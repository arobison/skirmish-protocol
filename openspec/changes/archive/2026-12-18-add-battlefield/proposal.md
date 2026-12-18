# Proposal

## Why

Movement, line of sight, shooting, close combat and objectives all need models standing somewhere. Today a match has units with models but no board and no positions. This change adds the battlefield, how distance is measured on it, and a deployment phase where players place their armies, so movement (#10) has a board to move on.

Pillars served: 2 (position shifts the odds: where you deploy is the first positional choice of a match) and 1 (every activation is a real choice: deployment alternates unit by unit, like activations).

## What Changes

- A map file sets the battlefield's width and depth and each player's deployment zone, as rectangles in meters. Map files are checked like faction files.
- Positions are free, not a grid. Every model has its own position, measured in tenths of a meter. Distances between models are measured edge to edge between their bases, exactly.
- Every model has a round base, its diameter given in the faction file. Bases can't overlap and must stay on the battlefield.
- Unit spread: every model must be within 2 m of another model in its unit, and the unit must be one connected group.
- Deployment happens after the first-player roll and before round 1. Players alternate placing one whole unit at a time, the roll's winner first. A placement puts every model of the unit fully inside the player's zone.
- **BREAKING (turn-sequence):** the first-player roll moves from just before round 1 to just before deployment. Its winner places first and still takes the first turn of round 1.
- **BREAKING (army-data):** every model entry needs a base diameter, and a match is set up from a map file plus two faction files.

Out of scope, each for a later change:

- Moving after deployment (`add-movement`, #10).
- Terrain, line of sight, cover and high ground (#11).
- Choosing zones, reserves, or units arriving later; scenario rules on maps.
- An army too big to fit its zone: no rule yet; test maps are sized so test armies fit.
- How the board, rings and distances look on screen (#17).

## Capabilities

### New Capabilities

- `battlefield`: The map file, positions, distance measurement, bases and unit spread.
- `deployment`: How players place their units before round 1.

### Modified Capabilities

- `turn-sequence`: The first-player roll happens before deployment, not just before round 1.
- `army-data`: Model entries give a base diameter; a match is set up from a map file and two faction files.

## Impact

- `crates/rules`: positions, distance checks and a deployment phase in the match, driven by a new placement order (ADR 0011).
- `crates/content`: map files, and base diameters in faction files.
- New ADR 0016: positions and distances are tenths of a meter, measured edge to edge with exact integer comparisons. Every later range and move builds on it.
- Glossary gains Base, Deployment zone and Spread distance.
- Tier 2: new data format (map file) and a new order.
- Refs #41.
