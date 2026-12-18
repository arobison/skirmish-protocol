# Design

## Context

`add-battlefield` (approved, being built in #43) adds positions, bases, edge-to-edge measurement, unit spread and deployment. `turn-sequence` has activations with a test-only action budget. This change adds the first real action, a move, and a fixed budget of 2 actions. See proposal.md and the delta specs.

ADRs this design relies on: 0003, 0004, 0011 (orders in, events out), 0014 (TOML data), 0016 (positions and distances). It adds ADR 0017, which amends 0016 for path length.

## Goals / Non-Goals

**Goals:**
- A move action that reuses the battlefield geometry and adds only path checks.
- Exact, integer-only checks, same on server and browser.

**Non-Goals:**
- Pathfinding, terrain, charges, shooting.

## Decisions

### Action budget

- `Activation { unit, actions_taken: u8, moved: bool }`. `MAX_ACTIONS = 2`. After the second action the activation ends inside the same `apply` call, as the turn-sequence "no action left" rule already requires.
- The `cfg(test)` test action and its per-unit budget stay for the turn-sequence tests, but count against the same 2-action limit when a unit has a profile. Units without a profile (old tests) keep their test budget.
- `Match::has_moved_this_activation(unit) -> bool` is a read-only query (ADR 0011).

### The move order

- `Action::Move { paths: Vec<(ModelIndex, Vec<Position>)> }`. Each path lists the points after the start; the start is the model's current position.
- All checks run before any state changes: unit is activated; at least one model actually moves; each model index is in the unit and listed once; path length; enemy crossing; 1 m keep-away; then the battlefield checks (on battlefield, overlap, spread) on the final positions.
- Event `UnitMoved { unit, paths }` with the start point included.

### Path length (ADR 0017)

- Each leg's length is `ceil_sqrt(dx² + dy²)` in tenths, using `i64::isqrt` and adding 1 when the square isn't exact. The sum is compared with Move. No floats.

### Enemy crossing

- For each leg (segment from A to B, in half-tenths) and each enemy base center C, with R = sum of radii: the base crosses the enemy if the squared distance from C to segment AB is below R². Computed exactly in `i128`: project with `t = (C-A)·(B-A)`, clamp to `[0, |B-A|²]`, and compare `|(C-A)·|B-A|² - t·(B-A)|²` with `R²·|B-A|⁴`. Touching (equal) is allowed.
- Friendly bases are skipped for crossing; final-position overlap still applies to everyone.

### Data

- `ModelProfile` gains `move_distance: Tenths`. Faction files gain a required `move` key per model entry, parsed like `base`. Fixtures: troopers `move = 6.0`, leaders `move = 6.0`, plus one 7.5 entry for the scenario.

## Risks / Trade-offs

- [`i128` overflow] -> board coordinates are bounded by map size (at most 1000 m = 20,000 half-tenths), so the largest term stays far below `i128` limits; a unit test checks the worst case.
- [Depends on #43] -> merge this spec after #43 so the auto-build starts from the built battlefield.
- [Old test budget mixed with real actions] -> kept only for units without profiles; removed in a later cleanup when every test uses profiles.

## Open Questions

None.
