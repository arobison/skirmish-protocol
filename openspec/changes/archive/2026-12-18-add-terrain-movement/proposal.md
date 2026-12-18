# Proposal

## Why

Terrain blocks sight (#11) but not movement: models walk through walls, and no model can ever reach high ground, so the +1 to hit can't happen in play. This change makes terrain solid to movement and lets models climb onto it at a cost.

Pillar served: 2 (position shifts the odds; dice never decide alone). Taking a roof becomes a real trade of Move for a better shot.

## What Changes

- A moving model rides over terrain: during each leg it stands on the tallest piece its base passes over, so a base is never inside a piece. Brushing a piece's side is not climbing.
- Each leg costs its length plus its climb: up from its start level to the tallest piece it passes over, then down to its end level. Both up and down count.
- A move may end on terrain only with the whole base on one level: no hanging over an edge, no straddling two heights.
- A model's elevation is the level it ends on (0 on the ground).
- Deployment is ground only: no base may overlap a terrain piece. High ground is earned during the match.
- All distances between models count the height gap (3D): unit spread, the 1 m keep-away, reach in close combat, and later range. Objective control counts a model's elevation too.

Consequence to note: a model 2 m or more above its squadmates can't stay within the 2 m spread, so a unit takes a tall roof together or not at all.

Out of scope, each for a later change:

- Rough ground that slows moves (#59).
- Overhangs, bridges, stairs and ladders.
- Charges: close-combat's "Charge paths follow the move rules" picks up climbing and 3D reach with no spec change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `movement`: path length adds climbs; adds riding over terrain and ending on one level.
- `battlefield`: distance between models counts the height gap.
- `objectives`: control range counts a model's elevation.
- `line-of-sight`: elevation comes from the level a model stands on.
- `deployment`: placements must stay off terrain.

## Impact

- `crates/rules`: swept-base versus outline tests for each leg, the level check at the end of a move, 3D base distance, elevation set by moves.
- New ADR 0021: distances between bases are 3D; it amends ADR 0016.
- Tier 2: amends an ADR and changes measurement used by every later rule.
- Refs #50.
