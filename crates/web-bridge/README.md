# web-bridge

The one crate the browser page calls (ADR 0021, ADR 0025, ADR 0026). It implements the bridge half of the OpenSpec changes `add-battlefield-view`, `add-order-input` and `add-match-flow`.

- `loadFiles` (`load_files`): loads the map and every faction file the page offers before any is picked, and returns the faction names and the empty table (`phase: "setup"`), or every problem found.
- `MatchSession.start` (`MatchSession::start_seeded`): loads the map and player A's and player B's faction files through `crates/content`, sets up a 5-round match with every die rolled from the page's seed, makes the first-player roll and stops at deployment. Players place their units with `Order::Place` through `applyOrder`.
- `applyOrder`, `checkOrder`, `openActions`, `pathCost`, `moveUsed`, `chargeNeeds`: orders and planning questions, each answered by the rules (`src/orders.rs`).
- `Snapshot` (`src/snapshot.rs`): the read-only view the page draws. Every length is whole tenths of a meter; every rules value the page shows is worked out here: phase, round, whose placement or turn it is, unplaced units, zones, scores, live control per objective (`Match::objective_counts`), the latest round scored, the first-player rolls and the result with its reason.

`cargo test -p web-bridge` writes the TypeScript types to `web/src/bridge-types.ts`; CI fails if the committed file is stale. The page builds the wasm with `npm run build:wasm` in `web/`.
