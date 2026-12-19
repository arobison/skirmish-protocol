# Design

## Context

Built: the rules run a whole match (`Match::from_armies`, deployment through `Order::Place`, rounds, scoring, `MatchResult`), and the page draws a match from a read-only snapshot (ADR 0025). The page places units with a stand-in row layout and a fixed seed. `add-order-input` (#69, specced in parallel, builds first) makes the bridge stateful. This change uses its pieces and does not redefine them:

- `MatchSession` (wasm) with `applyOrder(orderJson)` returning `{ result: "accepted", snapshot, events } | { result: "rejected", reason }`, and `checkOrder(orderJson)` for previews (no dice, no change, any `Order`, `Place` included).
- `web/src/store.ts` `MatchStore`: holds the latest snapshot, `subscribe(listener)`, `apply(order)`.
- Snapshot fields `turn`, `activeUnit`, `actionsLeft`, `eligibleUnits`, per-unit `activatedThisRound` and `hasMoved`.

ADRs this design relies on: 0005 (seeded dice), 0006 (local hot-seat may run the rules in the browser), 0011 (orders in, events out), 0014, 0016, 0021 (three.js client, HTML HUD), 0025 (web/, snapshot bridge, Vitest scenario tests). No new ADR.

## Goals / Non-Goals

**Goals:** a full local match from setup to result, every rules value still from the bridge, every scenario tested without a GPU.

**Non-Goals:** online play, AI, the roll log, map or round-count choice.

## Decisions

### Bridge

- `MatchSession.start(mapToml, factionAToml, factionBToml, seed)` replaces `startMatch`'s auto-placement: it loads the files, sets up the match with `MatchSettings::default()` (5 rounds) and stops at deployment. The row layout (`layout.rs`) is deleted with the REMOVED requirement. A load-only `loadFiles` entry keeps "A rejected file shows its problems" working at page open, before any faction is picked; the setup screen lists faction names from it.
- Snapshot fields added (ts-rs regenerates `bridge-types.ts`): `phase` (`"deploying" | "playing" | "ended"`), `round`, `roundCount`, `placing` (player or null), `unplaced` (unit ids of the placing player, in unit order), `zones` (both zones' corners, for drawing), `scores` `[a, b]`, `control` (per objective: counts `[a, b]` and controller or null), `lastScoring` (round, controller per objective, points each player gained; null before the first scoring), `firstPlayerRolls` (`[a, b]` per attempt) and `result` (null, or `{ winner, reason, round }` with reason `"score" | "wipeout" | "bothWipedOut"`).
- Reason: the bridge records it from the `MatchEnded` event's context: `bothWipedOut` if neither side has a unit left, `wipeout` if one side has none, else `score`. Points gained per round are the difference between consecutive `RoundScored` scores. TypeScript formats these and never works them out.
- `crates/rules` gains a public read-only `Match::objective_counts() -> Vec<[usize; 2]>` exposing the count scoring already uses (`models_counting`), so live control and round-end scoring can never disagree. No rules behavior changes, so no rules spec delta.

### Seed

- The page draws the seed with `crypto.getRandomValues` (64 bits) at Start and passes it to `MatchSession.start`. The setup module takes a seed source parameter so tests inject fixed seeds; "New match after a finished one" uses a source that would return 42 twice and checks the page draws again until it differs. The seed is not shown in the page (ADR 0006 keeps it hidden online; showing it locally can come with replays).

### Formation (client-side preview, rules decide)

- `web/src/formation.ts`, pure: given the click point, the unit's bases (tenths) and which way is "toward the enemy" (+y for A, -y for B, from the zones in the snapshot), returns one position per model in model order. Gap = widest base, capped at the 2 m spread distance (from the snapshot's constants, not a TS literal). Rows of up to 5; row 1 nearest the enemy; each row centered on the click x; the block centered on the click y; centers rounded to whole tenths away from the block center so rounding never shrinks a gap.
- The preview calls `checkOrder(Place { player, unit, positions })` on every click; a rejection marks the preview refused and shows the rules' message as is. Place/Enter calls `MatchStore.apply` with the same order only when the last check accepted it.
- Nudging: the preview keeps one position per model plus a picked model index. A click on a preview mesh picks that model; the next table click replaces only its position (straight replacement, no path) and re-runs `checkOrder`. A table click with no model picked re-centers the whole formation and drops all nudges. Click-then-click, not drag, so it matches #69's single-model move planning and leaves the drag-to-orbit camera untouched (no battlefield-view change).
- Clicks during deployment go to the table raycast (ADR 0025 picking); a click that hits a model or terrain uses the table point under it. Model selection still works with the panel.

### Screens (HTML HUD, ADR 0021)

- `setup.ts`: two faction selects (default A = first starter faction file, B = second), Start. Remembers the last picks for New match.
- `roll-banner.ts`: one line per attempt from `firstPlayerRolls`, then who places first; hides on the first placement.
- `deploy-panel.ts`: placing player, unplaced units with model counts, the picked unit (default first), Place button.
- `match-bar.ts`: round of round count, whose turn (from #69's `turn`, or `placing` during deployment) with faction name, both scores.
- Objective labels: a three.js `CSS2DObject` over each objective post showing controller and counts from `control`, restyled when they change.
- `round-summary.ts`: from `lastScoring` when it changes; closes on the next `MatchStore.apply` or its close button.
- `end-screen.ts`: from `result`; New match disposes the session and returns to setup.
- Zones: translucent quads at ground level from `zones`, added in `scene.ts` only while `phase === "deploying"`.

### Testing (ADR 0013, 0025)

- Rust tests in `crates/web-bridge` for snapshot fields: seed handling, rolls, phase, unplaced, control counts, lastScoring and each result reason, driven by `Order`s on a small fixture match. Scenario names on the tests whose behavior lives in the bridge (rolls, end reasons).
- Vitest for every page scenario, `// Scenario: <exact name>` above each test: formation math in Node; screens in happy-dom with a fake `MatchStore` fed hand-built snapshots; zones and labels as scene-graph checks.
- The removed scenarios' tests ("Both armies on the table", "Same layout every time") and `layout.rs` go; tests that relied on an auto-placed match build one through placements instead (add-only setup edits where they touch approved tests, ADR 0019).
- Manual WebGPU check before archive: published as a private artifact, as for #68.

## Risks / Trade-offs

- **Depends on #69's session and store.** If their names change during #69's build, this change follows them; the tasks name them so the build agent stops and asks if they are missing.
- **Formation can be refused near zone edges or terrain.** The player moves the click; no auto-fit, because a silent shift would place models where the player did not click.
- **Hot-seat shows both players everything.** Nothing is hidden in this game, so this only matters for online play (#15).
