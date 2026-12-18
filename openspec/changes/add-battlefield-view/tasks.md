# Tasks

## 1. Bridge

- [x] 1.1 Create `crates/web-bridge` with `startMatch` loading the map and two faction files and returning problems; verify with "Map with a zone past the edge" and "Two problems in one army file"
- [x] 1.2 Place every unit through `Order::Place` in the fixed row layout; verify with "Both armies on the table" and "Same layout every time"
- [x] 1.3 Return the snapshot with generated TypeScript types; verify the generated file matches and the crate builds for wasm32

## 2. Page and scene

- [ ] 2.1 Scaffold `web/` (Vite, TypeScript, three.js WebGPU, Vitest) with `build:wasm`, `dev`, `test` and `build` scripts; verify `npm run build`
- [ ] 2.2 Add the WebGPU check and message; verify with "Browser without WebGPU" and "WebGPU with no usable adapter"
- [ ] 2.3 Draw the table, terrain and objectives; verify with "Table for a 60 by 44 map", "Ruin drawn as a block", "Triangle drawn as a block", "Map with no terrain drawn" and "Center objective ring"
- [ ] 2.4 Draw models by owner and skip destroyed ones; verify with "Model on the ground", "Model on a terrain piece", "Two armies", "Unit with losses" and "Whole unit destroyed"
- [ ] 2.5 Show load problems in place of the battlefield; verify the page lists the bridge's problems

## 3. Camera

- [ ] 3.1 Orbit controller with first view and limits; verify with "First view of a 60 by 44 map", "Drag sideways", "Drag down past the limit", "Drag up past straight down", "Zoom in past the limit", "Zoom out past the limit" and "Pan past the east edge"
- [ ] 3.2 Top-down toggle on T and a HUD button; verify with "Snap to top-down" and "Snap back"

## 4. Picking and panel

- [ ] 4.1 Raycast picking with the click/drag rule; verify with "Pick an enemy model", "Two models under the pointer", "Model behind terrain", "Orbit from a model", "Small slip", "Click the table" and "Escape"
- [ ] 4.2 Highlight the selected model and its unit; verify with "Squad member selected"
- [ ] 4.3 HTML panel for unit, stat line and weapons; verify with "Squad that lost two models", "Wounded leader", "No Ward", "Rifle in the panel" and "Unarmed model"
- [ ] 4.4 Document how to build and run the page in `web/README.md`; verify cargo test, clippy, `npm test`, `npm run build` and the fitness check pass

## Workflow follow-up

- Manual check on a WebGPU browser before archive (Austin).
- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR (ADR 0008).
