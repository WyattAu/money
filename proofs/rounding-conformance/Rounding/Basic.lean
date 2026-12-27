/-!
# Rounding spec (mirror of decimal-money's documented policies)

SPEC.md §rounding as a total function over scaled-integer fixed point:
the amount is an integer mantissa `m` at scale `s`; rounding to
`p` places uses `factor = 10^(s - p)`; the result is the mantissa at
scale `p`. Domain v0: **non-negative** mantissas, where Lean's
truncated `/` and `%` coincide with the schoolbook quotient and
remainder (negative-amount midpoint semantics are a later iteration).

This file is the SPEC side of the extraction bridge
(proofs/README.md): the IMPLEMENTATION side is the fixture list the
real `decimal-money` produced (Rounding/Fixtures.lean, generated).
-/

namespace RoundingConformance

/-! The five `RoundingPolicy` constructors, same order as
decimal-money src/rounding.rs. -/

inductive Policy
  | halfUp | halfEven | halfDown | floor | ceiling

/-- SPEC §rounding: round scaled mantissa `m` to places `p` via
`factor = 10^(s - p)` under policy `pol`. -/
def specRound (m : Int) (factor : Nat) (pol : Policy) : Int :=
  let f : Int := factor
  let q := m / f
  let r := m % f
  match pol with
  | .floor => q
  | .ceiling => if r = 0 then q else q + 1
  | .halfUp => if 2 * r ≥ f then q + 1 else q
  | .halfDown => if 2 * r > f then q + 1 else q
  | .halfEven =>
      if 2 * r > f then q + 1
      else if 2 * r < f then q
      else if q % 2 == 0 then q else q + 1

/-- Iteration 2: the signed domain. `rust_decimal` rounds the decimal
value, so on negatives the policies mirror: half-policies are
sign-symmetric, and floor/ceiling swap (floor of a negative is the
ceiling of its magnitude, negated). Stated against the extracted
negative-magnitude fixtures rather than assumed. -/
def specRoundSigned (m : Int) (factor : Nat) (pol : Policy) : Int :=
  if m ≥ 0 then specRound m factor pol
  else
    let a := -m
    match pol with
    | .floor => -(specRound a factor .ceiling)
    | .ceiling => -(specRound a factor .floor)
    | .halfUp => -(specRound a factor .halfUp)
    | .halfDown => -(specRound a factor .halfDown)
    | .halfEven => -(specRound a factor .halfEven)

end RoundingConformance
