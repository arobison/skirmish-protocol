# Proposal

## Why

A model entry's count has no upper limit, so a typo such as `count = 2000000000` would make loading try to create two billion models, and nothing stops a faction file from fielding one huge unit. Both are rules the game should state, not accidents of the data.

Pillar served: 1 (every activation is a real choice). Under alternating activation, one activation of a 60-model horde would move a whole army at once, and the other player waits through it.

## What Changes

- A faction file is rejected if any unit has more than 20 models in total, counted across all its model entries.
- The problem names the unit and its model total, and is reported along with every other problem in the file.
- A count far past the limit is rejected the same way, without building the models first.

Out of scope:

- A per-side limit on units or models (an open question in `docs/vision.md`, for playtests).
- Different limits per faction or per unit.
- Army building or points.

## Capabilities

### Modified Capabilities

- `army-data`: adds the unit size limit.

## Impact

- `crates/rules`: `UnitProfile::new` refuses more than `MAX_UNIT_MODELS` (20) models.
- `crates/content`: the parser sums a unit's counts before building its models and reports an oversized unit.
- No change to faction data files: the test fixtures' largest unit has 10 models.
- Refs #51.
