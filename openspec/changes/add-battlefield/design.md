# Design

## Context

Matches have units with models (`army-data`) and a turn loop (`turn-sequence`), but no board. This change adds a battlefield, positions, measurement and deployment. See proposal.md for scope and the delta specs for behavior.

ADRs this design relies on: 0003 (pure rules crate), 0004 (integer-only math), 0011 (orders in, events out), 0014 (TOML data parsed in `crates/content`). It adds ADR 0016 (positions and distances).

## Goals / Non-Goals

**Goals:**
- One geometry module that movement, line of sight and ranges reuse: positions, base overlap, edge-to-edge distance, board bounds, unit spread.
- Exact, integer-only checks that give the same answer on the server and in the browser.

**Non-Goals:**
- Movement, terrain, line of sight, rendering.
- Pathfinding. Placement only checks the final positions.

## Decisions

### Integer geometry (ADR 0016)

- Lengths in data and orders are tenths of a meter (`Tenths(i32)`). Inside `crates/rules/src/battlefield.rs` they are doubled into half-tenths, so a base radius (diameter / 2) is always a whole number.
- Edge-to-edge "within d" between bases of radii r1 and r2 with centers dx, dy apart is `dx² + dy² <= (d + r1 + r2)²` in `i64`. Overlap is `dx² + dy² < (r1 + r2)²`; touching is allowed. Exact, no square roots, no rounding.
- A reported distance (for the roll log and UI later) is `isqrt(dx² + dy²) - r1 - r2`, rounded down to a tenth, with `i64::isqrt`. Rules decisions never use the rounded value; they use the squared comparisons above.
- Board bounds: `x - r >= 0`, `x + r <= width`, same for y. Zone containment is the same test against the zone rectangle.
- Unit spread: build the "within 2 m" graph over a unit's models and check it is connected (breadth-first search; units are small).

Alternatives considered: fixed-point with square roots (rounding differences between platforms), and storing radius in data (odd diameters would need half-tenths in the file).

### Match setup and deployment state

- `Battlefield { name, width, depth, zones: [Zone; 2] }` and `Zone { min, max }` in the rules crate, validated on construction like the army profiles.
- `ModelProfile` gains `base: Tenths` (diameter). Every model in a match gets `position: Option<Position>`; `None` until placed.
- `Match::from_armies(settings, &Battlefield, &Army, &Army, dice)` replaces the current signature. It rolls for first player, then enters a `Phase::Deployment { next: Player }`. `Match::new` without a battlefield stays for the turn-sequence unit tests and goes straight to round 1, as today; it is documented as such.
- New order `Place { unit, positions: Vec<Position> }` (one per model, in the unit's model order). It goes through `Match::apply` (ADR 0011). Every check runs before any state changes. Errors: `NotYourPlacement`, `UnitAlreadyPlaced`, `WrongModelCount`, `OutsideZone(model)`, `OffBattlefield(model)`, `Overlap(model, other)`, `UnitSpread(unit)`, `NotDuringDeployment`.
- New events `DeploymentStarted { first }`, `UnitPlaced { unit, positions }`, `DeploymentEnded`. Round 1 starts in the same `apply` call that places the last unit.
- During deployment `Act`, `EndActivation` and `Pass` return `NotDuringDeployment`. During rounds, `Place` returns the same kind of error.

### Map files in `crates/content`

- `content::parse_map(file_name, text) -> Result<Battlefield, Vec<Problem>>`, same two-pass checking and `Problem` type as `parse_faction`.
- Lengths are TOML numbers in meters. An integer or a float is accepted if `value * 10` is within 1e-9 of a whole number; otherwise it is a "more than one decimal place" problem. Converted to `Tenths` by rounding that product. `crates/content` may use floats; `crates/rules` still may not (ADR 0004).
- Faction files gain a required `base` key per model entry, same length rules.

```toml
name = "Test Field"
width = 60
depth = 44

[zones.a]        # player A
min = [0, 0]
max = [60, 12]

[zones.b]
min = [0, 32]
max = [60, 44]
```

### Fixtures

`crates/content/tests/fixtures/test-field.toml`, and `base = 1.0` (leaders 1.2) added to both test factions.

## Risks / Trade-offs

- [`from_armies` signature changes] -> the army-data tests that call it get a map argument; the MODIFIED requirement covers this.
- [Floats in the content crate] -> confined to one conversion function with its own tests at the boundaries (0.1, 60.25, 1e9).
- [No rule for an army that doesn't fit its zone] -> out of scope; a player could be stuck placing. Test maps are sized so test armies fit; a later change adds a rule if real maps need one.

## Open Questions

None.
