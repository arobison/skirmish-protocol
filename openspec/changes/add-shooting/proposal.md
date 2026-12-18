# Proposal

## Why

Units can move, see and (soon) fight, but can't shoot, which is the main way most units deal damage. Shooting is the last piece that turns sight, cover, high ground and mixed-unit attacks into play.

Pillars served: 1 (every activation is a real choice: move then shoot, shoot then move, or stand still for heavy weapons) and 2 (position shifts the odds: sight, range and cover decide who can be hit and how easily).

## What Changes

- A shoot action picks one enemy unit. Every model in the shooting unit fires every ranged weapon it carries.
- A weapon fires only at target models its model can see and that are within the weapon's range, measured edge to edge (3D, ADR 0021). A weapon with no such model doesn't fire.
- Hits go through attack resolution: most visible model first, then nearest, with per-model cover and high ground (ADR 0022).
- A unit shoots at most once per activation.
- Units in combat can't shoot and can't be picked as a target.
- Heavy weapons don't fire if their unit moved earlier in the same activation; shoot-then-move is fine.
- A shoot action that would fire nothing is rejected and uses no action.
- Faction data: every ranged weapon has a required range in meters; any weapon may be marked heavy.
- Shooting is reported with its full roll log.

Out of scope:

- Weapon special rules beyond heavy, rerolls (#20).
- Overwatch or reactions, indirect fire, blast or area weapons.
- The UI that shows ranges and lines (#17).

## Capabilities

### New Capabilities

- `shooting`: the shoot action, who fires what at whom, limits, and how it is reported.

### Modified Capabilities

- `army-data`: adds a required range for ranged weapons and an optional heavy flag.

## Impact

- `crates/rules`: a `Shoot` order through `Match::apply` (ADR 0011) that builds the attack input from `Match::sight` and shared distance, then calls attack resolution.
- `crates/content`: `range` and `heavy` keys on weapons; fixtures updated (add-only test edits pass the judge, ADR 0019).
- New ADR 0023: shooting builds each attack from per-model sight and range.
- Depends on `add-close-combat` (#13) for weapon kinds and "in combat" (ADR 0018). Its code must merge before this change is built.
- Tier 2: new data fields and an ADR.
- Refs #12.
