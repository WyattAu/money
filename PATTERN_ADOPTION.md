# Pattern adoption: decimal-money

Relationship of this crate to the WyattAu pattern canon
(`pattern-standards/references/catalog.md`). Validated by
`pattern-standards/scripts/adoption-check.py`.

| Pattern | Status | Evidence |
|---|---|---|
| P11 | adopted | src/amount.rs:165 (ratio allocation over minor units), src/amount.rs:236 (undistributed units go to largest remainders), src/amount.rs:252 (sum of parts must equal the original), tests/proptest.rs:168 (allocate_parts_sum_exactly) |
| P12 | adopted | src/amount.rs:285 (Add rejects mixed currencies), src/amount.rs:303 (Sub likewise), src/fx.rs:28 (cross-currency only via explicit FxRate; zero and negative rates rejected) |
| P64 | adopted | tests/proptest.rs:32, tests/proptest.rs:168 (proptest suites over currencies, allocation, rounding) |
| P15 | n/a | src/amount.rs:233 (no floats in the domain: rust_decimal cannot form NaN or Inf; overflow is checked and returns MoneyError) |
| T27 | n/a | canon baseline line names this repo; code shows no implementation of T27: pure decimal arithmetic (src/amount.rs), no ledger, journal, debit, or credit surface; ledger ownership sits in consuming crates |
