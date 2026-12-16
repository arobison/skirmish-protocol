# Proposal

## Why

Every later rule (movement, shooting, close combat, objectives, online play, the AI) needs a match loop to act inside. Alternating unit activation is what the vision says sets the game apart, so it comes first: both players decide all the time, and nobody waits through a whole enemy army's turn.

Pillars served: 1 (every activation is a real choice) and 5 (a match fits in one sitting).

## What Changes

- A match is a fixed number of rounds, set in its match settings (5 to start, tuned by playtests).
- A seeded roll-off decides who goes first in round 1; the first player then alternates every round.
- Players take turns. On a turn a player either activates one of their units that has not activated this round, or passes.
- A unit is activated only when it takes its first action. Looking at a unit's options commits nothing. The activation lasts until the player ends it or the unit has nothing left to do, then the turn passes.
- Passing skips only the current turn. A player with no unit left to activate passes automatically. Two passes in a row end the round, and units that did not activate lose that round's activation. Why: passing gives a smaller army a way to answer a bigger one's extra activations, and stalling cannot go on forever.
- A destroyed unit cannot activate.
- The end of each round is reported, as the hook where objective scoring will plug in.
- The match ends after its last round (no winner until objectives exist), or at once when a side has no units left (that side loses).
- Orders out of turn, for an ineligible unit, or after the match ends are rejected with no change to the match.
- A match replays exactly from its seed and its orders.

Out of scope, each for a later change:

- What actions exist and how many a unit may take (`add-movement`, `add-shooting`, `add-close-combat`). This change defines when an activation starts and ends, not what happens inside it.
- Showing activated units, unit options and the pass button on screen (`add-battlefield-ui`).
- Scoring and winning on objectives (`add-objectives`).
- Turn timers, deployment, and reactions out of turn.
- The real AI opponent. A throwaway random-order player is built here as a test tool only (see design.md).

## Capabilities

### New Capabilities

- `turn-sequence`: How a match runs as rounds of alternating unit activations, from the first-player roll-off to the end of the match.

### Modified Capabilities

None.

## Impact

- New match state in `crates/rules`: units, rounds, turns, orders and a match event log. No board, geometry or stats yet.
- Uses the existing `dice` capability for the roll-off.
- New ADR 0010: match state changes only through validated orders. Movement, shooting, the server and the AI all build on it.
- Refs #7.
