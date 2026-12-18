//! Resolving attacks from one unit against another (spec: `attack-resolution`).
//!
//! Attacks resolve one at a time: each picks a target model, then rolls to
//! hit, harm and save against that model (ADR 0022). The caller says which
//! target models each attacking model may hit, with sight lines, nearness,
//! cover and high ground for each pair; nothing here measures distance or
//! checks sight.
//!
//! All arithmetic is integer-only, so the native server and the WebAssembly
//! client compute identical results from the same inputs and seed.

use std::cmp::Reverse;
use std::fmt;

use crate::army::Stat;
use crate::dice::{Dice, Roll};

/// An attacking model's weapon.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Weapon {
    /// Attacks the model makes with this weapon.
    pub attacks: i32,
    /// Target number on the hit roll: 3 means 3+.
    pub accuracy: i32,
    /// Compared with the target model's Resilience on the harm roll.
    pub power: i32,
    /// How much the weapon worsens Armor: 1 turns 3+ into 4+.
    pub penetration: i32,
    /// Health removed from a model per failed save.
    pub damage: i32,
}

/// One target model an attacking model may hit, and how it stands against
/// that attacking model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Reach {
    /// Index of the model in [`Attack::target`].
    pub target: usize,
    /// Clear sight lines from the attacking model to this model, 0 to 5.
    /// Close combat passes 5 for every model in reach.
    pub clear_lines: u8,
    /// Any value that orders by distance, smaller being nearer. The caller
    /// passes the comparison key of the shared distance function, so this
    /// module never measures.
    pub nearness: u64,
    /// The model is in cover from the attacking model: -1 to hit.
    pub in_cover: bool,
    /// The attacking model is on high ground against this model: +1 to hit.
    pub high_ground: bool,
}

/// One attacking model.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Attacker {
    pub weapon: Weapon,
    /// The target models this attacking model may hit. An attack with no
    /// surviving model here is lost and rolls nothing.
    pub reach: Vec<Reach>,
}

/// One model of the target unit, with its own stat line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TargetModel {
    /// How hard the model is to harm.
    pub resilience: i32,
    /// Normal save target number: 3 means 3+.
    pub armor: i32,
    /// Save target number that Penetration never worsens, if the model has one.
    pub ward: Option<i32>,
    /// Current Health.
    pub health: i32,
}

/// Everything needed to resolve one unit's attacks against another.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Attack {
    /// The attacking models, in unit order. They attack in this order.
    pub attackers: Vec<Attacker>,
    /// The target unit's models, in unit order.
    pub target: Vec<TargetModel>,
    /// Extra hit modifiers from other rules, each usually +1 or -1.
    pub extra_hit_modifiers: Vec<i32>,
    /// Extra harm modifiers from other rules, each usually +1 or -1.
    pub extra_harm_modifiers: Vec<i32>,
}

/// An input that is out of range. The attack was rejected and no dice were
/// rolled. `attacker` and `model` index [`Attack::attackers`] and
/// [`Attack::target`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvalidInput {
    /// There are no attacking models.
    NoAttackingModels,
    Attacks {
        attacker: usize,
        value: i32,
    },
    Accuracy {
        attacker: usize,
        value: i32,
    },
    Power {
        attacker: usize,
        value: i32,
    },
    Penetration {
        attacker: usize,
        value: i32,
    },
    Damage {
        attacker: usize,
        value: i32,
    },
    /// The target unit has no models.
    TargetHasNoModels,
    Resilience {
        model: usize,
        value: i32,
    },
    Armor {
        model: usize,
        value: i32,
    },
    Ward {
        model: usize,
        value: i32,
    },
    /// A model in the target unit is at 0 Health or less.
    TargetModelOutOfHealth {
        model: usize,
        health: i32,
    },
    /// An attacking model's reach names a model that is not in the target
    /// unit, or names the same model twice.
    Reach {
        attacker: usize,
        model: usize,
    },
}

impl fmt::Display for InvalidInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::NoAttackingModels => {
                write!(f, "there must be at least 1 attacking model, got none")
            }
            Self::Attacks { attacker, value } => write!(
                f,
                "attacking model {attacker}: Attacks must be at least 1, got {value}"
            ),
            Self::Accuracy { attacker, value } => write!(
                f,
                "attacking model {attacker}: Accuracy must be 2+ to 6+, got {value}+"
            ),
            Self::Power { attacker, value } => write!(
                f,
                "attacking model {attacker}: Power must be at least 1, got {value}"
            ),
            Self::Penetration { attacker, value } => write!(
                f,
                "attacking model {attacker}: Penetration must be at least 0, got {value}"
            ),
            Self::Damage { attacker, value } => write!(
                f,
                "attacking model {attacker}: Damage must be at least 1, got {value}"
            ),
            Self::TargetHasNoModels => write!(f, "target unit has no models"),
            Self::Resilience { model, value } => write!(
                f,
                "target model {model}: Resilience must be at least 1, got {value}"
            ),
            Self::Armor { model, value } => {
                write!(
                    f,
                    "target model {model}: Armor must be 2+ to 6+, got {value}+"
                )
            }
            Self::Ward { model, value } => {
                write!(
                    f,
                    "target model {model}: Ward must be 2+ to 6+, got {value}+"
                )
            }
            Self::TargetModelOutOfHealth { model, health } => write!(
                f,
                "target model {model} has {health} Health; every model needs at least 1"
            ),
            Self::Reach { attacker, model } => write!(
                f,
                "attacking model {attacker} lists target model {model}, \
                 which is not in the target unit or is listed twice"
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
    /// Index of the attacking model whose attack this roll belongs to.
    pub attacker: usize,
    /// Index of the target model that attack picked.
    pub target: usize,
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
    if attack.attackers.is_empty() {
        return Err(InvalidInput::NoAttackingModels);
    }
    for (attacker, a) in attack.attackers.iter().enumerate() {
        let w = &a.weapon;
        if !Stat::Attacks.accepts(w.attacks) {
            let value = w.attacks;
            return Err(InvalidInput::Attacks { attacker, value });
        }
        if !Stat::Accuracy.accepts(w.accuracy) {
            let value = w.accuracy;
            return Err(InvalidInput::Accuracy { attacker, value });
        }
        if !Stat::Power.accepts(w.power) {
            let value = w.power;
            return Err(InvalidInput::Power { attacker, value });
        }
        if !Stat::Penetration.accepts(w.penetration) {
            let value = w.penetration;
            return Err(InvalidInput::Penetration { attacker, value });
        }
        if !Stat::Damage.accepts(w.damage) {
            let value = w.damage;
            return Err(InvalidInput::Damage { attacker, value });
        }
    }
    if attack.target.is_empty() {
        return Err(InvalidInput::TargetHasNoModels);
    }
    for (model, t) in attack.target.iter().enumerate() {
        if !Stat::Resilience.accepts(t.resilience) {
            return Err(InvalidInput::Resilience {
                model,
                value: t.resilience,
            });
        }
        if !Stat::Armor.accepts(t.armor) {
            return Err(InvalidInput::Armor {
                model,
                value: t.armor,
            });
        }
        if let Some(ward) = t.ward
            && !Stat::Ward.accepts(ward)
        {
            return Err(InvalidInput::Ward { model, value: ward });
        }
        if !Stat::Health.accepts(t.health) {
            return Err(InvalidInput::TargetModelOutOfHealth {
                model,
                health: t.health,
            });
        }
    }
    for (attacker, a) in attack.attackers.iter().enumerate() {
        let mut listed = vec![false; attack.target.len()];
        for r in &a.reach {
            match listed.get_mut(r.target) {
                Some(seen) if !*seen => *seen = true,
                _ => {
                    return Err(InvalidInput::Reach {
                        attacker,
                        model: r.target,
                    });
                }
            }
        }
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

/// Picks the target model for the next attack from what the attacking model
/// may hit: the surviving model with the most clear sight lines, then the
/// nearest, then the least Health left, then the first in unit order.
fn pick_target(reach: &[Reach], health: &[i32]) -> Option<Reach> {
    reach
        .iter()
        .filter(|r| health[r.target] > 0)
        .min_by_key(|r| {
            (
                Reverse(r.clear_lines),
                r.nearness,
                health[r.target],
                r.target,
            )
        })
        .copied()
}

/// Resolves `attack` with `dice`, one attack at a time: for each attacking
/// model in order, and each of its weapon's Attacks, pick the target model,
/// roll to hit, to harm if it hit, and to save if it harmed, applying damage
/// if the save failed before the next attack picks. An attack whose
/// attacking model may hit no surviving model rolls nothing. Rolling stops
/// once the target unit is destroyed.
///
/// Returns an error, with no dice rolled, if any input is out of range.
pub fn resolve_attack(attack: &Attack, dice: &mut impl Dice) -> Result<AttackResult, InvalidInput> {
    validate(attack)?;

    let mut log = Vec::new();
    let mut totals = Totals::default();
    let mut health: Vec<i32> = attack.target.iter().map(|m| m.health).collect();
    let harm_mod = net_modifier(attack.extra_harm_modifiers.iter().copied());

    'attackers: for (attacker, a) in attack.attackers.iter().enumerate() {
        let w = &a.weapon;
        for _ in 0..w.attacks {
            if health.iter().all(|&h| h <= 0) {
                break 'attackers; // Target destroyed: no more rolls.
            }
            // Health only goes down, so once nothing in reach survives this
            // attacking model's remaining attacks are lost too.
            let Some(pick) = pick_target(&a.reach, &health) else {
                break;
            };
            let model = pick.target;
            let m = &attack.target[model];
            let entry = |step, roll: Roll, needed, success, damage| RollEntry {
                attacker,
                target: model,
                step,
                natural: roll.natural(),
                modifier: roll.modifier(),
                modified: roll.modified(),
                needed,
                success,
                damage,
            };

            // Hit roll, with this pair's cover and high ground.
            let hit_mod = net_modifier(
                [
                    if pick.in_cover { -1 } else { 0 },
                    if pick.high_ground { 1 } else { 0 },
                ]
                .into_iter()
                .chain(attack.extra_hit_modifiers.iter().copied()),
            );
            let roll = Roll::new(dice.roll_d6()).with_modifier(hit_mod);
            let hit = hit_or_harm_succeeds(roll, w.accuracy);
            totals.hits += u32::from(hit);
            log.push(entry(Step::Hit, roll, w.accuracy, hit, None));
            if !hit {
                continue;
            }

            // Harm roll, against the picked model's Resilience.
            let harm_target = harm_needed(w.power, m.resilience);
            let roll = Roll::new(dice.roll_d6()).with_modifier(harm_mod);
            let harmed = hit_or_harm_succeeds(roll, harm_target);
            totals.harms += u32::from(harmed);
            log.push(entry(Step::Harm, roll, harm_target, harmed, None));
            if !harmed {
                continue;
            }

            // Save roll, with the picked model's Armor and Ward.
            let save_target = save_needed(m.armor, w.penetration, m.ward);
            let roll = Roll::new(dice.roll_d6());
            let saved = save_succeeds(roll.natural(), save_target);
            let damage = if saved {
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
            log.push(entry(Step::Save, roll, save_target, saved, damage));
        }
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

    // --- Test inputs ---
    //
    // `UnitAttack` is the one-stat-line input the tests of unchanged
    // scenarios were written against. It turns into an `Attack` with
    // `attacking_models` attacking models, each carrying `weapon` and able
    // to hit every target model with 5 clear sight lines, all equally near,
    // with the unit-wide cover and high ground. Every target model shares
    // `target`'s stat line. That is how the design says those tests move to
    // the new input, while their bodies and assertions stay as approved.

    #[derive(Debug, Clone)]
    struct TargetUnit {
        resilience: i32,
        armor: i32,
        ward: Option<i32>,
        model_health: Vec<i32>,
    }

    #[derive(Debug, Clone)]
    struct UnitAttack {
        attacking_models: i32,
        weapon: Weapon,
        target: TargetUnit,
        target_in_cover: bool,
        attacker_on_high_ground: bool,
        extra_hit_modifiers: Vec<i32>,
        extra_harm_modifiers: Vec<i32>,
    }

    trait AsAttack {
        fn attack(&self) -> Attack;
    }

    impl AsAttack for Attack {
        fn attack(&self) -> Attack {
            self.clone()
        }
    }

    impl AsAttack for UnitAttack {
        fn attack(&self) -> Attack {
            let t = &self.target;
            let reach: Vec<Reach> = (0..t.model_health.len())
                .map(|target| Reach {
                    target,
                    clear_lines: 5,
                    nearness: 0,
                    in_cover: self.target_in_cover,
                    high_ground: self.attacker_on_high_ground,
                })
                .collect();
            Attack {
                attackers: (0..self.attacking_models.max(0))
                    .map(|_| Attacker {
                        weapon: self.weapon.clone(),
                        reach: reach.clone(),
                    })
                    .collect(),
                target: t
                    .model_health
                    .iter()
                    .map(|&health| TargetModel {
                        resilience: t.resilience,
                        armor: t.armor,
                        ward: t.ward,
                        health,
                    })
                    .collect(),
                extra_hit_modifiers: self.extra_hit_modifiers.clone(),
                extra_harm_modifiers: self.extra_harm_modifiers.clone(),
            }
        }
    }

    /// Resolves either test input with the real [`super::resolve_attack`].
    fn resolve_attack(
        attack: &impl AsAttack,
        dice: &mut impl Dice,
    ) -> Result<AttackResult, InvalidInput> {
        super::resolve_attack(&attack.attack(), dice)
    }

    /// One model, one attack, Accuracy 3+, Power 4 against Resilience 4
    /// (harm 4+), Armor 4+, no Penetration, Damage 1, one model with 10 Health.
    fn base() -> UnitAttack {
        UnitAttack {
            attacking_models: 1,
            weapon: rifle(),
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

    /// 1 Attack, Accuracy 3+, Power 4, Penetration 0, Damage 1.
    fn rifle() -> Weapon {
        Weapon {
            attacks: 1,
            accuracy: 3,
            power: 4,
            penetration: 0,
            damage: 1,
        }
    }

    /// Resilience 4, Armor 4+, no Ward.
    fn model(health: i32) -> TargetModel {
        TargetModel {
            resilience: 4,
            armor: 4,
            ward: None,
            health,
        }
    }

    /// `target` seen with `clear_lines` at `metres`, in the open, no high
    /// ground. Nearness is the squared distance in metres.
    fn sees(target: usize, clear_lines: u8, metres: u64) -> Reach {
        Reach {
            target,
            clear_lines,
            nearness: metres * metres,
            in_cover: false,
            high_ground: false,
        }
    }

    /// One attacking model with `weapon` and `reach` against `target`.
    fn one_attacker(weapon: Weapon, reach: Vec<Reach>, target: Vec<TargetModel>) -> Attack {
        Attack {
            attackers: vec![Attacker { weapon, reach }],
            target,
            extra_hit_modifiers: vec![],
            extra_harm_modifiers: vec![],
        }
    }

    fn resolve(attack: &impl AsAttack, script: &[u8]) -> AttackResult {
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

    fn assert_rejected(attack: &impl AsAttack, expected: InvalidInput, name: &str) {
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

    #[test]
    fn mixed_weapons() {
        let mut a = one_attacker(rifle(), vec![sees(0, 5, 4)], vec![model(10)]);
        a.attackers[0].weapon.attacks = 3;
        a.attackers.push(Attacker {
            weapon: Weapon {
                accuracy: 5,
                ..rifle()
            },
            reach: vec![sees(0, 5, 4)],
        });
        let r = resolve(&a, &[2, 2, 2, 2]); // all miss
        let hits = entries(&r, Step::Hit);
        assert_eq!(hits.len(), 4);
        let by: Vec<(usize, i32)> = hits.iter().map(|e| (e.attacker, e.needed)).collect();
        assert_eq!(by, vec![(0, 3), (0, 3), (0, 3), (1, 5)]);
    }

    // --- Invalid inputs are rejected ---

    #[test]
    fn accuracy_out_of_range() {
        let mut a = base();
        a.weapon.accuracy = 1;
        assert_rejected(
            &a,
            InvalidInput::Accuracy {
                attacker: 0,
                value: 1,
            },
            "Accuracy",
        );
    }

    #[test]
    fn negative_penetration() {
        let mut a = base();
        a.weapon.penetration = -1;
        assert_rejected(
            &a,
            InvalidInput::Penetration {
                attacker: 0,
                value: -1,
            },
            "Penetration",
        );
    }

    #[test]
    fn target_already_destroyed() {
        let mut a = base();
        a.target.model_health = vec![];
        assert_rejected(&a, InvalidInput::TargetHasNoModels, "target");
    }

    #[test]
    fn one_target_model_out_of_range() {
        let leader = model(2);
        let trooper = TargetModel {
            armor: 7,
            ..model(1)
        };
        let a = one_attacker(rifle(), vec![sees(0, 5, 4)], vec![leader, trooper]);
        let expected = InvalidInput::Armor { model: 1, value: 7 };
        assert_rejected(&a, expected, "target model 1");
        assert_rejected(&a, expected, "Armor");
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
        type Case = (fn(&mut UnitAttack), InvalidInput, &'static str);
        let cases: Vec<Case> = vec![
            (
                |a| a.attacking_models = 0,
                InvalidInput::NoAttackingModels,
                "attacking model",
            ),
            (
                |a| a.weapon.attacks = 0,
                InvalidInput::Attacks {
                    attacker: 0,
                    value: 0,
                },
                "Attacks",
            ),
            (
                |a| a.weapon.accuracy = 7,
                InvalidInput::Accuracy {
                    attacker: 0,
                    value: 7,
                },
                "Accuracy",
            ),
            (
                |a| a.weapon.power = 0,
                InvalidInput::Power {
                    attacker: 0,
                    value: 0,
                },
                "Power",
            ),
            (
                |a| a.weapon.damage = 0,
                InvalidInput::Damage {
                    attacker: 0,
                    value: 0,
                },
                "Damage",
            ),
            (
                |a| a.target.resilience = 0,
                InvalidInput::Resilience { model: 0, value: 0 },
                "Resilience",
            ),
            (
                |a| a.target.armor = 1,
                InvalidInput::Armor { model: 0, value: 1 },
                "Armor",
            ),
            (
                |a| a.target.armor = 7,
                InvalidInput::Armor { model: 0, value: 7 },
                "Armor",
            ),
            (
                |a| a.target.ward = Some(1),
                InvalidInput::Ward { model: 0, value: 1 },
                "Ward",
            ),
            (
                |a| a.target.ward = Some(7),
                InvalidInput::Ward { model: 0, value: 7 },
                "Ward",
            ),
        ];
        for (change, expected, name) in cases {
            let mut a = base();
            change(&mut a);
            assert_rejected(&a, expected, name);
        }
    }

    #[test]
    fn reach_to_a_model_not_in_the_target() {
        let a = one_attacker(rifle(), vec![sees(1, 5, 4)], vec![model(1)]);
        let expected = InvalidInput::Reach {
            attacker: 0,
            model: 1,
        };
        assert_rejected(&a, expected, "target model 1");

        let twice = one_attacker(rifle(), vec![sees(0, 5, 4), sees(0, 2, 4)], vec![model(1)]);
        let expected = InvalidInput::Reach {
            attacker: 0,
            model: 0,
        };
        assert_rejected(&twice, expected, "listed twice");
    }

    // --- Order of rolls ---

    #[test]
    fn only_hits_roll_to_harm() {
        let mut a = base();
        a.weapon.attacks = 10;
        // 6 hits, each followed by a harm roll that fails; 4 misses.
        let r = resolve(&a, &[3, 2, 4, 2, 5, 2, 6, 2, 3, 2, 4, 2, 2, 2, 1, 2]);
        assert_eq!(r.totals.hits, 6);
        assert_eq!(entries(&r, Step::Harm).len(), 6);
    }

    #[test]
    fn only_harms_roll_to_save() {
        let mut a = base();
        a.weapon.attacks = 6;
        // 6 hits; harms 4,5,6,4 succeed and are saved on a 5; 2,3 fail.
        let r = resolve(&a, &[6, 4, 5, 6, 2, 6, 5, 5, 6, 3, 6, 6, 5, 6, 4, 5]);
        assert_eq!(r.totals.harms, 4);
        assert_eq!(entries(&r, Step::Save).len(), 4);
        assert!(!r.target_destroyed());
    }

    #[test]
    fn rolls_follow_each_attack() {
        let mut a = base();
        a.weapon.attacks = 2;
        // First attack: hit 3, harm 4, save 5 made. Second: hit 2 misses.
        let r = resolve(&a, &[3, 4, 5, 2]);
        let steps: Vec<(Step, bool)> = r.log.iter().map(|e| (e.step, e.success)).collect();
        assert_eq!(
            steps,
            vec![
                (Step::Hit, true),
                (Step::Harm, true),
                (Step::Save, true),
                (Step::Hit, false),
            ]
        );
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

    // --- Cover and high ground are per pair of models ---

    #[test]
    fn picked_model_is_in_cover() {
        let mut reach = sees(0, 3, 4);
        reach.in_cover = true;
        let a = one_attacker(rifle(), vec![reach], vec![model(10)]);
        let hit = first(&resolve(&a, &[3]), Step::Hit);
        assert_eq!(hit.modifier, -1);
        assert!(!hit.success);
    }

    #[test]
    fn picked_model_in_the_open() {
        let mut behind_wall = sees(1, 2, 4);
        behind_wall.in_cover = true;
        let a = one_attacker(
            rifle(),
            vec![sees(0, 5, 6), behind_wall],
            vec![model(10), model(10)],
        );
        let hit = first(&resolve(&a, &[3, 1]), Step::Hit);
        assert_eq!(hit.target, 0);
        assert_eq!(hit.modifier, 0);
        assert!(hit.success);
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
        // A natural 6 harms despite -1 (then is saved on a 5); a natural 5
        // with -1 does not.
        let r = resolve(&a, &[3, 6, 5, 3, 5]);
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

    // --- Harm and save use the picked model's stat line ---

    #[test]
    fn leader_saves_with_its_own_armor() {
        let leader = TargetModel {
            armor: 3,
            ..model(2)
        };
        let trooper = TargetModel {
            armor: 5,
            ..model(1)
        };
        let a = one_attacker(
            rifle(),
            vec![sees(0, 5, 6), sees(1, 3, 4)],
            vec![leader, trooper],
        );
        let save = first(&resolve(&a, &[3, 4, 3]), Step::Save);
        assert_eq!((save.target, save.needed), (0, 3));
        assert!(save.success);
    }

    #[test]
    fn tougher_model_is_harder_to_harm() {
        let tough = TargetModel {
            resilience: 8,
            ..model(3)
        };
        let a = one_attacker(
            rifle(),
            vec![sees(0, 5, 6), sees(1, 3, 4)],
            vec![tough, model(1)],
        );
        let harm = first(&resolve(&a, &[3, 5]), Step::Harm);
        assert_eq!((harm.target, harm.needed), (0, 6));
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
        let r = resolve(&a, &[3, 4, 1, 3, 4, 1]);
        assert_eq!(r.model_health, vec![1, 3]);
    }

    // --- Which model takes the damage ---

    #[test]
    fn nearest_model_takes_it() {
        let a = one_attacker(
            rifle(),
            vec![sees(0, 5, 6), sees(1, 5, 4)],
            vec![model(10), model(10)],
        );
        let r = resolve(&a, &[3, 4, 1]);
        assert!(r.log.iter().all(|e| e.target == 1));
        assert_eq!(r.model_health, vec![10, 9]);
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
    fn most_visible_beats_nearest() {
        let a = one_attacker(
            rifle(),
            vec![sees(0, 1, 4), sees(1, 5, 6)],
            vec![model(10), model(10)],
        );
        let r = resolve(&a, &[3, 4, 1]);
        assert!(r.log.iter().all(|e| e.target == 1));
        assert_eq!(r.model_health, vec![10, 9]);
    }

    #[test]
    fn damaged_model_further_away() {
        let a = one_attacker(
            rifle(),
            vec![sees(0, 5, 6), sees(1, 5, 4)],
            vec![model(1), model(3)],
        );
        let r = resolve(&a, &[3, 4, 1]);
        assert!(r.log.iter().all(|e| e.target == 1));
        assert_eq!(r.model_health, vec![1, 2]);
    }

    #[test]
    fn next_attack_picks_again_after_a_kill() {
        let mut a = one_attacker(
            rifle(),
            vec![sees(0, 5, 4), sees(1, 5, 6)],
            vec![model(1), model(1)],
        );
        a.attackers[0].weapon.attacks = 2;
        let r = resolve(&a, &[3, 4, 1, 3, 4, 1]);
        let dealt: Vec<DamageDealt> = r.log.iter().filter_map(|e| e.damage).collect();
        assert_eq!(dealt.len(), 2);
        assert_eq!((dealt[0].model, dealt[0].destroyed), (0, true));
        assert_eq!((dealt[1].model, dealt[1].destroyed), (1, true));
        assert!(r.target_destroyed());
    }

    // --- Excess damage is lost ---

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

    // --- Attack ends when the target is destroyed ---

    #[test]
    fn unit_destroyed_before_all_saves_are_rolled() {
        let mut a = base();
        a.weapon.attacks = 3;
        a.target.model_health = vec![1];
        // The first attack hits, harms and fails its save; the unit is gone.
        let r = resolve(&a, &[3, 4, 1]);
        assert!(r.target_destroyed());
        assert_eq!(r.log.len(), 3);
    }

    // --- An attack with no model to hit is lost ---

    #[test]
    fn one_attacker_sees_nothing() {
        let mut a = one_attacker(rifle(), vec![], vec![model(10)]);
        a.attackers.push(Attacker {
            weapon: rifle(),
            reach: vec![sees(0, 5, 4)],
        });
        let r = resolve(&a, &[2]); // misses
        let hits = entries(&r, Step::Hit);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].attacker, 1);
    }

    #[test]
    fn last_visible_model_destroyed() {
        let mut a = one_attacker(rifle(), vec![sees(0, 5, 4)], vec![model(1), model(3)]);
        a.attackers[0].weapon.attacks = 2;
        let r = resolve(&a, &[3, 4, 1]);
        assert_eq!(r.log.len(), 3);
        assert_eq!(r.model_health, vec![0, 3]);
    }

    // --- Roll log and totals ---

    #[test]
    fn log_matches_the_dice() {
        // Attacking model 0 (2 Attacks) may hit both models and picks model
        // 0; attacking model 1 (1 Attack) may hit only model 1.
        let mut a = one_attacker(
            rifle(),
            vec![sees(0, 5, 4), sees(1, 5, 4)],
            vec![model(2), model(2)],
        );
        a.attackers[0].weapon.attacks = 2;
        a.attackers.push(Attacker {
            weapon: rifle(),
            reach: vec![sees(1, 5, 4)],
        });
        // 0: hit 5, harm 4, save 3 fails; 0: hit 2 misses; 1: hit 4, harm 1 fails.
        let script = [5, 4, 3, 2, 4, 1];
        let r = resolve(&a, &script);
        let naturals: Vec<u8> = r.log.iter().map(|e| e.natural).collect();
        assert_eq!(naturals, script);
        let steps: Vec<(usize, usize, Step, bool)> = r
            .log
            .iter()
            .map(|e| (e.attacker, e.target, e.step, e.success))
            .collect();
        assert_eq!(
            steps,
            vec![
                (0, 0, Step::Hit, true),
                (0, 0, Step::Harm, true),
                (0, 0, Step::Save, false),
                (0, 0, Step::Hit, false),
                (1, 1, Step::Hit, true),
                (1, 1, Step::Harm, false),
            ]
        );
        let save = r.log[2];
        assert_eq!((save.needed, save.modifier, save.modified), (4, 0, 3));
        assert_eq!(r.model_health, vec![1, 2]);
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
