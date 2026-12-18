# content

Reads Skirmish Protocol faction files into the rules crate's army types (ADR 0014). It implements the parsing half of the OpenSpec change `add-army-data` (capability `army-data`); the profile types and match setup live in `crates/rules` (`rules::army`, `rules::turn::Match::from_armies`).

The crate does no file I/O, so it runs on the server and in WebAssembly. The caller reads the file and passes its name and text in. `crates/rules` stays free of dependencies (ADR 0003); this crate depends on `rules` and `toml`.

## Public API

- `parse_faction(file_name: &str, text: &str) -> Result<rules::army::Army, Vec<Problem>>`: reads one faction file. A file with any problem produces no army. A well-formed file reports every problem it has at once; a file that is not valid TOML reports one problem naming the line where it stops being readable.
- `Problem { file, location, message }`: one problem. `location` runs from outermost to innermost (`unit "Line Squad"`, `model entry 2`; `weapon "Rifle"`; `army`; `line 7`). It displays as `test-faction-a.toml: unit "Line Squad", model entry 2: Health 0 is below 1`.

## File format

One faction per file, in TOML. Every field below is required unless marked optional, and there are no defaults, so a typo can't silently change balance. Any other field is a problem.

```toml
# Test Faction A: placeholder for tests, not real content.
name = "Test Faction A"           # the faction's name

# Weapons are defined once, by name, and models refer to them by that name.
[weapons.Rifle]
attacks = 2                       # at least 1
accuracy = 4                      # target number, 2 to 6: 4 means 4+
power = 4                         # at least 1
penetration = 0                   # at least 0
damage = 1                        # at least 1

[weapons.Pistol]
attacks = 1
accuracy = 3
power = 4
penetration = 0
damage = 1

[weapons.Blade]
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
  weapons = ["Pistol", "Blade"]   # optional; names defined above

  [[units.models]]                # model entry 2: two troopers
  count = 2                       # optional, at least 1; default 1
  resilience = 4
  armor = 4
  health = 1
  weapons = ["Rifle"]
```

All numbers must be whole numbers. A weapon name with spaces is quoted: `[weapons."Heavy Rifle"]`. Defining a weapon name twice makes the file unreadable TOML, so it is reported as a malformed-file problem that quotes the name.

The fixtures in `tests/fixtures/` are two small placeholder factions used by the tests; they are not real content.

## Example

```rust
let text = r#"
name = "Example"

[weapons.Rifle]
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
```

## Checks

```sh
cargo test -p content
cargo build -p content --target wasm32-unknown-unknown
```
