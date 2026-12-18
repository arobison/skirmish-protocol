# rules

The game's rules core: a pure, integer-only Rust library with no I/O, networking or rendering. It runs natively on the authoritative server and as WebAssembly in the browser, and both compute identical results from the same inputs and dice seed.

This crate implements the OpenSpec changes `add-attack-resolution` (capabilities `dice` and `attack-resolution`), `add-turn-sequence` (capability `turn-sequence`), the rules half of `add-army-data` (capability `army-data`; faction files are parsed by `crates/content`), the rules half of `add-battlefield` (capabilities `battlefield` and `deployment`; map files are parsed by `crates/content`), `add-movement` (capability `movement`, the two-action budget in `turn-sequence` and the Move in `army-data`), the rules half of `add-objectives` (capability `objectives` and the score-decided match end in `turn-sequence`), the rules half of `add-line-of-sight` (capability `line-of-sight` and the Height in `army-data`; terrain in map files is parsed by `crates/content`) and `add-terrain-movement` (climbing and levels in `movement`, 3D distance in `battlefield` and `objectives`, elevation set by moves in `line-of-sight`, and ground-only placement in `deployment`) `add-mixed-unit-attacks` (per-model targets, one attack at a time and most-visible-then-nearest allocation in `attack-resolution`) `add-close-combat` (capability `close-combat`, the weapon kind in `army-data`, casualty splits in `battlefield`) and the rules half of `add-shooting` (capability `shooting`, weapon range and heavy in `army-data`; faction files are parsed by `crates/content`).

## Public API

### `rules::dice`

- `Dice`: a source of six-sided die results (`roll_d6() -> u8`, always 1 to 6). Every rule that rolls takes one as an argument; there is no global random state.
- `SeededDice::new(seed: u64)`: the reproducible source. The same seed always gives the same rolls. It uses an in-house SplitMix64, so a dependency upgrade can never change the sequence and break saved replays.
- `Roll`: one die result that keeps its natural value (`natural()`) alongside the net `modifier()` and `modified()` value.

### `rules::attack`

- `resolve_attack(&Attack, &mut impl Dice) -> Result<AttackResult, InvalidInput>`: resolves one attack at a time (ADR 0022), attacking model by attacking model in unit order and each of its weapon's Attacks in turn. Each attack picks its target model, rolls to hit with that pair's cover and high ground, to harm against the model's Resilience if it hit, and to save with the model's Armor and Ward if it harmed, applying damage before the next attack picks. It stops once the target is destroyed.
- Which model an attack picks: of the surviving models the attacking model may hit, the one with the most clear sight lines, then the nearest, then the least Health left, then the first in unit order. An attack whose attacking model may hit no surviving model is lost and rolls nothing.
- `Attack`: the `attackers` (each an `Attacker` with its `Weapon`, of Attacks, Accuracy, Power, Penetration and Damage, and its `reach`), the `target` models (each a `TargetModel` with Resilience, Armor, optional Ward and current Health), and extra hit and harm modifiers. Target numbers are stored as the number before the `+`, so `accuracy: 3` means 3+.
- `Reach`: one target model an attacking model may hit, by index into `target`, with its `clear_lines` (0 to 5 from the sight query; close combat passes 5), a `nearness` key where smaller is nearer (the caller passes the shared distance comparison key; this module never measures), and the `in_cover` and `high_ground` flags for that pair. The caller decides what each attacking model may hit: shooting passes the models it can see, close combat the models in reach.
- `AttackResult`: the roll `log` (each `RollEntry` gives its attacking model, target model, step, natural value, net modifier, modified value, number needed, outcome and, for a failed save, the damage dealt), the `Totals` (hits, harms, failed saves, Health removed without excess, models destroyed), and each model's Health afterwards.
- `InvalidInput`: returned, with no dice rolled, when an input is out of range, including a reach that names a model not in the target or names one twice. Its message names the bad input and the attacking or target model it belongs to.
- Helpers: `harm_needed(power, resilience)`, `save_needed(armor, penetration, ward)` and `net_modifier(modifiers)`.

### `rules::army`

- `WeaponProfile` (name, `WeaponKind` (`Close` or `Ranged`, ADR 0018; `new` makes a ranged weapon and `with_kind` changes it), Attacks, Accuracy, Power, Penetration, Damage, `range()` as `Option<Tenths>` (`None` from `new`; `with_range(range)` sets it and refuses one below `MIN_RANGE`, 0.1 m, with `RangeTooSmall`; a weapon with no range never shoots) and `heavy()` (`false` from `new`; `with_heavy(bool)` sets it)), `ModelProfile` (Resilience, Armor, optional Ward, Health, base diameter as `Tenths`, at least `MIN_BASE` (0.1 m), Move as `Tenths` through `move_distance()`, at least `MIN_MOVE` (0.1 m), Height as `Tenths` through `height()`, at least `MIN_HEIGHT` (0.1 m), weapons), `UnitProfile` (name, one `ModelProfile` per model) and `Army` (faction name, units). Each constructor returns `Result<_, InvalidStat>` and fields are read through getters, so a profile that exists always holds values the rules accept. Units need at least one model and armies at least one unit.
- `Stat`: each stat's range (`min()`, `max()`, `accepts(value)`, `check(value)`), built on `TARGET_NUMBER_MIN`/`TARGET_NUMBER_MAX` (2+ to 6+), `AT_LEAST_ONE_MIN` and `PENETRATION_MIN`. Attack resolution validates against the same `Stat` ranges, so a loaded army can never cause a rejected attack.

### `rules::battlefield`

Positions and distances follow ADR 0016, amended by ADR 0021: every length is a whole number of tenths of a meter, distances between models are 3D, and every rules decision is an exact integer comparison of squared distances, with no square roots or rounding.

- `Tenths(i32)`: a length in tenths of a meter (`Tenths::meters(2)` is 2 m); it displays as `1.5 m`. `Position { x, y }`: a point, from the corner where player A's side begins; `Position::new(123, 47)` is (12.3 m, 4.7 m). There is no grid.
- `Footprint { center, base, elevation }`: a round base where it stands, a flat disc at its elevation. `Footprint::new(center, base)` is on the ground and `raised(elevation)` lifts it. `compare_distance(other, length)` compares the shortest distance between the two discs, the plan gap between the edges combined with the height gap, exactly with `length`; `within(other, d)` is true when that distance is at most `d` (exactly `d` counts). Spread, the 1 m keep-away and objective control all use it. `overlaps(other)` is true when the bases overlap in plan (touching does not); `inside(min, max)` is true when the whole base lies in a rectangle.
- `distance(a, b) -> Tenths`: that 3D distance rounded down to a tenth, for display only.
- `compare_nearness(from, a, b) -> Ordering`: which of two bases is nearer to `from`, by that same 3D distance, compared exactly (sums of square roots compared by careful squaring, no rounding). Close combat ranks targets with it.
- `unit_is_spread_legally(&[Footprint])`: whether a unit's models form one connected group, each link within `SPREAD_DISTANCE` (2 m).
- `path_length(start, &[Position]) -> i128`: a path's length in tenths, each straight leg rounded up to the next tenth with an integer square root (ADR 0017, the one rounding in rules decisions). Every rule that measures a path uses it; `climb::path_cost` adds the climbs.
- `leg_crosses(base, from, to, other: Footprint)`: whether a base moving in a straight line passes through any part of `other`; touching is not crossing. Exact for any `i32` positions and bases: squared terms are `i128` and the last comparison widens to 256 bits.
- `Zone { min, max }` and `Battlefield::new(name, width, depth, zone_a, zone_b) -> Result<Battlefield, InvalidBattlefield>`: refuses a width or depth below `MIN_BATTLEFIELD_SIZE` (1 m), a zone with no area or reaching past the edge, and overlapping zones. `Battlefield::zone(player)` and `holds(footprint)` answer the placement checks.
- Objectives: `Objective { name, at }` is a named point. `Battlefield::with_objectives(Vec<Objective>)` adds them, refusing an empty list (`NoObjectives`), one off the battlefield (`ObjectiveOffBattlefield(ObjectiveId)`; the edges count as on) and a repeated name (`DuplicateObjectiveName(ObjectiveId)`); `objectives()` lists them, and an `ObjectiveId` is a place in that list. A battlefield built only with `new` has no objectives. `Objective::in_range(footprint)` is true when the base, at its elevation, is within `CONTROL_RANGE` (3 m) of the point on the ground, measured like any other distance with the objective as a base of no size; a model on a roof 3.1 m up never counts. `controller(a, b)` gives the player with more models counting, or `None` on equal counts.
- Terrain: `TerrainPiece::new(name, corners, height) -> Result<TerrainPiece, InvalidTerrain>` is a convex outline raised straight up to its height. It refuses fewer than 3 corners (`TooFewCorners`), an outline that is not convex, has a corner that is not a real turn or winds around more than once (`NotConvex`), and a height below `MIN_TERRAIN_HEIGHT` (0.1 m, `TooLow`). Corners may run either way round and are kept counterclockwise (`corners()`). `Battlefield::with_terrain(Vec<TerrainPiece>)` adds them, refusing a piece with a corner off the battlefield (`TerrainOffBattlefield(TerrainId)`; the edges count as on); pieces may overlap each other and the zones, and the list may be empty. `terrain()` lists them, and a `TerrainId` is a place in that list.

### `rules::climb`

Moving over terrain (ADR 0021). A base "covers" a piece when it overlaps the piece's outline with some area; touching a side does not count. Every test is exact for any `i32` positions, bases and outlines: points that are not whole are kept as fractions, and products that could pass `i128` are compared in 256 bits.

- `passes_over(base, from, to, &piece)`: whether a base moving straight from `from` to `to` covers the piece at some point (with `from == to`, a base standing still).
- `level_at(base, at, &terrain) -> Tenths`: the height of the tallest piece the base covers, or 0.
- `leg_climb(base, from, to, &terrain) -> i128`: one leg's climb in tenths: up from its start level to its highest level, then down to its end level, where its highest level is the tallest piece it passes over or its start or end level if higher. Climbing up and jumping down cost the same; one long leg over two separate walls pays for one climb.
- `path_cost(base, start, &points, &terrain) -> i128`: `path_length` plus every leg's climb. A move's path must cost no more than the model's Move.
- `one_level(base, at, &terrain) -> Option<Tenths>`: the one level a base stands on: 0 when it covers no piece, or the pieces' height when every piece it covers has that height and together they cover the whole base, with no gap or hole under it. `None` when part of the base hangs off or it is over pieces of different heights.
- `over_terrain(base, at, &terrain)`: whether the base covers any piece; placements must not.

### `rules::sight`

What one model can see of another, in 3D (ADR 0020). A model is an upright cylinder, its base raised from its elevation to its elevation plus its Height; a terrain piece is a prism. Every test is exact: rationals on integers, widened to 256 bits where a product could pass `i128`, so any `i32` positions, bases and heights are safe.

- `Point3 { x, y, z }`: a point in tenths, `z` above the ground; it displays as `(10.0 m, 10.0 m, 2.0 m)`.
- `SightReport { eye, lines, visible, in_cover, high_ground }`: the shooter's eye (top center), and five `SightLine { point, result }`: the target's head (top center), chest (center at half its Height, rounded down to a tenth), the base point nearest the shooter and the two base points at right angles (the first a quarter turn counterclockwise). Base points are rounded to the nearest tenth, halves away from the base center. `result` is a `LineResult`: `Clear`, `BlockedByTerrain` (terrain wins when models block the line too) or `BlockedByModels`. A line is blocked only when it passes strictly inside a solid; touching an edge, face or point is clear.
- `visible` is true when any line is clear; `in_cover` when visible and terrain blocks at least one line (models never give cover); `high_ground` when the shooter's base stands at least `HIGH_GROUND` (2 m) above the target's.
- The query is `Match::sight` (below); every rule that needs sight uses it.

### `rules::turn`

A match is a state machine that changes only through validated orders (ADR 0011).

- `Match::from_armies(MatchSettings, &Battlefield, &Army, &Army, &mut impl Dice) -> Result<(Match, Vec<Event>), SetupError>`: player A's units come from the first army, in order, then player B's from the second; both may be the same army (a mirror match). It refuses a round count below 1 or a player with no units before rolling anything, then makes the first-player roll (rolling again on ties) and starts deployment, with the roll's winner placing first. Unit ids (`UnitId`) follow that order.
- `Match::new(MatchSettings, &[UnitSetup], &mut impl Dice)`: the same checks and roll with no battlefield; it skips deployment and starts round 1 at once. It exists for the turn-sequence tests. `UnitSetup::from_profile(owner, &UnitProfile)` builds one unit; `UnitSetup::new(owner)` makes a unit with no name and no models.
- Deployment: players alternate placing one whole unit, the roll's winner first; once a player has placed all their units, the other places the rest. `Order::Place { player, unit, positions }` gives one `Position` per model, in the unit's model order. Every model's base must lie inside the player's zone, cover no terrain piece (`OverTerrain(ModelId)`; touching a side is allowed, so every model starts on the ground), overlap no placed base and keep the unit in one group; everything is checked before anything changes. Round 1 starts, with the roll's winner taking the first turn, in the same `apply` call that places the last unit. During deployment `turn()` is `None`, `round()` is 0 and any other order is rejected with `NotDuringDeployment`; afterwards a `Place` is rejected with `OnlyDuringDeployment`.
- `Unit::name()`, `Unit::placed()` and `Unit::models()`: each `Model` has its `profile()`, current `health()`, which starts at the profile's full Health, `position()`, `None` until its unit is placed, and `elevation()`, how high the bottom of its base stands: 0 when placed, then the level a move ends on.
- `Match::apply(Order, &mut impl Dice) -> Result<Vec<Event>, OrderError>`: applies one player's order. An `Order` is `Place { player, unit, positions }`, `Act { player, unit, action }`, `EndActivation { player }` or `Pass { player }`. The returned events include any automatic passes, round ends and the match end that follow, so the match is always waiting for a player's order or over. A rejected order returns an `OrderError` and changes nothing: `MatchOver`, `NotYourTurn`, `UnitNotEligible`, `ActivationInProgress`, `NoActivation`, `ActionNotAvailable`, and for deployment `NotDuringDeployment`, `OnlyDuringDeployment`, `NotYourPlacement`, `NotYourUnit`, `UnitAlreadyPlaced`, `WrongModelCount`, `OffBattlefield(ModelId)`, `OutsideZone(ModelId)`, `OverTerrain(ModelId)`, `Overlap(ModelId, ModelId)` and `UnitSpread`. A `ModelId { unit, model }` names a model by its unit and its place in the unit, counting from 0.
- Read-only queries, which take no dice: `battlefield()`, `placing()` (whose placement it is, `None` after deployment), `unplaced_units(player)`, `eligible_units(player)`, `actions_for(unit)` (fully specified actions; a move isn't listed because the player picks its paths), `can_move(unit)`, `has_moved_this_activation(unit)`, `turn()` (`None` during deployment and once the match is over), `round()`, `first_player()`, `active_unit()`, `result()`, `scores()`, `units()`, `unit(id)` and `sight(shooter: ModelId, target: ModelId) -> Option<SightReport>`. Every terrain piece and every model on the battlefield blocks sight, friend or enemy, except the shooter, the target and the rest of the shooter's unit; unplaced and destroyed models block nothing. `sight` is `None` when either model does not exist or is not on the battlefield, or both are the same model. A check tests each of its five lines against each terrain piece and model at most once.
- Actions: an activation allows at most `MAX_ACTIONS` (2) actions, in any order, and the same action may be taken twice; the activation ends inside the `apply` call that takes the last one. `Action::Move { paths }` gives each model that moves (`ModelIndex`, its place in the unit) the points of its path after its current position; models left out stay put. A move is checked in full before anything changes, in this order: every model named is the unit's and named once (`NoSuchModel`, `ModelListedTwice`); some model ends somewhere new (`NothingMoves`); each path, legs rounded up plus each leg's climb (`climb::path_cost`), is within the model's Move (`PathTooLong`); no leg passes through an enemy base in plan, while friendly bases may be passed (`CrossesEnemy(model, enemy)`); every moved model ends with its whole base on one level (`NotOnOneLevel(model)`; turning points may hang over an edge); no model ends within `KEEP_AWAY` (1 m, exactly 1 m counts, the height gap included) of an enemy (`TooCloseToEnemy(model, enemy)`); then, at the final positions, the battlefield rules: `OffBattlefield`, `Overlap` (in plan) and `UnitSpread` (the height gap included, so a unit takes a tall roof together or not at all). A move sets each moved model's elevation to the level it ends on. A rejected move uses no action. A unit can move only on a battlefield, so a match from `Match::new` has no moves.
- Close combat (`turn/combat.rs`): `REACH` is 1 m and `KEEP_AWAY` is the same constant (ADR 0018). `Match::in_combat(unit)` is true while any of the unit's models is within reach of an enemy model. A unit in combat can't move or charge (`InCombat`). `Action::Charge { target, paths }` is checked like a move, except each path may be up to `CHARGE_MAX` (12 m) (`ChargeTooLong`), at least one moved model must end within reach of the target (`ChargeOutOfReach`) and none within reach of another enemy unit (`TooCloseToEnemy`); only then are 2 dice rolled (`Event::ChargeRolled`). It lands when the total, in meters, is at least the longest path cost; then the models move (`UnitMoved`) and the unit fights the target in the same action. A failed charge moves nothing and uses the action. `Action::Fight { target }` needs a model within reach of the target (`NotWithinReach`). In a fight, every model within reach of the other unit strikes with its first close-combat weapon, through `attack::resolve_attack` with every opposing model fully visible, no cover and no high ground, and exact nearness ranks from `battlefield::compare_nearness`, so ties go to least Health, then unit order (shooting ranks the same way). The defender's survivors then strike back; this never touches its activation. `Event::Fight` carries both sides' `Strikes` (strikers, targets, log, totals); a unit with no models left is then destroyed. `Action::Withdraw { paths }` is only a first action, needs the unit in combat (`NotInCombat`), follows the move checks, and every model must end more than 1 m from every enemy; it ends the activation. A model at 0 Health is off the battlefield; casualties may split a unit, and its next move, charge or withdraw must end in one group.
- Shooting (`turn/shooting.rs`, ADR 0023): `Action::Shoot { target }` names one enemy unit. It is checked in full before any dice, in this order: the unit may act on the battlefield (`ActionNotAvailable`); the target is an enemy unit standing on the battlefield (`NotAnEnemy`); the unit is not in combat (`InCombat`); the target is not in combat (`TargetInCombat`); the unit has not shot this activation (`AlreadyShot`); and some weapon would fire (`NothingToShoot(target)`). A rejected shoot uses no action. Each standing model of the unit, in order, fires each ranged weapon it carries that has a range, in the order it carries them; heavy weapons don't fire once the unit has moved this activation (moving after shooting is fine). A weapon may hit only target models its model can see (`Match::sight`, checked once per pair of models) that are within its range, base edge to base edge with the 3D distance (exactly at range counts); a weapon with no such model doesn't fire. Each firing weapon is one attacker in a single `attack::resolve_attack` call, with the sight report's clear lines, cover and high ground and exact nearness ranks, so later weapons see earlier casualties. `Event::UnitShot { unit, target, volley }` carries a `Volley`: the weapons that fired (`Shooter { model, weapon }`), the target's standing models, the roll log as `ShotRoll { model, weapon, target, roll }` in the order rolled, and the totals; a unit with no models left is then destroyed.
- Scoring: when a round ends on a battlefield, each objective goes to the player with more models counting toward it (placed, not destroyed, within the control range), decided only from where models stand at that moment, and each player scores 1 point per objective they control. `scores()` is `[a, b]`, both starting at 0. After the last round the higher score wins and equal scores mean no winner. Wiping out a side still ends the match at once, with no scoring for that round. A match set up with `Match::new` has no battlefield, so it is never scored and always ends its last round with no winner.
- `Event`: the first-player roll (each attempt), deployment started (who places first), unit placed (with its positions), deployment ended, round started, turn started, unit activated, action taken, unit moved (each model moved with its full path, starting where it stood), charge rolled, fight, unit shot, unit destroyed, activation ended, passed (chosen or automatic), round ended, round scored (`RoundScored { round, control, scores }`: each objective's `ObjectiveId` with its controller or `None`, then both scores; it comes right after the round ended and before the next round starts or the match ends) and match ended with its `MatchResult` (`winner: Option<Player>`).
- `MatchSettings { rounds }` defaults to `DEFAULT_ROUNDS` (5). `Player` is `A` or `B`.
- The actions are move, charge, fight, withdraw and shoot. The crate's own tests also use a test-only stand-in action, which counts against the same two-action limit for units with models.

A match replays exactly from its settings, units, dice seed and list of orders.

## Example

```rust
use rules::attack::{Attack, Attacker, Reach, TargetModel, Weapon, resolve_attack};
use rules::dice::SeededDice;

// Every attacking model may hit every target model, all in cover with 5 clear lines.
let reach: Vec<Reach> = (0..10)
    .map(|target| Reach { target, clear_lines: 5, nearness: 100, in_cover: true, high_ground: false })
    .collect();
let weapon = Weapon { attacks: 2, accuracy: 3, power: 4, penetration: 1, damage: 1 };
let attack = Attack {
    attackers: vec![Attacker { weapon, reach }; 5],
    target: vec![TargetModel { resilience: 4, armor: 3, ward: None, health: 1 }; 10],
    extra_hit_modifiers: vec![],
    extra_harm_modifiers: vec![],
};

let result = resolve_attack(&attack, &mut SeededDice::new(42)).unwrap();

// 5 models with 2 Attacks each make 10 hit rolls.
assert_eq!(result.log.iter().filter(|e| e.step == rules::attack::Step::Hit).count(), 10);
// The same seed always gives the same result.
assert_eq!(result, resolve_attack(&attack, &mut SeededDice::new(42)).unwrap());
// Each failed save against 1-Health models removes one model.
assert_eq!(result.totals.models_destroyed, result.totals.failed_saves);
```

Playing a match with the turn sequence:

```rust
use rules::dice::SeededDice;
use rules::turn::{Event, Match, MatchResult, MatchSettings, Order, OrderError, Player, UnitSetup};

let units = [UnitSetup::new(Player::A), UnitSetup::new(Player::B), UnitSetup::new(Player::B)];
let mut dice = SeededDice::new(42);
let (mut game, mut log) = Match::new(MatchSettings::default(), &units, &mut dice).unwrap();
assert!(matches!(log[0], Event::FirstPlayerRoll { .. }));

// An order out of turn is rejected and changes nothing.
let first = game.turn().unwrap();
let before = game.clone();
let out_of_turn = Order::Pass { player: first.other() };
assert_eq!(game.apply(out_of_turn, &mut dice), Err(OrderError::NotYourTurn(first.other())));
assert_eq!(game, before);

// With no battlefield and no models there is nothing to do, so players
// pass; two passes in a row end a round.
while let Some(player) = game.turn() {
    log.extend(game.apply(Order::Pass { player }, &mut dice).unwrap());
}
assert_eq!(game.round(), 5);
let no_winner = MatchResult { winner: None };
assert_eq!(game.result(), Some(no_winner));
assert_eq!(log[log.len() - 2..], [Event::RoundEnded { round: 5 }, Event::MatchEnded { result: no_winner }]);
```

Deploying on a battlefield:

```rust
use rules::army::{Army, ModelProfile, UnitProfile};
use rules::battlefield::{Battlefield, Objective, Position, Tenths, Zone};
use rules::dice::SeededDice;
use rules::turn::{Action, Event, Match, MatchSettings, ModelId, Order, OrderError, Player, UnitId};

let field = Battlefield::new(
    "Test Field",
    Tenths::meters(60),
    Tenths::meters(44),
    Zone::new(Position::new(0, 0), Position::new(600, 120)),
    Zone::new(Position::new(0, 320), Position::new(600, 440)),
)
.unwrap()
.with_objectives(vec![Objective::new("North", Position::new(100, 60))])
.unwrap();
let trooper = ModelProfile::new(4, 4, None, 1, Tenths::meters(1), Tenths::meters(6), Tenths::meters(2), vec![]).unwrap();
let army = Army::new("Example", vec![UnitProfile::new("Pair", vec![trooper; 2]).unwrap()]).unwrap();

// The roll's winner places first; nobody has a turn until round 1.
let mut dice = SeededDice::new(42);
let (mut game, _) = Match::from_armies(MatchSettings::default(), &field, &army, &army, &mut dice).unwrap();
let first = game.placing().unwrap();
assert_eq!((game.round(), game.turn()), (0, None));

// Player A's unit is unit 0 and player B's is unit 1. Zone A ends at
// y 12 m, zone B starts at y 32 m.
let unit = |player| if player == Player::A { 0 } else { 1 };
let row = |player, y| Order::Place { player, unit: UnitId(unit(player)), positions: vec![Position::new(100, y), Position::new(115, y)] };
let y = |player| if player == Player::A { 50 } else { 400 };

// A base reaching past its zone's edge is rejected, naming the model.
let off = if first == Player::A { 116 } else { 315 };
let order = Order::Place { player: first, unit: UnitId(unit(first)), positions: vec![Position::new(100, y(first)), Position::new(115, off)] };
let model = ModelId { unit: UnitId(unit(first)), model: 1 };
assert_eq!(game.apply(order, &mut dice), Err(OrderError::OutsideZone(model)));

game.apply(row(first, y(first)), &mut dice).unwrap();
let second = first.other();
game.apply(row(second, y(second)), &mut dice).unwrap();

// The last placement starts round 1, and the roll's winner goes first.
assert_eq!((game.round(), game.turn()), (1, Some(first)));

// Across open ground, each model sees the other, out of cover. Both stand
// at elevation 0, so nobody has high ground.
let a = ModelId { unit: UnitId(0), model: 0 };
let b = ModelId { unit: UnitId(1), model: 0 };
let report = game.sight(a, b).unwrap();
assert!(report.visible && !report.in_cover && !report.high_ground);
assert_eq!(report.eye.to_string(), "(10.0 m, 5.0 m, 2.0 m)");

// A move: model 0 goes 3 m up and 4 m across (5 m), then 1 m across, a
// path of exactly its 6 m Move. Model 1 follows in one straight leg.
let mover = UnitId(unit(first));
let up = if first == Player::A { 1 } else { -1 };
let path = vec![Position::new(140, y(first) + 30 * up), Position::new(150, y(first) + 30 * up)];
let paths = vec![(0, path), (1, vec![Position::new(165, y(first) + 30 * up)])];
let events = game.apply(Order::Act { player: first, unit: mover, action: Action::Move { paths } }, &mut dice).unwrap();
assert!(events.iter().any(|e| matches!(e, Event::UnitMoved { unit, .. } if *unit == mover)));
assert!(game.has_moved_this_activation(mover));

// One action is left; ending the activation passes the turn.
game.apply(Order::EndActivation { player: first }, &mut dice).unwrap();
assert_eq!(game.turn(), Some(second));
```

## Checks

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build -p rules --target wasm32-unknown-unknown
```
