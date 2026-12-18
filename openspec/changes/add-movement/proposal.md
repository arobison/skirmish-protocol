# Proposal

## Why

Units can be deployed but not moved, so position can't yet shift the odds. Movement is the first real action a unit takes in its activation, and line of sight, shooting, charging and objectives all build on it. It also fixes how many actions an activation has, which shapes every later action.

Pillars served: 1 (every activation is a real choice: two actions in any order) and 2 (position shifts the odds).

## What Changes

- An activation has up to 2 actions, in any order. The same action may be taken twice. Moving twice is how a unit covers extra ground.
- Each model has its own Move, in meters, in the faction file. Mixed units keep their models' different speeds.
- A move action moves any of the unit's models (at least one) along a path with bends. Each straight leg of the path counts its length rounded up to the next tenth of a meter, and the total can't exceed the model's Move.
- Paths may cross friendly bases but not enemy bases. A move can't end within 1 m of an enemy model. Contact comes only from charging (#13).
- After a move, the battlefield rules still hold: on the battlefield, no overlapping bases, unit spread. Otherwise the move is rejected and nothing changes.
- Every move is reported with each model's path, so it can be shown and replayed.
- The match remembers whether a unit has moved in its current activation, for heavy weapons in shooting (#12).

Out of scope, each for a later change:

- Terrain, difficult ground and line of sight (#11).
- Charging, close combat and leaving combat (#13).
- Shooting and the heavy weapon rule itself (#12).
- Vehicles, turning limits and immobile models.
- Pathfinding help: the player (or UI) gives the path; the rules only check it.

## Capabilities

### New Capabilities

- `movement`: The move action: path length, what a path may cross, where it may end, and how moves are reported.

### Modified Capabilities

- `turn-sequence`: Adds the two-action budget for an activation.
- `army-data`: Adds a required Move for every model entry.

## Impact

- `crates/rules`: a `Move` action through `Match::apply` (ADR 0011), path checks reusing the battlefield geometry, an action counter and a "moved this activation" flag on activations.
- `crates/content`: a required `move` key per model entry; test fixtures updated.
- New ADR 0017: a path's length rounds each leg up to a tenth of a meter. It amends ADR 0016's "never round" for path length only.
- Builds on `add-battlefield` (#41). Merge this spec only after that change's code PR (#43) merges, so the auto-build has the battlefield to build on.
- Tier 2: amends an ADR and adds an order.
- Refs #10.
