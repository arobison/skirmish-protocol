# Design

## Context

The battlefield (positions, bases, edge-to-edge distance) and movement are built. Attack resolution takes cover and high ground as booleans. This change adds terrain to map files, a Height per model, an elevation per model, and a read-only 3D sight query. See proposal.md and the delta specs.

ADRs this design relies on: 0003 (pure rules crate), 0004 (integer-only), 0011 (orders in, events out), 0014 (TOML data), 0016 (positions and distances), 0019 (add-only test setup edits). It adds ADR 0020 for 3D sight.

## Goals / Non-Goals

**Goals:**
- One exact, integer-only sight query that server and browser answer identically.
- The answers #12 and #37 need: visible, in cover, high ground, per shooter model and target model.

**Non-Goals:**
- Terrain blocking movement or placement (#50), shooting (#12), hit allocation (#37), performance work beyond the budget below.

## Decisions

### Data

- `ModelProfile` gains `height: Tenths` (at least 1 tenth). Faction files gain a required `height` key per model entry, parsed like `base`. Existing fixtures and approved tests get `height = 2.0` added; ADR 0019 lets those add-only edits pass the judge.
- Map files gain an optional `[[terrain]]` list: `name`, `corners = [[x, y], ...]`, `height`. Parsed in `crates/content/src/map.rs` with the same problem reporting as objectives.
- `TerrainPiece { name, corners: Vec<Position>, height: Tenths }` on `Battlefield`. Convexity: every consecutive corner triple has a cross product of the same nonzero sign (either winding accepted, stored counterclockwise).
- `Model` gains `elevation: Tenths`, always 0 in this change.

### The query

- `Match::sight(shooter: (UnitId, ModelIndex), target: (UnitId, ModelIndex)) -> SightReport`. Read-only (ADR 0011); no order or event.
- `SightReport { eye: Point3, lines: [SightLine; 5], visible: bool, in_cover: bool, high_ground: bool }`; `SightLine { point: Point3, result: Clear | BlockedByTerrain | BlockedByModels }`. Terrain wins when both block a line. `in_cover` is false when not visible.
- `Point3 { x, y, z }` in tenths. Internally everything is doubled into half-tenths, as in `battlefield.rs`, so radii stay whole.
- Base points: the unit vector from target center toward shooter center is irrational, so each coordinate is `round(r * d / |d|)` computed exactly with integer square root and a remainder check, ties away from the base center (see the spec). Same for the two right-angle points with the vector turned 90 degrees.

### Blocking tests (exact)

A line is the segment `P(t) = A + t (B - A)`, `t` in `[0, 1]`. A solid blocks it when some `t` puts `P(t)` strictly inside. All comparisons use rationals with `i128` numerators and denominators, widening to the existing 256-bit helper where a product could overflow.

- **Terrain piece (convex prism):** clip `t` against each outline edge's half-plane and against `0 < z < height`, keeping an open interval `(lo, hi)` as rationals. Blocked when `lo < hi`. Strict inequalities make touching a face, edge or corner clear.
- **Model (cylinder):** the `z` slab gives an open interval of `t`; intersect with `[0, 1]`. Horizontal distance squared to the axis is a convex quadratic `f(t)`; blocked when the minimum of `f(t) - r²` over the interval is below 0. The minimum sits at the clamped vertex `-b / 2a`, a rational, so the test is exact. A vertical segment (`a = 0`) is a constant check.
- Skipped solids: the shooter, the target, and every model of the shooter's unit. Destroyed and unplaced models don't block.

### High ground

- `shooter.elevation - target.elevation >= 20` tenths.

### Budget

- A check is 5 lines times (pieces + models). With 30 pieces and 40 models that is 350 segment tests, each a few dozen integer operations. Target: under 1 ms per check in a native release build; a benchmark-style unit test asserts the operation count stays linear.

## Alternatives considered

- **2.5D (footprints with a height, sight in plan view):** simpler, but Austin chose full 3D so tall models see over low walls naturally.
- **Floats with an epsilon:** platform differences would break replays (ADR 0004).
- **Many sampled points or exact visibility:** costlier and harder to explain; five points are few enough to draw for the player.
- **Models give cover too:** rejected by Austin; cover would be nearly universal in crowded fights.

## Risks / Trade-offs

- [Rounded base points] -> a line can shift by up to 0.05 m; accepted, and identical on every machine.
- [Models inside terrain until #50] -> moves ignore terrain, so a model may stand inside a piece; its lines start inside the solid and are blocked. #50 removes this by forbidding it.
- [Overflow] -> coordinates are bounded by map size; a unit test checks the worst case on a 1000 m map.

## Open Questions

None. Defaults chosen in explore and open to review: Height required per model; terrain in the map file; ties in base-point rounding go away from the center.
