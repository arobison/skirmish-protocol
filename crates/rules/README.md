# rules

The game's rules core: a pure, integer-only Rust library with no I/O, networking or rendering. It runs natively on the authoritative server and as WebAssembly in the browser, and both compute identical results from the same inputs and dice seed.

This crate implements the OpenSpec change `add-attack-resolution` (capabilities `dice` and `attack-resolution`).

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

## Checks

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build -p rules --target wasm32-unknown-unknown
```
