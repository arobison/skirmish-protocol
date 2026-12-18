# Tasks

## 1. Distance

- [x] 1.1 Make base distance 3D per ADR 0021 and route spread, keep-away and objective control through it; verify with "Exactly 2 m apart", "Just over", "Diagonal measured exactly", "Down from a roof", "Beside a 3 m roof edge", "Roof 3 m above the objective", "Roof 3.1 m above the objective" and the existing objective scenarios

## 2. Moving over terrain

- [x] 2.1 Add the swept-base versus outline test and per-leg climb; verify with "Brushing past a crate", "Onto a crate", "Over the crate and down", "Tallest piece sets the climb" and "Climb pushes past Move", and that the existing path length scenarios pass
- [x] 2.2 Add the one-level check for final positions and set elevation after a move; verify with "Hanging off the edge", "Straddling two heights", "Two pieces of the same height" and "Moved onto a crate"
- [x] 2.3 Reject placements over terrain; verify with "Base on a crate", "Base touching a crate" and "Deployed on the ground"

## 3. Property test and docs

- [ ] 3.1 Extend the random-order property test with a map that has terrain, so random legal moves climb; verify every match ends and replays exactly, and extend the `i128` worst-case test to the new predicates
- [ ] 3.2 Document climbing, levels and 3D distance in the rules README; verify `cargo test --workspace`, clippy, the wasm builds of `rules` and `content`, and `scripts/fitness/rules-crate-purity.sh` pass

## Workflow follow-up

- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR (ADR 0008); ADR 0015's lifecycle action handles the merge when the run is clean.
