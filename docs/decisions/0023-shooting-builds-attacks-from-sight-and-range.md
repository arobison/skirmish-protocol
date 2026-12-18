# 0023. Shooting builds each attack from per-model sight and range

- Status: Accepted
- Date: 2026-12-18
- Decided by: Austin (one target unit, all ranged weapons, no shooting in or into combat, once per activation chosen in explore on 2026-12-18; merging the `add-shooting` spec PR accepts it, per ADR 0008)
- Source: `add-shooting` design.md
- Enforced by: review; the shooting scenario tests

## Context

Attack resolution (ADR 0022) takes, per attacking model, the target models it may hit with their visibility, nearness, cover and high ground. Sight (ADR 0020) and distance (ADR 0021) answer those per pair of models. Shooting must connect them the same way every time, and later ranged abilities will build on it.

## Decision

- Each (model, ranged weapon) is one attacker. It may hit a target model only if the model can see it and it is within the weapon's range, measured base to base with the shared distance.
- Clear sight lines, cover and high ground come from the one sight query; nearness from the one distance function.
- A weapon with no model to hit doesn't fire; a shoot in which nothing fires is rejected before any dice.
- Range is weapon data on ranged weapons only. Heavy is a weapon flag checked against "moved this activation".

## Alternatives considered

- **Unit-level checks (any model sees and is in range, so all fire):** fewer checks, but a model behind a wall would shoot through it.
- **Per-weapon target units:** more control, but more choices per activation than a newcomer can handle.

## Consequences

- What a model can shoot is exactly what the board shows: its own sight and its weapon's range.
- Future ranged abilities (blast, indirect fire) need a new ADR if they bypass sight.
