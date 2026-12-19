# Proposal

## Why

The browser page (#68) shows a match but nobody can play it: every rule lives behind Rust tests. This change lets a player run an activation by clicking: select a unit, plan a move, charge, shot, fight or withdrawal, see what it would cost and whether the rules allow it, confirm it, and see what happened.

Pillars served: 1 (every activation is a real choice: the player places models and picks targets, and sees the options the rules leave open) and 3 (learn it in one match: a refused plan says which rule refuses it, and every result is described).

## What Changes

- Order controls (Move, Charge, Shoot, Fight, Withdraw, End activation, Pass) for the selected unit when its owner's turn lets it act. Only actions the rules allow now can be used. Hot-seat: the controls follow whose turn it is.
- Moves, charges and withdrawals: click a spot and the unit goes there in formation; Shift-click extends the path, each Shift-clicked spot a possible end; Backspace takes back the last segment; click one model then a spot to place it alone. The preview draws each path and end base and shows Move used, climbs counted.
- Charges pick their target first, then their paths, and show the 2-dice total needed.
- Shoot and Fight mark the enemy units the rules allow as targets; click one to target it.
- Every plan is checked by the rules as it changes. A refused plan shows the rules' reason and cannot be confirmed. Nothing happens until Confirm or Enter; Escape cancels.
- After each order the battlefield redraws and one line says what happened (hits, failed saves, models destroyed, charge roll, turn handover).
- While an order is planned, clicks go to the plan, not to selection (MODIFIES two battlefield-view requirements).

Out of scope:

- Turn and round indicator, scores, deployment by hand, match start and end screens (#70). The auto-placed starter match stays until #70 replaces it.
- Odds before committing and the full roll log (#17); range rings and sight lines.
- Online play (#14, #15) and the AI opponent (#18). Undo after confirm (dice can't be taken back).
- Keyboard shortcuts beyond Enter and Escape, drag-to-move, animation.

## Capabilities

### New Capabilities

- `order-input`: how a player plans, previews, confirms or cancels orders on the page, and how results are reported.

### Modified Capabilities

- `battlefield-view`: "Clicking a model selects it" and "Clicking elsewhere clears the selection" apply only while no order is being planned.

## Impact

- `crates/web-bridge`: the session keeps the match and takes orders; new entry points to apply an order and to check one without changing anything; snapshot gains whose turn it is, the active unit, actions left, eligible units and per-unit activation state. Order, event and result types are generated for TypeScript.
- `crates/rules`: read-only queries only (check an order, the cost of a planned path, a unit's open targets). No rule changes.
- `web/`: a match store, planning state, order controls, path preview and result line.
- New ADR 0026: orders cross the bridge as JSON; the page previews only through the rules' own check.
- #70 (match flow) builds on the store and the apply entry point; split agreed with that thread.
- Tier 2: a new public interface (orders across the bridge) and an ADR.
- Refs #69.
