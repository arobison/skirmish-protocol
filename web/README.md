# web

The Skirmish Protocol browser client (ADR 0021, ADR 0025, ADR 0026): TypeScript, three.js on WebGPU, an HTML HUD. It implements the page half of the OpenSpec changes `add-battlefield-view` (capability `battlefield-view`), `add-order-input` (capability `order-input`) and `add-match-flow` (capability `match-flow`): both players pick factions at one screen (hot-seat), see the first-player roll, deploy by hand, take turns giving orders, follow the round, turn, scores and objective control, and see who won and why.

## Build and run

You need Node 22, the Rust toolchain from `rust-toolchain.toml` (with the `wasm32-unknown-unknown` target) and the `wasm-bindgen` CLI at the same version as the `wasm-bindgen` crate in `Cargo.lock`:

```sh
cargo install wasm-bindgen-cli --version <version from Cargo.lock> --locked
```

Then, in `web/`:

```sh
npm ci
npm run build:wasm   # builds crates/web-bridge for wasm32 into src/wasm/ (git-ignored)
npm run dev          # serves the page at http://localhost:5173
```

Open the page in a browser with WebGPU: Chrome or Edge 113 or later, Safari 26 or later, or Firefox 141 or later on Windows. Other browsers get a message instead of the battlefield.

Other scripts:

- `npm run typecheck`: strict TypeScript check (needs `build:wasm` first).
- `npm test`: Vitest. Runs without a GPU or the wasm build.
- `npm run build`: the production build in `dist/`.

## Controls

- Drag with the left button to turn the camera; drag with the right button to pan; the wheel zooms.
- T, or the Top-down button, switches to a straight-down view and back.
- Click a model to select it and see its unit, stat line and weapons. Click anything else, or press Escape, to clear the selection.

## Starting a match and deploying

1. The page opens on the setup: pick a faction for player A and one for player B (the same one is allowed) and press Start. Every match gets a new dice seed. A match lasts 5 rounds.
2. The first-player roll is shown, with any re-rolls after a tie, and who places first. The deployment zones are drawn on the table in each player's color.
3. The deploy panel names the player whose placement it is and lists their unplaced units. Pick one (the first is picked until you do), then click the table: the unit is previewed in rows of up to 5, the front row toward the enemy, centered on the click. A preview the rules would refuse turns amber and says why. Click again to move it.
4. To move one previewed model on its own, click it, then click its spot. A click elsewhere with no model picked puts the whole unit back in formation around the new spot.
5. Press Place or Enter to place the unit; Escape clears the preview. Placement is final. Players alternate until every unit is placed, then round 1 starts.

## During and after the match

- The match bar at the top shows the round of 5, whose turn or placement it is with their faction, and both scores from round 1.
- Each objective's label shows who would control it if the round ended now, with both players' model counts. Scoring still happens only at the end of a round.
- After each scored round a summary shows who controlled each objective and what each player scored; it closes with the next order or its Close button.
- When the match ends, the end screen names the winner (or no winner), why (score, a wipeout, or both armies destroyed) and both final scores. New match goes back to the setup with the same picks. Reloading the page also starts over.

## Playing an activation

The bar at the top says whose turn it is and what the last order did. The rules decide everything; the page asks them before and after each order.

1. Select a model of a unit that can act now: one of your units that has not activated this round, or the unit whose activation is in progress. Its order controls appear under the panel. Actions the rules don't allow now are greyed out.
2. Choose an action:
   - **Move** or **Withdraw**: click where the selected model goes; the rest of the unit keeps its formation. Click again to replace the plan. Shift-click adds a bend to every path first. To place one model on its own, click it (or its planned base), then click its spot; a new unit spot puts everyone back in formation.
   - **Charge**: click a model of the enemy unit to charge, then plan the paths as for a move. The page shows the 2-dice total the charge needs.
   - **Shoot** or **Fight**: the enemy units you can target are marked; click one of their models. Clicking an unmarked enemy says why the rules refuse it.
3. The plan shows each path and end base, and the Move used by the path that uses the largest share of its model's Move, climbs counted. If the rules would refuse it, it turns amber and says why, and can't be confirmed.
4. Press Enter or Confirm to give the order, or Escape or Cancel to drop it. Nothing happens until you confirm. While a plan is open, clicks go to the plan, not to selection.
5. After each order the battlefield is drawn as it now stands and the top bar says what happened. A unit's activation ends after its second action; End activation ends it after one. With no activation in progress, Pass passes the turn.

## Layout

- `src/bridge-types.ts`: generated by `cargo test -p web-bridge`; don't edit it. CI fails if it is stale.
- `src/bridge.ts`: loads the wasm bridge and the starter map and factions (`data/`), and starts a match session per Start as a `MatchStore`.
- `src/match-flow.ts`: a match from setup to result around one `MatchStore`: `setup.ts` (faction picks, seeds), `roll-banner.ts`, `deploy-panel.ts` (deployment by hand) with `formation.ts` (the click preview's positions), `match-bar.ts`, `objective-labels.ts`, `round-summary.ts` and `end-screen.ts`. It routes clicks and keys to deployment while it lasts, then to the order controls.
- `src/store.ts`: `MatchStore`, the latest snapshot and the one way to change it: an order through the bridge. Previews (`checkOrder`, `openActions`, `moveUsed`, `chargeNeeds`) are asked of the bridge too (ADR 0026).
- `src/plan.ts`: the planning state: clicks to an order, without a DOM.
- `src/orders.ts`: the order controls, the plan's preview text, Confirm, Cancel, End activation and Pass.
- `src/result-line.ts`: events to the one line that says what an order did.
- `src/app.ts`: boot order: WebGPU check (`gpu.ts`), the files, then the match page (`view.ts`) or the problems (`problems.ts`).
- `src/scene.ts`: snapshot to three.js objects. Rules x and y are three.js x and -z, with y up; lengths arrive in tenths of a meter and are drawn in meters.
- `src/camera.ts`, `src/controller.ts`: the orbit camera, its limits and the top-down toggle, and the input that drives them.
- `src/picking.ts`: raycast picking and the click-or-drag rule.
- `src/panel.ts`: the selected model's panel.
- `src/theme.ts`: colors, until a `DESIGN.md` exists.

## Tests

Each scenario of `battlefield-view`, `order-input` and `match-flow` has a Vitest test with `// Scenario: <name>` on the line above it (ADR 0013, ADR 0025). Tests check scene objects, camera math, raycasts and HTML, not pixels; DOM tests use happy-dom. Order tests use a fake bridge (`src/test-bridge.ts`) that gives each scenario's rules answers; the bridge's Rust tests (`crates/web-bridge/src/order_tests.rs`, `flow_tests.rs`) check the real rules give them. Whether the scene actually draws is checked by hand on a WebGPU browser before the change is archived.
