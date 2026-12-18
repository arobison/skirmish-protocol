# Tasks

## 1. Data and budget

- [ ] 1.1 Add `move_distance` to `ModelProfile` and a required `move` key to faction files; update fixtures; verify with tests for "Trooper and leader speeds", "Missing Move" and "Move of 0 or too precise", and that existing army-data tests pass
- [ ] 1.2 Add the 2-action budget and the moved-this-activation flag; verify with tests for "Move twice", "One action then end", "Moved, then asked" and "New activation next round", and that existing turn-sequence tests pass

## 2. The move action

- [ ] 2.1 Add `Action::Move`, its validation order and the `UnitMoved` event; verify with tests for "Move part of a unit", "Move that moves nothing" and "Report of a two-leg move"
- [ ] 2.2 Implement path length per ADR 0017; verify with tests for "Exactly the full Move", "One tenth too far" and "Diagonal leg rounds up"
- [ ] 2.3 Implement enemy crossing and the 1 m keep-away; verify with tests for "Through a friendly model", "Through an enemy model", "Around an enemy model", "Ending exactly 1 m away" and "Ending 1.1 m away"
- [ ] 2.4 Apply the battlefield checks to final positions; verify with tests for "Move breaks unit spread" and "Ending on a friendly model"

## 3. Property test and docs

- [ ] 3.1 Extend the random-order property test to take random legal moves; verify every match ends and replays exactly, and add the `i128` worst-case test
- [ ] 3.2 Document the move action and the `move` key in the rules and content READMEs; verify `cargo test --workspace`, clippy, the wasm builds of `rules` and `content`, and `scripts/fitness/rules-crate-purity.sh` pass

## Workflow follow-up

- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR (ADR 0008); ADR 0015's lifecycle action handles the merge when the run is clean.
