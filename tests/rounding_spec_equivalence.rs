//! Spec-equivalence sweep (track B, iteration 3): the Lean mirror's
//! `specRoundSigned` (accounting-spec §rounding, proofs/rounding-conformance)
//! ported to Rust and checked against the REAL `round_to_with_policy`
//! exhaustively on the small-mantissa domain plus stratified boundary
//! classes — complementing the 450-row kernel proof with ~100k rows
//! the Rust test loop can afford.
//!
//! Deterministic: no RNG, no proptest dependency. The sweep covers
//! every mantissa in [-5_000, 5_000] (both scales' midpoints,
//! quarter-points, and carries) plus a prime-stride sweep to ±1e6 for
//! high-digit coverage.

use decimal_money::{Currency, CurrencyAmount, RoundingPolicy};
use rust_decimal::Decimal;

const SCALE: u32 = 2;

/// The Lean `RoundingConformance::specRoundSigned`, ported verbatim:
/// sign-mirrored fixed-point rounding of mantissa `m` to `factor`
/// (10^(scale - places)).
fn spec_round_signed(m: i128, factor: i128, policy: RoundingPolicy) -> i128 {
    let q = m / factor;
    let r = m % factor;
    if m >= 0 {
        match policy {
            RoundingPolicy::Floor => q,
            RoundingPolicy::Ceiling => {
                if r == 0 {
                    q
                } else {
                    q + 1
                }
            }
            RoundingPolicy::HalfUp => {
                if 2 * r >= factor {
                    q + 1
                } else {
                    q
                }
            }
            RoundingPolicy::HalfDown => {
                if 2 * r > factor {
                    q + 1
                } else {
                    q
                }
            }
            RoundingPolicy::HalfEven => {
                if 2 * r > factor || (2 * r == factor && q % 2 != 0) {
                    q + 1
                } else {
                    q
                }
            }
        }
    } else {
        let a = -m;
        match policy {
            RoundingPolicy::Floor => -spec_round_signed(a, factor, RoundingPolicy::Ceiling),
            RoundingPolicy::Ceiling => -spec_round_signed(a, factor, RoundingPolicy::Floor),
            RoundingPolicy::HalfUp => -spec_round_signed(a, factor, RoundingPolicy::HalfUp),
            RoundingPolicy::HalfDown => -spec_round_signed(a, factor, RoundingPolicy::HalfDown),
            RoundingPolicy::HalfEven => -spec_round_signed(a, factor, RoundingPolicy::HalfEven),
        }
    }
}

fn places_factor(places: u32) -> i128 {
    10i128.pow(SCALE - places)
}

#[test]
fn spec_matches_implementation_exhaustive_small_domain() {
    let policies = [
        RoundingPolicy::HalfUp,
        RoundingPolicy::HalfEven,
        RoundingPolicy::HalfDown,
        RoundingPolicy::Floor,
        RoundingPolicy::Ceiling,
    ];
    let mut checked: u64 = 0;
    for m in -5_000_i128..=5_000 {
        for &places in &[0_u32, 1] {
            let factor = places_factor(places);
            for &policy in &policies {
                let d = Decimal::from_i128_with_scale(m, SCALE);
                let out = CurrencyAmount::new(d, Currency::USD)
                    .round_to_with_policy(places, policy)
                    .amount;
                assert_eq!(
                    out.scale(),
                    places,
                    "scale drift at m={m} places={places} policy={policy:?}"
                );
                assert_eq!(
                    out.mantissa(),
                    spec_round_signed(m, factor, policy),
                    "m={m} places={places} policy={policy:?}: implementation diverged from the accounting-spec mirror"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 100_010, "exhaustive core row count");
}

#[test]
fn spec_matches_implementation_stratified_high_digits() {
    // Prime stride over ±1e6: lands on carries, nines, and long
    // mantissas the exhaustive core cannot reach. HalfEven carries the
    // parity midpoint logic — the strictest policy.
    let mut m = -1_000_003_i128;
    let mut checked: u64 = 0;
    while m <= 1_000_003 {
        for &places in &[0_u32, 1] {
            let factor = places_factor(places);
            let d = Decimal::from_i128_with_scale(m, SCALE);
            let out = CurrencyAmount::new(d, Currency::USD)
                .round_to_with_policy(places, RoundingPolicy::HalfEven)
                .amount;
            assert_eq!(
                out.mantissa(),
                spec_round_signed(m, factor, RoundingPolicy::HalfEven)
            );
            checked += 1;
        }
        m += 997;
    }
    assert!(checked >= 4_000, "stratified sweep coverage: {checked}");
}
