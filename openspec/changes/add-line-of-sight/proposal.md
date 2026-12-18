# Proposal

## Why

Shooting (#12) and hit allocation (#37) need to know which enemy models a model can see, which of them are in cover, and when the shooter is on high ground. Attack resolution already takes cover and high ground as inputs; nothing decides them yet. The battlefield also has no terrain.

Pillar served: 2 (position shifts the odds; dice never decide alone). Where a unit stands, and what stands between it and the enemy, now changes who can be shot and how easily.

## What Changes

- Map files may list terrain pieces: each a convex outline in meters, raised straight up to a height. Pieces may overlap to build bigger shapes.
- Each model has a required Height in the faction file and stands at an elevation (always 0 until #50 lets models climb).
- Sight is fully 3D. A model is an upright cylinder: its base, raised to its Height.
- Sight runs from the shooter's eye (top center) along five lines to the target: its head (top center), its chest (center at half Height) and three points at the bottom of its base (nearest the shooter and the two sides).
- Terrain pieces and every model block a line, friend or enemy, except models in the shooter's own unit. A line that only touches a surface is not blocked.
- A target model is visible when at least one line is clear.
- A visible target model is in cover when terrain blocks at least one line. Models never give cover.
- The shooter is on high ground when the bottom of its base stands at least 2 m above the bottom of the target's base.
- Each sight check reports its eye point, its five points and which ones are blocked, so the UI can show why.

Out of scope, each for a later change:

- Terrain's effect on movement and placement: walls, climbing, rough ground (#50). Until then, moves and placements ignore terrain, and every model stands on the ground.
- Shooting, range and which models may shoot (#12); which model takes each hit (#37).
- Sight for close combat (#13 ignores cover and high ground).
- Overhangs, bridges and see-through terrain such as woods.

## Capabilities

### New Capabilities

- `line-of-sight`: Terrain in map files, the shapes that block sight, the five sight lines, visibility, cover and high ground.

### Modified Capabilities

- `army-data`: Adds a required Height for every model entry.

## Impact

- `crates/rules`: terrain pieces on the battlefield, model elevation, a read-only sight query (ADR 0011) with exact integer geometry (new ADR 0020).
- `crates/content`: `[[terrain]]` in map files and a required `height` per model entry; fixtures updated. Test edits that only add `height` pass the judge (ADR 0019).
- Glossary: Terrain piece, Height, Sight points, Line of sight, Cover, High ground.
- Tier 2: new data format fields and an ADR.
- Refs #11.
