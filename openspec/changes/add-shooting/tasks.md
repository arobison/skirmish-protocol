# Tasks

## 1. Data

- [x] 1.1 Add `range` and `heavy` to weapons and faction files; update fixtures; verify with "Rifle and pistol ranges", "Ranged weapon without a range", "Blade with a range" and "Heavy launcher", and that existing army-data tests pass

## 2. The shoot action

- [ ] 2.1 Add `Action::Shoot` and its checks; verify with "Shooting a friendly unit", "Shoot twice", "Shoot again next round", "Shooting from combat", "Shooting into a fight", "Target hidden" and "Only heavy weapons, after moving"
- [ ] 2.2 Build the attack input from sight and range; verify with "Whole unit fires at one target", "Two ranged weapons and a blade", "Exactly at range", "Just out of range", "Only the nearer model is in range" and "One model can't see"
- [ ] 2.3 Apply the heavy rule; verify with "Moved, then shot" and "Shot, then moved"
- [ ] 2.4 Report shooting with weapon names in the log; verify with "Report of a shoot action"

## 3. Property test and docs

- [ ] 3.1 Extend the random-order property test to take random legal shoot actions; verify every match ends and replays exactly
- [ ] 3.2 Document the shoot action, `range` and `heavy` in the rules and content READMEs; verify `cargo test --workspace`, clippy, the wasm builds of `rules` and `content`, and `scripts/fitness/rules-crate-purity.sh` pass

## Workflow follow-up

- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR (ADR 0008); ADR 0015's lifecycle action handles the merge when the run is clean.
