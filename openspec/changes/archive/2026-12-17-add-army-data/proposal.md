# Proposal

## Why

Every remaining rules change needs units with real stats. Today a match unit is only an owner, and attack resolution takes its stat line as loose numbers. Movement, line of sight, shooting, close combat and objectives all need units that carry their models and weapons into a match. Unit stats are data, not rules (see `openspec/config.yaml`), so they come from files that can be rebalanced without a spec change.

Pillars served: 3 (learn it in one match: every number a player sees comes from one readable source) and 2 (position shifts the odds: mixed units make which model is exposed matter, once line of sight exists).

## What Changes

- Each faction is one data file. It names the faction, defines its weapons once by name, and lists one ready-made army: units, and the models in each unit.
- Models in one unit can have different stat lines (Resilience, Armor, optional Ward, Health) and different weapons. A model entry can repeat with a count, so ten identical models are one entry.
- Loading checks every value against the ranges attack resolution already accepts, and rejects unknown fields, missing fields, unknown weapon names and empty armies or units.
- A file with any problem loads nothing, and every problem in it is reported with where it is.
- A match can be set up from two faction files, one per player. The same faction may be used by both. Every model starts at full Health.

Out of scope, each for a later change:

- Resolving attacks against mixed units (#37, after line of sight). Until then, attack resolution keeps its one-stat-line rule; nothing in this change attacks a mixed unit.
- A move distance and its integer distance unit (`add-movement`, #10). It will be added to the data format there.
- Army building: points, choosing units, unlocks. Each faction has one fixed army for now.
- Battlefield, terrain and deployment data.
- Unit abilities and weapon special rules.
- The actual factions' names, lore and balance. This change ships two small placeholder factions for tests only.

## Capabilities

### New Capabilities

- `army-data`: How faction files describe units, models and weapons, how they are checked when loaded, and how a match is set up from two of them.

### Modified Capabilities

None.

## Impact

- New crate `crates/content` that reads faction files (TOML) into rules-crate types. `crates/rules` stays free of dependencies (ADR 0003); the new crate adds `serde` and `toml`.
- New rules-crate types for unit, model and weapon profiles, and a way to set up a match from them.
- New ADR 0014: faction data is TOML, parsed outside the rules crate.
- Tier 2: adds a data format.
- Refs #8.
