# Design

## Context

Terrain pieces (convex prisms), model elevation and the sight query are built (`add-line-of-sight`). Movement checks path length, enemy crossing, the 1 m keep-away and the battlefield rules on final positions. Elevation is always 0 today. See proposal.md and the delta specs.

ADRs this design relies on: 0003, 0004, 0011 (orders in, events out), 0016 (positions and distances), 0017 (path legs round up), 0020 (3D sight). It adds ADR 0021, which amends 0016: distances between bases are 3D.

## Goals / Non-Goals

**Goals:**
- Exact, integer-only climb, level and distance checks, same on server and browser.
- One shared 3D distance used by every rule that measures.

**Non-Goals:**
- Rough ground (#59), overhangs, pathfinding help.

## Decisions

### Riding over terrain, per leg

- For a leg from A to B with base radius r, a piece is "passed over" when the swept base (a capsule: all points within r of segment AB) overlaps the piece's outline with positive area; touching does not count. Test: the capsule overlaps a convex polygon iff the segment intersects the polygon, or the distance from the segment to any polygon edge is below r. Both are exact in `i128` with the squared-distance-to-segment form already used for enemy crossing (ADR 0016's "no square root").
- `peak = max(start_level, end_level, max(height of pieces passed over))`; `climb = (peak - start_level) + (peak - end_level)`. Path cost = sum of rounded leg lengths (ADR 0017) + sum of climbs.
- Alternative considered: exact total variation of the level along the leg (charging every up and down). Rejected: needs ordering irrational event points along the leg, and players can't see it at a glance. Trade-off: one long leg over two separate walls pays for one climb; accepted and recorded in ADR 0021.

### Ending on one level

- At each leg end (including the final point), the base disc must be either clear of every outline (touching allowed) or covered by the union of outlines of pieces of one height h, with no taller piece overlapping it. Coverage of a disc by a union of convex polygons is checked by: every outline overlapping the disc has height h, and every point of the disc boundary lies in some such outline. The boundary test is exact on the arcs between intersection points with outline edges, using the same i128 segment-circle predicates.
- Intermediate path points are not leg ends for this rule; only the final position must be on one level. Each leg's start and end levels for the climb are the level at that point if the base is on one level, otherwise the tallest piece under the base.
- A move sets each moved model's elevation to its final level.

### 3D distance (ADR 0021)

- Base distance = `sqrt(g^2 + dz^2)` where `g = max(0, d - r1 - r2)`, `d` the center distance, `dz` the elevation difference. "Within L" is decided without roots: false if `dz > L`; else with `s^2 = L^2 - dz^2` and `R = r1 + r2`, it holds iff `d <= R + s`, checked by squaring twice with sign checks in `i128`/256-bit. Every caller (spread, keep-away, reach, objectives) goes through the same function, so close combat (#13) and range (#12) pick it up.
- Objective control uses the same formula with the objective as a radius-0 base at elevation 0.

### Deployment

- A placement is rejected if any base overlaps an outline with positive area, using the same disc-versus-polygon test.

## Risks / Trade-offs

- [Spread with height] -> a unit split across a tall roof breaks spread; called out in the proposal for review.
- [Undercounted climbs on long legs] -> accepted; one climb per leg is the stated rule.
- [Overflow] -> bounded by map size; extend the existing worst-case test to the new predicates.

## Open Questions

None. Defaults open to review: a base can't pass inside a piece (it rides over); jumping down any height is allowed and costs that height; only the final position must be on one level.
