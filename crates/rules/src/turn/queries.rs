//! Read-only questions a player can ask while planning an order (ADR 0026).
//!
//! `Match` methods kept apart from `turn.rs` for size. Each takes `&self`
//! and no dice, so asking changes nothing (spec: `turn-sequence`, "Asking
//! for options changes nothing"). Every answer comes from the same code
//! [`Match::check`] and [`Match::apply`] use, so a preview can't disagree
//! with the order it previews.

use crate::battlefield::{Position, Tenths};
use crate::climb;

use super::{Action, MAX_ACTIONS, Match, ModelIndex, Order, UnitId};

/// Which kind of targeted action to list targets for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TargetKind {
    Shoot,
    Fight,
}

impl Match {
    /// What a path from where `model` of `unit` stands through each of
    /// `points` costs in Move: its length with each leg rounded up, plus
    /// its climbs, as a move, charge or withdraw measures it. `None` if
    /// the match has no battlefield or the model is not on it.
    pub fn path_cost(
        &self,
        unit: UnitId,
        model: ModelIndex,
        points: &[Position],
    ) -> Option<Tenths> {
        let terrain = self.battlefield.as_ref()?.terrain();
        let unit = self.unit(unit).filter(|u| !u.destroyed)?;
        let from = unit.models.get(model as usize)?.footprint()?;
        let cost = climb::path_cost(from.base, from.center, points, terrain);
        i32::try_from(cost).ok().map(Tenths)
    }

    /// The enemy units `unit` could shoot or fight right now: each one an
    /// order of that kind at it would pass [`Match::check`]. Empty when the
    /// unit can't take the action at all.
    pub fn targets(&self, unit: UnitId, kind: TargetKind) -> Vec<UnitId> {
        let Some(owner) = self.unit(unit).map(|u| u.owner) else {
            return Vec::new();
        };
        self.units
            .iter()
            .filter(|t| t.owner != owner)
            .map(|t| t.id)
            .filter(|&target| {
                let action = match kind {
                    TargetKind::Shoot => Action::Shoot { target },
                    TargetKind::Fight => Action::Fight { target },
                };
                self.check(&Order::Act {
                    player: owner,
                    unit,
                    action,
                })
                .is_ok()
            })
            .collect()
    }

    /// Whether `unit` could charge right now, given a target and legal
    /// paths: it may take an action on the battlefield and is not in
    /// combat.
    pub fn can_charge(&self, unit: UnitId) -> bool {
        self.can_take_field_action(unit) && !self.in_combat(unit)
    }

    /// Whether `unit` could withdraw right now, given legal paths: it may
    /// take an action on the battlefield, no activation is in progress
    /// (withdrawing is only ever a first action) and it is in combat.
    pub fn can_withdraw(&self, unit: UnitId) -> bool {
        self.can_take_field_action(unit) && self.activation.is_none() && self.in_combat(unit)
    }

    /// How many actions the activation in progress has left, or `None` when
    /// no activation is in progress.
    pub fn actions_left_in_activation(&self) -> Option<u8> {
        self.activation
            .map(|a| MAX_ACTIONS.saturating_sub(a.actions_taken))
    }

    /// How many models of player A and of player B count toward each
    /// objective right now, in the battlefield's order: the same counts
    /// round-end scoring uses, so a live view can't disagree with it.
    /// Empty for a match with no battlefield.
    pub fn objective_counts(&self) -> Vec<[usize; 2]> {
        self.battlefield
            .as_ref()
            .map(|b| {
                b.objectives()
                    .iter()
                    .map(|o| self.models_counting(o))
                    .collect()
            })
            .unwrap_or_default()
    }
}
