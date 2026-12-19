//! The read-only snapshot of a match the page draws (ADR 0025).
//!
//! Every length is a whole number of tenths of a meter. Every rules value
//! the page shows (models left, Health left, elevation, whether a model is
//! still on the battlefield) is worked out here, from the match, so the
//! page only draws and formats.

use rules::army::{WeaponKind, WeaponProfile};
use rules::battlefield::{Battlefield, CONTROL_RANGE, Position, SPREAD_DISTANCE, controller};
use rules::turn::{Match, MatchSettings, Model, Player, Unit};
use serde::{Deserialize, Serialize};

/// What `startMatch` returns: the match's snapshot, or every problem that
/// stopped it from starting.
// Built once and turned into JSON at once, so its size is moot.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum StartResult {
    Started { snapshot: Snapshot },
    Rejected { problems: Vec<LoadProblem> },
}

/// What `loadFiles` returns: the faction names and the empty table, or
/// every problem found in the files.
// Built once and turned into JSON at once, so its size is moot.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum LoadResult {
    Loaded {
        /// Each faction file's faction name, in the order the files came.
        factions: Vec<String>,
        /// The battlefield with no match on it yet.
        table: Snapshot,
    },
    Rejected {
        problems: Vec<LoadProblem>,
    },
}

/// Where a match stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// No match yet: the table before Start.
    Setup,
    /// Players are placing their units.
    Deploying,
    /// Rounds are being played.
    Playing,
    /// The match has a result.
    Ended,
}

/// A player's deployment zone, for drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ZoneView {
    pub owner: Owner,
    /// The lower corner.
    pub min: Point,
    /// The upper corner.
    pub max: Point,
}

/// Who would control an objective if the round ended now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ObjectiveControl {
    /// How many models of player A and of player B count toward it.
    pub counts: [u32; 2],
    /// Who controls it with those counts, or `null` for nobody.
    pub controller: Option<Owner>,
}

/// The latest round scored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ScoringView {
    pub round: u32,
    /// Who controlled each objective for the round, in the map's order, or
    /// `null` for nobody.
    pub control: Vec<Option<Owner>>,
    /// The points player A and player B scored in the round.
    pub gained: [u32; 2],
    /// Both scores after the round.
    pub scores: [u32; 2],
}

/// Why a match ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum ResultReason {
    /// The last round was played and scored.
    Score,
    /// One side has no unit left.
    Wipeout,
    /// Neither side has a unit left.
    BothWipedOut,
}

/// How a match ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ResultView {
    /// The winner, or `null` for no winner.
    pub winner: Option<Owner>,
    pub reason: ResultReason,
    /// The round the match ended in.
    pub round: u32,
}

/// One problem with a map or army file, or with placing a unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct LoadProblem {
    /// The file the problem is in, or `deployment` for a refused placement.
    pub file: String,
    /// Where in the file, outermost first; empty for the top level.
    pub location: Vec<String>,
    /// What is wrong.
    pub message: String,
}

impl From<content::Problem> for LoadProblem {
    fn from(p: content::Problem) -> Self {
        Self {
            file: p.file,
            location: p.location,
            message: p.message,
        }
    }
}

/// A point on the battlefield, in tenths of a meter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl From<Position> for Point {
    fn from(p: Position) -> Self {
        Self { x: p.x.0, y: p.y.0 }
    }
}

/// A player, as the page names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Owner {
    A,
    B,
}

impl From<Player> for Owner {
    fn from(p: Player) -> Self {
        match p {
            Player::A => Self::A,
            Player::B => Self::B,
        }
    }
}

/// The whole match as the page sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// The battlefield's width (x), in tenths.
    pub width: i32,
    /// The battlefield's depth (y), in tenths.
    pub depth: i32,
    pub terrain: Vec<TerrainView>,
    pub objectives: Vec<ObjectiveView>,
    pub units: Vec<UnitView>,
    /// Every model of every unit, destroyed ones included, in unit order.
    pub models: Vec<ModelView>,
    /// Whose turn it is, or `null` during deployment and after the match.
    pub turn: Option<Owner>,
    /// The unit whose activation is in progress, if any.
    pub active_unit: Option<u32>,
    /// How many actions the activation in progress has left, if any.
    pub actions_left: Option<u32>,
    /// The units the player whose turn it is could activate now.
    pub eligible_units: Vec<u32>,
    pub phase: Phase,
    /// The current round from 1, 0 during deployment, or the last round
    /// played once the match has ended.
    pub round: u32,
    /// How many rounds the match lasts.
    pub round_count: u32,
    /// Whose placement it is, or `null` outside deployment.
    pub placing: Option<Owner>,
    /// The placing player's unplaced units, in unit order.
    pub unplaced: Vec<u32>,
    /// Both deployment zones, player A's first.
    pub zones: Vec<ZoneView>,
    /// How close each model must be to another of its unit, in tenths.
    pub spread_distance: i32,
    /// Player A's and player B's scores.
    pub scores: [u32; 2],
    /// Who would control each objective if the round ended now, in the
    /// map's order.
    pub control: Vec<ObjectiveControl>,
    /// The latest round scored, or `null` before the first scoring.
    pub last_scoring: Option<ScoringView>,
    /// Each attempt at the first-player roll, in order: player A's die,
    /// then player B's.
    pub first_player_rolls: Vec<[u8; 2]>,
    /// How the match ended, or `null` while it is in progress.
    pub result: Option<ResultView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TerrainView {
    pub name: String,
    /// The outline, in the map file's order.
    pub corners: Vec<Point>,
    /// In tenths.
    pub height: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ObjectiveView {
    pub name: String,
    pub at: Point,
    /// In tenths.
    pub control_range: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct UnitView {
    pub id: u32,
    pub name: String,
    pub owner: Owner,
    /// How many models the unit started the match with.
    pub starting_models: u32,
    /// How many of them are still on the battlefield.
    pub models_left: u32,
    /// Whether the unit has activated this round.
    pub activated_this_round: bool,
    /// Whether the unit has taken a move action in its activation in
    /// progress.
    pub has_moved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ModelView {
    /// The model's unit's id.
    pub unit: u32,
    /// The model's place in its unit, from 0.
    pub index: u32,
    /// Whether the model is placed and not destroyed.
    pub on_battlefield: bool,
    /// The center of its base, or `null` before its unit is placed.
    pub at: Option<Point>,
    /// In tenths.
    pub elevation: i32,
    /// Base diameter, in tenths.
    pub base: i32,
    /// In tenths.
    pub height: i32,
    /// Health left.
    pub health: i32,
    pub starting_health: i32,
    /// Move, in tenths.
    #[serde(rename = "move")]
    pub move_distance: i32,
    pub resilience: i32,
    /// Target number: 3 means 3+.
    pub armor: i32,
    /// Target number, or `null` for a model with no Ward.
    pub ward: Option<i32>,
    pub weapons: Vec<WeaponView>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum WeaponKindView {
    Ranged,
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WeaponView {
    pub name: String,
    pub kind: WeaponKindView,
    pub attacks: i32,
    /// Target number: 4 means 4+.
    pub accuracy: i32,
    pub power: i32,
    pub penetration: i32,
    pub damage: i32,
}

impl From<&WeaponProfile> for WeaponView {
    fn from(w: &WeaponProfile) -> Self {
        Self {
            name: w.name().to_owned(),
            kind: match w.kind() {
                WeaponKind::Ranged => WeaponKindView::Ranged,
                WeaponKind::Close => WeaponKindView::Close,
            },
            attacks: w.attacks(),
            accuracy: w.accuracy(),
            power: w.power(),
            penetration: w.penetration(),
            damage: w.damage(),
        }
    }
}

/// Whether a model stands on the battlefield: placed, with Health left, in
/// a unit that is not destroyed.
fn on_battlefield(unit: &Unit, model: &Model) -> bool {
    !unit.destroyed() && model.health() > 0 && model.position().is_some()
}

fn zones(battlefield: &Battlefield) -> Vec<ZoneView> {
    [Player::A, Player::B]
        .into_iter()
        .map(|player| {
            let zone = battlefield.zone(player);
            ZoneView {
                owner: player.into(),
                min: zone.min.into(),
                max: zone.max.into(),
            }
        })
        .collect()
}

/// Why a match ended, from whether player A and player B still have a
/// unit: a match that ends with both sides standing ended on score.
pub(crate) fn reason_for(alive: [bool; 2]) -> ResultReason {
    match alive {
        [false, false] => ResultReason::BothWipedOut,
        [true, true] => ResultReason::Score,
        _ => ResultReason::Wipeout,
    }
}

/// Why `game`, which has ended, ended.
fn reason(game: &Match) -> ResultReason {
    let alive = |player| {
        game.units()
            .iter()
            .any(|u| u.owner() == player && !u.destroyed())
    };
    reason_for([alive(Player::A), alive(Player::B)])
}

impl Snapshot {
    /// The table of `battlefield` with no match on it: the setup screen's.
    pub fn of_table(battlefield: &Battlefield, settings: MatchSettings) -> Self {
        Self {
            width: battlefield.width().0,
            depth: battlefield.depth().0,
            terrain: terrain(battlefield),
            objectives: objectives(battlefield),
            units: Vec::new(),
            models: Vec::new(),
            turn: None,
            active_unit: None,
            actions_left: None,
            eligible_units: Vec::new(),
            phase: Phase::Setup,
            round: 0,
            round_count: settings.rounds,
            placing: None,
            unplaced: Vec::new(),
            zones: zones(battlefield),
            spread_distance: SPREAD_DISTANCE.0,
            scores: [0, 0],
            control: Vec::new(),
            last_scoring: None,
            first_player_rolls: Vec::new(),
            result: None,
        }
    }

    /// The snapshot of `game`, which must have a battlefield. The
    /// first-player rolls and the latest scoring are left empty: they come
    /// from events, which the session keeps.
    pub fn of(game: &Match) -> Self {
        let battlefield = game
            .battlefield()
            .expect("the page only shows matches on a battlefield");
        let units = game
            .units()
            .iter()
            .map(|u| UnitView {
                id: u.id().0,
                name: u.name().to_owned(),
                owner: u.owner().into(),
                starting_models: u.models().len() as u32,
                models_left: u.models().iter().filter(|m| on_battlefield(u, m)).count() as u32,
                activated_this_round: u.activated_this_round(),
                has_moved: game.has_moved_this_activation(u.id()),
            })
            .collect();
        let models = game
            .units()
            .iter()
            .flat_map(|u| {
                u.models().iter().enumerate().map(move |(i, m)| {
                    let p = m.profile();
                    ModelView {
                        unit: u.id().0,
                        index: i as u32,
                        on_battlefield: on_battlefield(u, m),
                        at: m.position().map(Point::from),
                        elevation: m.elevation().0,
                        base: p.base().0,
                        height: p.height().0,
                        health: m.health(),
                        starting_health: p.health(),
                        move_distance: p.move_distance().0,
                        resilience: p.resilience(),
                        armor: p.armor(),
                        ward: p.ward(),
                        weapons: p.weapons().iter().map(WeaponView::from).collect(),
                    }
                })
            })
            .collect();
        let placing = game.placing();
        let phase = if game.result().is_some() {
            Phase::Ended
        } else if placing.is_some() {
            Phase::Deploying
        } else {
            Phase::Playing
        };
        Self {
            units,
            models,
            turn: game.turn().map(Owner::from),
            active_unit: game.active_unit().map(|u| u.0),
            actions_left: game.actions_left_in_activation().map(u32::from),
            eligible_units: game
                .turn()
                .map(|p| game.eligible_units(p).into_iter().map(|u| u.0).collect())
                .unwrap_or_default(),
            phase,
            round: game.round(),
            placing: placing.map(Owner::from),
            unplaced: placing
                .map(|p| game.unplaced_units(p).into_iter().map(|u| u.0).collect())
                .unwrap_or_default(),
            scores: game.scores(),
            control: game
                .objective_counts()
                .into_iter()
                .map(|[a, b]| ObjectiveControl {
                    counts: [a as u32, b as u32],
                    controller: controller(a, b).map(Owner::from),
                })
                .collect(),
            result: game.result().map(|r| ResultView {
                winner: r.winner.map(Owner::from),
                reason: reason(game),
                round: game.round(),
            }),
            ..Self::of_table(battlefield, game.settings())
        }
    }
}

fn terrain(battlefield: &Battlefield) -> Vec<TerrainView> {
    battlefield
        .terrain()
        .iter()
        .map(|t| TerrainView {
            name: t.name().to_owned(),
            corners: t.corners().iter().copied().map(Point::from).collect(),
            height: t.height().0,
        })
        .collect()
}

fn objectives(battlefield: &Battlefield) -> Vec<ObjectiveView> {
    battlefield
        .objectives()
        .iter()
        .map(|o| ObjectiveView {
            name: o.name.clone(),
            at: o.at.into(),
            control_range: CONTROL_RANGE.0,
        })
        .collect()
}
