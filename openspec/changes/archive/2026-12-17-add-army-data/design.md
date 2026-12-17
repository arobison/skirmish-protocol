# Design

## Context

`crates/rules` has dice, attack resolution and the turn sequence. A match unit is only an owner (`UnitSetup::new(owner)`), and attack resolution takes a single stat line as loose numbers (`TargetUnit`, `Weapon`). This change gives units real models and weapons, loaded from faction files. See proposal.md for scope and `specs/army-data/spec.md` for behavior.

ADRs this design relies on: 0003 (pure rules crate, no dependencies), 0004 (integer-only math), 0011 (orders in, events out). This design adds ADR 0014 (faction data is TOML, parsed outside the rules crate).

## Goals / Non-Goals

**Goals:**
- Faction files a person can edit by hand, with comments, and fix in one pass from the problem list.
- Rules-crate profile types that can't hold an out-of-range value, so later changes never re-check stats.
- Units in a match that carry their models, each with its own profile and current Health.

**Non-Goals:**
- Resolving attacks against these units (#37, after line of sight). `attack::Attack` is unchanged.
- Move distance (`add-movement`), army building, terrain, abilities.
- Reading files from disk inside the rules or content crate. Callers pass the text in.

## Decisions

### Profile types live in the rules crate, validated on construction

New module `crates/rules/src/army.rs`:

- `WeaponProfile { name, attacks, accuracy, power, penetration, damage }`
- `ModelProfile { resilience, armor, ward: Option<i32>, health, weapons: Vec<WeaponProfile> }`
- `UnitProfile { name, models: Vec<ModelProfile> }` (one entry per model, counts already expanded)
- `Army { faction: String, units: Vec<UnitProfile> }`

Each has a constructor that returns `Result<_, InvalidStat>`, where `InvalidStat` names the stat and the value. Fields are private with getters, so an invalid profile can't be built. The ranges are the ones `attack::InvalidInput` already enforces; both use shared constants so they can't drift.

Alternative considered: plain public structs validated only by the loader. Rejected: anything else that builds a profile (tests, a future army builder) could skip the check.

### Match units carry models

`UnitSetup` gains a constructor `UnitSetup::from_profile(owner, &UnitProfile)`, and `Match::from_armies(settings, &Army, &Army, dice)` builds the unit list: A's units in file order, then B's, so unit ids follow that order. `Unit` gets `name()` and `models()`, each model holding its `ModelProfile` and current Health (starting at full). `UnitSetup::new(owner)` stays for the existing turn-sequence tests; such units have no models. `UnitSetup` stops being `Copy` (it now holds a `Vec`); it stays `Clone`.

`Match::from_armies` is a convenience over `Match::new`, so ADR 0011 holds: state still changes only through `apply`.

### Parsing lives in a new crate, `crates/content` (ADR 0014)

- Depends on `rules` and `toml` (1.x, default features). `crates/rules` keeps no dependencies, so the purity fitness check still passes.
- API: `content::parse_faction(file_name: &str, text: &str) -> Result<Army, Vec<Problem>>`. No file I/O, so it runs on the server and in WebAssembly; callers read the file.
- `Problem { file, location: Vec<String>, message }`, with `Display` like `test-faction-a.toml: unit "Line Squad", model entry 2: Health 0 is below 1`. Model entries are numbered from 1 in file order.
- Parsing is two passes. First `text.parse::<toml::Table>()`; a syntax error becomes the single "malformed file" problem with its line. Then a hand-written walk over the table checks every key and value and collects every problem, instead of serde derive, which stops at the first error. Unknown keys are found because the walk knows the allowed keys at each level.
- `toml::Value::Float` for an integer stat is a "not a whole number" problem. Integers outside `i32` are out of range.

Alternative considered: serde derive with `deny_unknown_fields`. Rejected: it reports one problem per attempt, which the spec forbids.

### File format

```toml
# Test Faction A: placeholder for tests, not real content.
name = "Test Faction A"

[weapons.Rifle]
attacks = 2
accuracy = 4      # 4 means 4+
power = 4
penetration = 0
damage = 1

[[units]]
name = "Command Team"

  [[units.models]]          # model entry 1: the leader
  resilience = 4
  armor = 3
  ward = 5
  health = 3
  weapons = ["Pistol", "Blade"]

  [[units.models]]          # model entry 2: two troopers
  count = 2
  resilience = 4
  armor = 4
  health = 1
  weapons = ["Rifle"]
```

Allowed keys: top level `name`, `weapons`, `units`; weapon `attacks`, `accuracy`, `power`, `penetration`, `damage`; unit `name`, `models`; model entry `count`, `resilience`, `armor`, `ward`, `health`, `weapons`. Target numbers are written as the number (`4` for 4+).

### Test fixtures

Two placeholder factions in `crates/content/tests/fixtures/` (`test-faction-a.toml`, `test-faction-b.toml`) match the spec's scenarios. Invalid-file scenarios build their text inline in each test. Real factions come later as data, not in this change.

## Risks / Trade-offs

- [`UnitSetup` no longer `Copy`] -> existing turn tests that rely on copying need `.clone()`; mechanical.
- [Two error types for the same ranges] -> shared constants in `army.rs`, and a test that `attack::InvalidInput` and `InvalidStat` reject the same boundary values.
- [Hand-written walk is more code than serde] -> it is the only way to report every problem; keep it table-driven by allowed keys.

## Open Questions

None.
