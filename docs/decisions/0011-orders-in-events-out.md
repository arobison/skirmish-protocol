# 0011. Change match state only through validated orders

- Status: Accepted
- Date: 2026-12-16
- Decided by: Austin (merging the `add-turn-sequence` spec PR accepts it, per ADR 0008)
- Source: `add-turn-sequence` design.md
- Enforced by: Review; the random-order property test in `crates/rules/src/turn/random_play.rs`

## Context

`add-turn-sequence` adds the first state in `crates/rules` that lasts a whole match. Movement, shooting, close combat, objectives, the server (ADR 0006), the browser and the AI opponent will all read and change that state. If each one changes it its own way, the server cannot validate what clients send, and replays (ADR 0005) break the first time a caller skips a rule.

## Decision

- A match changes only through one function that takes a player's order and the dice source, and returns either the events that happened or an error that leaves the match unchanged.
- Questions a player can ask (which units are eligible, which actions a unit has) are read-only and roll no dice.
- Every rules change that adds something a player can do adds a variant to the order or action type and the events it produces, and goes through that same function. It never adds a second way to change the match.
- A match is replayed from its setup, its seed and its list of orders.

## Alternatives considered

- **Public mutable state that each feature changes directly:** rejected. Nothing enforces the turn rules, and the server would have to re-check every field a client might have touched.
- **A loop inside the rules crate that calls back to ask players for input:** rejected. It fixes the control flow inside the crate and doesn't fit a server that receives orders over the network at any time.

## Consequences

- The server, browser, tests and AI all drive the match the same way, so a bug found by any of them reproduces in the others.
- The order and event types grow with every rules change. Revisit if they get too big to review, for example by splitting events per capability.
- Saving a match is just its setup, seed and orders, once a wrapper crate adds serialization (ADR 0003 keeps `serde` out of the rules crate).
