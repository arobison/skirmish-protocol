//! Shooting (spec: `shooting`, ADR 0023).
//!
//! `Match` methods kept apart from `turn.rs` for size. A shoot order is
//! checked in full before any dice (ADR 0011). Each (model, ranged weapon)
//! pair is one attacking entry for attack resolution (ADR 0022); it may hit
//! only target models its model can see ([`Match::sight`]) that are within
//! the weapon's range, measured base edge to base edge with the shared
//! distance (ADR 0021).

use std::cmp::Ordering;

use crate::army::WeaponKind;
use crate::attack::{self, Attack, Attacker, Reach, RollEntry, TargetModel, Totals, Weapon};
use crate::battlefield::{Footprint, compare_nearness};
use crate::dice::Dice;
use crate::sight::{LineResult, SightReport};

use super::{Event, Match, ModelId, ModelIndex, OrderError, UnitId};

/// One weapon that fired in a shoot action: the model that carries it and
/// the weapon's name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Shooter {
    pub model: ModelIndex,
    pub weapon: String,
}

/// One roll of a shoot action: the model and weapon whose attack it
/// belongs to, the target model that attack picked, and the roll itself.
/// In `roll`, `attacker` indexes [`Volley::shooters`] and `target` indexes
/// [`Volley::targets`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ShotRoll {
    pub model: ModelIndex,
    pub weapon: String,
    pub target: ModelIndex,
    pub roll: RollEntry,
}

/// What a shoot action did: which weapons fired, the target unit's models
/// still standing when it began, every roll in the order it was made, and
/// the totals.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Volley {
    /// Every weapon that fired, in model order, then the order the model
    /// carries its weapons.
    pub shooters: Vec<Shooter>,
    /// The target unit's models standing when the shoot began, in unit
    /// order.
    pub targets: Vec<ModelIndex>,
    pub log: Vec<ShotRoll>,
    pub totals: Totals,
}

/// A checked shoot, ready to roll: who fires, and the attack input.
struct Plan {
    shooters: Vec<Shooter>,
    targets: Vec<ModelIndex>,
    attack: Attack,
}

impl Match {
    /// Checks a shoot order by `unit` at `target` without changing
    /// anything. In order: the unit may take an action on the battlefield;
    /// the target is an enemy unit standing on it; the unit is not in
    /// combat; the target is not in combat; the unit has not shot this
    /// activation; and at least one weapon would fire.
    pub(super) fn check_shoot(&self, unit: UnitId, target: UnitId) -> Result<(), OrderError> {
        if !self.can_take_field_action(unit) {
            return Err(OrderError::ActionNotAvailable(unit));
        }
        self.check_enemy(unit, target)?;
        if self.in_combat(unit) {
            return Err(OrderError::InCombat(unit));
        }
        if self.in_combat(target) {
            return Err(OrderError::TargetInCombat(target));
        }
        if self.activation.is_some_and(|a| a.unit == unit && a.shot) {
            return Err(OrderError::AlreadyShot(unit));
        }
        if self.shoot_plan(unit, target).shooters.is_empty() {
            return Err(OrderError::NothingToShoot(target));
        }
        Ok(())
    }

    /// Resolves a checked shoot: one attack sequence for every weapon that
    /// fires, then the damage is applied and the unit is marked as having
    /// shot this activation.
    pub(super) fn shoot(
        &mut self,
        unit: UnitId,
        target: UnitId,
        dice: &mut impl Dice,
        events: &mut Vec<Event>,
    ) {
        let Plan {
            shooters,
            targets,
            attack,
        } = self.shoot_plan(unit, target);
        let result = attack::resolve_attack(&attack, dice)
            .expect("profiles hold only values attack resolution accepts");
        let struck = &mut self.units[target.0 as usize];
        for (&i, &health) in targets.iter().zip(&result.model_health) {
            struck.models[i as usize].health = health;
        }
        let log = result
            .log
            .into_iter()
            .map(|roll| ShotRoll {
                model: shooters[roll.attacker].model,
                weapon: shooters[roll.attacker].weapon.clone(),
                target: targets[roll.target],
                roll,
            })
            .collect();
        if let Some(activation) = &mut self.activation {
            activation.shot = true;
        }
        events.push(Event::UnitShot {
            unit,
            target,
            volley: Volley {
                shooters,
                targets,
                log,
                totals: result.totals,
            },
        });
        let struck = &mut self.units[target.0 as usize];
        if !struck.destroyed && struck.models.iter().all(|m| m.health <= 0) {
            struck.destroyed = true;
            events.push(Event::UnitDestroyed { unit: target });
        }
    }

    /// Who fires what in a shoot by `unit` at `target`. Each standing model
    /// of `unit`, in order, fires each of its ranged weapons with a range,
    /// in the order it carries them, except heavy weapons once the unit has
    /// moved this activation. A weapon fires only if some target model is
    /// visible to its model and within its range; those models are its
    /// reach. Sight is checked once per pair of models.
    fn shoot_plan(&self, unit: UnitId, target: UnitId) -> Plan {
        let moved = self.has_moved_this_activation(unit);
        let struck = &self.units[target.0 as usize];
        let targets: Vec<(ModelIndex, Footprint)> = struck
            .models
            .iter()
            .enumerate()
            .filter_map(|(i, m)| m.footprint().map(|f| (i as ModelIndex, f)))
            .collect();
        let mut shooters = Vec::new();
        let mut attackers = Vec::new();
        for (i, model) in self.units[unit.0 as usize].models.iter().enumerate() {
            let Some(from) = model.footprint() else {
                continue;
            };
            let weapons: Vec<_> = model
                .profile
                .weapons()
                .iter()
                .filter(|w| w.kind() == WeaponKind::Ranged && !(moved && w.heavy()))
                .filter_map(|w| w.range().map(|range| (w, range)))
                .collect();
            if weapons.is_empty() {
                continue;
            }
            let shooter = ModelId {
                unit,
                model: i as u32,
            };
            // Each visible target model: its place in `targets`, base and
            // sight report.
            let seen: Vec<(usize, Footprint, SightReport)> = targets
                .iter()
                .enumerate()
                .filter_map(|(k, &(j, f))| {
                    let report = self.sight(
                        shooter,
                        ModelId {
                            unit: target,
                            model: j,
                        },
                    )?;
                    report.visible.then_some((k, f, report))
                })
                .collect();
            let ranks = nearness_ranks(from, &seen);
            for (weapon, range) in weapons {
                let reach: Vec<Reach> = seen
                    .iter()
                    .zip(&ranks)
                    .filter(|&(&(_, f, _), _)| from.within(f, range))
                    .map(|(&(k, _, report), &nearness)| Reach {
                        target: k,
                        clear_lines: clear_lines(&report),
                        nearness,
                        in_cover: report.in_cover,
                        high_ground: report.high_ground,
                    })
                    .collect();
                if reach.is_empty() {
                    continue;
                }
                shooters.push(Shooter {
                    model: i as ModelIndex,
                    weapon: weapon.name().to_owned(),
                });
                attackers.push(Attacker {
                    weapon: Weapon {
                        attacks: weapon.attacks(),
                        accuracy: weapon.accuracy(),
                        power: weapon.power(),
                        penetration: weapon.penetration(),
                        damage: weapon.damage(),
                    },
                    reach,
                });
            }
        }
        let target_models = targets
            .iter()
            .map(|&(i, _)| {
                let m = &struck.models[i as usize];
                TargetModel {
                    resilience: m.profile.resilience(),
                    armor: m.profile.armor(),
                    ward: m.profile.ward(),
                    health: m.health,
                }
            })
            .collect();
        Plan {
            shooters,
            targets: targets.iter().map(|&(i, _)| i).collect(),
            attack: Attack {
                attackers,
                target: target_models,
                extra_hit_modifiers: Vec::new(),
                extra_harm_modifiers: Vec::new(),
            },
        }
    }
}

/// How many of the five sight lines are clear.
fn clear_lines(report: &SightReport) -> u8 {
    report
        .lines
        .iter()
        .filter(|l| l.result == LineResult::Clear)
        .count() as u8
}

/// A nearness rank for each seen model from a shooter at `from`, from the
/// shared distance comparison: equally near models share a rank, so attack
/// resolution breaks the tie by least Health left, then unit order.
fn nearness_ranks(from: Footprint, seen: &[(usize, Footprint, SightReport)]) -> Vec<u64> {
    let mut order: Vec<usize> = (0..seen.len()).collect();
    order.sort_by(|&a, &b| compare_nearness(from, seen[a].1, seen[b].1));
    let mut rank = vec![0_u64; seen.len()];
    for k in 1..order.len() {
        let (prev, here) = (order[k - 1], order[k]);
        rank[here] = match compare_nearness(from, seen[prev].1, seen[here].1) {
            Ordering::Equal => rank[prev],
            _ => rank[prev] + 1,
        };
    }
    rank
}
