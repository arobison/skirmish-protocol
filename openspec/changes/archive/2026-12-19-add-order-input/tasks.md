# Tasks

## 1. Rules queries

- [x] 1.1 Make `Match::check` public and add `path_cost`, `targets`, `can_charge` and `can_withdraw`; verify each leaves the match equal and rolls no dice

## 2. Bridge

- [x] 2.1 Turn the session into `MatchSession` with `applyOrder` and `checkOrder` over JSON mirror types (ts-rs); verify round trips and a rejection reason in Rust tests
- [x] 2.2 Add `turn`, `activeUnit`, `actionsLeft`, `eligibleUnits`, `activatedThisRound`, `hasMoved` to the snapshot, plus `openActions`, `pathCost` and `chargeNeeds`; verify the charge thresholds (7 m, 6.1 m, 12.1 m)

## 3. Client

- [x] 3.1 `MatchStore` with subscribe, apply and check; the scene and panel redraw from it
- [x] 3.2 Order controls for the selected unit; verify "Own eligible unit", "Enemy unit selected", "Unit that already activated", "Another unit during an activation", "Unit in combat", "Unit that already shot" and "Nothing to shoot at"
- [x] 3.3 Planning state for moves; verify "Squad moves in formation", "Click again replaces the plan", "Move around a block", "Every Shift-click is a possible end", "Plain click after Shift-clicks starts over", "Take back a leg that ran too far", "Take back the only segment", "Pull one model behind cover" and "New unit spot resets single placements"
- [x] 3.4 Path preview and Move used; verify "Flat move", "Move over a block" and "Mixed Move in one unit"
- [x] 3.5 Refused plans; verify "Path longer than Move", "Ending too close to an enemy" and "Plan fixed by a new click"
- [x] 3.6 Confirm and cancel; verify "Plan left unconfirmed", "Confirm a move" and "Cancel a planned shot"
- [x] 3.7 Shoot, Fight, Charge and Withdraw planning; verify "One target in combat", "Click an unmarked enemy", "Fight the only unit within reach", "Charge planned", "Longest path a whole number", "Longest path one tenth over", "Charge out of dice range" and "Withdrawal ends too close"
- [x] 3.8 Click routing while planning; verify "Click an enemy while planning a shot", "Click the table while planning a move" and the unchanged selection scenarios
- [x] 3.9 Result line; verify "Shot that destroys a model", "Failed charge" and "Landed charge and fight"
- [x] 3.10 End activation and Pass; verify "End after one action", "Pass with units left", "No pass mid-activation" and "Second action ends the activation"
- [x] 3.11 Update `web/README.md` with how to play an activation; verify cargo test, clippy, `npm test`, `npm run build` and the fitness check pass

## Workflow follow-up

- Manual check on a WebGPU browser before archive (Austin), through a private artifact build.
- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR (ADR 0008).
