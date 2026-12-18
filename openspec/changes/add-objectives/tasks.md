# Tasks

## 1. Data

- [x] 1.1 Add `Objective` and `objectives` to `Battlefield`, with validation (at least one, unique names, on the board); verify with tests for "Objective on the edge" and "Objective past the edge"
- [x] 1.2 Parse `[[objectives]]` in `content::parse_map` and add three objectives to `test-field.toml`; verify with tests for "Three objectives", "No objectives" and "Duplicate name and two decimal places"

## 2. Control

- [x] 2.1 Add `CONTROL_RANGE` and the count of models within it, using ADR 0016's edge-to-edge check; verify with tests for "Exactly 3 m", "Just outside", "Base over the objective" and "Destroyed model"
- [x] 2.2 Decide control from the counts; verify with tests for "Three against two", "Equal counts", "Nobody near", "One model alone" and "Two units of one player"

## 3. Scoring and match end

- [x] 3.1 Score in `end_round` and emit `RoundScored`; verify with tests for "Split control", "Scores add up", "Nothing controlled", "Left before the round ended", "Held last round, lost this round", "Report order" and "No scoring when a side is wiped out"
- [ ] 3.2 Decide the winner by score at the last round, add scores to `MatchResult`, and move the old no-winner test to equal scores; verify with tests for "Higher score wins", "Equal scores", "Last round decides it" and "Wipeout beats score"
- [x] 3.3 Extend the random-order property test to score every round and check scores never fall and the winner matches the scores; verify every match still ends and replays exactly
- [x] 3.4 Document objectives, scoring and the map format change in `crates/rules/README.md` and `crates/content/README.md`; verify `cargo test --workspace`, clippy, the wasm builds of `rules` and `content`, and `scripts/fitness/rules-crate-purity.sh` pass

## Workflow follow-up

- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR (ADR 0008); ADR 0015's lifecycle action handles the merge when the run is clean.
