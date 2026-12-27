import Rounding.Basic
import Rounding.Fixtures

/-!
# Extraction conformance: SPEC ↔ implementation

The theorem that turns accounting-spec's "mapping by review" into
"mapping by extraction" for the rounding fixture set: every row the
REAL `decimal-money` exported (`cargo run --example export_rounding`)
is reproduced by the SPEC function `RoundingConformance.specRound`.

Kernel-checked by `decide` on every build — the bridge cannot silently
rot; regenerating fixtures re-proves it (proofs/README.md, track B).
-/

open RoundingConformance

/-- For every extracted fixture row — positive and negative — the
SPEC's signed rounding function equals the implementation's output
mantissa. -/
theorem conformance :
    ∀ (m : Int) (f : Nat) (pol : Policy) (out : Int),
      (m, f, pol, out) ∈ fixtures → specRoundSigned m f pol = out := by
  decide
