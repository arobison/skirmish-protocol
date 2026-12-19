//! Orders in, events out, as JSON (ADR 0011, ADR 0026).
//!
//! The rules crate stays free of `serde` (ADR 0003), so these mirror types
//! stand in for the rules' `Order`, `Action` and `Event` one to one and
//! convert to and from them. Every length is a whole number of tenths of a
//! meter.

use rules::attack::{DamageDealt, RollEntry, Step, Totals};
use rules::battlefield::Position;
use rules::turn::{Action, Event, ModelIndex, Order, Player, Strikes, UnitId, Volley};
use serde::{Deserialize, Serialize};

use crate::snapshot::{Owner, Point, Snapshot};

impl From<Owner> for Player {
    fn from(o: Owner) -> Self {
        match o {
            Owner::A => Self::A,
            Owner::B => Self::B,
        }
    }
}

impl From<Point> for Position {
    fn from(p: Point) -> Self {
        Position::new(p.x, p.y)
    }
}

/// One model's path: the model's place in its unit and the points it
/// passes through after where it stands, the last being where it ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct PathJson {
    pub model: u32,
    pub points: Vec<Point>,
}

fn paths_in(paths: Vec<PathJson>) -> Vec<(ModelIndex, Vec<Position>)> {
    paths
        .into_iter()
        .map(|p| (p.model, p.points.into_iter().map(Position::from).collect()))
        .collect()
}

fn paths_out(paths: Vec<(ModelIndex, Vec<Position>)>) -> Vec<PathJson> {
    paths
        .into_iter()
        .map(|(model, points)| PathJson {
            model,
            points: points.into_iter().map(Point::from).collect(),
        })
        .collect()
}

/// Something a unit can do during its activation (rules: `Action`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ActionJson {
    Move { paths: Vec<PathJson> },
    Charge { target: u32, paths: Vec<PathJson> },
    Fight { target: u32 },
    Withdraw { paths: Vec<PathJson> },
    Shoot { target: u32 },
}

impl From<ActionJson> for Action {
    fn from(a: ActionJson) -> Self {
        match a {
            ActionJson::Move { paths } => Action::Move {
                paths: paths_in(paths),
            },
            ActionJson::Charge { target, paths } => Action::Charge {
                target: UnitId(target),
                paths: paths_in(paths),
            },
            ActionJson::Fight { target } => Action::Fight {
                target: UnitId(target),
            },
            ActionJson::Withdraw { paths } => Action::Withdraw {
                paths: paths_in(paths),
            },
            ActionJson::Shoot { target } => Action::Shoot {
                target: UnitId(target),
            },
        }
    }
}

impl From<Action> for ActionJson {
    fn from(a: Action) -> Self {
        match a {
            Action::Move { paths } => Self::Move {
                paths: paths_out(paths),
            },
            Action::Charge { target, paths } => Self::Charge {
                target: target.0,
                paths: paths_out(paths),
            },
            Action::Fight { target } => Self::Fight { target: target.0 },
            Action::Withdraw { paths } => Self::Withdraw {
                paths: paths_out(paths),
            },
            Action::Shoot { target } => Self::Shoot { target: target.0 },
        }
    }
}

/// An order from a player (rules: `Order`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OrderJson {
    Place {
        player: Owner,
        unit: u32,
        positions: Vec<Point>,
    },
    Act {
        player: Owner,
        unit: u32,
        action: ActionJson,
    },
    EndActivation {
        player: Owner,
    },
    Pass {
        player: Owner,
    },
}

impl From<OrderJson> for Order {
    fn from(o: OrderJson) -> Self {
        match o {
            OrderJson::Place {
                player,
                unit,
                positions,
            } => Order::Place {
                player: player.into(),
                unit: UnitId(unit),
                positions: positions.into_iter().map(Position::from).collect(),
            },
            OrderJson::Act {
                player,
                unit,
                action,
            } => Order::Act {
                player: player.into(),
                unit: UnitId(unit),
                action: action.into(),
            },
            OrderJson::EndActivation { player } => Order::EndActivation {
                player: player.into(),
            },
            OrderJson::Pass { player } => Order::Pass {
                player: player.into(),
            },
        }
    }
}

/// Which roll of an attack (rules: `Step`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum StepJson {
    Hit,
    Harm,
    Save,
}

/// What a failed save did (rules: `DamageDealt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DamageJson {
    pub model: u32,
    pub health_removed: i32,
    pub destroyed: bool,
}

/// One roll (rules: `RollEntry`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RollJson {
    pub attacker: u32,
    pub target: u32,
    pub step: StepJson,
    pub natural: u8,
    pub modifier: i8,
    pub modified: i8,
    pub needed: i32,
    pub success: bool,
    pub damage: Option<DamageJson>,
}

impl From<RollEntry> for RollJson {
    fn from(r: RollEntry) -> Self {
        Self {
            attacker: r.attacker as u32,
            target: r.target as u32,
            step: match r.step {
                Step::Hit => StepJson::Hit,
                Step::Harm => StepJson::Harm,
                Step::Save => StepJson::Save,
            },
            natural: r.natural,
            modifier: r.modifier,
            modified: r.modified,
            needed: r.needed,
            success: r.success,
            damage: r.damage.map(|d: DamageDealt| DamageJson {
                model: d.model as u32,
                health_removed: d.health_removed,
                destroyed: d.destroyed,
            }),
        }
    }
}

/// Totals of one attack (rules: `Totals`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TotalsJson {
    pub hits: u32,
    pub harms: u32,
    pub failed_saves: u32,
    pub health_removed: i32,
    pub models_destroyed: u32,
}

impl From<Totals> for TotalsJson {
    fn from(t: Totals) -> Self {
        Self {
            hits: t.hits,
            harms: t.harms,
            failed_saves: t.failed_saves,
            health_removed: t.health_removed,
            models_destroyed: t.models_destroyed,
        }
    }
}

/// One side's strikes in a fight (rules: `Strikes`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StrikesJson {
    pub unit: u32,
    pub strikers: Vec<u32>,
    pub targets: Vec<u32>,
    pub log: Vec<RollJson>,
    pub totals: TotalsJson,
}

impl From<Strikes> for StrikesJson {
    fn from(s: Strikes) -> Self {
        Self {
            unit: s.unit.0,
            strikers: s.strikers,
            targets: s.targets,
            log: s.log.into_iter().map(RollJson::from).collect(),
            totals: s.totals.into(),
        }
    }
}

/// One weapon that fired (rules: `Shooter`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ShooterJson {
    pub model: u32,
    pub weapon: String,
}

/// One roll of a shoot action (rules: `ShotRoll`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ShotRollJson {
    pub model: u32,
    pub weapon: String,
    pub target: u32,
    pub roll: RollJson,
}

/// What a shoot action did (rules: `Volley`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct VolleyJson {
    pub shooters: Vec<ShooterJson>,
    pub targets: Vec<u32>,
    pub log: Vec<ShotRollJson>,
    pub totals: TotalsJson,
}

impl From<Volley> for VolleyJson {
    fn from(v: Volley) -> Self {
        Self {
            shooters: v
                .shooters
                .into_iter()
                .map(|s| ShooterJson {
                    model: s.model,
                    weapon: s.weapon,
                })
                .collect(),
            targets: v.targets,
            log: v
                .log
                .into_iter()
                .map(|r| ShotRollJson {
                    model: r.model,
                    weapon: r.weapon,
                    target: r.target,
                    roll: r.roll.into(),
                })
                .collect(),
            totals: v.totals.into(),
        }
    }
}

/// Who controls one objective after a round (`null` for nobody).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ControlJson {
    pub objective: u32,
    pub controller: Option<Owner>,
}

/// Something that happened in a match (rules: `Event`), in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EventJson {
    FirstPlayerRoll {
        a: u8,
        b: u8,
    },
    DeploymentStarted {
        first: Owner,
    },
    UnitPlaced {
        unit: u32,
        positions: Vec<Point>,
    },
    DeploymentEnded,
    RoundStarted {
        round: u32,
        #[serde(rename = "firstPlayer")]
        first_player: Owner,
    },
    TurnStarted {
        player: Owner,
    },
    UnitActivated {
        unit: u32,
    },
    ActionTaken {
        unit: u32,
        action: ActionJson,
    },
    UnitMoved {
        unit: u32,
        paths: Vec<PathJson>,
    },
    /// `total` is the two dice added up, the number the charge rolled.
    ChargeRolled {
        unit: u32,
        target: u32,
        dice: [u8; 2],
        total: u8,
        landed: bool,
    },
    Fight {
        attacker: u32,
        defender: u32,
        strikes: StrikesJson,
        #[serde(rename = "strikeBack")]
        strike_back: Option<StrikesJson>,
    },
    UnitShot {
        unit: u32,
        target: u32,
        volley: VolleyJson,
    },
    UnitDestroyed {
        unit: u32,
    },
    ActivationEnded {
        unit: u32,
    },
    Passed {
        player: Owner,
        automatic: bool,
    },
    RoundEnded {
        round: u32,
    },
    RoundScored {
        round: u32,
        control: Vec<ControlJson>,
        scores: [u32; 2],
    },
    MatchEnded {
        winner: Option<Owner>,
    },
}

impl From<Event> for EventJson {
    fn from(e: Event) -> Self {
        match e {
            Event::FirstPlayerRoll { a, b } => Self::FirstPlayerRoll { a, b },
            Event::DeploymentStarted { first } => Self::DeploymentStarted {
                first: first.into(),
            },
            Event::UnitPlaced { unit, positions } => Self::UnitPlaced {
                unit: unit.0,
                positions: positions.into_iter().map(Point::from).collect(),
            },
            Event::DeploymentEnded => Self::DeploymentEnded,
            Event::RoundStarted {
                round,
                first_player,
            } => Self::RoundStarted {
                round,
                first_player: first_player.into(),
            },
            Event::TurnStarted { player } => Self::TurnStarted {
                player: player.into(),
            },
            Event::UnitActivated { unit } => Self::UnitActivated { unit: unit.0 },
            Event::ActionTaken { unit, action } => Self::ActionTaken {
                unit: unit.0,
                action: action.into(),
            },
            Event::UnitMoved { unit, paths } => Self::UnitMoved {
                unit: unit.0,
                paths: paths_out(paths),
            },
            Event::ChargeRolled {
                unit,
                target,
                dice,
                landed,
            } => Self::ChargeRolled {
                unit: unit.0,
                target: target.0,
                dice,
                total: dice[0] + dice[1],
                landed,
            },
            Event::Fight {
                attacker,
                defender,
                strikes,
                strike_back,
            } => Self::Fight {
                attacker: attacker.0,
                defender: defender.0,
                strikes: strikes.into(),
                strike_back: strike_back.map(StrikesJson::from),
            },
            Event::UnitShot {
                unit,
                target,
                volley,
            } => Self::UnitShot {
                unit: unit.0,
                target: target.0,
                volley: volley.into(),
            },
            Event::UnitDestroyed { unit } => Self::UnitDestroyed { unit: unit.0 },
            Event::ActivationEnded { unit } => Self::ActivationEnded { unit: unit.0 },
            Event::Passed { player, automatic } => Self::Passed {
                player: player.into(),
                automatic,
            },
            Event::RoundEnded { round } => Self::RoundEnded { round },
            Event::RoundScored {
                round,
                control,
                scores,
            } => Self::RoundScored {
                round,
                control: control
                    .into_iter()
                    .map(|(objective, controller)| ControlJson {
                        objective: objective.0,
                        controller: controller.map(Owner::from),
                    })
                    .collect(),
                scores,
            },
            Event::MatchEnded { result } => Self::MatchEnded {
                winner: result.winner.map(Owner::from),
            },
        }
    }
}

/// What `applyOrder` returns: the match as it now stands and what
/// happened, or the rules' reason for refusing the order, in words.
// Built once per order and turned into JSON at once, so its size is moot.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum OrderResult {
    Accepted {
        snapshot: Snapshot,
        events: Vec<EventJson>,
    },
    Rejected {
        reason: String,
    },
}

/// What `checkOrder` returns: whether the rules would accept the order
/// now, and if not, why, in words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct CheckResult {
    pub ok: bool,
    pub reason: Option<String>,
}

/// What a unit can do right now (`openActions`). A targeted action can be
/// used when its list of targets is not empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct OpenActions {
    pub unit: u32,
    #[serde(rename = "move")]
    pub can_move: bool,
    #[serde(rename = "charge")]
    pub can_charge: bool,
    #[serde(rename = "withdraw")]
    pub can_withdraw: bool,
    /// The enemy units it could shoot.
    pub shoot: Vec<u32>,
    /// The enemy units it could fight.
    pub fight: Vec<u32>,
}

/// The planned path that uses the largest share of its model's Move: its
/// cost with climbs, and that model's Move, both in tenths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MoveUsed {
    pub model: u32,
    pub used: i32,
    pub of: i32,
}
