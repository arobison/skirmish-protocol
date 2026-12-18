# 0025. Keep the browser client in web/, talk to it through a snapshot, and test its scenarios in TypeScript

- Status: Proposed
- Date: 2026-12-18
- Decided by: Austin (merging this ADR's PR accepts it)
- Source: explore for #68, change `add-battlefield-view`
- Enforced by: review; the scenario check once the tooling PR below merges
- Builds on: [0013](0013-review-guardrails-in-ci.md), [0021](0021-threejs-client-html-hud.md) (three.js client, HTML HUD)

## Context

ADR 0021 picked a TypeScript and three.js client that reaches the rules through one wasm-bindgen crate. Every later client change (#69 orders, #70 match flow, #17 odds and log) builds on where that code lives, what crosses the boundary and how its scenarios are tested. ADR 0013 requires a test for every scenario, but the check only reads Rust `#[test]` functions under `crates/`, and CI and the auto-build only run cargo.

## Decision

- The client lives in `web/` (Vite, strict TypeScript, Vitest). The bridge is `crates/web-bridge`, the only crate built for the page.
- The bridge returns a read-only **snapshot** of the match as JSON after each state change, and takes orders in (ADR 0011). TypeScript draws and formats the snapshot; it never derives a rules value from it. Lengths cross as integer tenths of a meter.
- TypeScript types for the snapshot and orders are generated from the Rust types (`ts-rs`) and checked in; CI fails if they are stale.
- Client scenarios are tested with Vitest in `web/**/*.test.ts`. A test covers a scenario when `// Scenario: <exact name>` is on the line above its `test(` or `it(` call. The scenario check counts these as it counts Rust tests, and the judge protects them the same way.
- Client tests must run without a GPU: scene objects, camera math, raycasting and HTML, not pixels. A WebGPU browser check by a person happens before archive.

## Alternatives considered

- **Rust tests only, by moving view logic into the bridge:** camera, picking and HTML can't be tested from Rust without rebuilding them there. Rejected.
- **Browser end-to-end tests (Playwright):** CI runners have no WebGPU, so they would exercise a path we don't ship. Rejected for now; revisit when hosted runners offer WebGPU.
- **Fine-grained bridge getters:** a chatty boundary and many more generated types. Rejected.

## Consequences

- A tooling PR (owner-merged, ADR 0013) must land before the first client build: a `web` CI job, `scripts/checks` reading `web/` tests, and npm in the auto-build's allowed tools.
- Pixel-level bugs only show up in the manual check.
- Revisit if the snapshot gets large enough that per-change JSON shows up in frame time, or if WebGPU-capable CI runners appear.
