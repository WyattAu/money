# M2 status (2026-12-30): Charon extraction ✓ - Aeneas Lean generation BLOCKED on OCaml provisioning

## What succeeded

- charon v0.1.343 installed (built with its pinned nightly-2026-11-25
  + rustc-dev; `cargo +nightly-2026-11-25 install --locked --git
  https://github.com/AeneasVerif/charon.git charon` - plain stable
  fails: libspecr needs `#![feature]`).
- `charon cargo --preset=aeneas` over the probe crate (dep:
  rust_decimal 1, fn round_half_to_even via round_dp_with_strategy)
  produced **m2_probe.llbc (159 KB)**: rust_decimal + the probe
  extract cleanly to LLBC. The M2 prerequisite is met.

## What was blocked (now resolved: opam provisioned at /fast/aeneas-build - OCaml 5.3.0 + 59 pkgs + ppx_deriving_hash; aeneas binary at /fast/aeneas-build/aeneas/bin/aeneas; regenerate LLBC with aeneas/charon/bin/charon)

- The LLBC → Lean step runs the **aeneas OCaml engine**: no opam on
  this box, no ghcr image at ghcr.io/aeneasverif/aeneas. Next session:
  `opam init && opam repository add aeneas-verif
  https://github.com/AeneasVerif/opam-repository.git && opam install
  aeneas` (their README's provisioning path), then re-run with
  aeneas' charon-matched build.
- Artifacts preserved here: probe_lib.rs, probe_Cargo.toml,
  m2_probe.llbc.

## The prize (unchanged)

M3: prove RoundingConformance.specRoundSigned ≡ extracted round_dp -
upgrading equivalence evidence from "104k tested rows" to "all
inputs, machine-checked".
