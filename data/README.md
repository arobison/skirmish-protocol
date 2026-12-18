# Game content

Real factions and maps, as opposed to the test fixtures in `crates/content/tests/fixtures/`. The file formats are in `crates/content/README.md`; content is data, not specs, so a balance change here needs no OpenSpec change.

- `factions/ninth-bastion.toml`: the elite starter faction.
- `factions/cinder-host.toml`: the horde starter faction.
- `maps/foundry-crossing.toml`: the starter map, mirrored through its center.

All numbers are a first guess sized for a 40 to 60 minute match (vision pillar 5); playtests tune them. `crates/content/tests/starter_content.rs` checks that every file loads, that a match sets up with either faction as player A, and that the map stays mirrored.

Weapon kind, range and heavy can't be written yet: close combat (#13) and shooting (#12) add those keys. Until then each weapon's planned values sit in a comment beside it, and those builds turn them into keys (the starter content test fails until they do).
