# Tasks

## 1. Rules-crate profiles

- [x] 1.1 Add `crates/rules/src/army.rs` with `WeaponProfile`, `ModelProfile`, `UnitProfile`, `Army` and `InvalidStat`, validated constructors and shared range constants used by `attack`; verify with tests for "Range limits are accepted" and a boundary test that `attack::InvalidInput` agrees
- [ ] 1.2 Add `UnitSetup::from_profile`, `Match::from_armies`, and `Unit::name()` / `models()` with current Health; verify with tests for "Two different factions", "Mirror match" and "Leader and troops at start", and that all existing turn-sequence tests still pass

## 2. Content crate

- [ ] 2.1 Create `crates/content` (depends on `rules` and `toml` 1.x), add it to the workspace, and implement `parse_faction` for well-formed valid files; verify with tests for "Two-unit army in file order", "Leader with a Ward among troops without one", "Ten identical models", "Entry without a count", "Shared weapon", "Model without a Ward" and "Model without weapons" using the two fixtures
- [ ] 2.2 Implement value checks; verify with tests for "Accuracy of 1+", "Ward of 7+", "Model with 0 Health", "Count of 0", "Negative Penetration" and "Fractional Power"
- [ ] 2.3 Implement structure checks; verify with tests for "Misspelled weapon name", "Weapon defined twice", "Weapon without Penetration", "Model without Armor", "Misspelled stat name", "Army with no units" and "Unit with no models"
- [ ] 2.4 Implement problem collection and malformed-file handling; verify with tests for "Two problems in one file", "Unclosed quote" and "One bad unit among good ones"
- [ ] 2.5 Document `crates/content` and the file format in `crates/content/README.md`; verify `cargo build -p content --target wasm32-unknown-unknown`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `scripts/fitness/rules-crate-purity.sh` pass

## Workflow follow-up

- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR, then merge it (ADR 0008).
