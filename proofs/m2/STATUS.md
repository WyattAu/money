# M2 status (corrected 2027-01-02)

The M2 probe artifacts are preserved here as history:

- `probe_lib.rs`, `probe_Cargo.toml`: the probe crate (`round_half_to_even`).
- `m2_probe.llbc`, `extracted/M2Probe.lean`: Charon and Aeneas output for the
  probe crate. In this crate `rust_decimal` is foreign, so Charon emitted
  `Decimal` and `round_dp_with_strategy` as axioms. The Lean model contains
  the wrapper only, not the rounding algorithm, so it cannot be the premise of
  M3 (`specRoundSigned ≡ extracted`).

Provisioning that remains valid: Aeneas engine at
`/fast/aeneas-build/aeneas/bin/aeneas`, its pinned Charon at
`/fast/aeneas-build/aeneas/charon/bin/charon`, toolchain
`nightly-2026-11-25` (with `rustc-dev`).

The usable extraction, with bodies intact, is in `proofs/m3/`. See
`proofs/m3/STATUS.md` for the recipe, hashes, remaining trusted externals, and
next steps.
