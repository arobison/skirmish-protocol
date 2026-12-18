# Tasks

## 1. Data and reach

- [ ] 1.1 Add the required weapon `kind` to faction files and `WeaponProfile`; update fixtures; verify with tests for "One of each kind", "Weapon without a kind" and "Unknown kind", and that existing army-data tests pass
- [ ] 1.2 Add `REACH`, the in-combat query, and the not-in-combat check on move; verify with tests for "Exactly 1 m apart", "1.1 m apart", "Move while in combat" and "Charge while in combat"

## 2. Charge

- [ ] 2.1 Add `Action::Charge` and its checks before any roll; verify with tests for "Paths end within reach", "No path ends within reach", "Charge ends near a second enemy unit", "Charge through a screening enemy" and "Path of 12.1 m"
- [ ] 2.2 Roll the charge and apply it; verify with tests for "Roll exactly the longest path", "Roll one tenth short", "Double 1", "Failed charge as the first action", "Move, then charge and fight" and "Charge, then asked"

## 3. Fight

- [ ] 3.1 Add `Action::Fight`, strikers and weapon choice; verify with tests for "Fight a unit within reach", "Fight a unit out of reach", "Fight twice", "Front two of five strike", "First of two close-combat weapons" and "Model with only a ranged weapon"
- [ ] 3.2 Resolve strikes with nearest-model hits and no cover; verify with tests for "Fighting into cover", "Nearest of two", "Two equally near, one damaged" and "Two equally near and equally damaged"
- [ ] 3.3 Add strike back; verify with tests for "Survivor strikes back", "Destroyed models do not strike back", "Target wiped out", "Strike back before activating" and "Strike back after activating"

## 4. Withdraw and reports

- [ ] 4.1 Add `Action::Withdraw`; verify with tests for "Withdraw clear of the enemy", "Withdraw ends within 1 m", "Withdraw after fighting", "Withdraw when not in combat" and "Nothing after a withdraw"
- [ ] 4.2 Add the charge, fight and withdraw events; verify with tests for "Report of a failed charge" and "Report of a fight with strike back"

## 5. Property test and docs

- [ ] 5.1 Extend the random-order property test with random legal charges, fights and withdrawals; verify every match ends and replays exactly
- [ ] 5.2 Document the new actions and the `kind` key in the rules and content READMEs; verify `cargo test --workspace`, clippy, the wasm builds and `scripts/fitness/rules-crate-purity.sh` pass

## Workflow follow-up

- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR (ADR 0008); ADR 0015's lifecycle action handles the merge when the run is clean.
