# Tasks

## 1. Data

- [x] 1.1 Add `height` to `ModelProfile` and a required `height` key to faction files; add `height = 2.0` to fixtures and tests; verify with tests for "Trooper and walker heights", "Missing Height" and "Height of 0 or too precise", and that existing tests pass
- [ ] 1.2 Add `[[terrain]]` to map files and `TerrainPiece` to `Battlefield`; verify with tests for "One ruin", "Open field", "Overlapping pieces", "L-shaped outline", "Corner past the edge", "Corner on the edge" and "Two corners and no height"
- [ ] 1.3 Add `elevation` to models (always 0); verify with "Deployed on the ground"

## 2. Sight geometry

- [ ] 2.1 Add `Point3`, the eye and the five sight points with exact base-point rounding; verify with "Points of a 2 m model straight ahead", "Chest of a 2.5 m model" and "Diagonal target"
- [ ] 2.2 Implement the segment-versus-prism test; verify with "Behind a tall wall", "Wall exactly at eye height" and unit tests for touching a corner and a face
- [ ] 2.3 Implement the segment-versus-cylinder test and the skip rules; verify with "Line passes over a short model", "Hidden behind an enemy model", "Hidden behind the target's squadmate" and "Squadmate in front"

## 3. The query

- [ ] 3.1 Add `Match::sight` and `SightReport` with visible, cover and high ground; verify with "Open ground", "Only the head shows", "Head over a low wall", "Hidden target has no cover result", "Partly hidden by a model only", "Exactly 2 m higher", "Just under 2 m higher", "Target higher than the shooter" and "Report of a low wall"
- [ ] 3.2 Add the worst-case overflow test on a 1000 m map and the linear operation-count test
- [ ] 3.3 Document terrain, `height` and the sight query in the rules and content READMEs; verify `cargo test --workspace`, clippy, the wasm builds of `rules` and `content`, and `scripts/fitness/rules-crate-purity.sh` pass

## Workflow follow-up

- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR (ADR 0008); ADR 0015's lifecycle action handles the merge when the run is clean.
