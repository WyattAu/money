# proofs/ - the extraction bridge (track B)

accounting-spec's Lean formalization (76 theorems, zero `sorry`s) proves
the money spec's *internal* algebra; its own header states the remaining
gap: **"the mapping to the Rust implementation is by review, not by
extraction."** This directory closes that gap for rounding, the policy
surface where money incidents actually live (see the 2026-12-27
x402 verify-amount incidents).

## The bridge

```text
decimal-money (implementation, crates.io)
  └─ examples/export_rounding.rs   runs the REAL round_to_with_policy
       │                           over mantissa×places×policy vectors;
       │                           prints rows as JSON (scale 2, places 0/1,
       │                           5 policies, non-negative domain v0)
       ▼
proofs/gen_fixtures.py             wraps rows into
  ├─ rounding-conformance/Rounding/Fixtures.lean   (the Lean fixture list)
  └─ fixtures.json                 (estate.data envelope, kind
                                    money.rounding-fixtures)

proofs/rounding-conformance/       Lean 4 core only (no mathlib),
  ├─ Rounding/Basic.lean           SPEC side: Policy + specRound over
  │                                scaled-integer fixed point
  └─ RoundingConformance.lean      theorem conformance : ∀ row ∈ fixtures,
                                   specRound row = implementation output
                                   -- by decide (kernel-checked)
```

Gate: `lake build` (hosting01, elan; lean-toolchain v4.35.0). The
theorem is checked by the kernel on every build, so the bridge cannot
silently rot, and regenerating fixtures re-proves it.

## Regenerate

```sh
cargo run --example export_rounding | python3 proofs/gen_fixtures.py
```

## Scope and honest limits (v0)

- Non-negative mantissas only: Lean's truncated `/`/`%` are the
  schoolbook quotient/remainder there; negative-amount midpoint
  semantics are the next iteration (rust_decimal rounds on the decimal
  value; the mirrored Int arithmetic must split sign first).
- Coverage is the fixture set (230 rows), not all of ℝ: this proves
  *agreement on the extracted corpus*, plus the SPEC function's
  definition. Full equivalence needs a mathematical proof of specRound
  ≡ rust_decimal's algorithm (Iterations.md extraction roadmap).
- The `fixtures.json` envelope (kind `money.rounding-fixtures`) is
  durable state under the estate.data standard; schemas/kinds/ carries
  its schema when a second consumer appears (EP-3).
