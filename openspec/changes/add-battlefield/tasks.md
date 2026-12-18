# Tasks

## 1. Geometry

- [x] 1.1 Add `crates/rules/src/battlefield.rs` with `Tenths`, `Position`, `Zone` and `Battlefield` (validated), edge-to-edge "within", overlap, board-bound and zone checks per design.md; verify with tests for "Position between whole meters", "Exactly 2 m apart", "Just over", "Diagonal measured exactly", "Touching bases", "Overlapping bases", "Base on the edge" and "Base over the edge"
- [x] 1.2 Add the unit-spread check; verify with tests for "Line of five", "Two separate groups" and "Single model unit"

## 2. Data

- [ ] 2.1 Add `base` to `ModelProfile` and faction files, and update both fixtures; verify with tests for "Trooper and vehicle bases", "Missing base" and "Base too small or too precise", and that all existing army-data tests pass
- [ ] 2.2 Add `content::parse_map` and `test-field.toml`; verify with tests for "Standard test map", "Zone past the edge", "Overlapping zones", "Two decimal places" and "Missing zone and misspelled field"

## 3. Deployment

- [ ] 3.1 Move the first-player roll before a new deployment phase in `Match::from_armies(settings, battlefield, a, b, dice)`; verify with tests for "Higher roll goes first", "Tie is rolled again", "Natural 6 against natural 1", "Roll comes before any placement", "Two different factions" and "Mirror match"
- [ ] 3.2 Add the `Place` order, its checks and events; verify with tests for "Whole unit in zone", "One base over the zone line", "Missing a model" and "Unit already placed"
- [ ] 3.3 Implement placement order and the end of deployment; verify with tests for "Winner places first", "Larger army finishes", "Round 1 waits for the last placement", "Pass during deployment" and "Placing out of turn"
- [ ] 3.4 Extend the random-order property test to deploy random legal placements before playing; verify every match still ends and replays exactly
- [ ] 3.5 Document the battlefield, map format and `Place` order in `crates/rules/README.md` and `crates/content/README.md`; verify `cargo test --workspace`, clippy, the wasm builds of `rules` and `content`, and `scripts/fitness/rules-crate-purity.sh` pass

## Workflow follow-up

- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR (ADR 0008); ADR 0015's lifecycle action handles the merge when the run is clean.
