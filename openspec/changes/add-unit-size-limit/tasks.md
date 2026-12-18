# Tasks

## 1. Rules

- [x] 1.1 Add `MAX_UNIT_MODELS` and `InvalidStat::UnitTooLarge` to `crates/rules/src/army.rs`, and refuse more than 20 models in `UnitProfile::new`; verify with a unit test at 20 and 21 models

## 2. Faction files

- [ ] 2.1 Sum a unit's counts in `crates/content` before building its models and report an oversized unit at the unit; verify with tests for "Exactly 20 models", "21 models across two entries" and "Mistyped count"
- [ ] 2.2 Document the limit in `crates/content/README.md`; verify `cargo test --workspace`, clippy, the wasm builds of `rules` and `content`, and `scripts/fitness/rules-crate-purity.sh` pass

## Workflow follow-up

- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR (ADR 0008); ADR 0015's lifecycle action handles the merge when the run is clean.
