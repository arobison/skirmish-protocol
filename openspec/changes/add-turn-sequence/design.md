# Design

## Context

`crates/rules` has dice and attack resolution and nothing that remembers state between calls. This change adds the first state that lasts a whole match. There is still no board, no unit stats, no actions a player can really take, no server and no UI. See proposal.md for why the turn sequence comes first, and `specs/turn-sequence/spec.md` for the behavior.

ADRs this design relies on: 0003 (pure rules crate), 0004 (integer-only math), 0005 (dice passed in, SplitMix64), 0006 (server holds the seed and decides outcomes). This design adds ADR 0011.

## Goals / Non-Goals

**Goals:**
- One match state that the server, the browser and the test AI all drive the same way, through orders.
- A test that plays thousands of random matches and proves every one ends, follows the spec and replays exactly.

**Non-Goals:**
- Real actions (move, shoot, fight). Later changes add them inside the activation defined here.
- Unit stats, army lists and loading them (`add-army-data`).
- Serialization, networking and turn timers.

## Decisions

### Orders in, events out (ADR 0011)

The match is a state machine in a new `crates/rules/src/turn.rs` (module name `turn`). The only way to change it is `Match::apply(order, dice) -> Result<Vec<Event>, OrderError>`.

- `Order` is `Act { unit, action }`, `EndActivation` or `Pass`, each sent by a player (A or B).
- `Event` covers the first-player roll (both dice, each attempt), round started, turn started, unit activated, action taken, activation ended, passed (chosen or automatic), unit destroyed, round ended and match ended with its result.
- A rejected order returns an `OrderError` naming why (not your turn, unit not eligible, activation in progress, match over) and leaves the state untouched. The function checks everything first and changes state only after the order is valid, so a rejection can never leave the state half-changed.
- Automatic passes and round changes happen inside `apply` straight after the order that causes them. The caller always gets back a state that is waiting for a real player's order, or is over.
- Read-only queries, `eligible_units(player)` and `actions_for(unit)`, take `&self` and no dice, which is how the spec's "asking changes nothing" requirement is guaranteed by the type system.

The server applies orders and sends events to clients (ADR 0006). The browser can run the same state to predict and display. The test AI picks from the same queries a player would see.

*Alternatives considered:* public mutable fields that callers change directly (rejected: nothing would stop a caller breaking the turn rules, and online play needs one gate that validates); a callback-driven loop that asks each player for input (rejected: it pulls control flow into the rules crate and doesn't fit a server that receives orders over the network at any time).

### Creating a match rolls for the first player

`Match::new(settings, units, dice) -> Result<(Match, Vec<Event>), SetupError>` validates the setup, then makes the first-player roll with the injected dice and starts round 1. The roll happens at creation, not on the first order, so the first events a client sees already say who goes first. `MatchSettings` holds the round count. `DEFAULT_ROUNDS = 5` is a named constant for now and moves into match data when scenario data exists.

### Units are ids and owners only

A unit here is a `UnitId`, its owner, whether it is destroyed and whether it activated this round. Stats come with `add-army-data`, which extends the unit, not this sequence. Players are a two-value enum (A, B), matching the 1v1 scope in docs/vision.md.

### Actions are an extension point; a test action stands in for now

`actions_for(unit)` returns the actions a unit can take right now, and an activation ends when the list is empty (spec: "Activation end"). This change ships no real actions, so in normal builds the list is always empty and only `Pass` does anything. Tests need units that act, so behind `cfg(test)` there is one test action with two forms: `Step`, which does nothing, and `Destroy(UnitId)`, which destroys a unit. Each test unit is created with a budget of test actions. `add-movement` will add the first real action as a new variant of the same `Action` enum.

*Alternatives considered:* ship a "hold" action that does nothing (rejected: Austin decided in explore that a player who does nothing should pass the turn, not activate a unit to do nothing); make the match generic over an action trait (rejected: generics would spread to every caller, and there will be a small, closed set of actions).

### Throwaway random-order player (test tool)

A `cfg(test)` module in the crate, `crates/rules/src/turn/random_play.rs`, holds a player that, on its turn, picks uniformly among all legal orders: each eligible unit's actions, `EndActivation` when an activation is in progress, and `Pass`. It uses its own `SeededDice`, separate from the match dice, so its choices never shift the match's rolls. It is a test helper only, not the AI opponent (#18), and is not part of the crate's public API. It lives inside the crate rather than in `tests/` because the test action only exists under `cfg(test)`, and this keeps it running under the plain `cargo test --workspace` that CI and the auto-build workflow already run, with no feature flag and no workflow change.

The property test plays 2,000 matches across fixed seeds, 1 to 8 units a side and 1 to 6 rounds, and checks after every order that:
- no order picked from the legal list is rejected;
- no unit activates twice in a round and no destroyed unit activates;
- each round takes at most `2 * units + 2` turns (the bound that "two passes in a row" guarantees);
- every match ends, and replaying its recorded orders gives identical events.

No property-testing crate is added: a loop over seeds is enough and keeps the crate dependency-free (ADR 0003).

*Alternative considered:* `proptest` as a dev-dependency (allowed by ADR 0003, but its shrinking adds little to a state machine this small, and the fixed seed list keeps failures reproducible).

### Scripted dice for the first-player roll scenarios

Scenarios such as "both players roll 4, then A rolls 2 and B rolls 6" use the existing scripted dice, which panic if asked for an unexpected extra roll. That catches the "exactly four dice were rolled" condition.

### Tests trace to scenarios

As in `add-attack-resolution`, each spec scenario gets one test named after it, so verify can map them one to one.

## Risks / Trade-offs

- [Waiting games: with free passes, a player may pass to make the opponent commit first, which could feel slow] → Two passes in a row end the round, so waiting risks losing the round's activations. If playtests find it tedious, switching to a limited number of passes is a MODIFIED requirement, not a redesign.
- [Bigger armies still get more activations in total] → Passing gives the smaller side a way to answer. Unit counts per side are not decided yet (docs/vision.md); revisit with real armies.
- [Other crates (server, browser) can't use the test action in their own tests] → Nothing needs it yet. When one does, add a `test-support` cargo feature then; `cfg(test)` alone keeps the test action out of every real build today.
- [An unbounded tie loop in the first-player roll] → It ends with probability 1 on fair dice. Scripted tests cover ties, and the property test covers thousands of real seeds.
