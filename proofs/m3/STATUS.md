# M3 status (2027-01-02): selective extraction of rust_decimal rounding

## What M2 actually delivered

`proofs/m2/extracted/M2Probe.lean` was generated from `m2_probe.llbc`, where
`rust_decimal` is a foreign crate. Charon therefore left
`rust_decimal::decimal::Decimal` and `round_dp_with_strategy` as axioms:
`M2Probe.lean` defines `round_half_to_even` only as a wrapper around
uninterpreted Decimal operations. It cannot support the planned M3 theorem
`specRoundSigned ≡ extracted`, because the implementation body is not in the
model.

A full-crate extraction of `rust_decimal` also fails in Aeneas on unrelated
code (`core::str::pattern`, serde visitors, nested-loop breaks). Neither
M2 artifact is a usable M3 premise.

## What this directory contains

`RustDecimalRound.lean` is an Aeneas Lean model of the actual rounding path,
extracted selectively from the `round_dp_with_strategy` and `mantissa` call
graph of rust_decimal 1.43.0:

- `decimal.Decimal` (fields `lo`, `mid`, `hi`, `flags`), `RoundingStrategy`
  (all 12 variants), `flags`, `from_parts`, `scale`, `is_zero`,
  `is_sign_negative`;
- `constants.POWERS_10` and the `ops.array` arithmetic helpers
  (`div_by_u32`, `mul_by_u32`, `cmp_internal`, `sub_by_internal`,
  `add_one_internal`, `manage_add_by_internal`);
- `decimal.Decimal.round_dp_with_strategy` with all four loop bodies;
- `decimal.Decimal.mantissa`.

Provenance:

| Item | Value |
|---|---|
| rust_decimal source | 1.43.0 (crates.io) |
| charon | aeneas-pinned build, commit bea3fcc27f625ee05ffe2a1acd1d761e8d2f32b9 |
| aeneas | git f06cd91 |
| toolchain | nightly-2026-11-25 (rustc 1.102.0-nightly) |
| `rust_decimal_round.llbc` sha256 | `54fd4d0a789872c91f8ce7942c4a07163d24032c6bf5c6df8bad9a641947d633` |
| `RustDecimalRound.lean` sha256 | `e8c0e6878fe0f158cb0feecb1903a1632d513b95556b4c056fcdc8adf5312d6d` |

`extract.sh` reproduces the Lean file.

## Remaining trusted externals

The generated file declares 4 `axiom`s, all from `core` iterator methods that
Aeneas's Lean library does not model:

- `core.iter.traits.iterator.Iterator.all.default`
- `core.slice.iter.Iter.Insts.CoreIterTraitsIteratorIteratorSharedAT.all`
- `core.slice.iter.IterMut.Insts.CoreIterTraitsIteratorIteratorMutAT.all`
- `core.slice.iter.IterMut.Insts.CoreIterTraitsDouble_endedDoubleEndedIteratorMutT.next_back`

Only the slice `Iter::all` axiom is on the rounding path, via
`ops.array.is_all_zero` (`bits.iter().all(|b| *b == 0)`). Before an end-to-end
kernel-checked theorem, supply a Lean definition for that method (Aeneas
recommends `-split-files` for unknown externals) or replace `is_all_zero` with
an explicit loop and prove the rewrite equivalent.

## Next steps

1. Build `RustDecimalRound.lean` against the Aeneas Lean library
   (`backends/lean`, Lean v4.38.0-rc2 + mathlib) on hosting01. This was not
   yet run: hosting01 rebooted during provisioning and no Lean build has been
   executed on this workstation (standing rule).
2. Discharge the `Iterator::all` axiom as above so no `axiom` remains on the
   rounding path.
3. Model `from_i128_with_scale` (the probe wrapper's constructor; it failed
   Aeneas translation at decimal.rs:480) directly in Lean, then state the M3
   theorem against `Decimal.round_dp_with_strategy` and `Decimal.mantissa`.
4. Until the full theorem lands, the fixture theorem in
   `proofs/rounding-conformance` remains the checked evidence (450 rows,
   kernel `decide`).
