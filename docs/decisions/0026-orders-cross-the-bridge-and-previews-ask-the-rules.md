# 0026. Send orders across the bridge as JSON, and preview them only by asking the rules

- Status: Proposed
- Date: 2026-12-18
- Decided by: Austin (merging this ADR's PR accepts it)
- Source: explore for #69, change `add-order-input`
- Enforced by: review; bridge tests that every preview value comes from a rules query
- Builds on: [0011](0011-orders-in-events-out.md) (orders in, events out), [0025](0025-browser-client-layout-and-tests.md) (snapshot bridge)

## Context

ADR 0025 made the bridge read-only: it returns a snapshot and nothing changes. Giving orders from the page needs a way to send them, and a planning preview needs answers before an order is sent: is this plan legal, why not, how much Move does a path use, what roll does a charge need. Match flow (#70), online play (#14) and the AI opponent (#18) will send the same orders. If the page worked any of those answers out itself, it would drift from the rules the server enforces.

## Decision

- The bridge keeps one match per session. `applyOrder(order)` takes an order as JSON and returns either the new snapshot with the events, or the rules' rejection with its reason in words. It goes through `Match::apply` and nothing else.
- `checkOrder(order)` answers whether an order would be accepted, and why not, without changing the match or rolling dice. It takes any order, placements included.
- Every preview number (path cost with climbs, the charge total needed, which targets are open) comes from a read-only rules query through the bridge. TypeScript only draws and formats.
- The JSON order, event and result types mirror the rules types one to one and are generated for TypeScript (`ts-rs`), like the snapshot. The rules crate stays free of `serde` (ADR 0003): the bridge owns the mirror types and converts.
- Lengths cross as integer tenths of a meter, as in ADR 0025.

## Alternatives considered

- **Validate plans in TypeScript:** instant, but a second copy of the movement and charge rules that can disagree with the server. Rejected.
- **Apply on a cloned match to preview:** no new rules query needed, but charges would roll dice to answer a question, and failures would come back as events, not reasons. Rejected.
- **Pass rules types through `serde-wasm-bindgen` directly:** needs `serde` in the rules crate. Rejected (ADR 0003).

## Consequences

- One order format for the page, the server and the AI; the online server (#14) can accept the same JSON.
- The rules crate gains public read-only queries; each must change nothing and roll no dice (turn-sequence "Asking for options changes nothing").
- A check per pointer move during planning; revisit if it shows up in frame time.
