# rules

The game's rules core: a pure, integer-only Rust library with no I/O, networking or rendering. It runs natively on the authoritative server and as WebAssembly in the browser, and both compute identical results from the same inputs and dice seed.

This crate implements the OpenSpec changes `add-attack-resolution` (capabilities `dice` and `attack-resolution`), `add-turn-sequence` (capability `turn-sequence`) and the rules half of `add-army-data` (capability `army-data`; faction files are parsed by `crates/content`).

## Public API

### `rules::dice`

- `Dice`: a source of six-sided die results (`roll_d6() -> u8`, always 1 to 6). Every rule that rolls takes one as an argument; there is no global random state.
- `SeededDice::new(seed: u64)`: the reproducible source. The same seed always gives the same rolls. It uses an in-house SplitMix64, so a dependency upgrade can never change the sequence and break saved replays.
- `Roll`: one die result that keeps its natural value (`natural()`) alongside the net `modifier()` and `modified()` value.

### `rules::attack`

- `resolve_attack(&Attack, &mut impl Dice) -> Result<AttackResult, InvalidInput>`: makes every hit roll, then a harm roll per hit, then one save at a time per harm, applying damage after each failed save and stopping once the target is destroyed.
- `Attack`: the attacking model count, the `Weapon` (Attacks, Accuracy, Power, Penetration, Damage), the `TargetUnit` (Resilience, Armor, optional Ward, current Health of each model), the cover and high ground flags, and extra hit and harm modifiers. Target numbers are stored as the number before the `+`, so `accuracy: 3` means 3+.
- `AttackResult`: the roll `log` (each `RollEntry` gives its step, natural value, net modifier, modified value, number needed, outcome and, for a failed save, the damage dealt), the `Totals` (hits, harms, failed saves, Health removed without excess, models destroyed), and each model's Health afterwards.
- `InvalidInput`: returned, with no dice rolled, when an input is out of range. Its message names the bad input.
- Helpers: `harm_needed(power, resilience)`, `save_needed(armor, penetration, ward)` and `net_modifier(modifiers)`.

### `rules::army`

- `WeaponProfile` (name, Attacks, Accuracy, Power, Penetration, Damage), `ModelProfile` (Resilience, Armor, optional Ward, Health, weapons), `UnitProfile` (name, one `ModelProfile` per model) and `Army` (faction name, units). Each constructor returns `Result<_, InvalidStat>` and fields are read through getters, so a profile that exists always holds values the rules accept. Units need at least one model and armies at least one unit.
- `Stat`: each stat's range (`min()`, `max()`, `accepts(value)`, `check(value)`), built on `TARGET_NUMBER_MIN`/`TARGET_NUMBER_MAX` (2+ to 6+), `AT_LEAST_ONE_MIN` and `PENETRATION_MIN`. Attack resolution validates against the same `Stat` ranges, so a loaded army can never cause a rejected attack.

### `rules::turn`

A match is a state machine that changes only through validated orders (ADR 0011).

- `Match::new(MatchSettings, &[UnitSetup], &mut impl Dice) -> Result<(Match, Vec<Event>), SetupError>`: refuses a round count below 1 or a player with no units before rolling anything, then makes the first-player roll (rolling again on ties) and starts round 1. Unit ids (`UnitId`) are positions in the unit list.
- `Match::from_armies(MatchSettings, &Army, &Army, &mut impl Dice)`: the same as `Match::new` with player A's units from the first army, in order, then player B's from the second. Both may be the same army (a mirror match). `UnitSetup::from_profile(owner, &UnitProfile)` builds one such unit; `UnitSetup::new(owner)` makes a unit with no name and no models.
- `Unit::name()` and `Unit::models()`: each `Model` has its `profile()` and current `health()`, which starts at the profile's full Health.
- `Match::apply(Order, &mut impl Dice) -> Result<Vec<Event>, OrderError>`: applies one player's order. An `Order` is `Act { player, unit, action }`, `EndActivation { player }` or `Pass { player }`. The returned events include any automatic passes, round ends and the match end that follow, so the match is always waiting for a player's order or over. A rejected order returns an `OrderError` (`MatchOver`, `NotYourTurn`, `UnitNotEligible`, `ActivationInProgress`, `NoActivation`, `ActionNotAvailable`) and changes nothing.
- Read-only queries, which take no dice: `eligible_units(player)`, `actions_for(unit)`, `turn()` (`None` once the match is over), `round()`, `first_player()`, `active_unit()`, `result()`, `units()` and `unit(id)`.
- `Event`: the first-player roll (each attempt), round started, turn started, unit activated, action taken, unit destroyed, activation ended, passed (chosen or automatic), round ended and match ended with its `MatchResult` (`winner: Option<Player>`).
- `MatchSettings { rounds }` defaults to `DEFAULT_ROUNDS` (5). `Player` is `A` or `B`.
- `Action` has no variants yet: movement, shooting and close combat add them. Until then a player can only pass. The crate's own tests use a test-only stand-in action.

A match replays exactly from its settings, units, dice seed and list of orders.

## Example

```rust
use rules::attack::{Attack, TargetUnit, Weapon, resolve_attack};
use rules::dice::SeededDice;

let attack = Attack {
    attacking_models: 5,
    weapon: Weapon { attacks: 2, accuracy: 3, power: 4, penetration: 1, damage: 1 },
    target: TargetUnit { resilience: 4, armor: 3, ward: None, model_health: vec![1; 10] },
    target_in_cover: true,
    attacker_on_high_ground: false,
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

// No actions exist yet, so players pass; two passes in a row end a round.
while let Some(player) = game.turn() {
    log.extend(game.apply(Order::Pass { player }, &mut dice).unwrap());
}
assert_eq!(game.round(), 5);
let no_winner = MatchResult { winner: None };
assert_eq!(game.result(), Some(no_winner));
assert_eq!(log[log.len() - 2..], [Event::RoundEnded { round: 5 }, Event::MatchEnded { result: no_winner }]);
```

## Checks

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build -p rules --target wasm32-unknown-unknown
```
