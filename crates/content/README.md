# content

Reads Skirmish Protocol faction files and map files into the rules crate's types (ADR 0014). It implements the parsing half of the OpenSpec changes `add-army-data` (capability `army-data`) `add-battlefield` (map files, capability `battlefield`), `add-objectives` (objectives in map files, capability `objectives`) `add-line-of-sight` (terrain in map files, capability `line-of-sight`, and each model's Height, capability `army-data`), `add-close-combat` (each weapon's kind, capability `army-data`) and `add-shooting` (each weapon's range and heavy flag, capability `army-data`); the profile types, battlefield and match setup live in `crates/rules` (`rules::army`, `rules::battlefield`, `rules::turn::Match::from_armies`).

The crate does no file I/O, so it runs on the server and in WebAssembly. The caller reads the file and passes its name and text in. `crates/rules` stays free of dependencies (ADR 0003); this crate depends on `rules` and `toml`.

## Public API

- `parse_faction(file_name: &str, text: &str) -> Result<rules::army::Army, Vec<Problem>>`: reads one faction file. A file with any problem produces no army. A well-formed file reports every problem it has at once; a file that is not valid TOML reports one problem naming the line where it stops being readable.
- `parse_map(file_name: &str, text: &str) -> Result<rules::battlefield::Battlefield, Vec<Problem>>`: reads one map file, checked the same way.
- `Problem { file, location, message }`: one problem. `location` runs from outermost to innermost (`unit "Line Squad"`, `model entry 2`; `weapon "Rifle"`; `army`; `zone b (player B)`; `zones`; `objective 2 "Center"`; `objectives`; `terrain piece 1 "Ruin"`; `terrain`; `line 7`). It displays as `test-faction-a.toml: unit "Line Squad", model entry 2: Health 0 is below 1`.

## Lengths

Lengths (bases, Move, Height, weapon ranges, map sizes, zone corners, objective positions, terrain corners and heights) are in meters, with at most one decimal place: `1`, `1.0`, `0.1` and `60.7` are lengths; `1.25` is a problem. The rules crate stores them as whole tenths of a meter (ADR 0016). This crate is the only place a float is read; it is converted to tenths at once.

## Faction file format

One faction per file, in TOML. Every field below is required unless marked optional, and there are no defaults, so a typo can't silently change balance. Any other field is a problem.

```toml
# Test Faction A: placeholder for tests, not real content.
name = "Test Faction A"           # the faction's name

# Weapons are defined once, by name, and models refer to them by that name.
[weapons.Rifle]
kind = "ranged"                   # "ranged" (shooting) or "close" (fights); required
range = 24.0                      # meters, at least 0.1; required on ranged weapons, not allowed on close
attacks = 2                       # at least 1
accuracy = 4                      # target number, 2 to 6: 4 means 4+
power = 4                         # at least 1
penetration = 0                   # at least 0
damage = 1                        # at least 1
# heavy = true                    # optional, default false: doesn't fire after its unit moved this activation

[weapons.Pistol]
kind = "ranged"
range = 12.0
attacks = 1
accuracy = 3
power = 4
penetration = 0
damage = 1

[weapons.Blade]
kind = "close"
attacks = 3
accuracy = 3
power = 4
penetration = 1
damage = 1

# The army: units in order. An army needs at least one unit.
[[units]]
name = "Command Team"

  # Model entries in order, numbered from 1 in problems. A unit needs at
  # least one. Models in one unit may differ.
  [[units.models]]                # model entry 1: the leader
  resilience = 4                  # at least 1
  armor = 3                       # target number, 2 to 6
  ward = 5                        # optional; target number, 2 to 6
  health = 3                      # at least 1
  base = 1.2                      # base diameter in meters, at least 0.1
  move = 6.0                      # Move in meters, at least 0.1
  height = 2.0                    # Height in meters, at least 0.1
  weapons = ["Pistol", "Blade"]   # optional; names defined above

  [[units.models]]                # model entry 2: two troopers
  count = 2                       # optional, at least 1; default 1
  resilience = 4
  armor = 4
  health = 1
  base = 1.0
  move = 6.0
  height = 2.0
  weapons = ["Rifle"]
```

A weapon's `range` (capability `army-data`, used by `shooting`) is measured base edge to base edge and is a length like the others. Every ranged weapon needs one and a close-combat weapon may not have one. `heavy` is optional and must be `true` or `false`; a heavy weapon doesn't fire if its unit moved earlier in the same activation.

All stats and counts must be whole numbers. A unit may have at most 20 models in total, counted across all its model entries (`rules::army::MAX_UNIT_MODELS`); a larger unit is one problem at the unit that gives its total, and its models are never built. A weapon name with spaces is quoted: `[weapons."Heavy Rifle"]`. Defining a weapon name twice makes the file unreadable TOML, so it is reported as a malformed-file problem that quotes the name.

## Map file format

One battlefield per file, in TOML. Every field is required except `terrain`, and any other field is a problem. Coordinates are `[x, y]` in meters from the corner where player A's side begins: x runs across the battlefield and y runs from player A's edge toward player B's.

```toml
# Test Field: placeholder map for tests, not real content.
name = "Test Field"
width = 60          # meters across, at least 1
depth = 44          # meters from player A's edge to player B's, at least 1

# Objectives: named points players score for controlling (capability
# `objectives`). A map needs at least one; problems number them from 1.
[[objectives]]
name = "North"      # each objective's name must differ
at = [30, 8]        # [x, y]; on the battlefield, edges included

[[objectives]]
name = "Center"
at = [30, 22]

[[objectives]]
name = "South"
at = [30, 36]

[zones.a]           # player A's deployment zone
min = [0, 0]        # [x, y] of the lower corner
max = [60, 12]      # [x, y] of the upper corner

[zones.b]           # player B's deployment zone
min = [0, 32]
max = [60, 44]
```

Each zone must have area and lie on the battlefield, and the two zones must not overlap (sharing an edge is allowed). Each objective must lie on the battlefield (its edges count) and have a name no other objective has, and a map with no objectives is a problem. The objectives can come anywhere among the tables; the fixture lists them before the zones. A misspelled field that is close to a missing one (`widht` for `width`) is one problem that suggests the right name, not two.

Terrain pieces (capability `line-of-sight`) are optional; a map may list none. Each is a convex outline raised straight up to its height, and blocks sight:

```toml
[[terrain]]
name = "Ruin"                              # required
corners = [[19, 5], [21, 5], [21, 15], [19, 15]]   # [x, y] corners, in order
height = 3                                 # meters, at least 0.1
```

A piece needs at least 3 corners, every corner on the battlefield (its edges count), and a convex outline: every corner turns the same way, either way round, and the outline goes around once. Build L-shapes and other outlines from several pieces; pieces may overlap each other and the deployment zones. Problems name the piece as `terrain piece 2 "Ruin"`, numbered from 1. Terrain does not affect movement or placement yet.

The fixtures in `tests/fixtures/` are two small placeholder factions and a placeholder map used by the tests; they are not real content.

## Example

```rust
let text = r#"
name = "Example"

[weapons.Rifle]
kind = "ranged"
range = 24.0
attacks = 2
accuracy = 4
power = 4
penetration = 0
damage = 1

[[units]]
name = "Line Squad"

  [[units.models]]
  count = 5
  resilience = 4
  armor = 4
  health = 1
  base = 1.0
  move = 6.0
  height = 2.0
  weapons = ["Rifle"]
"#;

let army = content::parse_faction("example.toml", text).unwrap();
assert_eq!(army.faction(), "Example");
assert_eq!(army.units()[0].models().len(), 5);

let problems = content::parse_faction("bad.toml", &text.replace("health = 1", "health = 0")).unwrap_err();
assert_eq!(
    problems[0].to_string(),
    r#"bad.toml: unit "Line Squad", model entry 1: Health 0 is below 1"#
);

let map = "name = \"Field\"\nwidth = 30\ndepth = 20.5\n\n[[objectives]]\nname = \"Middle\"\nat = [15, 10.2]\n\n[zones.a]\nmin = [0, 0]\nmax = [30, 6]\n\n[zones.b]\nmin = [0, 14.5]\nmax = [30, 20.5]\n";
let field = content::parse_map("field.toml", map).unwrap();
assert_eq!(field.depth(), rules::battlefield::Tenths(205));
assert_eq!(field.objectives()[0].at, rules::battlefield::Position::new(150, 102));
```

## Checks

```sh
cargo test -p content
cargo build -p content --target wasm32-unknown-unknown
```
