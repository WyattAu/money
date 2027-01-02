#!/usr/bin/env bash
# Regenerate proofs/m3/RustDecimalRound.lean from rust_decimal 1.43.0.
#
# Requires:
# - aeneas + its pinned charon built at AENEAS_BUILD (see proofs/m2/STATUS.md);
# - rustup toolchain nightly-2026-11-25 with rustc-dev;
# - the crates.io source of rust_decimal 1.43.0 in the local cargo registry.
#
# Do NOT pass --extract-opaque-bodies to charon: it makes external core items
# transparent and pulls in core::str::pattern / SIMD, which Aeneas rejects.
# The aeneas preset already treats the current crate (rust_decimal) as
# transparent, so the rounding call graph extracts with bodies intact.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
aeneas_build="${AENEAS_BUILD:-/fast/aeneas-build}"
toolchain="${CHARON_TOOLCHAIN:-nightly-2026-11-25}"
target_dir="${CARGO_TARGET_DIR:-/fast/cargo-target-m2-charon}"
work="${WORK_DIR:-$aeneas_build/rust_decimal-round-src}"
out="${OUT_DIR:-$aeneas_build/rust_decimal-round-extract}"
registry_src="${RUST_DECIMAL_SRC:-$HOME/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rust_decimal-1.43.0}"

if [ ! -d "$registry_src" ]; then
  echo "missing rust_decimal 1.43.0 source at $registry_src" >&2
  echo "run: cargo fetch (in a project depending on rust_decimal =1.43.0)" >&2
  exit 1
fi

rm -rf "$work"
cp -a "$registry_src" "$work"
chmod -R u+w "$work"

cd "$work"
RUSTUP_TOOLCHAIN="$toolchain" CARGO_TARGET_DIR="$target_dir" \
  "$aeneas_build/aeneas/charon/bin/charon" cargo \
  --preset=aeneas \
  --start-from 'rust_decimal::decimal::_::round_dp_with_strategy' \
  --start-from 'rust_decimal::decimal::_::mantissa' \
  --dest-file=rust_decimal_round.llbc

rm -rf "$out"
mkdir -p "$out"
"$aeneas_build/aeneas/bin/aeneas" -backend lean -dest "$out" rust_decimal_round.llbc

cp "$out/RustDecimalRound.lean" "$here/RustDecimalRound.lean"
sha256sum "$here/RustDecimalRound.lean"
