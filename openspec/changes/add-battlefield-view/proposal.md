# Proposal

## Why

Every rule so far lives in Rust tests. Nobody can see a battlefield yet, so nobody can playtest, and every later client change (orders by clicking #69, match flow #70, odds and roll log #17) needs a scene to build on. This is the first browser client: open the game, see the battlefield, its terrain and every model in 3D, and click a model to see what it is.

Pillar served: 3 (learn it in one match). A player can look at any model, friend or enemy, and read its stats, weapons and Health without a rulebook.

## What Changes

- A browser page that draws the battlefield in 3D: the table at the map's size, terrain pieces raised to their height, objectives with their control-range ring, and every model as an upright cylinder at its position and elevation, colored by player. Destroyed models are not drawn.
- An orbit camera (rotate, pan, zoom, with limits) and a top-down control that snaps to a straight-down view and back.
- Clicking a model selects it and highlights the rest of its unit; clicking anything else or pressing Escape clears the selection. A drag never selects.
- An HTML panel for the selected model: its unit's name, owner and models left, the model's Health left, its stat line and its weapons.
- Until match flow (#70) exists, the page loads the starter map and both starter armies and places every unit in its owner's deployment zone through the deployment rules. A rejected file shows its problems instead of a battlefield.
- A browser without WebGPU, or with no usable graphics adapter, gets a message naming the browsers that work (ADR 0021).

Out of scope:

- Giving orders, moving or shooting from the page (#69).
- Turns, rounds, deployment by hand, score and match end on screen (#70).
- Odds, the roll log, range rings and sight lines (#17).
- Online play and hosting the page (#14, #71).
- Deployment zones drawn on the table (#70 shows them when players deploy).
- Hover tooltips, sound, animation, art beyond simple shapes.

## Capabilities

### New Capabilities

- `battlefield-view`: what the browser page draws, how the camera moves, how a model is picked and what the panel shows about it.

### Modified Capabilities

None. The view reads match state and places units only through existing rules.

## Impact

- New `web/`: TypeScript, three.js WebGPU renderer, HTML HUD (ADR 0021).
- New `crates/web-bridge`: the one wasm-bindgen crate the page calls; it loads files, places units and returns a read-only snapshot of the match. `crates/rules` stays dependency-free.
- New ADR 0024: client layout, the snapshot bridge, and how client tests count as scenario tests.
- Needs a separate tooling PR before the build: CI builds and tests `web/`, the scenario check reads `web/` tests, and the auto-build may run npm. A change can't edit its judges (ADR 0013).
- Uses the starter map and armies from #67 when they exist, else the test fixtures.
- Tier 2: a new public interface (the bridge) and an ADR.
- Refs #68.
