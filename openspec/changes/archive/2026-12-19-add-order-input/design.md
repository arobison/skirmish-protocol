# Design

## Context

Built: the full rules (`crates/rules`: move, charge, fight, withdraw, shoot, end activation, pass, all through `Match::apply`), and the read-only page from `add-battlefield-view` (`web/`, `crates/web-bridge`, ADR 0025). The bridge today starts a match, auto-places units and returns a snapshot; it takes no orders. Match flow (#70, `add-match-flow`) is specced in parallel and builds after this change on the same store and bridge. See proposal.md and the delta specs.

ADRs this design relies on: 0003 (pure rules crate), 0004, 0005, 0011 (orders in, events out), 0013, 0016/0017/0021 (tenths, rounded legs, climbs), 0021 (three.js client, HTML HUD), 0025 (snapshot bridge, Vitest scenarios). It adds ADR 0026.

## Goals / Non-Goals

**Goals:** play a whole round hot-seat by clicking; every preview value from the rules; every scenario tested without a GPU.

**Non-Goals:** odds and the roll log (#17), turn HUD and match screens (#70), online (#14).

## Decisions

### Rules crate: read-only queries only

- Make `Match::check(&Order) -> Result<(), OrderError>` public (it already exists and changes nothing).
- Add `Match::path_cost(unit, model, points) -> Option<Tenths>`: a model's path length with climbs, as `check_paths` measures it.
- Add `Match::targets(unit, kind) -> Vec<UnitId>` for Shoot and Fight, from the existing `check_shoot` / `check_fight`, and `Match::can_charge` / `can_withdraw` beside `can_move`.
- Charge total needed = longest `path_cost`, rounded up to whole meters; a bridge helper, tested against the close-combat thresholds.
- No rule changes, so no existing scenario changes. A test asserts each query leaves the match equal and rolls no dice.

### Bridge

- `BattlefieldSession` becomes `MatchSession` (wasm class) holding the match and a `SeededDice`. Locally the seed is fixed per page load; the server will hold it online (ADR 0006).
- `applyOrder(json) -> OrderResult` = `{result:"accepted", snapshot, events}` | `{result:"rejected", reason}`; `checkOrder(json) -> {ok:true} | {ok:false, reason}`; `pathCost`, `chargeNeeds`, `openActions(unit)` (each action usable or not, plus targets).
- Mirror types `OrderJson`, `ActionJson`, `EventJson` (serde + ts-rs) convert to and from rules types; reasons are the rules' `OrderError` text.
- Snapshot adds `turn`, `activeUnit`, `actionsLeft`, `eligibleUnits`, and per unit `activatedThisRound`, `hasMoved`. #70 adds phase, round, scores and result (agreed with that thread).

### Client

- `store.ts` `MatchStore`: holds the latest snapshot, `apply(order)`, `check(order)`, `subscribe(listener)`. The scene, panel and #70's HUD redraw from it.
- `plan.ts`: pure planning state machine (idle, choosing target, placing paths, single-model placement) that builds `ActionJson` from clicks; tested without DOM.
- Formation: offsets from the selected model's start, applied to its clicked end and to each bend. Single-model placement replaces that model's path with one straight leg.
- Preview: ghost cylinders and path lines in `scene.ts`; refused plans use a warning color from `theme.ts`. Check and cost run on each plan change, not each pointer move.
- `orders.ts` (HTML controls) and `result-line.ts` (formats events into one line). Enter confirms, Escape cancels the plan before it clears the selection.
- Click routing in `controller.ts`: while a plan is open, clicks go to the plan; otherwise selection as before.

### Testing (ADR 0013, 0025)

- Rules queries: Rust tests in `crates/rules`. Bridge round trips and refusals: Rust tests in `crates/web-bridge`.
- Every order-input scenario: Vitest with `// Scenario:` comments, driving `ViewController`, `plan.ts` and the HTML controls against a fake `MatchStore` that replays JSON fixtures written by the bridge's Rust tests, so client tests need neither wasm nor a GPU. Picking reuses the existing raycast fixtures.
- Manual WebGPU check before archive: a private artifact build, as for #68.

### Alternatives considered

- **Drag to move:** conflicts with drag-to-orbit (battlefield-view: a drag never selects). Rejected.
- **Plan check on every pointer move (hover preview):** more feedback, many more checks; deferred.
- **Auto-planned charge paths:** Austin's call in explore; the player places charges like moves.

## Risks / Trade-offs

- [#70 builds on the same files] -> names agreed in advance; whichever builds second rebases.
- [Formation moves often hit one blocked base] -> single-model placement fixes it without a new rule.
- [Starter armies auto-placed until #70] -> fine for playtesting orders.

## Open Questions

None. Defaults chosen and open to review: anchor = the selected model; each Shift-click is a possible end and turns the previous end into a bend; result line only (no log).
