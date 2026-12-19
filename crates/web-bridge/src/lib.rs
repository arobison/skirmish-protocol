//! The one crate the browser page calls (ADR 0021, ADR 0025, ADR 0026).
//!
//! A plain-Rust core, [`MatchSession`], loads the files, sets up the match,
//! places every unit through the deployment rules, and then takes orders
//! and answers planning questions through the rules' own queries. The
//! `#[wasm_bindgen]` functions only turn its results into JSON for the
//! page. The page never works out a rules value itself: it draws and
//! formats the [`Snapshot`] and the answers it gets here.

mod layout;
mod orders;
mod snapshot;

use rules::dice::SeededDice;
use rules::turn::{CHARGE_MAX, Match, MatchSettings, Order, Player, TargetKind, UnitId};
use wasm_bindgen::prelude::wasm_bindgen;

pub use orders::{
    ActionJson, CheckResult, ControlJson, DamageJson, EventJson, MoveUsed, OpenActions, OrderJson,
    OrderResult, PathJson, RollJson, ShooterJson, ShotRollJson, StepJson, StrikesJson, TotalsJson,
    VolleyJson,
};
pub use snapshot::{
    LoadProblem, ModelView, ObjectiveView, Owner, Point, Snapshot, StartResult, TerrainView,
    UnitView, WeaponKindView, WeaponView,
};

/// How problems name the map file.
pub const MAP_FILE: &str = "map";
/// How problems name player A's army file.
pub const ARMY_A_FILE: &str = "player A's army";
/// How problems name player B's army file.
pub const ARMY_B_FILE: &str = "player B's army";
/// How problems name a placement the deployment rules refused.
pub const DEPLOYMENT: &str = "deployment";

/// The seed for the first-player roll. Fixed, so opening the page twice
/// gives the same match; the layout doesn't depend on who places first.
const SETUP_SEED: u64 = 0;

/// The seed [`start_match`] gives the dice of later orders. The page passes
/// its own seed to [`open_match`].
const PLAY_SEED: u64 = 0;

/// The session's name before it took orders (`add-battlefield-view`).
pub type BattlefieldSession = MatchSession;

/// A match the page shows and plays, with the dice its orders roll.
#[wasm_bindgen]
#[derive(Debug, Clone)]
pub struct MatchSession {
    game: Match,
    dice: SeededDice,
}

impl MatchSession {
    /// Loads a map and two army files (player A's, then player B's) and
    /// places every unit in its owner's zone in the fixed row layout, each
    /// placement through `Order::Place`. Returns every problem found
    /// instead if a file is rejected or a placement is refused. The orders
    /// given afterward roll dice with a fixed seed.
    pub fn start(map: &str, army_a: &str, army_b: &str) -> Result<Self, Vec<LoadProblem>> {
        Self::start_seeded(map, army_a, army_b, PLAY_SEED)
    }

    /// [`MatchSession::start`], with the orders given afterward rolling dice
    /// seeded with `seed`.
    pub fn start_seeded(
        map: &str,
        army_a: &str,
        army_b: &str,
        seed: u64,
    ) -> Result<Self, Vec<LoadProblem>> {
        let battlefield = content::parse_map(MAP_FILE, map);
        let a = content::parse_faction(ARMY_A_FILE, army_a);
        let b = content::parse_faction(ARMY_B_FILE, army_b);
        let (battlefield, a, b) = match (battlefield, a, b) {
            (Ok(battlefield), Ok(a), Ok(b)) => (battlefield, a, b),
            (battlefield, a, b) => {
                return Err([battlefield.err(), a.err(), b.err()]
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(LoadProblem::from)
                    .collect());
            }
        };

        let mut dice = SeededDice::new(SETUP_SEED);
        let (mut game, _) =
            Match::from_armies(MatchSettings::default(), &battlefield, &a, &b, &mut dice).map_err(
                |e| {
                    vec![LoadProblem {
                        file: DEPLOYMENT.to_owned(),
                        location: Vec::new(),
                        message: e.to_string(),
                    }]
                },
            )?;

        // Every unit's positions, worked out per player up front.
        let mut planned: Vec<Vec<rules::battlefield::Position>> =
            vec![Vec::new(); game.units().len()];
        for player in [Player::A, Player::B] {
            let ids: Vec<UnitId> = game
                .units()
                .iter()
                .filter(|u| u.owner() == player)
                .map(|u| u.id())
                .collect();
            let bases: Vec<_> = ids
                .iter()
                .map(|&id| {
                    game.units()[id.0 as usize]
                        .models()
                        .iter()
                        .map(|m| m.profile().base())
                        .collect()
                })
                .collect();
            let rows = layout::rows(battlefield.zone(player), battlefield.depth(), &bases);
            for (id, positions) in ids.into_iter().zip(rows) {
                planned[id.0 as usize] = positions;
            }
        }

        // Place in the order deployment asks for: whoever is placing puts
        // down their next unplaced unit.
        while let Some(player) = game.placing() {
            let unit = game.unplaced_units(player)[0];
            let order = Order::Place {
                player,
                unit,
                positions: planned[unit.0 as usize].clone(),
            };
            if let Err(e) = game.apply(order, &mut dice) {
                let name = game.units()[unit.0 as usize].name().to_owned();
                return Err(vec![LoadProblem {
                    file: DEPLOYMENT.to_owned(),
                    location: vec![format!("unit {name:?} ({player})")],
                    message: format!("the unit could not be placed: {e}"),
                }]);
            }
        }
        Ok(Self::of(game, seed))
    }

    /// A session over a match already set up, its later orders rolling
    /// dice seeded with `seed`.
    pub fn of(game: Match, seed: u64) -> Self {
        Self {
            game,
            dice: SeededDice::new(seed),
        }
    }

    /// The match as it stands.
    pub fn game(&self) -> &Match {
        &self.game
    }

    /// The page's view of the match.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot::of(&self.game)
    }

    /// Gives an order through `Match::apply`: the new snapshot and the
    /// events, or the rules' reason for refusing it.
    pub fn apply(&mut self, order: OrderJson) -> OrderResult {
        match self.game.apply(Order::from(order), &mut self.dice) {
            Ok(events) => OrderResult::Accepted {
                snapshot: self.snapshot(),
                events: events.into_iter().map(EventJson::from).collect(),
            },
            Err(e) => OrderResult::Rejected {
                reason: e.to_string(),
            },
        }
    }

    /// Whether the rules would accept `order` now, and if not, why. Changes
    /// nothing and rolls no dice.
    pub fn check(&self, order: OrderJson) -> CheckResult {
        match self.game.check(&Order::from(order)) {
            Ok(()) => CheckResult {
                ok: true,
                reason: None,
            },
            Err(e) => CheckResult {
                ok: false,
                reason: Some(e.to_string()),
            },
        }
    }

    /// What `unit` could do right now.
    pub fn open_actions(&self, unit: u32) -> OpenActions {
        let id = UnitId(unit);
        let targets = |kind| {
            self.game
                .targets(id, kind)
                .into_iter()
                .map(|u| u.0)
                .collect()
        };
        OpenActions {
            unit,
            can_move: self.game.can_move(id),
            can_charge: self.game.can_charge(id),
            can_withdraw: self.game.can_withdraw(id),
            shoot: targets(TargetKind::Shoot),
            fight: targets(TargetKind::Fight),
        }
    }

    /// What a path for `model` of `unit` through `points` costs in Move,
    /// climbs counted, in tenths; `None` if the model is not on the
    /// battlefield.
    pub fn path_cost(&self, unit: u32, model: u32, points: &[Point]) -> Option<i32> {
        let points: Vec<_> = points.iter().copied().map(Into::into).collect();
        self.game
            .path_cost(UnitId(unit), model, &points)
            .map(|t| t.0)
    }

    /// Each planned path's model, cost and the model's Move, in plan order.
    fn costs(&self, unit: u32, paths: &[PathJson]) -> Vec<(u32, i32, i32)> {
        let Some(u) = self.game.unit(UnitId(unit)) else {
            return Vec::new();
        };
        paths
            .iter()
            .filter_map(|p| {
                let cost = self.path_cost(unit, p.model, &p.points)?;
                let of = u
                    .models()
                    .get(p.model as usize)?
                    .profile()
                    .move_distance()
                    .0;
                Some((p.model, cost, of))
            })
            .collect()
    }

    /// The planned path that uses the largest share of its model's Move
    /// (the first such path on a tie), or `None` for no paths.
    pub fn move_used(&self, unit: u32, paths: &[PathJson]) -> Option<MoveUsed> {
        let mut best: Option<MoveUsed> = None;
        for (model, used, of) in self.costs(unit, paths) {
            let larger = best.is_none_or(|b| {
                i64::from(used) * i64::from(b.of) > i64::from(b.used) * i64::from(of)
            });
            if larger {
                best = Some(MoveUsed { model, used, of });
            }
        }
        best
    }

    /// The 2-dice total a charge along `paths` needs to land: its longest
    /// path in whole meters, rounded up. `None` if no path moves, or the
    /// longest is beyond what 2 dice can roll.
    pub fn charge_needs(&self, unit: u32, paths: &[PathJson]) -> Option<u32> {
        let longest = self
            .costs(unit, paths)
            .into_iter()
            .map(|(_, cost, _)| cost)
            .max()?;
        if longest <= 0 || longest > CHARGE_MAX.0 {
            return None;
        }
        // Whole meters, rounded up: the longest is above 0.
        u32::try_from((longest + 9) / 10).ok()
    }
}

/// Starts a match from the files and returns its snapshot or its problems.
pub fn start_match(map: &str, army_a: &str, army_b: &str) -> StartResult {
    match MatchSession::start(map, army_a, army_b) {
        Ok(session) => StartResult::Started {
            snapshot: session.snapshot(),
        },
        Err(problems) => StartResult::Rejected { problems },
    }
}

/// [`start_match`] as JSON (a `StartResult`).
#[wasm_bindgen(js_name = startMatch)]
pub fn start_match_json(map: &str, army_a: &str, army_b: &str) -> String {
    to_json(&start_match(map, army_a, army_b))
}

/// The page's entry point: opens a match to play, its later orders rolling
/// dice seeded with `seed`. Throws the `StartResult` JSON with the problems
/// if the match can't start.
#[wasm_bindgen(js_name = openMatch)]
pub fn open_match(
    map: &str,
    army_a: &str,
    army_b: &str,
    seed: u32,
) -> Result<MatchSession, String> {
    MatchSession::start_seeded(map, army_a, army_b, u64::from(seed))
        .map_err(|problems| to_json(&StartResult::Rejected { problems }))
}

fn to_json(value: &impl serde::Serialize) -> String {
    serde_json::to_string(value).expect("bridge types are plain data and always serialize")
}

/// Reads JSON the page sent, or says why it can't.
fn from_json<T: serde::de::DeserializeOwned>(json: &str) -> Result<T, String> {
    serde_json::from_str(json).map_err(|e| format!("the page sent something unreadable: {e}"))
}

/// The JSON face of [`MatchSession`]: every argument and result is JSON
/// text in the shapes of `bridge-types.ts`.
#[wasm_bindgen]
impl MatchSession {
    /// The match as it stands (a `Snapshot`).
    #[wasm_bindgen(js_name = snapshot)]
    pub fn snapshot_json(&self) -> String {
        to_json(&self.snapshot())
    }

    /// Gives an `OrderJson`; returns an `OrderResult`.
    #[wasm_bindgen(js_name = applyOrder)]
    pub fn apply_order_json(&mut self, order: &str) -> String {
        to_json(&match from_json(order) {
            Ok(order) => self.apply(order),
            Err(reason) => OrderResult::Rejected { reason },
        })
    }

    /// Checks an `OrderJson` without changing anything; returns a
    /// `CheckResult`.
    #[wasm_bindgen(js_name = checkOrder)]
    pub fn check_order_json(&self, order: &str) -> String {
        to_json(&match from_json(order) {
            Ok(order) => self.check(order),
            Err(reason) => CheckResult {
                ok: false,
                reason: Some(reason),
            },
        })
    }

    /// `OpenActions` for a unit.
    #[wasm_bindgen(js_name = openActions)]
    pub fn open_actions_json(&self, unit: u32) -> String {
        to_json(&self.open_actions(unit))
    }

    /// A path's cost in tenths, from a `Point[]`, or `null`.
    #[wasm_bindgen(js_name = pathCost)]
    pub fn path_cost_json(&self, unit: u32, model: u32, points: &str) -> String {
        let points: Vec<Point> = from_json(points).unwrap_or_default();
        to_json(&self.path_cost(unit, model, &points))
    }

    /// `MoveUsed` for a `PathJson[]`, or `null`.
    #[wasm_bindgen(js_name = moveUsed)]
    pub fn move_used_json(&self, unit: u32, paths: &str) -> String {
        let paths: Vec<PathJson> = from_json(paths).unwrap_or_default();
        to_json(&self.move_used(unit, &paths))
    }

    /// The total a charge along a `PathJson[]` needs, or `null`.
    #[wasm_bindgen(js_name = chargeNeeds)]
    pub fn charge_needs_json(&self, unit: u32, paths: &str) -> String {
        let paths: Vec<PathJson> = from_json(paths).unwrap_or_default();
        to_json(&self.charge_needs(unit, &paths))
    }
}

#[cfg(test)]
mod order_tests;
#[cfg(test)]
mod tests;
