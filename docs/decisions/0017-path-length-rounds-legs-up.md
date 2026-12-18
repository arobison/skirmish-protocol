# 0017. Measure a path's length by rounding each straight leg up to a tenth of a meter

- Status: Proposed
- Date: 2026-12-18
- Decided by: Austin (paths with bends chosen in explore on 2026-12-17 PT; merging the `add-movement` spec PR accepts it, per ADR 0008)
- Amends: 0016, for path length only
- Source: `add-movement` design.md
- Enforced by: review; the path-length scenario tests in `add-movement`

## Context

ADR 0016 says rules decisions compare squared distances and never take a square root or round. A move follows a path with bends, and its length is a sum of straight legs. A sum of square roots can't be compared with a Move value using squared integers alone.

## Decision

- A path's length is the sum of its legs, each leg's length rounded up to the next tenth of a meter, computed with an integer square root.
- This is the only rounding in rules decisions. Every other distance check still follows ADR 0016.
- Later rules that measure a path (charges, terrain costs) use the same function.

## Alternatives considered

- **One straight leg per move action:** exact under ADR 0016, but going around anything takes both actions.
- **Exact sums with arbitrary-precision math:** exact, but slow and complex for no visible gain.
- **Round to nearest:** could let a model go slightly further than its Move.

## Consequences

- Moves are exact and replayable, and rounding never favors the mover.
- A path with many short legs loses up to 0.1 m per leg. The UI should draw paths with few legs. Revisit if players notice.
