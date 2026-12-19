//! The one crate the browser page calls (ADR 0021, ADR 0025, ADR 0026).
//!
//! A plain-Rust core, [`MatchSession`], loads the files, sets up the match
//! and stops at deployment; it then takes orders, placements included,
//! and answers planning questions through the rules' own queries. The
//! `#[wasm_bindgen]` functions only turn its results into JSON for the
//! page. The page never works out a rules value itself: it draws and
//! formats the [`Snapshot`] and the answers it gets here.

mod orders;
mod snapshot;

use rules::army::Army;
use rules::battlefield::Battlefield;
use rules::dice::SeededDice;
use rules::turn::{CHARGE_MAX, Event, Match, MatchSettings, Order, TargetKind, UnitId};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::wasm_bindgen;

pub use orders::{
    ActionJson, CheckResult, ControlJson, DamageJson, EventJson, MoveUsed, OpenActions, OrderJson,
    OrderResult, PathJson, RollJson, ShooterJson, ShotRollJson, StepJson, StrikesJson, TotalsJson,
    VolleyJson,
};
pub use snapshot::{
    LoadProblem, LoadResult, ModelView, ObjectiveControl, ObjectiveView, Owner, Phase, Point,
    ResultReason, ResultView, ScoringView, Snapshot, StartResult, TerrainView, UnitView,
    WeaponKindView, WeaponView, ZoneView,
};

/// How problems name the map file.
pub const MAP_FILE: &str = "map";
/// How problems name player A's army file.
pub const ARMY_A_FILE: &str = "player A's army";
/// How problems name player B's army file.
pub const ARMY_B_FILE: &str = "player B's army";
/// How problems name a placement the deployment rules refused.
pub const DEPLOYMENT: &str = "deployment";

/// The seed [`MatchSession::start`] uses. The page draws a new seed for
/// every match and passes it to [`MatchSession::start_seeded`].
const DEFAULT_SEED: u64 = 0;

/// The session's name before it took orders (`add-battlefield-view`).
pub type BattlefieldSession = MatchSession;

/// A match the page shows and plays, with the dice its orders roll and
/// what the page shows of events the match itself doesn't keep: the
/// first-player roll and the latest round's scoring.
#[wasm_bindgen]
#[derive(Debug, Clone)]
pub struct MatchSession {
    game: Match,
    dice: SeededDice,
    /// Each attempt at the first-player roll: player A's die, then B's.
    first_player_rolls: Vec<[u8; 2]>,
    /// The latest round scored, if any.
    last_scoring: Option<ScoringView>,
}

/// A map file and two army files (player A's, then player B's), parsed, or
/// every problem found in them.
fn parse_files(
    map: &str,
    army_a: &str,
    army_b: &str,
) -> Result<(Battlefield, Army, Army), Vec<LoadProblem>> {
    let battlefield = content::parse_map(MAP_FILE, map);
    let a = content::parse_faction(ARMY_A_FILE, army_a);
    let b = content::parse_faction(ARMY_B_FILE, army_b);
    match (battlefield, a, b) {
        (Ok(battlefield), Ok(a), Ok(b)) => Ok((battlefield, a, b)),
        (battlefield, a, b) => Err([battlefield.err(), a.err(), b.err()]
            .into_iter()
            .flatten()
            .flatten()
            .map(LoadProblem::from)
            .collect()),
    }
}

impl MatchSession {
    /// [`MatchSession::start_seeded`] with a fixed seed.
    pub fn start(map: &str, army_a: &str, army_b: &str) -> Result<Self, Vec<LoadProblem>> {
        Self::start_seeded(map, army_a, army_b, DEFAULT_SEED)
    }

    /// Loads a map and two army files (player A's, then player B's), sets
    /// up a match of the rules' default length, makes the first-player
    /// roll and stops at deployment: no unit is placed. Every die of the
    /// match, the first-player roll's included, is rolled from `seed`.
    /// Returns every problem found instead if a file is rejected or the
    /// match can't be set up.
    pub fn start_seeded(
        map: &str,
        army_a: &str,
        army_b: &str,
        seed: u64,
    ) -> Result<Self, Vec<LoadProblem>> {
        let (battlefield, a, b) = parse_files(map, army_a, army_b)?;
        let mut dice = SeededDice::new(seed);
        let (game, events) =
            Match::from_armies(MatchSettings::default(), &battlefield, &a, &b, &mut dice).map_err(
                |e| {
                    vec![LoadProblem {
                        file: DEPLOYMENT.to_owned(),
                        location: Vec::new(),
                        message: e.to_string(),
                    }]
                },
            )?;
        let mut session = Self {
            game,
            dice,
            first_player_rolls: Vec::new(),
            last_scoring: None,
        };
        session.record(&events);
        Ok(session)
    }

    /// A session over a match already set up, its later orders rolling
    /// dice seeded with `seed`.
    pub fn of(game: Match, seed: u64) -> Self {
        Self {
            game,
            dice: SeededDice::new(seed),
            first_player_rolls: Vec::new(),
            last_scoring: None,
        }
    }

    /// Keeps what the page shows of `events`: each first-player roll, and
    /// the latest round scored with the points each player gained in it
    /// (the difference from the round scored before it).
    fn record(&mut self, events: &[Event]) {
        for event in events {
            match event {
                Event::FirstPlayerRoll { a, b } => self.first_player_rolls.push([*a, *b]),
                Event::RoundScored {
                    round,
                    control,
                    scores,
                } => {
                    let before = self.last_scoring.as_ref().map_or([0, 0], |s| s.scores);
                    self.last_scoring = Some(ScoringView {
                        round: *round,
                        control: control.iter().map(|&(_, p)| p.map(Owner::from)).collect(),
                        gained: [
                            scores[0].saturating_sub(before[0]),
                            scores[1].saturating_sub(before[1]),
                        ],
                        scores: *scores,
                    });
                }
                _ => {}
            }
        }
    }

    /// The match as it stands.
    pub fn game(&self) -> &Match {
        &self.game
    }

    /// The page's view of the match.
    pub fn snapshot(&self) -> Snapshot {
        let mut snapshot = Snapshot::of(&self.game);
        snapshot.first_player_rolls = self.first_player_rolls.clone();
        snapshot.last_scoring = self.last_scoring.clone();
        snapshot
    }

    /// Gives an order through `Match::apply`: the new snapshot and the
    /// events, or the rules' reason for refusing it.
    pub fn apply(&mut self, order: OrderJson) -> OrderResult {
        match self.game.apply(Order::from(order), &mut self.dice) {
            Ok(events) => {
                self.record(&events);
                OrderResult::Accepted {
                    snapshot: self.snapshot(),
                    events: events.into_iter().map(EventJson::from).collect(),
                }
            }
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

/// One faction file the page offers: how problems name it, and its text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct FactionFile {
    pub file: String,
    pub text: String,
}

/// Loads the map and every faction file the page offers, before any is
/// picked and before any die is rolled: the faction names in file order
/// and the empty table, or every problem found.
pub fn load_files(map: &str, factions: &[FactionFile]) -> LoadResult {
    let battlefield = content::parse_map(MAP_FILE, map);
    let armies: Vec<_> = factions
        .iter()
        .map(|f| content::parse_faction(&f.file, &f.text))
        .collect();
    let mut problems: Vec<LoadProblem> = Vec::new();
    if let Err(p) = &battlefield {
        problems.extend(p.iter().cloned().map(LoadProblem::from));
    }
    for army in &armies {
        if let Err(p) = army {
            problems.extend(p.iter().cloned().map(LoadProblem::from));
        }
    }
    match battlefield {
        Ok(battlefield) if problems.is_empty() => LoadResult::Loaded {
            factions: armies
                .iter()
                .flatten()
                .map(|a| a.faction().to_owned())
                .collect(),
            table: Snapshot::of_table(&battlefield, MatchSettings::default()),
        },
        _ => LoadResult::Rejected { problems },
    }
}

/// [`load_files`] as JSON: `factions` is a `FactionFile[]`; returns a
/// `LoadResult`.
#[wasm_bindgen(js_name = loadFiles)]
pub fn load_files_json(map: &str, factions: &str) -> String {
    to_json(&match from_json::<Vec<FactionFile>>(factions) {
        Ok(factions) => load_files(map, &factions),
        Err(message) => LoadResult::Rejected {
            problems: vec![LoadProblem {
                file: "faction files".to_owned(),
                location: Vec::new(),
                message,
            }],
        },
    })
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
    /// The page's entry point: [`MatchSession::start_seeded`] with player
    /// A's and player B's faction files and the match's seed. Throws the
    /// `StartResult` JSON with the problems if the match can't start.
    #[wasm_bindgen(js_name = start)]
    pub fn start_json(
        map: &str,
        army_a: &str,
        army_b: &str,
        seed: u64,
    ) -> Result<MatchSession, String> {
        Self::start_seeded(map, army_a, army_b, seed)
            .map_err(|problems| to_json(&StartResult::Rejected { problems }))
    }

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
mod flow_tests;
#[cfg(test)]
mod order_tests;
#[cfg(test)]
mod tests;
