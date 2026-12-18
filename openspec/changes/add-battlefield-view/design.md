# Design

## Context

Built: map and faction loading in `crates/content` (ADR 0014), deployment through `Order::Place`, positions and 3D distance (ADR 0016, 0021 terrain), sight shapes (ADR 0020) and the full `Match` state. No browser code exists outside `spikes/renderer`, which is reference only. ADR 0021 (renderer) fixes the stack: TypeScript, three.js `WebGPURenderer`, WebGPU only, an HTML HUD, and one wasm-bindgen crate between the page and the rules. See proposal.md and the delta spec.

ADRs this design relies on: 0002, 0003, 0004, 0011 (orders in, events out), 0013 (every scenario has a test), 0014, 0016, 0020, 0021 (three.js client, HTML HUD). It adds ADR 0024.

## Goals / Non-Goals

**Goals:**
- A read-only page that later client changes (#69, #70, #17) extend rather than rewrite.
- Every scenario tested in CI without a GPU.

**Non-Goals:**
- Orders, match flow, odds, hosting. Frame-rate tuning beyond the budget below.

## Decisions

### Layout

- `crates/web-bridge`: a Rust library with a plain-Rust core (`BattlefieldSession`) and a thin `#[wasm_bindgen]` layer. Dependencies: `rules`, `content`, `wasm-bindgen`, `serde`, `serde_json`, `ts-rs` (dev). `crates/rules` stays dependency-free (fitness check unchanged).
- `web/`: Vite + TypeScript (strict), `three` (imported from `three/webgpu`), Vitest with happy-dom. `web/src/` holds `main.ts` (boot), `gpu.ts` (WebGPU check), `scene.ts` (snapshot to three.js objects), `camera.ts` (orbit state and limits, pure math over a `PerspectiveCamera`), `picking.ts` (raycast and click/drag rule), `panel.ts` (HTML panel) and `bridge.ts` (loads the wasm).
- The wasm is built with `cargo build -p web-bridge --target wasm32-unknown-unknown --release` then `wasm-bindgen --target web` (CLI pinned to the crate's version), run by `npm run build:wasm`. Output goes to `web/src/wasm/`, git-ignored.

### Bridge contract

- `startMatch(mapToml, factionAToml, factionBToml) -> Snapshot | Problems`. Loads through `crates/content`, then places units: alternate units as deployment orders require; each unit's models go in rows across its owner's zone, from the zone edge nearest the table edge, spaced one base apart; the next unit starts its own row. Every placement is an `Order::Place` through `Match::apply`; a refusal is reported as a problem naming the unit. Same input gives the same layout (no randomness).
- `Snapshot` is a serde struct, JSON across the boundary: battlefield size, terrain (name, corners, height), objectives (name, position, control range), units (id, name, owner, starting model count, models left) and models (id, unit, position, elevation, base, Height, Health left and starting, Move, Resilience, Armor, Ward, weapons with every value as named fields). All lengths are tenths of a meter as integers; TypeScript divides by 10 only to draw and print.
- TypeScript types come from `ts-rs` (`cargo test -p web-bridge` writes `web/src/bridge-types.ts`); CI fails if the file differs from what the test writes. Why: ADR 0021 prefers generated types, and the snapshot already has a dozen fields.
- TypeScript never derives a rules value: models left, elevation and Health left come from the snapshot. It only formats (3 -> "3+", 62 -> "6.2 m").

### Rendering

- Table: a box with its top at height 0. Terrain: `ExtrudeGeometry` of the outline, depth = height. Objectives: a short post plus a flat ring at control range (from the snapshot, not a TS constant). Models: `CylinderGeometry` (radius = base / 2, height = Height), positioned at elevation + Height / 2. Rules x/y map to three.js x/z with y up.
- Colors and the selected/unit-mate highlight (emissive tint plus outline ring at the base) are styling, kept in one `theme.ts` until a `DESIGN.md` exists.
- WebGPU check: `navigator.gpu` missing, or `requestAdapter()` resolving null, shows the HTML message and never creates the renderer. Browser list in the message: Chrome and Edge 113+, Safari 26+, Firefox 141+ on Windows (web.dev, "WebGPU is now supported in major browsers"); it lives in one string to update.
- Budget: 60 fps with two starter armies on a recent integrated GPU, checked by hand. Draws are small enough that instancing is not needed yet.

### Camera

- Own small controller over spherical coordinates (target point, distance, polar angle, azimuth), not three.js `OrbitControls`. Why: the limits (10 to 90 degrees, 3 m to 1.5 x longer side, target clamped to the table) and the top-down toggle are specified behavior and must be unit-testable as plain math; `OrbitControls` needs DOM events and its clamping differs at the poles.
- First view: target at the table center, azimuth behind player A's edge, 45 degrees, distance chosen so the four table corners fit the frustum (tested by projecting them).
- Top-down remembers the previous target, distance and angles; T or the HUD button toggles. Straight down uses up = +y so player B's edge is at the top.

### Picking

- `Raycaster` against model, terrain and table meshes together; the first hit wins, so terrain in front blocks a pick. Click vs drag: pointer movement over 5 CSS pixels between down and up is a drag.

### Testing (ADR 0013, 0024)

- Bridge scenarios (starter files, problems, layout) are Rust tests in `crates/web-bridge`, run natively with `cargo test`.
- Page scenarios are Vitest tests in `web/src/**/*.test.ts`, each with `// Scenario: <exact name>` above its `test(`. Raycasting, camera math and geometry run in Node without a GPU; the panel and the WebGPU message run in happy-dom with a fake `navigator.gpu`. No test needs a real renderer.
- A manual check on a WebGPU browser before archive: Austin opens `npm run dev` (or the build) and confirms the scene draws. The container's headless Chromium can't run WebGPU.

### Alternatives considered

- **Bridge returns rules types one call at a time** (getters per model): many calls per frame, chatty boundary. A snapshot per state change is simpler and fits orders-in, events-out (ADR 0011). Rejected.
- **`serde-wasm-bindgen` objects instead of JSON:** avoids a parse but makes the types harder to generate and test natively. JSON is microseconds at this size. Rejected for now.
- **three.js `OrbitControls`:** less code, but its limits aren't the specified ones and it is hard to test without a DOM. Rejected.
- **Placement layout in TypeScript:** would put a legality-sensitive choice outside Rust and outside the Rust tests. Rejected.
- **Playwright tests against a real page:** no WebGPU in CI runners, so they would test a fallback path we don't ship. Rejected.

## Risks / Trade-offs

- [CI and checks only know Rust today] -> a separate tooling PR, merged before this is built, adds a `web` CI job (npm ci, typecheck, test, build, generated-types diff), teaches `scripts/checks` to read `// Scenario:` comments in `web/**/*.test.ts`, and lets auto-build run `npm ci`, `npm run *` and `npx vitest`. A code PR can't edit those (ADR 0013).
- [No WebGPU in CI] -> rendering correctness is checked on scene objects, not pixels; the manual check covers the rest.
- [Starter content (#67) may not have merged] -> the page loads `crates/content` test fixtures until it does; the bridge takes file contents, so swapping is one import.
- [`spikes/renderer` is tracked with its build output and node_modules] -> left alone here; the new client doesn't import from it.

## Open Questions

None. Defaults chosen in explore and open to review: camera limits 10 to 90 degrees and 3 m to 1.5 x the longer side; T toggles top-down; drag threshold 5 pixels; enemy models can be picked; zones not drawn.
