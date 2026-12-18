# 0021. Draw the game with TypeScript and three.js, with the HUD in HTML

- Status: Proposed
- Date: 2026-12-18
- Decided by: Austin (three.js vs Bevy prototypes, HTML HUD, 3D orbit view and WebGPU only chosen on 2026-12-17 PT; merging this ADR's PR accepts it)
- Source: renderer spike #9; spike code (never merged) is commit [ae9a6e2](https://github.com/arobison/skirmish-protocol/tree/ae9a6e2/spikes/renderer), with build steps in its README
- Enforced by: review; not yet a fitness check
- Amends: [0002](0002-rust-wasm-webgpu-stack.md), which left the renderer and UI stack open

## Context

ADR 0002 runs the rules as Rust compiled to WebAssembly and renders with WebGPU, but left open whether the client is Rust or TypeScript. The battlefield scene is simple (a table, raised terrain prisms per ADR 0020, cylinders for models). Most client work is UI: odds before each action, the roll log and menus (pillar 3). The spike drew the same battlefield in TypeScript with three.js and in Bevy 0.20, measured on a 4-core container with no GPU:

| | three.js 0.187 + TS | Bevy 0.20 |
| --- | --- | --- |
| Download, gzipped | 0.32 MB (JS 0.23 + rules WASM 0.09) | 6.4 MB (19.9 MB WASM after wasm-opt) |
| Rebuild after a one-line change | under 1 s (Rust bridge: 10 s) | 3 min 15 s release, plus 3 min wasm-opt |
| Code for the same scene | 121 lines TS + 60-line bridge | 271 lines (hand-built orbit camera and polygon extrusion) |
| No WebGPU in the browser | can fall back to WebGL2 by itself (checked; not used, see below) | needs a second build; one binary is WebGPU-only or WebGL2-only |
| Upgrade churn | stable API | four API breaks against Bevy 0.16/0.17 code in this small scene |

Both picked models correctly and showed distances computed by `crates/rules`. Neither rendered under WebGPU in the container (software adapter lost the device for both), so frame rate was not compared.

## Decision

- The browser client is TypeScript. 3D rendering uses three.js's WebGPU renderer, WebGPU only, as ADR 0002 says. A browser without WebGPU gets a message naming the browsers that work, not a WebGL2 fallback. Why: one rendering path to build and test.
- The HUD, menus, odds and roll log are HTML and CSS over the canvas, not drawn by the renderer.
- The browser reaches the rules only through one wasm-bindgen crate. TypeScript never computes a rules result (hits, distances, sight, legality); it asks the rules crate. Why: one rules implementation (ADR 0002) and a server that decides outcomes (ADR 0006).
- The bridge crate holds every type that crosses into TypeScript. Generated TypeScript types are preferred over hand-written ones once the bridge has more than a few calls.

## Alternatives considered

- **Bevy:** one language and direct use of rules types, but a download 20 times larger, rebuilds measured in minutes, a weak UI toolkit, and breaking releases every few months. With WebGPU only, its one-backend-per-build limit doesn't count against it.
- **Raw wgpu:** small binary, but the camera, picking, text and UI would all be hand-built.
- **Babylon.js:** similar to three.js and heavier; adds nothing this game needs.
- **Allow a WebGL2 fallback:** three.js would do it for free, but it doubles the paths to test and caps effects at what WebGL2 can do.

## Consequences

- UI work iterates in about a second, with the browser's own text, layout and accessibility.
- Two languages in the repo, and a TS-to-WASM boundary to keep typed. A rules type change can break the bridge; CI should build it.
- Players on browsers or platforms without WebGPU can't play. Revisit with a new ADR if playtesters hit that.
- Revisit if the client needs heavy simulation in the browser, or if Bevy's size and UI story change a lot.
