# AGENTS.md; money

<!-- gen-agents-md v1 managed: begin (regenerate with scripts/gen-agents-md.py) -->

Generated 2027-01-02 from engineering-standards/estate.yml.

**What this is**: Publishes decimal-money. Accounting core.

| Registry | |
|---|---|
| area | money |
| status | support |
| crates.io | `decimal-money` |
| site | <https://money.wyattau.com/> |
| docs tier | k |

**Canon**: validation ladder and invariants live in engineering-standards/
AGENTS.md; fleet rules in ~/.config/opencode/instructions/; key pattern
in the estate-keys skill. Dogfood before writing: `gh search code --owner WyattAu`.
<!-- gen-agents-md v1 managed: end -->

<!-- hand-authored: preserved on regeneration -->
## Hard rules

- (repo-specific rules; what would break if an agent ignored them?)

## Known traps

- (lessons that cost real debugging time)
<!-- end hand-authored -->

## Where the truth lives

| Concern | File |
|---|---|
| Repo purpose and usage | `README.md` |
| Requirements | `REQUIREMENTS.md` |
| Threat model | `THREAT-MODEL.md` |
| Pattern adoption | `PATTERN_ADOPTION.md` |
| Security policy | `SECURITY.md` |
| Proofs | `proofs/` |
| Supply-chain audits | `deny.toml` |
| CI gates | `.github/workflows/ci.yml` |
