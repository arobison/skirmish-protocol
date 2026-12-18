# Tasks

## 1. Input and validation

- [x] 1.1 Replace the attack input with attacking models, target models and per-pair reach; move existing tests to it with assertions unchanged; verify with "Attack count", "Mixed weapons", "Accuracy out of range", "Negative Penetration", "Target already destroyed" and "One target model out of range", and that all unchanged attack-resolution scenario tests pass

## 2. One attack at a time

- [x] 2.1 Resolve attacks one at a time in attacker order; verify with "Only hits roll to harm", "Only harms roll to save", "Rolls follow each attack" and "Unit destroyed before all saves are rolled"
- [x] 2.2 Pick the target model per attack; verify with "Nearest model takes it", "Undamaged unit loses its first model first", "Several damaged models", "Damaged model further away", "Next attack picks again after a kill" and "Damage builds up on one model"
- [x] 2.3 Use per-pair cover and high ground and the picked model's stat line; verify with "Nearest model is in cover", "Nearest model in the open", "Leader saves with its own Armor" and "Tougher model is harder to harm"
- [x] 2.4 Skip attacks with no model to hit; verify with "One attacker sees nothing" and "Last visible model destroyed"
- [x] 2.5 Add attacker and target to log entries; verify with "Log matches the dice" and that "Replay an attack" and "Totals agree with the log" still pass

## 3. Docs

- [ ] 3.1 Update the rules README for the new attack input; verify `cargo test --workspace`, clippy, the wasm build of `rules`, and `scripts/fitness/rules-crate-purity.sh` pass

## Workflow follow-up

- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR (ADR 0008); ADR 0015's lifecycle action handles the merge when the run is clean.
