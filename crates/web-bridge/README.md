# web-bridge

The one crate the browser page calls (ADR 0021, ADR 0025). It implements the bridge half of the OpenSpec change `add-battlefield-view` (capability `battlefield-view`).

- `BattlefieldSession::start(map, army_a, army_b)`: loads a map file and two faction files through `crates/content`, sets up the match with a fixed first-player seed, and places every unit through `Order::Place` in a fixed row layout (`src/layout.rs`). Returns every problem instead if a file is rejected or a placement is refused.
- `Snapshot` (`src/snapshot.rs`): the read-only view the page draws. Every length is whole tenths of a meter; every rules value the page shows is worked out here.
- `startMatch` (wasm-bindgen): `start_match` as JSON, a `StartResult`.

`cargo test -p web-bridge` writes the TypeScript types to `web/src/bridge-types.ts`; CI fails if the committed file is stale. The page builds the wasm with `npm run build:wasm` in `web/`.
