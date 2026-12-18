# 0016. Measure positions and distances in tenths of a meter, edge to edge, with exact integer checks

- Status: Proposed
- Date: 2026-12-18
- Decided by: Austin (free movement and meters chosen in explore on 2026-12-17 PT; merging the `add-battlefield` spec PR accepts it, per ADR 0008)
- Amended by: 0017 (path length), 0021 (3D distance between models)
- Source: `add-battlefield` design.md
- Enforced by: `scripts/fitness/rules-crate-purity.sh` (no floats in the rules crate); review

## Context

Models stand anywhere on the battlefield, not on a grid, and every model has its own round base. Movement, unit spread, line of sight, weapon ranges, charges and objectives will all compare distances. The server and the browser must agree on every comparison (ADR 0006), and rules math is integer-only (ADR 0004).

## Decision

- Players see distances in meters, at world scale. The rules store every length as a whole number of tenths of a meter.
- A distance between two models is measured between the edges of their bases. "Within d" includes exactly d.
- Rules decisions compare squared distances in 64-bit integers and never take a square root or round. A rounded distance exists only for display.
- Every later rule that measures (move distance, range, charge, objective control) uses these same functions; none adds its own measurement.

## Alternatives considered

- **A square or hex grid:** simpler pathing, AI and line of sight, but loses the tabletop feel the vision promises.
- **Inches or centimeters:** too literal a copy of a tabletop. A made-up unit adds a term to learn. "Units" clashes with a unit of models.
- **Center-to-center distances:** simpler, but big bases would get no reach, and measuring to the edge is what players expect.
- **Fixed-point with square roots:** rounding can differ between platforms, which breaks replays.

## Consequences

- Rules stay exact and replayable. Every measuring rule gets one shared, tested geometry.
- Data uses meters with one decimal, so a designer can't express finer than 10 cm. Revisit if that proves too coarse.
- Pathing around terrain (later) is harder than on a grid; that cost lands in `add-movement` and `add-line-of-sight`.
