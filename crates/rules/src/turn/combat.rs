//! Charging, fighting and withdrawing (spec: `close-combat`).
//!
//! These are `Match` methods kept apart from `turn.rs` for size. Like every
//! action they are checked in full before anything changes (ADR 0011), and
//! fights resolve through the one attack sequence (ADR 0022) with every
//! opposing model passed as fully visible, with no cover and no high
//! ground.

use std::cmp::Ordering;

use crate::army::WeaponKind;
use crate::attack::{self, Attack, Attacker, Reach, RollEntry, TargetModel, Totals, Weapon};
use crate::battlefield::{Footprint, Position, compare_nearness};
use crate::climb::path_cost;
use crate::dice::Dice;

use super::{Event, MAX_ACTIONS, Match, ModelIndex, OrderError, PathMode, REACH, UnitId};

/// One side's strikes in a fight: which of its models struck, the models
/// of the other unit they could hit, and the roll log and totals. In the
/// log, `attacker` indexes `strikers` and `target` indexes `targets`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Strikes {
    /// The striking unit.
    pub unit: UnitId,
    /// The striking models, in unit order.
    pub strikers: Vec<ModelIndex>,
    /// The other unit's models still standing when the strikes began, in
    /// unit order.
    pub targets: Vec<ModelIndex>,
    pub log: Vec<RollEntry>,
    pub totals: Totals,
}

/// Every clear sight line: close combat needs no sight (ADR 0022).
const ALL_LINES: u8 = 5;

impl Match {
    /// Whether `unit` is in combat: any of its models is within reach,
    /// 1 m, of an enemy model. Asking changes nothing.
    pub fn in_combat(&self, unit: UnitId) -> bool {
        let Some(u) = self.unit(unit).filter(|u| !u.destroyed) else {
            return false;
        };
        let enemies: Vec<Footprint> = self
            .standing_models()
            .filter(|(id, _)| self.units[id.unit.0 as usize].owner != u.owner)
            .map(|(_, f)| f)
            .collect();
        u.models
            .iter()
            .filter_map(|m| m.footprint())
            .any(|f| enemies.iter().any(|&e| f.within(e, REACH)))
    }

    /// Whether any model of `a` is within reach of any model of `b`.
    fn units_within_reach(&self, a: UnitId, b: UnitId) -> bool {
        let feet = |u: UnitId| -> Vec<Footprint> {
            self.units[u.0 as usize]
                .models
                .iter()
                .filter_map(|m| m.footprint())
                .collect()
        };
        let theirs = feet(b);
        feet(a)
            .iter()
            .any(|f| theirs.iter().any(|&t| f.within(t, REACH)))
    }

    /// `target` is an enemy of `unit`, placed and not destroyed.
    pub(super) fn check_enemy(&self, unit: UnitId, target: UnitId) -> Result<(), OrderError> {
        let owner = self.units[unit.0 as usize].owner;
        match self.unit(target) {
            Some(t) if t.owner != owner && t.placed && !t.destroyed => Ok(()),
            _ => Err(OrderError::NotAnEnemy(target)),
        }
    }

    pub(super) fn check_charge(
        &self,
        unit: UnitId,
        target: UnitId,
        paths: &[(ModelIndex, Vec<Position>)],
    ) -> Result<(), OrderError> {
        if !self.can_take_field_action(unit) {
            return Err(OrderError::ActionNotAvailable(unit));
        }
        if self.in_combat(unit) {
            return Err(OrderError::InCombat(unit));
        }
        self.check_enemy(unit, target)?;
        self.check_paths(unit, paths, PathMode::Charge(target))
    }

    pub(super) fn check_fight(&self, unit: UnitId, target: UnitId) -> Result<(), OrderError> {
        if !self.can_take_field_action(unit) {
            return Err(OrderError::ActionNotAvailable(unit));
        }
        self.check_enemy(unit, target)?;
        if !self.units_within_reach(unit, target) {
            return Err(OrderError::NotWithinReach(target));
        }
        Ok(())
    }

    pub(super) fn check_withdraw(
        &self,
        unit: UnitId,
        paths: &[(ModelIndex, Vec<Position>)],
    ) -> Result<(), OrderError> {
        // Withdrawing is only ever the first action of an activation.
        if !self.can_take_field_action(unit) || self.activation.is_some() {
            return Err(OrderError::ActionNotAvailable(unit));
        }
        if !self.in_combat(unit) {
            return Err(OrderError::NotInCombat(unit));
        }
        self.check_paths(unit, paths, PathMode::Withdraw)
    }

    /// Rolls a checked charge; if it lands, moves the models and fights.
    pub(super) fn charge(
        &mut self,
        unit: UnitId,
        target: UnitId,
        paths: Vec<(ModelIndex, Vec<Position>)>,
        dice: &mut impl Dice,
        events: &mut Vec<Event>,
    ) {
        let terrain = self.battlefield.as_ref().map_or(&[][..], |b| b.terrain());
        let models = &self.units[unit.0 as usize].models;
        let longest = paths
            .iter()
            .map(|(model, points)| {
                let from = models[*model as usize]
                    .footprint()
                    .expect("checked models stand on the battlefield");
                path_cost(from.base, from.center, points, terrain)
            })
            .max()
            .unwrap_or(0);
        let rolled = [dice.roll_d6(), dice.roll_d6()];
        let total_tenths = 10 * (i128::from(rolled[0]) + i128::from(rolled[1]));
        let landed = total_tenths >= longest;
        events.push(Event::ChargeRolled {
            unit,
            target,
            dice: rolled,
            landed,
        });
        if landed {
            self.move_unit(unit, paths, events);
            self.fight(unit, target, dice, events);
        }
    }

    /// Moves a checked withdraw and ends the activation after it.
    pub(super) fn withdraw(
        &mut self,
        unit: UnitId,
        paths: Vec<(ModelIndex, Vec<Position>)>,
        events: &mut Vec<Event>,
    ) {
        self.move_unit(unit, paths, events);
        if let Some(activation) = &mut self.activation {
            activation.actions_taken = MAX_ACTIONS;
        }
    }

    /// A fight between `attacker` and `defender`: the attacker strikes,
    /// then the defender's survivors within reach strike back. Striking back
    /// leaves the defender's activation alone.
    pub(super) fn fight(
        &mut self,
        attacker: UnitId,
        defender: UnitId,
        dice: &mut impl Dice,
        events: &mut Vec<Event>,
    ) {
        let strikes = self.strike(attacker, defender, dice);
        let wiped_out = self.units[defender.0 as usize]
            .models
            .iter()
            .all(|m| m.health <= 0);
        let strike_back = if wiped_out {
            None
        } else {
            Some(self.strike(defender, attacker, dice))
        };
        events.push(Event::Fight {
            attacker,
            defender,
            strikes,
            strike_back,
        });
        for unit in [defender, attacker] {
            let u = &mut self.units[unit.0 as usize];
            if !u.destroyed && u.models.iter().all(|m| m.health <= 0) {
                u.destroyed = true;
                events.push(Event::UnitDestroyed { unit });
            }
        }
    }

    /// `striking`'s models within reach of `struck` attack it, each with its
    /// first close-combat weapon, and the damage is applied. A unit wiped
    /// out here is marked destroyed by [`Match::fight`].
    fn strike(&mut self, striking: UnitId, struck: UnitId, dice: &mut impl Dice) -> Strikes {
        let targets: Vec<(ModelIndex, Footprint)> = self.units[struck.0 as usize]
            .models
            .iter()
            .enumerate()
            .filter_map(|(i, m)| m.footprint().map(|f| (i as ModelIndex, f)))
            .collect();
        let mut strikers = Vec::new();
        let mut attackers = Vec::new();
        for (i, model) in self.units[striking.0 as usize].models.iter().enumerate() {
            let Some(from) = model.footprint() else {
                continue;
            };
            if !targets.iter().any(|&(_, t)| from.within(t, REACH)) {
                continue;
            }
            let Some(weapon) = model
                .profile
                .weapons()
                .iter()
                .find(|w| w.kind() == WeaponKind::Close)
            else {
                continue;
            };
            strikers.push(i as ModelIndex);
            attackers.push(Attacker {
                weapon: Weapon {
                    attacks: weapon.attacks(),
                    accuracy: weapon.accuracy(),
                    power: weapon.power(),
                    penetration: weapon.penetration(),
                    damage: weapon.damage(),
                },
                reach: nearness_ranks(from, &targets),
            });
        }
        let mut report = Strikes {
            unit: striking,
            strikers,
            targets: targets.iter().map(|&(i, _)| i).collect(),
            log: Vec::new(),
            totals: Totals::default(),
        };
        if attackers.is_empty() || targets.is_empty() {
            return report;
        }
        let struck_models = &self.units[struck.0 as usize].models;
        let attack = Attack {
            attackers,
            target: targets
                .iter()
                .map(|&(i, _)| {
                    let m = &struck_models[i as usize];
                    TargetModel {
                        resilience: m.profile.resilience(),
                        armor: m.profile.armor(),
                        ward: m.profile.ward(),
                        health: m.health,
                    }
                })
                .collect(),
            extra_hit_modifiers: Vec::new(),
            extra_harm_modifiers: Vec::new(),
        };
        let result = attack::resolve_attack(&attack, dice)
            .expect("profiles hold only values attack resolution accepts");
        for (&(i, _), &health) in targets.iter().zip(&result.model_health) {
            self.units[struck.0 as usize].models[i as usize].health = health;
        }
        report.log = result.log;
        report.totals = result.totals;
        report
    }
}

/// Every target model as a fully visible pick for a striker at `from`,
/// with no cover and no high ground, and a nearness rank that is exact:
/// equally near models share a rank, so attack resolution breaks the tie
/// by least Health left, then unit order.
fn nearness_ranks(from: Footprint, targets: &[(ModelIndex, Footprint)]) -> Vec<Reach> {
    let bases: Vec<Footprint> = targets.iter().map(|&(_, f)| f).collect();
    ranks(from, &bases)
        .into_iter()
        .enumerate()
        .map(|(target, nearness)| Reach {
            target,
            clear_lines: ALL_LINES,
            nearness,
            in_cover: false,
            high_ground: false,
        })
        .collect()
}

/// An exact nearness rank for each of `bases` from `from`, by the shared
/// distance comparison: 0 for the nearest, and equally near bases share a
/// rank.
pub(super) fn ranks(from: Footprint, bases: &[Footprint]) -> Vec<u64> {
    let mut order: Vec<usize> = (0..bases.len()).collect();
    order.sort_by(|&a, &b| compare_nearness(from, bases[a], bases[b]));
    let mut rank = vec![0_u64; bases.len()];
    for k in 1..order.len() {
        let (prev, here) = (order[k - 1], order[k]);
        rank[here] = match compare_nearness(from, bases[prev], bases[here]) {
            Ordering::Equal => rank[prev],
            _ => rank[prev] + 1,
        };
    }
    rank
}
