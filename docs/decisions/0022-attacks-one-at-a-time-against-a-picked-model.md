# 0022. Resolve attacks one at a time against a target model picked before the hit roll

- Status: Accepted
- Date: 2026-12-18
- Decided by: Austin (one attack at a time, most-visible-first and the least-Health tie-break chosen in explore on 2026-12-18; merging the `add-mixed-unit-attacks` spec PR accepts it, per ADR 0008)
- Source: `add-mixed-unit-attacks` design.md
- Enforced by: review; scenario tests in `attack-resolution`

## Context

Units mix models with different stat lines, and with 3D sight each model of a target unit can have different cover from each attacker. The old sequence rolled every hit before any model was chosen, so it could only use one unit-wide cover answer and one stat line.

## Decision

- An attack sequence resolves one attack at a time: pick the target model, roll hit, harm and save, apply damage, then the next attack picks again.
- The model is the surviving model the attacking model may hit that it has the most clear sight lines to; ties go to the nearest, then least Health left, then unit order.
- The caller supplies, per attacking model, which target models it may hit, how many clear sight lines it has to each, how near each is, and cover and high ground for each pair. The sequence never measures or checks sight itself.
- Shooting, close combat and any later attack rule call this one sequence.

## Alternatives considered

- **Roll all hits, then allocate:** fast to show, but cover must be unit-wide and the hit roll can't use the picked model.
- **Nearest visible model only:** simpler, but a model showing one line counts the same as one in the open, so true sight barely matters.
- **Dice weighted by visible lines:** realistic, but adds rolls and the player can't predict who is hit.
- **Defender chooses the model:** a tactical choice, but adds a prompt during the other player's turn and slows online play.

## Consequences

- Cover, high ground and stat lines are exact per model, and later attacks see earlier casualties.
- More interleaved dice per attack; replays stay exact because the order is fixed.
- Cover pays twice: -1 to hit, and a model partly behind terrain is hit after models in the open.
- Close combat passes every model in reach as fully visible, so only distance and the tie-breaks apply there.
