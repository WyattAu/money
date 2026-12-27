//! Rounding-fixture exporter for the accounting-spec extraction bridge
//! (track B). Prints an estate.data JSON document of rounding vectors
//! produced by the REAL implementation: for each (mantissa, policy,
//! places) row, the actual `round_to_with_policy` output mantissa at
//! the target scale.
//!
//! The Lean side (proofs/rounding-conformance) proves the SPEC's
//! rounding function agrees with every exported row — turning
//! accounting-spec's "mapping by review" into "mapping by extraction"
//! for this fixture set. Run: `cargo run --example export_rounding`.
//! Domain v0: non-negative mantissas at scale 2, places 0 and 1
//! (negative-amount truncation semantics are a later iteration).

use decimal_money::{Currency, CurrencyAmount, RoundingPolicy};
use rust_decimal::Decimal;

const SCALE: u32 = 2;
const PLACES: [u32; 2] = [0, 1];
/// Interesting mantissas at scale 2: zero, sub-midpoints, exact
/// midpoints for both factors (10, 100), above-midpoints, carries.
const MANTISSAS: [i128; 23] = [
    0, 1, 5, 10, 15, 25, 35, 49, 50, 51, 99, 100, 105, 115, 125, 149, 150,
    151, 249, 250, 255, 1234, 1255,
];
/// Iteration 2: their negatives (0 excluded — already covered), so the
/// bridge proves the sign-mirror semantics (floor↔ceiling swap,
/// half-policies symmetric), not just the non-negative core.
const NEGATIVE_MANTISSAS: [i128; 22] = [
    -1, -5, -10, -15, -25, -35, -49, -50, -51, -99, -100, -105, -115, -125,
    -149, -150, -151, -249, -250, -255, -1234, -1255,
];

fn policy_idx(p: RoundingPolicy) -> u8 {
    match p {
        RoundingPolicy::HalfUp => 0,
        RoundingPolicy::HalfEven => 1,
        RoundingPolicy::HalfDown => 2,
        RoundingPolicy::Floor => 3,
        RoundingPolicy::Ceiling => 4,
    }
}

fn main() {
    let mut rows: Vec<serde_json::Value> = Vec::new();
    let mut emit = |m: i128, rows: &mut Vec<serde_json::Value>| {
        for &p in &PLACES {
            for policy in [
                RoundingPolicy::HalfUp,
                RoundingPolicy::HalfEven,
                RoundingPolicy::HalfDown,
                RoundingPolicy::Floor,
                RoundingPolicy::Ceiling,
            ] {
                let d = Decimal::from_i128_with_scale(m, SCALE);
                let amt = CurrencyAmount::new(d, Currency::USD);
                let out = amt.round_to_with_policy(p, policy);
                let res = out.amount;
                assert_eq!(
                    res.scale(),
                    p,
                    "round_to_with_policy({p}) must produce scale {p}"
                );
                rows.push(serde_json::json!({
                    "m": m, "s": SCALE, "p": p,
                    "policy": policy_idx(policy),
                    "out": res.mantissa(),
                }));
            }
        }
    };
    for &m in &MANTISSAS {
        emit(m, &mut rows);
    }
    for &m in &NEGATIVE_MANTISSAS {
        emit(m, &mut rows);
    }
    let doc = serde_json::json!({
        "scale": SCALE,
        "rows": rows,
    });
    println!("{}", serde_json::to_string_pretty(&doc).unwrap());
}
