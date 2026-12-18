//! Resolving attacks from one unit against another (spec: `attack-resolution`).
//!
//! All arithmetic is integer-only, so the native server and the WebAssembly
//! client compute identical results from the same inputs and seed.

use std::fmt;

use crate::army::Stat;
use crate::dice::{Dice, Roll};

/// The weapon used by every attacking model.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Weapon {
    /// Attacks each model makes with this weapon.
    pub attacks: i32,
    /// Target number on the hit roll: 3 means 3+.
    pub accuracy: i32,
    /// Compared with the target's Resilience on the harm roll.
    pub power: i32,
    /// How much the weapon worsens Armor: 1 turns 3+ into 4+.
    pub penetration: i32,
    /// Health removed from a model per failed save.
    pub damage: i32,
}

/// The target unit. All of its models share one stat line.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TargetUnit {
    /// How hard a model is to harm.
    pub resilience: i32,
    /// Normal save target number: 3 means 3+.
    pub armor: i32,
    /// Save target number that Penetration never worsens, if the unit has one.
    pub ward: Option<i32>,
    /// Current Health of each model in the unit.
    pub model_health: Vec<i32>,
}

/// Everything needed to resolve one attack.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Attack {
    /// Number of models in the attacking unit.
    pub attacking_models: i32,
    pub weapon: Weapon,
    pub target: TargetUnit,
    /// The target is in cover: -1 to hit.
    pub target_in_cover: bool,
    /// The attacker is on high ground: +1 to hit.
    pub attacker_on_high_ground: bool,
    /// Extra hit modifiers from other rules, each usually +1 or -1.
    pub extra_hit_modifiers: Vec<i32>,
    /// Extra harm modifiers from other rules, each usually +1 or -1.
    pub extra_harm_modifiers: Vec<i32>,
}

/// An input that is out of range. The attack was rejected and no dice were
/// rolled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvalidInput {
    AttackingModels(i32),
    Attacks(i32),
    Accuracy(i32),
    Power(i32),
    Penetration(i32),
    Damage(i32),
    Resilience(i32),
    Armor(i32),
    Ward(i32),
    /// The target unit has no models.
    TargetHasNoModels,
    /// A model in the target unit is at 0 Health or less.
    TargetModelOutOfHealth {
        model: usize,
        health: i32,
    },
}

impl fmt::Display for InvalidInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::AttackingModels(n) => {
                write!(f, "number of attacking models must be at least 1, got {n}")
            }
            Self::Attacks(n) => write!(f, "Attacks must be at least 1, got {n}"),
            Self::Accuracy(n) => write!(f, "Accuracy must be 2+ to 6+, got {n}+"),
            Self::Power(n) => write!(f, "Power must be at least 1, got {n}"),
            Self::Penetration(n) => write!(f, "Penetration must be at least 0, got {n}"),
            Self::Damage(n) => write!(f, "Damage must be at least 1, got {n}"),
            Self::Resilience(n) => write!(f, "Resilience must be at least 1, got {n}"),
            Self::Armor(n) => write!(f, "Armor must be 2+ to 6+, got {n}+"),
            Self::Ward(n) => write!(f, "Ward must be 2+ to 6+, got {n}+"),
            Self::TargetHasNoModels => write!(f, "target unit has no models"),
            Self::TargetModelOutOfHealth { model, health } => write!(
                f,
                "target model {model} has {health} Health; every model needs at least 1"
            ),
        }
    }
}

impl std::error::Error for InvalidInput {}

/// The step of the attack a roll belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Step {
    Hit,
    Harm,
    Save,
}

/// What a failed save did to the target unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DamageDealt {
    /// Index of the model that took the damage, in the unit as it stood
    /// before the attack.
    pub model: usize,
    /// Health actually removed, not counting excess damage.
    pub health_removed: i32,
    /// Whether the model was destroyed.
    pub destroyed: bool,
}

/// One roll in the order it was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RollEntry {
    pub step: Step,
    /// The number the die showed.
    pub natural: u8,
    /// Net modifier after the +1/-1 cap. Always 0 for saves.
    pub modifier: i8,
    /// Natural value plus modifier.
    pub modified: i8,
    /// The target number: 4 means 4+. A save can need 7 or more, which
    /// always fails.
    pub needed: i32,
    /// Whether the roll succeeded (for a save, whether the save was made).
    pub success: bool,
    /// For a failed save, the damage it dealt.
    pub damage: Option<DamageDealt>,
}

/// Totals for one resolved attack.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Totals {
    pub hits: u32,
    pub harms: u32,
    pub failed_saves: u32,
    /// Health removed, not counting excess damage.
    pub health_removed: i32,
    pub models_destroyed: u32,
}

/// The outcome of one attack.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AttackResult {
    /// Every roll, in the order it was made.
    pub log: Vec<RollEntry>,
    pub totals: Totals,
    /// Current Health of each model after the attack, in the input order.
    /// Destroyed models show 0.
    pub model_health: Vec<i32>,
}

impl AttackResult {
    /// True when no model in the target unit is left.
    pub fn target_destroyed(&self) -> bool {
        self.model_health.iter().all(|&h| h <= 0)
    }
}

/// Checks every input against the ranges in [`Stat`], which the army
/// profiles share, so the two can't drift apart.
fn validate(attack: &Attack) -> Result<(), InvalidInput> {
    let w = &attack.weapon;
    let t = &attack.target;
    if !Stat::Count.accepts(attack.attacking_models) {
        return Err(InvalidInput::AttackingModels(attack.attacking_models));
    }
    if !Stat::Attacks.accepts(w.attacks) {
        return Err(InvalidInput::Attacks(w.attacks));
    }
    if !Stat::Accuracy.accepts(w.accuracy) {
        return Err(InvalidInput::Accuracy(w.accuracy));
    }
    if !Stat::Power.accepts(w.power) {
        return Err(InvalidInput::Power(w.power));
    }
    if !Stat::Penetration.accepts(w.penetration) {
        return Err(InvalidInput::Penetration(w.penetration));
    }
    if !Stat::Damage.accepts(w.damage) {
        return Err(InvalidInput::Damage(w.damage));
    }
    if !Stat::Resilience.accepts(t.resilience) {
        return Err(InvalidInput::Resilience(t.resilience));
    }
    if !Stat::Armor.accepts(t.armor) {
        return Err(InvalidInput::Armor(t.armor));
    }
    if let Some(ward) = t.ward
        && !Stat::Ward.accepts(ward)
    {
        return Err(InvalidInput::Ward(ward));
    }
    if t.model_health.is_empty() {
        return Err(InvalidInput::TargetHasNoModels);
    }
    if let Some((model, &health)) = t
        .model_health
        .iter()
        .enumerate()
        .find(|(_, h)| !Stat::Health.accepts(**h))
    {
        return Err(InvalidInput::TargetModelOutOfHealth { model, health });
    }
    Ok(())
}

/// Sums every modifier that applies, then caps the total at +1 and -1.
pub fn net_modifier(modifiers: impl IntoIterator<Item = i32>) -> i8 {
    let sum = modifiers
        .into_iter()
        .fold(0i64, |acc, m| acc.saturating_add(m as i64));
    sum.clamp(-1, 1) as i8
}

/// A hit or harm roll: a natural 6 always succeeds, a natural 1 always
/// fails, otherwise the modified roll must reach `needed`.
fn hit_or_harm_succeeds(roll: Roll, needed: i32) -> bool {
    match roll.natural() {
        6 => true,
        1 => false,
        _ => i32::from(roll.modified()) >= needed,
    }
}

/// The number a harm roll needs, from Power against Resilience.
///
/// Compares doubled integers so halves are never rounded.
pub fn harm_needed(power: i32, resilience: i32) -> i32 {
    let (p, r) = (i64::from(power), i64::from(resilience));
    if p >= 2 * r {
        2
    } else if p > r {
        3
    } else if p == r {
        4
    } else if 2 * p <= r {
        6
    } else {
        5
    }
}

/// The number a save needs: Armor worsened by Penetration, or the Ward if
/// that is easier. Can be 7 or more, which always fails.
pub fn save_needed(armor: i32, penetration: i32, ward: Option<i32>) -> i32 {
    let worsened = armor.saturating_add(penetration);
    match ward {
        Some(ward) => worsened.min(ward),
        None => worsened,
    }
}

/// A save roll takes no modifiers. A natural 1 always fails, and a target
/// worse than 6+ always fails, even on a natural 6.
fn save_succeeds(natural: u8, needed: i32) -> bool {
    natural != 1 && needed <= 6 && i32::from(natural) >= needed
}

/// Picks the model that takes the next failed save: one that has already
/// lost Health before any undamaged one. Models in a unit share one stat
/// line, so the living model with the least Health is always a damaged one
/// when any exists. Ties go to the first model in input order.
fn model_to_damage(health: &[i32]) -> Option<usize> {
    health
        .iter()
        .enumerate()
        .filter(|(_, h)| **h > 0)
        .min_by_key(|(i, h)| (**h, *i))
        .map(|(i, _)| i)
}

/// Resolves `attack` with `dice`: all hit rolls, then a harm roll for each
/// hit, then one save at a time for each harm, applying damage after each
/// failed save and stopping once the target unit is destroyed.
///
/// Returns an error, with no dice rolled, if any input is out of range.
pub fn resolve_attack(attack: &Attack, dice: &mut impl Dice) -> Result<AttackResult, InvalidInput> {
    validate(attack)?;
    let w = &attack.weapon;
    let t = &attack.target;

    let mut log = Vec::new();
    let mut totals = Totals::default();
    let mut health = t.model_health.clone();

    // Hit rolls.
    let hit_mod = net_modifier(
        [
            if attack.target_in_cover { -1 } else { 0 },
            if attack.attacker_on_high_ground { 1 } else { 0 },
        ]
        .into_iter()
        .chain(attack.extra_hit_modifiers.iter().copied()),
    );
    let hit_rolls = i64::from(attack.attacking_models) * i64::from(w.attacks);
    for _ in 0..hit_rolls {
        let roll = Roll::new(dice.roll_d6()).with_modifier(hit_mod);
        let success = hit_or_harm_succeeds(roll, w.accuracy);
        totals.hits += u32::from(success);
        log.push(RollEntry {
            step: Step::Hit,
            natural: roll.natural(),
            modifier: roll.modifier(),
            modified: roll.modified(),
            needed: w.accuracy,
            success,
            damage: None,
        });
    }

    // Harm rolls, one per hit.
    let harm_mod = net_modifier(attack.extra_harm_modifiers.iter().copied());
    let harm_target = harm_needed(w.power, t.resilience);
    for _ in 0..totals.hits {
        let roll = Roll::new(dice.roll_d6()).with_modifier(harm_mod);
        let success = hit_or_harm_succeeds(roll, harm_target);
        totals.harms += u32::from(success);
        log.push(RollEntry {
            step: Step::Harm,
            natural: roll.natural(),
            modifier: roll.modifier(),
            modified: roll.modified(),
            needed: harm_target,
            success,
            damage: None,
        });
    }

    // Saves, one at a time, damage applied before the next.
    let save_target = save_needed(t.armor, w.penetration, t.ward);
    for _ in 0..totals.harms {
        let Some(model) = model_to_damage(&health) else {
            break; // Target destroyed: no more saves.
        };
        let natural = dice.roll_d6();
        let success = save_succeeds(natural, save_target);
        let damage = if success {
            None
        } else {
            let removed = w.damage.min(health[model]);
            health[model] -= removed;
            let destroyed = health[model] == 0;
            totals.failed_saves += 1;
            totals.health_removed += removed;
            totals.models_destroyed += u32::from(destroyed);
            Some(DamageDealt {
                model,
                health_removed: removed,
                destroyed,
            })
        };
        log.push(RollEntry {
            step: Step::Save,
            natural,
            modifier: 0,
            modified: natural as i8,
            needed: save_target,
            success,
            damage,
        });
    }

    Ok(AttackResult {
        log,
        totals,
        model_health: health,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dice::{ScriptedDice, SeededDice};

    /// One model, one attack, Accuracy 3+, Power 4 against Resilience 4
    /// (harm 4+), Armor 4+, no Penetration, Damage 1, one model with 10 Health.
    fn base() -> Attack {
        Attack {
            attacking_models: 1,
            weapon: Weapon {
                attacks: 1,
                accuracy: 3,
                power: 4,
                penetration: 0,
                damage: 1,
            },
            target: TargetUnit {
                resilience: 4,
                armor: 4,
                ward: None,
                model_health: vec![10],
            },
            target_in_cover: false,
            attacker_on_high_ground: false,
            extra_hit_modifiers: vec![],
            extra_harm_modifiers: vec![],
        }
    }

    fn resolve(attack: &Attack, script: &[u8]) -> AttackResult {
        let mut dice = ScriptedDice::new(script);
        let result = resolve_attack(attack, &mut dice).expect("valid attack");
        assert_eq!(
            dice.rolls_made(),
            script.len(),
            "not every scripted die was used"
        );
        result
    }

    fn entries(result: &AttackResult, step: Step) -> Vec<RollEntry> {
        result
            .log
            .iter()
            .copied()
            .filter(|e| e.step == step)
            .collect()
    }

    fn first(result: &AttackResult, step: Step) -> RollEntry {
        entries(result, step)[0]
    }

    fn assert_rejected(attack: &Attack, expected: InvalidInput, name: &str) {
        let mut dice = ScriptedDice::new(&[]);
        let err = resolve_attack(attack, &mut dice).unwrap_err();
        assert_eq!(err, expected);
        assert!(err.to_string().contains(name), "{err} does not name {name}");
        assert_eq!(dice.rolls_made(), 0);
    }

    // --- Attack inputs ---

    #[test]
    fn attack_count() {
        let mut a = base();
        a.attacking_models = 5;
        a.weapon.attacks = 2;
        let r = resolve(&a, &[2; 10]); // all miss
        assert_eq!(entries(&r, Step::Hit).len(), 10);
    }

    // --- Invalid inputs are rejected ---

    #[test]
    fn accuracy_out_of_range() {
        let mut a = base();
        a.weapon.accuracy = 1;
        assert_rejected(&a, InvalidInput::Accuracy(1), "Accuracy");
    }

    #[test]
    fn negative_penetration() {
        let mut a = base();
        a.weapon.penetration = -1;
        assert_rejected(&a, InvalidInput::Penetration(-1), "Penetration");
    }

    #[test]
    fn target_already_destroyed() {
        let mut a = base();
        a.target.model_health = vec![];
        assert_rejected(&a, InvalidInput::TargetHasNoModels, "target");
    }

    #[test]
    fn target_model_at_zero_health() {
        let mut a = base();
        a.target.model_health = vec![2, 0];
        assert_rejected(
            &a,
            InvalidInput::TargetModelOutOfHealth {
                model: 1,
                health: 0,
            },
            "target",
        );
    }

    #[test]
    fn other_out_of_range_inputs() {
        type Case = (fn(&mut Attack), InvalidInput, &'static str);
        let cases: Vec<Case> = vec![
            (
                |a| a.attacking_models = 0,
                InvalidInput::AttackingModels(0),
                "attacking models",
            ),
            (
                |a| a.weapon.attacks = 0,
                InvalidInput::Attacks(0),
                "Attacks",
            ),
            (
                |a| a.weapon.accuracy = 7,
                InvalidInput::Accuracy(7),
                "Accuracy",
            ),
            (|a| a.weapon.power = 0, InvalidInput::Power(0), "Power"),
            (|a| a.weapon.damage = 0, InvalidInput::Damage(0), "Damage"),
            (
                |a| a.target.resilience = 0,
                InvalidInput::Resilience(0),
                "Resilience",
            ),
            (|a| a.target.armor = 1, InvalidInput::Armor(1), "Armor"),
            (|a| a.target.armor = 7, InvalidInput::Armor(7), "Armor"),
            (|a| a.target.ward = Some(1), InvalidInput::Ward(1), "Ward"),
            (|a| a.target.ward = Some(7), InvalidInput::Ward(7), "Ward"),
        ];
        for (change, expected, name) in cases {
            let mut a = base();
            change(&mut a);
            assert_rejected(&a, expected, name);
        }
    }

    // --- Order of rolls ---

    #[test]
    fn only_hits_roll_to_harm() {
        let mut a = base();
        a.weapon.attacks = 10;
        // 6 hits, 4 misses; then 6 harm rolls that all fail.
        let r = resolve(&a, &[3, 4, 5, 6, 3, 4, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2]);
        assert_eq!(r.totals.hits, 6);
        assert_eq!(entries(&r, Step::Harm).len(), 6);
    }

    #[test]
    fn only_harms_roll_to_save() {
        let mut a = base();
        a.weapon.attacks = 6;
        // 6 hits; harms 4,5,6,4 succeed and 2,3 fail; 4 saves, all made.
        let r = resolve(&a, &[6, 6, 6, 6, 6, 6, 4, 2, 5, 3, 6, 4, 5, 5, 5, 5]);
        assert_eq!(r.totals.harms, 4);
        assert_eq!(entries(&r, Step::Save).len(), 4);
        assert!(!r.target_destroyed());
    }

    // --- Hit roll ---

    #[test]
    fn roll_meets_accuracy() {
        let r = resolve(&base(), &[3, 1]);
        assert!(first(&r, Step::Hit).success);
    }

    #[test]
    fn roll_below_accuracy() {
        let r = resolve(&base(), &[2]);
        assert!(!first(&r, Step::Hit).success);
    }

    #[test]
    fn target_in_cover() {
        let mut a = base();
        a.target_in_cover = true;
        let hit = first(&resolve(&a, &[3]), Step::Hit);
        assert_eq!(hit.modified, 2);
        assert!(!hit.success);
    }

    #[test]
    fn high_ground() {
        let mut a = base();
        a.weapon.accuracy = 4;
        a.attacker_on_high_ground = true;
        let hit = first(&resolve(&a, &[3, 1]), Step::Hit);
        assert_eq!(hit.modified, 4);
        assert!(hit.success);
    }

    #[test]
    fn cover_and_high_ground_cancel_out() {
        let mut a = base();
        a.weapon.accuracy = 4;
        a.target_in_cover = true;
        a.attacker_on_high_ground = true;
        let hit = first(&resolve(&a, &[3]), Step::Hit);
        assert_eq!(hit.modified, 3);
        assert!(!hit.success);
    }

    // --- Hit and harm modifiers are capped ---

    #[test]
    fn two_penalties_count_as_one() {
        let mut a = base();
        a.target_in_cover = true;
        a.extra_hit_modifiers = vec![-1];
        let hit = first(&resolve(&a, &[4, 1]), Step::Hit);
        assert_eq!(hit.modifier, -1);
        assert_eq!(hit.modified, 3);
        assert!(hit.success);
    }

    #[test]
    fn two_bonuses_count_as_one() {
        let mut a = base();
        a.target.resilience = 5; // Power 4 against Resilience 5: needs 5+
        a.extra_harm_modifiers = vec![1, 1];
        let harm = first(&resolve(&a, &[6, 3]), Step::Harm);
        assert_eq!(harm.needed, 5);
        assert_eq!(harm.modifier, 1);
        assert_eq!(harm.modified, 4);
        assert!(!harm.success);
    }

    // --- Natural 6 and natural 1 on hit and harm rolls ---

    #[test]
    fn natural_6_with_a_penalty() {
        let mut a = base();
        a.weapon.accuracy = 6;
        a.target_in_cover = true;
        let hit = first(&resolve(&a, &[6, 1]), Step::Hit);
        assert_eq!(hit.modified, 5);
        assert!(hit.success);
    }

    #[test]
    fn natural_1_with_a_bonus() {
        let mut a = base();
        a.weapon.accuracy = 2;
        a.attacker_on_high_ground = true;
        let hit = first(&resolve(&a, &[1]), Step::Hit);
        assert_eq!(hit.modified, 2);
        assert!(!hit.success);
    }

    #[test]
    fn natural_6_and_1_apply_to_harm_rolls() {
        let mut a = base();
        a.weapon.attacks = 2;
        a.target.resilience = 8; // Power 4 against 8: needs 6+
        a.extra_harm_modifiers = vec![-1];
        // A natural 6 harms despite -1; a natural 1 with +1 does not.
        let r = resolve(&a, &[3, 3, 6, 5, 5]);
        let harms = entries(&r, Step::Harm);
        assert!(harms[0].success && harms[0].modified == 5);
        assert!(!harms[1].success);

        let mut b = base();
        b.weapon.power = 8; // needs 2+
        b.extra_harm_modifiers = vec![1];
        let harm = first(&resolve(&b, &[3, 1]), Step::Harm);
        assert_eq!(harm.modified, 2);
        assert!(!harm.success);
    }

    // --- Harm roll ---

    #[test]
    fn power_exactly_double_resilience() {
        assert_eq!(harm_needed(8, 4), 2);
    }

    #[test]
    fn power_greater_than_resilience_but_less_than_double() {
        assert_eq!(harm_needed(7, 4), 3);
    }

    #[test]
    fn power_equal_to_resilience() {
        assert_eq!(harm_needed(4, 4), 4);
    }

    #[test]
    fn power_less_than_resilience_but_more_than_half() {
        assert_eq!(harm_needed(3, 5), 5);
    }

    #[test]
    fn power_exactly_half_of_resilience() {
        assert_eq!(harm_needed(2, 4), 6);
    }

    #[test]
    fn harm_roll_uses_the_table() {
        let mut a = base();
        a.weapon.power = 3;
        a.target.resilience = 5;
        let harm = first(&resolve(&a, &[3, 4]), Step::Harm);
        assert_eq!(harm.needed, 5);
        assert!(!harm.success);
    }

    // --- Saves ---

    #[test]
    fn penetration_worsens_armor() {
        let mut a = base();
        a.target.armor = 3;
        a.weapon.penetration = 1;
        let save = first(&resolve(&a, &[3, 4, 4]), Step::Save);
        assert_eq!(save.needed, 4);
        assert!(save.success);
    }

    #[test]
    fn ward_is_used_when_it_is_better() {
        assert_eq!(save_needed(2, 3, Some(4)), 4);
    }

    #[test]
    fn armor_is_used_when_it_is_better() {
        assert_eq!(save_needed(2, 1, Some(4)), 3);
    }

    #[test]
    fn save_succeeds() {
        let save = first(&resolve(&base(), &[3, 4, 4]), Step::Save);
        assert!(save.success);
        assert_eq!(save.damage, None);
        assert_eq!(save.modifier, 0);
    }

    #[test]
    fn save_fails() {
        let r = resolve(&base(), &[3, 4, 3]);
        assert!(!first(&r, Step::Save).success);
        assert_eq!(r.totals.health_removed, 1);
    }

    #[test]
    fn natural_1_against_the_best_save() {
        let mut a = base();
        a.target.armor = 2;
        let save = first(&resolve(&a, &[3, 4, 1]), Step::Save);
        assert_eq!(save.needed, 2);
        assert!(!save.success);
    }

    #[test]
    fn armor_pushed_past_6_plus() {
        let mut a = base();
        a.target.armor = 5;
        a.weapon.penetration = 2;
        let save = first(&resolve(&a, &[3, 4, 6]), Step::Save);
        assert_eq!(save.needed, 7);
        assert!(!save.success);
    }

    #[test]
    fn ward_still_saves_on_a_6_when_armor_is_past_6_plus() {
        let mut a = base();
        a.target.armor = 5;
        a.target.ward = Some(6);
        a.weapon.penetration = 3;
        let save = first(&resolve(&a, &[3, 4, 6]), Step::Save);
        assert_eq!(save.needed, 6);
        assert!(save.success);
    }

    // --- Damage ---

    #[test]
    fn damage_builds_up_on_one_model() {
        let mut a = base();
        a.weapon.attacks = 2;
        a.target.model_health = vec![3, 3];
        let r = resolve(&a, &[3, 3, 4, 4, 1, 1]);
        assert_eq!(r.model_health, vec![1, 3]);
    }

    #[test]
    fn damage_goes_to_the_damaged_model_first() {
        let mut a = base();
        a.target.model_health = vec![3, 3, 1];
        let r = resolve(&a, &[3, 4, 1]);
        assert_eq!(r.model_health, vec![3, 3, 0]);
        assert_eq!(r.totals.models_destroyed, 1);
    }

    #[test]
    fn undamaged_unit_loses_its_first_model_first() {
        let mut a = base();
        a.target.model_health = vec![2, 2, 2];
        let r = resolve(&a, &[3, 4, 1]);
        assert_eq!(r.model_health, vec![1, 2, 2]);
    }

    #[test]
    fn several_damaged_models() {
        let mut a = base();
        a.target.model_health = vec![2, 1, 1];
        let r = resolve(&a, &[3, 4, 1]);
        assert_eq!(r.model_health, vec![2, 0, 1]);
        assert_eq!(r.totals.models_destroyed, 1);
    }

    #[test]
    fn overkill_on_one_model() {
        let mut a = base();
        a.weapon.damage = 5;
        a.target.model_health = vec![2, 2];
        let r = resolve(&a, &[3, 4, 1]);
        assert_eq!(r.model_health, vec![0, 2]);
        assert_eq!(r.totals.health_removed, 2);
        assert_eq!(r.totals.models_destroyed, 1);
    }

    #[test]
    fn unit_destroyed_before_all_saves_are_rolled() {
        let mut a = base();
        a.weapon.attacks = 3;
        a.target.model_health = vec![1];
        // 3 hits, 3 harms, then only one save: it fails and the unit is gone.
        let r = resolve(&a, &[3, 3, 3, 4, 4, 4, 1]);
        assert!(r.target_destroyed());
        assert_eq!(entries(&r, Step::Save).len(), 1);
    }

    // --- Roll log and totals ---

    #[test]
    fn log_matches_the_dice() {
        let mut a = base();
        a.weapon.attacks = 3;
        a.target.model_health = vec![2];
        // Hits: 5 hit, 2 miss, 4 hit. Harms: 4 harm, 1 fails. Save: 3 fails.
        let script = [5, 2, 4, 4, 1, 3];
        let r = resolve(&a, &script);
        let naturals: Vec<u8> = r.log.iter().map(|e| e.natural).collect();
        assert_eq!(naturals, script);
        let steps: Vec<(Step, bool)> = r.log.iter().map(|e| (e.step, e.success)).collect();
        assert_eq!(
            steps,
            vec![
                (Step::Hit, true),
                (Step::Hit, false),
                (Step::Hit, true),
                (Step::Harm, true),
                (Step::Harm, false),
                (Step::Save, false),
            ]
        );
        let save = r.log[5];
        assert_eq!((save.needed, save.modifier, save.modified), (4, 0, 3));
    }

    #[test]
    fn totals_agree_with_the_log() {
        let mut a = base();
        a.attacking_models = 10;
        a.weapon.attacks = 2;
        a.weapon.damage = 3;
        a.weapon.penetration = 1;
        a.target.model_health = vec![2, 2, 2, 2, 2];
        let r = resolve_attack(&a, &mut SeededDice::new(99)).unwrap();
        let count = |step: Step, success: bool| {
            r.log
                .iter()
                .filter(|e| e.step == step && e.success == success)
                .count() as u32
        };
        let dealt: Vec<DamageDealt> = r.log.iter().filter_map(|e| e.damage).collect();
        assert_eq!(r.totals.hits, count(Step::Hit, true));
        assert_eq!(r.totals.harms, count(Step::Harm, true));
        assert_eq!(r.totals.failed_saves, count(Step::Save, false));
        assert_eq!(
            r.totals.health_removed,
            dealt.iter().map(|d| d.health_removed).sum::<i32>()
        );
        assert_eq!(
            r.totals.models_destroyed,
            dealt.iter().filter(|d| d.destroyed).count() as u32
        );
        // Damage 3 against 2-Health models: excess is not counted.
        assert_eq!(r.totals.health_removed, 2 * r.totals.failed_saves as i32);
        assert!(
            r.totals.failed_saves > 0,
            "seed should produce failed saves"
        );
    }

    #[test]
    fn replay_an_attack() {
        let mut a = base();
        a.attacking_models = 10;
        a.weapon.attacks = 3;
        a.target.model_health = vec![2; 5];
        let first = resolve_attack(&a, &mut SeededDice::new(42)).unwrap();
        let second = resolve_attack(&a, &mut SeededDice::new(42)).unwrap();
        assert_eq!(first, second);
    }
}
