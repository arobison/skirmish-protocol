# 0021. Measure distances between bases in 3D, and count one climb per path leg

- Status: Accepted
- Date: 2026-12-18
- Decided by: Austin (climbing costs height, whole base on one level, ground-only deployment and 3D distances chosen in explore on 2026-12-18; merging the `add-terrain-movement` spec PR accepts it, per ADR 0008)
- Amends: [0016](0016-positions-and-distances.md) (distance between models)
- Source: `add-terrain-movement` design.md
- Enforced by: `scripts/fitness/rules-crate-purity.sh` (no floats); review

## Context

Models can now stand on terrain at different elevations. ADR 0016 measures distance edge to edge in plan only, which would let a model on a roof fight, screen, group with or hold an objective over models below it. Climbing needs a cost rule that is exact and easy to read.

## Decision

- The distance between two models is the shortest distance between their bases as flat discs at their elevations: the plan edge gap combined with the height difference. Objectives are points on the ground. Every rule that measures uses this one function, as ADR 0016 already requires.
- "Within" is decided exactly, with squared integer comparisons and no square roots or rounding.
- A path leg costs its rounded length (ADR 0017) plus one climb: up from its start level to its highest level, then down to its end level, where the highest level is the tallest piece the swept base passes over, or the start or end level if higher.

## Alternatives considered

- **Plan-only distance:** simpler, but rooftops would act as if at ground level.
- **Vertical gap ignored below a threshold (for example 1 m):** another number to learn and test, with a cliff at the threshold.
- **Exact total climb along a leg:** fairer for long legs over several walls, but needs ordering irrational crossing points and is hard to show the player.

## Consequences

- Reach, spread, keep-away, objectives and future range all respect height with no extra rules.
- A unit can't spread across a drop of 2 m or more, so it climbs together.
- One long leg over separate walls pays for one climb. Revisit if playtests find players exploiting it; the fix is counting each separate piece group.
