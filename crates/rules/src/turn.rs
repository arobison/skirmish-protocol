//! Running a match: deployment, then rounds of alternating unit activations
//! (specs: `turn-sequence`, `deployment`).
//!
//! A [`Match`] is a state machine (ADR 0011). [`Match::from_armies`] makes
//! the first-player roll and starts deployment on a battlefield;
//! [`Match::new`] makes the roll and starts round 1 at once, with no
//! battlefield. After that the match changes only through [`Match::apply`],
//! which takes one player's [`Order`] and returns the [`Event`]s it caused,
//! or an [`OrderError`] that leaves the match unchanged. The questions a
//! player can ask, such as [`Match::eligible_units`] and
//! [`Match::actions_for`], take `&self` and no dice, so asking changes
//! nothing.

use std::fmt;

use crate::army::{Army, ModelProfile, UnitProfile};
#[cfg(test)]
use crate::battlefield::path_length;
use crate::battlefield::{
    Battlefield, Footprint, Objective, ObjectiveId, Position, Tenths, controller, leg_crosses,
    unit_is_spread_legally,
};
use crate::climb::{level_at, one_level, over_terrain, path_cost};
use crate::dice::Dice;
use crate::sight::{self, Cylinder, SightReport};

mod combat;
#[cfg(test)]
mod combat_tests;
#[cfg(test)]
mod deployment_tests;
#[cfg(test)]
mod movement_tests;
pub use combat::Strikes;
#[cfg(test)]
mod objective_tests;
mod queries;
#[cfg(test)]
mod queries_tests;
pub use queries::TargetKind;
#[cfg(test)]
mod random_play;
mod shooting;
#[cfg(test)]
mod shooting_tests;
pub use shooting::{Shooter, ShotRoll, Volley};
#[cfg(test)]
mod sight_tests;
#[cfg(test)]
mod terrain_tests;

/// The number of rounds in a match unless its settings say otherwise.
///
/// Moves into match data when scenario data exists.
pub const DEFAULT_ROUNDS: u32 = 5;

/// The most actions a unit can take in one activation.
pub const MAX_ACTIONS: u8 = 2;

/// Reach: how close a model must be to an enemy model to fight it, 1 m
/// edge to edge. Exactly 1 m counts as within. One distance for every rule
/// about contact (ADR 0018).
pub const REACH: Tenths = Tenths::meters(1);

/// How close to an enemy model no move may end: reach, 1 m.
pub const KEEP_AWAY: Tenths = REACH;

/// The longest charge path: 2 dice can't roll more than 12 m.
pub const CHARGE_MAX: Tenths = Tenths::meters(12);

/// A model's place in its unit's model order, counting from 0.
pub type ModelIndex = u32;

/// One of the two players in a match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Player {
    A,
    B,
}

impl Player {
    /// The other player.
    pub fn other(self) -> Self {
        match self {
            Self::A => Self::B,
            Self::B => Self::A,
        }
    }
}

/// Where `player`'s entry is in a pair such as the scores: 0 for player A,
/// 1 for player B.
fn player_index(player: Player) -> usize {
    match player {
        Player::A => 0,
        Player::B => 1,
    }
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::A => write!(f, "player A"),
            Self::B => write!(f, "player B"),
        }
    }
}

/// Identifies a unit in a match: its position in the list given to
/// [`Match::new`], counting from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitId(pub u32);

impl fmt::Display for UnitId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unit {}", self.0)
    }
}

/// A unit as it enters a match.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnitSetup {
    /// The player the unit belongs to.
    pub owner: Player,
    /// The unit's name and models, if it was set up from a profile.
    profile: Option<UnitProfile>,
    #[cfg(test)]
    test_budget: TestBudget,
}

impl UnitSetup {
    /// A unit belonging to `owner`, with no name and no models.
    pub fn new(owner: Player) -> Self {
        Self {
            owner,
            profile: None,
            #[cfg(test)]
            test_budget: TestBudget::default(),
        }
    }

    /// A unit belonging to `owner`, with the name and models of `profile`.
    pub fn from_profile(owner: Player, profile: &UnitProfile) -> Self {
        Self {
            profile: Some(profile.clone()),
            ..Self::new(owner)
        }
    }
}

/// Identifies a model in a match: its unit and its place in the unit's
/// model order, counting from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModelId {
    pub unit: UnitId,
    pub model: u32,
}

impl fmt::Display for ModelId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} model {}", self.unit, self.model)
    }
}

/// A model in a match: its profile, its current Health and where it stands.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Model {
    profile: ModelProfile,
    health: i32,
    position: Option<Position>,
    elevation: Tenths,
}

impl Model {
    /// A model at the full Health its profile gives, not yet placed, on
    /// the ground.
    fn new(profile: &ModelProfile) -> Self {
        Self {
            health: profile.health(),
            profile: profile.clone(),
            position: None,
            elevation: Tenths(0),
        }
    }

    /// How high above the ground the bottom of the model's base stands.
    /// Always 0 until a rule lets models climb (spec: `line-of-sight`).
    pub fn elevation(&self) -> Tenths {
        self.elevation
    }

    /// Where the center of the model's base stands, or `None` before its
    /// unit is placed.
    pub fn position(&self) -> Option<Position> {
        self.position
    }

    /// The model's base where it stands, at its elevation, if placed and
    /// not destroyed. A model at 0 Health is off the battlefield.
    fn footprint(&self) -> Option<Footprint> {
        self.position
            .filter(|_| self.health > 0)
            .map(|p| Footprint::new(p, self.profile.base()).raised(self.elevation))
    }

    /// The model's stat line and weapons.
    pub fn profile(&self) -> &ModelProfile {
        &self.profile
    }

    /// The model's current Health.
    pub fn health(&self) -> i32 {
        self.health
    }
}

/// A unit in a match.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Unit {
    id: UnitId,
    owner: Player,
    name: String,
    models: Vec<Model>,
    placed: bool,
    destroyed: bool,
    activated_this_round: bool,
    #[cfg(test)]
    test_budget: TestBudget,
    #[cfg(test)]
    test_actions_taken: u32,
}

impl Unit {
    /// The unit's id.
    pub fn id(&self) -> UnitId {
        self.id
    }

    /// The player the unit belongs to.
    pub fn owner(&self) -> Player {
        self.owner
    }

    /// The unit's name, or `""` for a unit set up without a profile.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The unit's models in order, or none for a unit set up without a
    /// profile.
    pub fn models(&self) -> &[Model] {
        &self.models
    }

    /// Whether the unit has been placed on the battlefield. Always true in a
    /// match set up without a battlefield, which skips deployment.
    pub fn placed(&self) -> bool {
        self.placed
    }

    /// Whether the unit has been destroyed.
    pub fn destroyed(&self) -> bool {
        self.destroyed
    }

    /// Whether the unit has activated in the current round.
    pub fn activated_this_round(&self) -> bool {
        self.activated_this_round
    }
}

/// Settings that shape a whole match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MatchSettings {
    /// How many rounds the match lasts, unless a side is wiped out first.
    pub rounds: u32,
}

impl Default for MatchSettings {
    fn default() -> Self {
        Self {
            rounds: DEFAULT_ROUNDS,
        }
    }
}

/// Why a match could not be set up. No dice were rolled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SetupError {
    /// The round count is below 1.
    RoundCount(u32),
    /// This player has no units.
    NoUnits(Player),
}

impl fmt::Display for SetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::RoundCount(n) => write!(f, "round count must be at least 1, got {n}"),
            Self::NoUnits(player) => write!(f, "{player} has no units"),
        }
    }
}

impl std::error::Error for SetupError {}

/// Something a unit can do during its activation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Action {
    /// Move some or all of the unit's models. Each entry gives a model and
    /// the points its path passes through after its current position, the
    /// last being where it ends. Models not listed stay where they are.
    Move {
        paths: Vec<(ModelIndex, Vec<Position>)>,
    },
    /// Charge `target`, an enemy unit: the paths are given before the
    /// charge roll, which must reach the longest of them. A charge that
    /// lands fights the target at once (spec: `close-combat`).
    Charge {
        target: UnitId,
        paths: Vec<(ModelIndex, Vec<Position>)>,
    },
    /// Fight `target`, an enemy unit within reach.
    Fight { target: UnitId },
    /// Leave combat: a move that must end more than 1 m from every enemy.
    /// Only as the first action; it ends the activation.
    Withdraw {
        paths: Vec<(ModelIndex, Vec<Position>)>,
    },
    /// Shoot `target`, an enemy unit: every model fires each of its ranged
    /// weapons at the target models it can see within the weapon's range
    /// (spec: `shooting`). At most once per activation.
    Shoot { target: UnitId },
    /// The stand-in action that exists only in this crate's tests.
    #[cfg(test)]
    Test(TestAction),
}

/// The test-only stand-in action.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TestAction {
    /// Does nothing except use up one of the unit's test actions.
    Step,
    /// Destroys the given unit.
    Destroy(UnitId),
    /// Destroys the given unit and the acting unit together.
    DestroyWithSelf(UnitId),
}

/// An order from a player.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Order {
    /// During deployment, place every model of `unit`: one position per
    /// model, in the unit's model order.
    Place {
        player: Player,
        unit: UnitId,
        positions: Vec<Position>,
    },
    /// Have `unit` carry out `action`. The first action activates the unit.
    Act {
        player: Player,
        unit: UnitId,
        action: Action,
    },
    /// End the activation in progress.
    EndActivation { player: Player },
    /// Pass the turn.
    Pass { player: Player },
}

impl Order {
    /// The player who gave the order.
    pub fn player(&self) -> Player {
        match *self {
            Self::Place { player, .. }
            | Self::Act { player, .. }
            | Self::EndActivation { player }
            | Self::Pass { player } => player,
        }
    }
}

/// Why an order was rejected. The match did not change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OrderError {
    /// The match has ended.
    MatchOver,
    /// It is not this player's turn.
    NotYourTurn(Player),
    /// The unit cannot activate: it is not the player's, does not exist, is
    /// destroyed or has activated this round.
    UnitNotEligible(UnitId),
    /// Another unit's activation is in progress; only it may act, or the
    /// player may end it.
    ActivationInProgress(UnitId),
    /// No activation is in progress to end.
    NoActivation,
    /// The unit cannot take that action now.
    ActionNotAvailable(UnitId),
    /// Only placements are allowed during deployment.
    NotDuringDeployment,
    /// Placements are allowed only during deployment, and this match is not
    /// deploying.
    OnlyDuringDeployment,
    /// It is not this player's placement.
    NotYourPlacement(Player),
    /// The unit to place does not exist or belongs to the other player.
    NotYourUnit(UnitId),
    /// The unit has already been placed.
    UnitAlreadyPlaced(UnitId),
    /// The placement does not give exactly one position per model.
    WrongModelCount(UnitId),
    /// Part of this model's base would be off the battlefield.
    OffBattlefield(ModelId),
    /// Part of this model's base would be outside the player's deployment
    /// zone.
    OutsideZone(ModelId),
    /// The first model's base would overlap the second's.
    Overlap(ModelId, ModelId),
    /// The unit's models would not be one connected group within the
    /// spread distance.
    UnitSpread(UnitId),
    /// The move would leave every model of the unit where it is.
    NothingMoves(UnitId),
    /// The move names a model the unit does not have.
    NoSuchModel(ModelId),
    /// The move gives this model more than one path.
    ModelListedTwice(ModelId),
    /// This model's path is longer than its Move.
    PathTooLong(ModelId),
    /// The first model's path would take its base through the second, an
    /// enemy model.
    CrossesEnemy(ModelId, ModelId),
    /// The first model would end its move within 1 m of the second, an
    /// enemy model.
    TooCloseToEnemy(ModelId, ModelId),
    /// Part of this model's base would be over a terrain piece during
    /// deployment.
    OverTerrain(ModelId),
    /// This model would end its move with its base partly over terrain and
    /// partly not, or over pieces of different heights.
    NotOnOneLevel(ModelId),
    /// The unit is in combat, so it can't move or charge.
    InCombat(UnitId),
    /// The unit is not in combat, so it can't withdraw.
    NotInCombat(UnitId),
    /// The unit named is not an enemy unit standing on the battlefield.
    NotAnEnemy(UnitId),
    /// No path of the charge ends within reach of this target unit.
    ChargeOutOfReach(UnitId),
    /// This model's charge path is longer than 12 m, which 2 dice can't
    /// roll.
    ChargeTooLong(ModelId),
    /// No model of the acting unit is within reach of this enemy unit.
    NotWithinReach(UnitId),
    /// This target unit is in combat, so it can't be shot.
    TargetInCombat(UnitId),
    /// The unit has already shot this activation.
    AlreadyShot(UnitId),
    /// No weapon of the shooting unit can see and reach a model of this
    /// target unit, so nothing would fire.
    NothingToShoot(UnitId),
}

impl fmt::Display for OrderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::MatchOver => write!(f, "the match has ended"),
            Self::NotYourTurn(player) => write!(f, "it is not {player}'s turn"),
            Self::UnitNotEligible(unit) => write!(f, "{unit} is not eligible to activate"),
            Self::ActivationInProgress(unit) => {
                write!(f, "{unit}'s activation is in progress")
            }
            Self::NoActivation => write!(f, "no activation is in progress"),
            Self::ActionNotAvailable(unit) => {
                write!(f, "{unit} cannot take that action now")
            }
            Self::NotDuringDeployment => write!(f, "only placements are allowed during deployment"),
            Self::OnlyDuringDeployment => {
                write!(f, "units can be placed only during deployment")
            }
            Self::NotYourPlacement(player) => write!(f, "it is not {player}'s placement"),
            Self::NotYourUnit(unit) => write!(f, "{unit} is not a unit of the player placing"),
            Self::UnitAlreadyPlaced(unit) => write!(f, "{unit} has already been placed"),
            Self::WrongModelCount(unit) => {
                write!(f, "the placement of {unit} needs one position per model")
            }
            Self::OffBattlefield(model) => {
                write!(f, "{model}'s base would be off the battlefield")
            }
            Self::OutsideZone(model) => {
                write!(f, "{model}'s base would be outside the deployment zone")
            }
            Self::Overlap(model, other) => {
                write!(f, "{model}'s base would overlap {other}'s")
            }
            Self::UnitSpread(unit) => write!(
                f,
                "{unit}'s models would not be one group within the spread distance"
            ),
            Self::NothingMoves(unit) => write!(f, "the move would not move any model of {unit}"),
            Self::NoSuchModel(model) => write!(f, "{model} does not exist"),
            Self::ModelListedTwice(model) => write!(f, "{model} is given more than one path"),
            Self::PathTooLong(model) => write!(f, "{model}'s path is longer than its Move"),
            Self::CrossesEnemy(model, enemy) => {
                write!(f, "{model}'s path would cross enemy {enemy}'s base")
            }
            Self::TooCloseToEnemy(model, enemy) => {
                write!(f, "{model} would end within {KEEP_AWAY} of enemy {enemy}")
            }
            Self::OverTerrain(model) => {
                write!(
                    f,
                    "{model}'s base would be over terrain; units deploy on the ground"
                )
            }
            Self::NotOnOneLevel(model) => {
                write!(f, "{model} would not end with its whole base on one level")
            }
            Self::InCombat(unit) => write!(f, "{unit} is in combat; it can fight or withdraw"),
            Self::NotInCombat(unit) => write!(f, "{unit} is not in combat"),
            Self::NotAnEnemy(unit) => write!(f, "{unit} is not an enemy unit on the battlefield"),
            Self::ChargeOutOfReach(unit) => {
                write!(f, "no charge path ends within {REACH} of {unit}")
            }
            Self::ChargeTooLong(model) => {
                write!(f, "{model}'s charge path is longer than {CHARGE_MAX}")
            }
            Self::NotWithinReach(unit) => write!(f, "{unit} is not within {REACH}"),
            Self::TargetInCombat(unit) => {
                write!(f, "{unit} is in combat; units in combat can't be shot")
            }
            Self::AlreadyShot(unit) => write!(f, "{unit} has already shot this activation"),
            Self::NothingToShoot(unit) => write!(
                f,
                "no weapon can fire at {unit}: none of its models is both visible and in range"
            ),
        }
    }
}

impl std::error::Error for OrderError {}

/// How a match ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MatchResult {
    /// The winner, or `None` if the match ended with no winner.
    pub winner: Option<Player>,
}

/// Something that happened in a match, in the order it happened.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Event {
    /// One attempt at the first-player roll: each player's die.
    FirstPlayerRoll { a: u8, b: u8 },
    /// Deployment started, and `first` places the first unit.
    DeploymentStarted { first: Player },
    /// A unit was placed: one position per model, in model order.
    UnitPlaced {
        unit: UnitId,
        positions: Vec<Position>,
    },
    /// Every unit has been placed.
    DeploymentEnded,
    /// A round started, and `first_player` takes its first turn.
    RoundStarted { round: u32, first_player: Player },
    /// A player's turn started.
    TurnStarted { player: Player },
    /// A unit took its first action this round and is now activated.
    UnitActivated { unit: UnitId },
    /// A unit carried out an action.
    ActionTaken { unit: UnitId, action: Action },
    /// A unit moved: each model that moved and its full path, starting
    /// where it stood.
    UnitMoved {
        unit: UnitId,
        paths: Vec<(ModelIndex, Vec<Position>)>,
    },
    /// A charge roll: both dice, and whether the total reached the longest
    /// path. A charge that landed is followed by `UnitMoved` and `Fight`.
    ChargeRolled {
        unit: UnitId,
        target: UnitId,
        dice: [u8; 2],
        landed: bool,
    },
    /// A fight: the active unit's strikes, then the opposing unit's strike
    /// back, if any of its models survived.
    Fight {
        attacker: UnitId,
        defender: UnitId,
        strikes: Strikes,
        strike_back: Option<Strikes>,
    },
    /// A unit shot at `target`: which weapons fired, and every roll with
    /// its model, weapon and target model.
    UnitShot {
        unit: UnitId,
        target: UnitId,
        volley: Volley,
    },
    /// A unit was destroyed.
    UnitDestroyed { unit: UnitId },
    /// A unit's activation ended.
    ActivationEnded { unit: UnitId },
    /// A player passed, by choice or automatically.
    Passed { player: Player, automatic: bool },
    /// A round ended.
    RoundEnded { round: u32 },
    /// A round was scored, right after it ended: who controls each
    /// objective, in the battlefield's order (`None` for nobody), and both
    /// players' scores so far, player A's first. Only matches on a
    /// battlefield are scored.
    RoundScored {
        round: u32,
        control: Vec<(ObjectiveId, Option<Player>)>,
        scores: [u32; 2],
    },
    /// The match ended.
    MatchEnded { result: MatchResult },
}

/// What a set of paths is for, which decides its length limit and how
/// near enemies it may end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PathMode {
    /// A move: within Move, ending more than 1 m from every enemy.
    Move,
    /// A charge at this unit: within 12 m, ending within reach of the
    /// target and of no other enemy unit.
    Charge(UnitId),
    /// A withdraw: within Move, every model of the unit ending more than
    /// 1 m from every enemy.
    Withdraw,
}

/// The activation in progress: its unit, how many actions it has taken and
/// whether one of them was a move, or a shoot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Activation {
    unit: UnitId,
    actions_taken: u8,
    moved: bool,
    shot: bool,
}

/// A match in progress or finished.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Match {
    settings: MatchSettings,
    battlefield: Option<Battlefield>,
    units: Vec<Unit>,
    /// Whose placement it is, while deployment lasts.
    placing: Option<Player>,
    round: u32,
    first_player: Player,
    turn: Player,
    activation: Option<Activation>,
    previous_turn_passed: bool,
    /// Each player's score, player A's first.
    scores: [u32; 2],
    result: Option<MatchResult>,
}

impl Match {
    /// Sets up a match with no battlefield: validates the settings and
    /// units, makes the first-player roll with `dice` and starts round 1 at
    /// once. There is no deployment, so models have no positions, and no
    /// objectives, so rounds are never scored and a match that lasts all
    /// its rounds ends with no winner. Kept for tests of the turn sequence;
    /// real matches use [`Match::from_armies`].
    ///
    /// Returns the match, waiting for the first player's order, and the
    /// events so far. Unit ids are positions in `units`.
    pub fn new(
        settings: MatchSettings,
        units: &[UnitSetup],
        dice: &mut impl Dice,
    ) -> Result<(Self, Vec<Event>), SetupError> {
        Self::setup(settings, None, units, dice)
    }

    /// Validates, rolls for first player, then starts deployment if there
    /// is a battlefield, or round 1 if not.
    fn setup(
        settings: MatchSettings,
        battlefield: Option<&Battlefield>,
        units: &[UnitSetup],
        dice: &mut impl Dice,
    ) -> Result<(Self, Vec<Event>), SetupError> {
        if settings.rounds < 1 {
            return Err(SetupError::RoundCount(settings.rounds));
        }
        for player in [Player::A, Player::B] {
            if !units.iter().any(|u| u.owner == player) {
                return Err(SetupError::NoUnits(player));
            }
        }

        let mut events = Vec::new();
        let first_player = loop {
            let a = dice.roll_d6();
            let b = dice.roll_d6();
            events.push(Event::FirstPlayerRoll { a, b });
            if a > b {
                break Player::A;
            }
            if b > a {
                break Player::B;
            }
        };

        let units = units
            .iter()
            .enumerate()
            .map(|(i, setup)| Unit {
                id: UnitId(i as u32),
                owner: setup.owner,
                name: setup
                    .profile
                    .as_ref()
                    .map_or_else(String::new, |p| p.name().to_owned()),
                models: setup
                    .profile
                    .iter()
                    .flat_map(|p| p.models())
                    .map(Model::new)
                    .collect(),
                placed: battlefield.is_none(),
                destroyed: false,
                activated_this_round: false,
                #[cfg(test)]
                test_budget: setup.test_budget,
                #[cfg(test)]
                test_actions_taken: 0,
            })
            .collect();
        let mut game = Self {
            settings,
            battlefield: battlefield.cloned(),
            units,
            placing: None,
            round: 0,
            first_player,
            turn: first_player,
            activation: None,
            previous_turn_passed: false,
            scores: [0, 0],
            result: None,
        };
        if game.battlefield.is_some() {
            game.placing = Some(first_player);
            events.push(Event::DeploymentStarted {
                first: first_player,
            });
        } else {
            game.start_first_round(&mut events);
        }
        Ok((game, events))
    }

    /// Sets up a match between two armies, which may be the same army, on
    /// `battlefield`: player A gets `a`'s units in order, then player B gets
    /// `b`'s, so unit ids follow that order. Every model starts at full
    /// Health and unplaced.
    ///
    /// Validates like [`Match::new`], makes the first-player roll with
    /// `dice` and starts deployment, with the roll's winner placing first.
    /// Round 1 starts once every unit is placed.
    pub fn from_armies(
        settings: MatchSettings,
        battlefield: &Battlefield,
        a: &Army,
        b: &Army,
        dice: &mut impl Dice,
    ) -> Result<(Self, Vec<Event>), SetupError> {
        let units: Vec<UnitSetup> = [(Player::A, a), (Player::B, b)]
            .into_iter()
            .flat_map(|(owner, army)| {
                army.units()
                    .iter()
                    .map(move |unit| UnitSetup::from_profile(owner, unit))
            })
            .collect();
        Self::setup(settings, Some(battlefield), &units, dice)
    }

    /// The match settings.
    pub fn settings(&self) -> MatchSettings {
        self.settings
    }

    /// The battlefield, or `None` for a match set up with [`Match::new`].
    pub fn battlefield(&self) -> Option<&Battlefield> {
        self.battlefield.as_ref()
    }

    /// Whose placement it is during deployment, or `None` once deployment
    /// has ended (or for a match with no deployment).
    pub fn placing(&self) -> Option<Player> {
        self.placing
    }

    /// The units `player` could place now: their own unplaced units. Empty
    /// when it is not `player`'s placement.
    pub fn unplaced_units(&self, player: Player) -> Vec<UnitId> {
        if self.placing != Some(player) {
            return Vec::new();
        }
        self.units
            .iter()
            .filter(|u| u.owner == player && !u.placed)
            .map(|u| u.id)
            .collect()
    }

    /// The current round, counting from 1, or 0 during deployment. After
    /// the match ends, the last round played.
    pub fn round(&self) -> u32 {
        self.round
    }

    /// The player who took (or, during deployment, will take) the first
    /// turn of the current round.
    pub fn first_player(&self) -> Player {
        self.first_player
    }

    /// Whose turn it is, or `None` during deployment and once the match has
    /// ended.
    pub fn turn(&self) -> Option<Player> {
        (self.result.is_none() && self.placing.is_none()).then_some(self.turn)
    }

    /// The unit whose activation is in progress, if any.
    pub fn active_unit(&self) -> Option<UnitId> {
        self.activation.map(|a| a.unit)
    }

    /// Whether `unit` has taken a move action in its activation in
    /// progress. False for any unit whose activation is not in progress.
    pub fn has_moved_this_activation(&self, unit: UnitId) -> bool {
        self.activation.is_some_and(|a| a.unit == unit && a.moved)
    }

    /// How the match ended, or `None` while it is in progress.
    pub fn result(&self) -> Option<MatchResult> {
        self.result
    }

    /// Each player's score from objectives so far, player A's first. Both
    /// start at 0, and only change when a round ends.
    pub fn scores(&self) -> [u32; 2] {
        self.scores
    }

    /// Every unit in the match, in id order.
    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    /// The unit with this id, if there is one.
    pub fn unit(&self, id: UnitId) -> Option<&Unit> {
        self.units.get(id.0 as usize)
    }

    /// What `shooter` can see of `target` (spec: `line-of-sight`): the five
    /// sight lines, each clear, blocked by terrain or blocked only by
    /// models, and whether the target is visible, in cover, and whether
    /// the shooter is on high ground. Every terrain piece and every model
    /// on the battlefield blocks sight, except the shooter, the target and
    /// the other models of the shooter's unit.
    ///
    /// `None` if either model does not exist, is not on the battlefield
    /// (unplaced or destroyed), or both are the same model. Asking changes
    /// nothing (ADR 0011).
    pub fn sight(&self, shooter: ModelId, target: ModelId) -> Option<SightReport> {
        self.sight_counting(shooter, target)
            .map(|(report, _)| report)
    }

    /// [`Match::sight`], with how many solids it tested.
    fn sight_counting(&self, shooter: ModelId, target: ModelId) -> Option<(SightReport, u64)> {
        if shooter == target {
            return None;
        }
        let shooter_solid = self.solid(shooter)?;
        let target_solid = self.solid(target)?;
        let blockers: Vec<Cylinder> = self
            .units
            .iter()
            .filter(|u| u.id != shooter.unit)
            .flat_map(|u| {
                (0..u.models.len() as u32).map(move |model| ModelId { unit: u.id, model })
            })
            .filter(|&id| id != target)
            .filter_map(|id| self.solid(id))
            .collect();
        let terrain = self
            .battlefield
            .as_ref()
            .map_or(&[][..], Battlefield::terrain);
        Some(sight::check(
            shooter_solid,
            target_solid,
            terrain,
            &blockers,
        ))
    }

    /// The cylinder a model takes up for sight, if it stands on the
    /// battlefield: placed, its unit not destroyed, and Health left.
    fn solid(&self, id: ModelId) -> Option<Cylinder> {
        let unit = self.unit(id.unit).filter(|u| !u.destroyed)?;
        let model = unit
            .models
            .get(id.model as usize)
            .filter(|m| m.health > 0)?;
        Some(Cylinder {
            center: model.position?,
            base: model.profile.base(),
            elevation: model.elevation,
            height: model.profile.height(),
        })
    }

    /// The units `player` could activate now: their own units that are not
    /// destroyed and have not activated this round. Empty when it is not
    /// `player`'s turn or the match has ended.
    pub fn eligible_units(&self, player: Player) -> Vec<UnitId> {
        if self.turn() != Some(player) {
            return Vec::new();
        }
        self.units
            .iter()
            .filter(|u| self.is_eligible(u.id))
            .map(|u| u.id)
            .collect()
    }

    /// The fully specified actions `unit` can take right now: those of the
    /// unit whose activation is in progress, or, when none is, of an
    /// eligible unit. Empty for any other unit. A move is not listed,
    /// because the player chooses its paths: ask [`Match::can_move`].
    pub fn actions_for(&self, unit: UnitId) -> Vec<Action> {
        if self.can_act(unit) {
            self.unit_actions(unit)
        } else {
            Vec::new()
        }
    }

    /// Whether `unit` could take a move action right now, given legal
    /// paths: it is the unit whose activation is in progress, or, when none
    /// is, an eligible unit, it stands on a battlefield and it has an
    /// action left.
    pub fn can_move(&self, unit: UnitId) -> bool {
        self.can_take_field_action(unit) && !self.in_combat(unit)
    }

    /// Whether `unit` could take an action on the battlefield right now
    /// (move, charge, fight, withdraw or shoot), given a legal order: it may act,
    /// stands on a battlefield and has an action left.
    fn can_take_field_action(&self, unit: UnitId) -> bool {
        self.can_act(unit)
            && self.battlefield.is_some()
            && self
                .unit(unit)
                .is_some_and(|u| u.placed && !u.destroyed && !u.models.is_empty())
            && self.actions_left(unit)
    }

    /// Whether `unit` may act now: its activation is in progress, or none
    /// is and it is eligible.
    fn can_act(&self, unit: UnitId) -> bool {
        match self.activation {
            Some(a) => a.unit == unit && self.result.is_none(),
            None => self.is_eligible(unit),
        }
    }

    /// Whether `unit`'s activation (or the one it would start) has an
    /// action left under [`MAX_ACTIONS`]. A test unit with no models keeps
    /// only its own test budget.
    fn actions_left(&self, unit: UnitId) -> bool {
        let Some(u) = self.unit(unit) else {
            return false;
        };
        if u.destroyed {
            return false;
        }
        if u.models.is_empty() {
            return true;
        }
        let taken = self
            .activation
            .filter(|a| a.unit == unit)
            .map_or(0, |a| a.actions_taken);
        taken < MAX_ACTIONS
    }

    /// Applies one player's order. Returns the events it caused, including
    /// any automatic passes and round changes that follow, so the match is
    /// then waiting for a player's order or has ended.
    ///
    /// A rejected order changes nothing.
    pub fn apply(&mut self, order: Order, dice: &mut impl Dice) -> Result<Vec<Event>, OrderError> {
        self.check(&order)?;
        let mut events = Vec::new();
        match order {
            Order::Place {
                player,
                unit,
                positions,
            } => self.place(player, unit, positions, &mut events),
            Order::Act { unit, action, .. } => {
                let activation = self.activation.get_or_insert(Activation {
                    unit,
                    actions_taken: 0,
                    moved: false,
                    shot: false,
                });
                let starting = activation.actions_taken == 0;
                activation.actions_taken += 1;
                if starting {
                    self.units[unit.0 as usize].activated_this_round = true;
                    events.push(Event::UnitActivated { unit });
                }
                events.push(Event::ActionTaken {
                    unit,
                    action: action.clone(),
                });
                self.carry_out(unit, action, dice, &mut events);
                if let Some(result) = self.elimination() {
                    self.activation = None;
                    events.push(Event::ActivationEnded { unit });
                    self.end_match(result, &mut events);
                } else if self.actions_for(unit).is_empty() && !self.can_take_field_action(unit) {
                    self.end_activation(&mut events);
                }
            }
            Order::EndActivation { .. } => self.end_activation(&mut events),
            Order::Pass { player } => self.pass(player, false, &mut events),
        }
        Ok(events)
    }

    /// Checks an order against the current state without changing anything
    /// or rolling dice: `Ok` exactly when [`Match::apply`] would accept it,
    /// otherwise the reason it would refuse it.
    pub fn check(&self, order: &Order) -> Result<(), OrderError> {
        if self.result.is_some() {
            return Err(OrderError::MatchOver);
        }
        let player = order.player();
        if let Some(placing) = self.placing {
            let Order::Place {
                unit, positions, ..
            } = order
            else {
                return Err(OrderError::NotDuringDeployment);
            };
            if player != placing {
                return Err(OrderError::NotYourPlacement(player));
            }
            return self.check_placement(player, *unit, positions);
        }
        if let Order::Place { .. } = order {
            return Err(OrderError::OnlyDuringDeployment);
        }
        if player != self.turn {
            return Err(OrderError::NotYourTurn(player));
        }
        match order {
            Order::Place { .. } => unreachable!("placements were checked above"),
            &Order::Act {
                unit, ref action, ..
            } => {
                match self.active_unit() {
                    Some(active) if active != unit => {
                        return Err(OrderError::ActivationInProgress(active));
                    }
                    Some(_) => {}
                    None if !self.is_eligible(unit) => {
                        return Err(OrderError::UnitNotEligible(unit));
                    }
                    None => {}
                }
                match action {
                    Action::Move { paths } => {
                        if !self.can_take_field_action(unit) {
                            return Err(OrderError::ActionNotAvailable(unit));
                        }
                        if self.in_combat(unit) {
                            return Err(OrderError::InCombat(unit));
                        }
                        self.check_paths(unit, paths, PathMode::Move)?;
                    }
                    Action::Charge { target, paths } => self.check_charge(unit, *target, paths)?,
                    Action::Fight { target } => self.check_fight(unit, *target)?,
                    Action::Withdraw { paths } => self.check_withdraw(unit, paths)?,
                    Action::Shoot { target } => self.check_shoot(unit, *target)?,
                    #[cfg(test)]
                    Action::Test(_) => {
                        if !self.actions_for(unit).contains(action) {
                            return Err(OrderError::ActionNotAvailable(unit));
                        }
                    }
                }
            }
            Order::EndActivation { .. } => {
                if self.activation.is_none() {
                    return Err(OrderError::NoActivation);
                }
            }
            Order::Pass { .. } => {
                if let Some(active) = self.active_unit() {
                    return Err(OrderError::ActivationInProgress(active));
                }
            }
        }
        Ok(())
    }

    /// Checks the paths of a move, charge or withdraw by `unit`, which may
    /// act now, without changing anything. In order: every model named is
    /// the unit's, not destroyed, and named once; some model ends somewhere
    /// new; each path, with its climbs, is within its limit (the model's
    /// Move, or 12 m for a charge); no path crosses an enemy base; every
    /// moved model ends with its whole base on one level; the reach rules
    /// of `mode` hold; then, at the final positions, every base is on the
    /// battlefield, overlaps no other base, and the unit is in one group.
    fn check_paths(
        &self,
        unit: UnitId,
        paths: &[(ModelIndex, Vec<Position>)],
        mode: PathMode,
    ) -> Result<(), OrderError> {
        let battlefield = self
            .battlefield
            .as_ref()
            .expect("a unit that can move stands on a battlefield");
        let moving = &self.units[unit.0 as usize];
        let id = |model: ModelIndex| ModelId { unit, model };
        let mut listed = vec![false; moving.models.len()];
        for &(model, _) in paths {
            let slot = listed
                .get_mut(model as usize)
                .filter(|_| moving.models[model as usize].health > 0)
                .ok_or(OrderError::NoSuchModel(id(model)))?;
            if *slot {
                return Err(OrderError::ModelListedTwice(id(model)));
            }
            *slot = true;
        }

        // Where each listed model starts, and its base.
        let start = |model: ModelIndex| {
            moving.models[model as usize]
                .footprint()
                .expect("a placed unit's surviving models have positions")
        };
        let moves_somewhere = paths.iter().any(|(model, points)| {
            points
                .last()
                .is_some_and(|&end| end != start(*model).center)
        });
        if !moves_somewhere {
            return Err(OrderError::NothingMoves(unit));
        }

        let terrain = battlefield.terrain();
        for (model, points) in paths {
            let from = start(*model);
            let cost = path_cost(from.base, from.center, points, terrain);
            match mode {
                PathMode::Charge(_) if cost > i128::from(CHARGE_MAX.0) => {
                    return Err(OrderError::ChargeTooLong(id(*model)));
                }
                PathMode::Charge(_) => {}
                PathMode::Move | PathMode::Withdraw => {
                    let limit =
                        i128::from(moving.models[*model as usize].profile.move_distance().0);
                    if cost > limit {
                        return Err(OrderError::PathTooLong(id(*model)));
                    }
                }
            }
        }

        let enemies: Vec<(ModelId, Footprint)> = self
            .standing_models()
            .filter(|(other, _)| self.units[other.unit.0 as usize].owner != moving.owner)
            .collect();
        for (model, points) in paths {
            let from = start(*model);
            let mut leg_start = from.center;
            for &leg_end in points {
                for &(enemy, footprint) in &enemies {
                    if leg_crosses(from.base, leg_start, leg_end, footprint) {
                        return Err(OrderError::CrossesEnemy(id(*model), enemy));
                    }
                }
                leg_start = leg_end;
            }
        }

        // Every surviving model of the unit where it would end, in model
        // order, on the one level its whole base stands on.
        let mut finals: Vec<Option<Footprint>> =
            moving.models.iter().map(Model::footprint).collect();
        for (model, points) in paths {
            if let Some(&end) = points.last() {
                let last = finals[*model as usize]
                    .as_mut()
                    .expect("listed models survive");
                last.center = end;
                last.elevation = one_level(last.base, end, terrain)
                    .ok_or(OrderError::NotOnOneLevel(id(*model)))?;
            }
        }
        let moved: Vec<ModelIndex> = paths.iter().map(|&(model, _)| model).collect();
        let final_of = |model: ModelIndex| finals[model as usize].expect("listed models survive");
        match mode {
            PathMode::Move => {
                for &model in &moved {
                    for &(enemy, footprint) in &enemies {
                        if final_of(model).within(footprint, KEEP_AWAY) {
                            return Err(OrderError::TooCloseToEnemy(id(model), enemy));
                        }
                    }
                }
            }
            PathMode::Charge(target) => {
                for &model in &moved {
                    for &(enemy, footprint) in &enemies {
                        if enemy.unit != target && final_of(model).within(footprint, REACH) {
                            return Err(OrderError::TooCloseToEnemy(id(model), enemy));
                        }
                    }
                }
                let reaches = moved.iter().any(|&model| {
                    enemies.iter().any(|&(enemy, footprint)| {
                        enemy.unit == target && final_of(model).within(footprint, REACH)
                    })
                });
                if !reaches {
                    return Err(OrderError::ChargeOutOfReach(target));
                }
            }
            PathMode::Withdraw => {
                for (model, footprint) in finals.iter().enumerate() {
                    let Some(footprint) = footprint else { continue };
                    for &(enemy, other) in &enemies {
                        if footprint.within(other, KEEP_AWAY) {
                            return Err(OrderError::TooCloseToEnemy(
                                id(model as ModelIndex),
                                enemy,
                            ));
                        }
                    }
                }
            }
        }

        for &model in &moved {
            if !battlefield.holds(final_of(model)) {
                return Err(OrderError::OffBattlefield(id(model)));
            }
        }
        for &model in &moved {
            let footprint = final_of(model);
            for (other, standing) in finals.iter().enumerate() {
                if let Some(standing) = standing
                    && other != model as usize
                    && footprint.overlaps(*standing)
                {
                    return Err(OrderError::Overlap(id(model), id(other as ModelIndex)));
                }
            }
            for (other, standing) in self.standing_models() {
                if other.unit != unit && footprint.overlaps(standing) {
                    return Err(OrderError::Overlap(id(model), other));
                }
            }
        }
        let standing: Vec<Footprint> = finals.into_iter().flatten().collect();
        if !unit_is_spread_legally(&standing) {
            return Err(OrderError::UnitSpread(unit));
        }
        Ok(())
    }

    /// Moves a unit's models along paths already checked, and reports it.
    fn move_unit(
        &mut self,
        unit: UnitId,
        paths: Vec<(ModelIndex, Vec<Position>)>,
        events: &mut Vec<Event>,
    ) {
        let terrain = self
            .battlefield
            .as_ref()
            .map_or(&[][..], Battlefield::terrain);
        let moving = &mut self.units[unit.0 as usize];
        let mut report = Vec::new();
        for (model, points) in paths {
            let Some(&end) = points.last() else {
                continue;
            };
            let model_state = &mut moving.models[model as usize];
            let start = model_state
                .position
                .expect("a placed unit's models have positions");
            model_state.position = Some(end);
            // The check found the whole base on one level, so the tallest
            // piece under it is that level.
            model_state.elevation = level_at(model_state.profile.base(), end, terrain);
            let mut path = Vec::with_capacity(points.len() + 1);
            path.push(start);
            path.extend(points);
            report.push((model, path));
        }
        if let Some(activation) = &mut self.activation {
            activation.moved = true;
        }
        events.push(Event::UnitMoved {
            unit,
            paths: report,
        });
    }

    /// Checks a placement by `player`, whose placement it is, without
    /// changing anything. Every model is checked against the battlefield
    /// edge and the zone, then against every base already placed and the
    /// earlier models of its own unit, then the unit's spread.
    fn check_placement(
        &self,
        player: Player,
        unit: UnitId,
        positions: &[Position],
    ) -> Result<(), OrderError> {
        let battlefield = self
            .battlefield
            .as_ref()
            .expect("a deploying match has a battlefield");
        let placing = self
            .unit(unit)
            .filter(|u| u.owner == player)
            .ok_or(OrderError::NotYourUnit(unit))?;
        if placing.placed {
            return Err(OrderError::UnitAlreadyPlaced(unit));
        }
        if positions.len() != placing.models.len() {
            return Err(OrderError::WrongModelCount(unit));
        }
        let id = |i: usize| ModelId {
            unit,
            model: i as u32,
        };
        let new: Vec<Footprint> = placing
            .models
            .iter()
            .zip(positions)
            .map(|(model, &p)| Footprint::new(p, model.profile.base()))
            .collect();
        let zone = battlefield.zone(player);
        for (i, &footprint) in new.iter().enumerate() {
            if !battlefield.holds(footprint) {
                return Err(OrderError::OffBattlefield(id(i)));
            }
            if !zone.contains(footprint) {
                return Err(OrderError::OutsideZone(id(i)));
            }
            if over_terrain(footprint.base, footprint.center, battlefield.terrain()) {
                return Err(OrderError::OverTerrain(id(i)));
            }
        }
        for (i, &footprint) in new.iter().enumerate() {
            for (j, &earlier) in new[..i].iter().enumerate() {
                if footprint.overlaps(earlier) {
                    return Err(OrderError::Overlap(id(i), id(j)));
                }
            }
            for (other, standing) in self.standing_models() {
                if footprint.overlaps(standing) {
                    return Err(OrderError::Overlap(id(i), other));
                }
            }
        }
        if !unit_is_spread_legally(&new) {
            return Err(OrderError::UnitSpread(unit));
        }
        Ok(())
    }

    /// Every model on the battlefield and its base. A destroyed unit's
    /// models are gone.
    fn standing_models(&self) -> impl Iterator<Item = (ModelId, Footprint)> + '_ {
        self.units.iter().filter(|u| !u.destroyed).flat_map(|u| {
            u.models.iter().enumerate().filter_map(move |(i, model)| {
                let id = ModelId {
                    unit: u.id,
                    model: i as u32,
                };
                model.footprint().map(|f| (id, f))
            })
        })
    }

    /// Places a unit, already checked, and moves deployment on: the other
    /// player places next if they have units left, otherwise the same
    /// player again; once every unit is placed, round 1 starts.
    fn place(
        &mut self,
        player: Player,
        unit: UnitId,
        positions: Vec<Position>,
        events: &mut Vec<Event>,
    ) {
        let placing = &mut self.units[unit.0 as usize];
        for (model, &position) in placing.models.iter_mut().zip(&positions) {
            model.position = Some(position);
        }
        placing.placed = true;
        events.push(Event::UnitPlaced { unit, positions });
        let has_unplaced = |p: Player| self.units.iter().any(|u| u.owner == p && !u.placed);
        self.placing = if has_unplaced(player.other()) {
            Some(player.other())
        } else if has_unplaced(player) {
            Some(player)
        } else {
            None
        };
        if self.placing.is_none() {
            events.push(Event::DeploymentEnded);
            self.start_first_round(events);
        }
    }

    fn start_first_round(&mut self, events: &mut Vec<Event>) {
        self.round = 1;
        events.push(Event::RoundStarted {
            round: 1,
            first_player: self.first_player,
        });
        self.start_turn(self.first_player, events);
    }

    fn is_eligible(&self, unit: UnitId) -> bool {
        self.result.is_none()
            && self.placing.is_none()
            && self
                .unit(unit)
                .is_some_and(|u| u.owner == self.turn && !u.destroyed && !u.activated_this_round)
    }

    /// The winner if a side has no units left, or `None` while both do.
    fn elimination(&self) -> Option<MatchResult> {
        let alive = |player| self.units.iter().any(|u| u.owner == player && !u.destroyed);
        match (alive(Player::A), alive(Player::B)) {
            (true, true) => None,
            (true, false) => Some(MatchResult {
                winner: Some(Player::A),
            }),
            (false, true) => Some(MatchResult {
                winner: Some(Player::B),
            }),
            (false, false) => Some(MatchResult { winner: None }),
        }
    }

    fn start_turn(&mut self, player: Player, events: &mut Vec<Event>) {
        self.turn = player;
        events.push(Event::TurnStarted { player });
        if self.eligible_units(player).is_empty() {
            self.pass(player, true, events);
        }
    }

    fn end_activation(&mut self, events: &mut Vec<Event>) {
        if let Some(Activation { unit, .. }) = self.activation.take() {
            events.push(Event::ActivationEnded { unit });
            self.previous_turn_passed = false;
            self.start_turn(self.turn.other(), events);
        }
    }

    fn pass(&mut self, player: Player, automatic: bool, events: &mut Vec<Event>) {
        events.push(Event::Passed { player, automatic });
        if self.previous_turn_passed {
            self.end_round(events);
        } else {
            self.previous_turn_passed = true;
            self.start_turn(player.other(), events);
        }
    }

    /// How many models of player A and of player B count toward
    /// `objective`: placed, not destroyed, and within the control range.
    fn models_counting(&self, objective: &Objective) -> [usize; 2] {
        let mut counts = [0, 0];
        for unit in self.units.iter().filter(|u| !u.destroyed) {
            let near = unit
                .models
                .iter()
                .filter(|m| m.health > 0)
                .filter_map(Model::footprint)
                .filter(|&f| objective.in_range(f))
                .count();
            counts[player_index(unit.owner)] += near;
        }
        counts
    }

    /// Who controls each objective, from where models stand now.
    fn control(&self) -> Vec<(ObjectiveId, Option<Player>)> {
        let Some(battlefield) = &self.battlefield else {
            return Vec::new();
        };
        battlefield
            .objectives()
            .iter()
            .enumerate()
            .map(|(i, objective)| {
                let [a, b] = self.models_counting(objective);
                (ObjectiveId(i as u32), controller(a, b))
            })
            .collect()
    }

    /// Scores the round that just ended: 1 point per objective controlled.
    fn score_round(&mut self, events: &mut Vec<Event>) {
        if self.battlefield.is_none() {
            return;
        }
        let control = self.control();
        for player in control.iter().filter_map(|&(_, p)| p) {
            self.scores[player_index(player)] += 1;
        }
        events.push(Event::RoundScored {
            round: self.round,
            control,
            scores: self.scores,
        });
    }

    fn end_round(&mut self, events: &mut Vec<Event>) {
        events.push(Event::RoundEnded { round: self.round });
        self.score_round(events);
        if self.round >= self.settings.rounds {
            let [a, b] = self.scores;
            let winner = controller(a as usize, b as usize);
            self.end_match(MatchResult { winner }, events);
            return;
        }
        self.round += 1;
        self.first_player = self.first_player.other();
        self.previous_turn_passed = false;
        for unit in &mut self.units {
            unit.activated_this_round = false;
            #[cfg(test)]
            {
                unit.test_actions_taken = 0;
            }
        }
        events.push(Event::RoundStarted {
            round: self.round,
            first_player: self.first_player,
        });
        self.start_turn(self.first_player, events);
    }

    fn end_match(&mut self, result: MatchResult, events: &mut Vec<Event>) {
        self.result = Some(result);
        events.push(Event::MatchEnded { result });
    }

    /// Every fully specified action a unit has, ignoring whether it may act
    /// now. Moves are not listed: see [`Match::can_move`].
    #[cfg(not(test))]
    fn unit_actions(&self, _unit: UnitId) -> Vec<Action> {
        Vec::new()
    }

    /// Carries out an action already checked.
    #[cfg(not(test))]
    fn carry_out(
        &mut self,
        unit: UnitId,
        action: Action,
        dice: &mut impl Dice,
        events: &mut Vec<Event>,
    ) {
        match action {
            Action::Move { paths } => self.move_unit(unit, paths, events),
            Action::Charge { target, paths } => self.charge(unit, target, paths, dice, events),
            Action::Fight { target } => self.fight(unit, target, dice, events),
            Action::Withdraw { paths } => self.withdraw(unit, paths, events),
            Action::Shoot { target } => self.shoot(unit, target, dice, events),
        }
    }

    /// Every fully specified action a unit has, ignoring whether it may act
    /// now. Moves are not listed: see [`Match::can_move`].
    #[cfg(test)]
    fn unit_actions(&self, unit: UnitId) -> Vec<Action> {
        let Some(u) = self.unit(unit) else {
            return Vec::new();
        };
        if u.destroyed || u.test_actions_taken >= u.test_budget.actions || !self.actions_left(unit)
        {
            return Vec::new();
        }
        let mut list = vec![Action::Test(TestAction::Step)];
        if u.test_budget.can_destroy {
            for target in self.units.iter().filter(|t| !t.destroyed) {
                list.push(Action::Test(TestAction::Destroy(target.id)));
                if target.id != unit {
                    list.push(Action::Test(TestAction::DestroyWithSelf(target.id)));
                }
            }
        }
        list
    }

    #[cfg(test)]
    fn carry_out(
        &mut self,
        unit: UnitId,
        action: Action,
        dice: &mut impl Dice,
        events: &mut Vec<Event>,
    ) {
        let test_action = match action {
            Action::Move { paths } => return self.move_unit(unit, paths, events),
            Action::Charge { target, paths } => {
                return self.charge(unit, target, paths, dice, events);
            }
            Action::Fight { target } => return self.fight(unit, target, dice, events),
            Action::Withdraw { paths } => return self.withdraw(unit, paths, events),
            Action::Shoot { target } => return self.shoot(unit, target, dice, events),
            Action::Test(test_action) => test_action,
        };
        self.units[unit.0 as usize].test_actions_taken += 1;
        let targets = match test_action {
            TestAction::Step => vec![],
            TestAction::Destroy(target) => vec![target],
            TestAction::DestroyWithSelf(target) => vec![target, unit],
        };
        for target in targets {
            self.units[target.0 as usize].destroyed = true;
            events.push(Event::UnitDestroyed { unit: target });
        }
    }
}

/// What the test action may do for one unit. Exists only in tests.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct TestBudget {
    /// Test actions the unit can take each round.
    actions: u32,
    /// Whether the unit may use the destroying forms.
    can_destroy: bool,
}

#[cfg(test)]
impl UnitSetup {
    /// A test unit with `actions` test actions per round.
    pub(crate) fn with_test_actions(owner: Player, actions: u32, can_destroy: bool) -> Self {
        Self {
            test_budget: TestBudget {
                actions,
                can_destroy,
            },
            ..Self::new(owner)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dice::ScriptedDice;

    const A: Player = Player::A;
    const B: Player = Player::B;
    const STEP: Action = Action::Test(TestAction::Step);

    fn destroy(unit: u32) -> Action {
        Action::Test(TestAction::Destroy(UnitId(unit)))
    }

    /// `a` units for player A, then `b` for player B, each with `budget`
    /// test actions per round and able to destroy.
    fn units(a: usize, b: usize, budget: u32) -> Vec<UnitSetup> {
        let mut list = vec![UnitSetup::with_test_actions(A, budget, true); a];
        list.extend(vec![UnitSetup::with_test_actions(B, budget, true); b]);
        list
    }

    fn rounds(n: u32) -> MatchSettings {
        MatchSettings { rounds: n }
    }

    /// A match in which `first` goes first in round 1.
    fn start(settings: MatchSettings, units: &[UnitSetup], first: Player) -> Match {
        let script = if first == A { [6, 1] } else { [1, 6] };
        Match::new(settings, units, &mut ScriptedDice::new(&script))
            .unwrap()
            .0
    }

    /// Applies an order that must succeed. No dice are available to it.
    fn ok(game: &mut Match, order: Order) -> Vec<Event> {
        game.apply(order.clone(), &mut ScriptedDice::new(&[]))
            .unwrap_or_else(|e| panic!("{order:?} rejected: {e}"))
    }

    /// Applies an order that must be rejected, and checks nothing changed.
    fn rejected(game: &mut Match, order: Order) -> OrderError {
        let before = game.clone();
        let err = game
            .apply(order, &mut ScriptedDice::new(&[]))
            .expect_err("order should be rejected");
        assert_eq!(*game, before, "a rejected order changed the match");
        err
    }

    fn act(player: Player, unit: u32, action: Action) -> Order {
        Order::Act {
            player,
            unit: UnitId(unit),
            action,
        }
    }

    fn step(player: Player, unit: u32) -> Order {
        act(player, unit, STEP)
    }

    fn end(player: Player) -> Order {
        Order::EndActivation { player }
    }

    fn pass(player: Player) -> Order {
        Order::Pass { player }
    }

    fn ids(list: &[u32]) -> Vec<UnitId> {
        list.iter().map(|&i| UnitId(i)).collect()
    }

    /// Each turn in `events` as (player, what they did): "act" for an
    /// activation, "pass" for a chosen pass, "auto" for an automatic one.
    fn turn_log(events: &[Event]) -> Vec<(Player, &'static str)> {
        let mut log = Vec::new();
        for pair in events.windows(2) {
            if let Event::TurnStarted { player } = pair[0] {
                let kind = match pair[1] {
                    Event::Passed {
                        automatic: true, ..
                    } => "auto",
                    Event::Passed { .. } => "pass",
                    _ => "act",
                };
                log.push((player, kind));
            }
        }
        log
    }

    // Requirement: Match setup is validated

    #[test]
    fn zero_rounds() {
        let mut dice = ScriptedDice::new(&[]);
        let err = Match::new(rounds(0), &units(1, 1, 1), &mut dice).unwrap_err();
        assert_eq!(err, SetupError::RoundCount(0));
        assert!(err.to_string().contains("round count"));
        assert_eq!(dice.rolls_made(), 0);
    }

    #[test]
    fn player_without_units() {
        let mut dice = ScriptedDice::new(&[]);
        let err = Match::new(rounds(5), &units(2, 0, 1), &mut dice).unwrap_err();
        assert_eq!(err, SetupError::NoUnits(B));
        assert!(err.to_string().contains("player B"));
        assert_eq!(dice.rolls_made(), 0);
    }

    // Requirement: First-player roll decides round 1 (with deployment) is
    // tested in `deployment_tests`.

    #[test]
    fn roll_without_a_battlefield_starts_round_1() {
        let mut dice = ScriptedDice::new(&[5, 3]);
        let (game, events) = Match::new(rounds(5), &units(1, 1, 1), &mut dice).unwrap();
        assert_eq!(game.turn(), Some(A));
        assert_eq!(game.placing(), None);
        assert!(game.units().iter().all(Unit::placed));
        assert_eq!(
            events,
            vec![
                Event::FirstPlayerRoll { a: 5, b: 3 },
                Event::RoundStarted {
                    round: 1,
                    first_player: A
                },
                Event::TurnStarted { player: A },
            ]
        );
        let mut game = game;
        let place = Order::Place {
            player: A,
            unit: UnitId(0),
            positions: vec![],
        };
        assert_eq!(rejected(&mut game, place), OrderError::OnlyDuringDeployment);
    }

    // Requirement: Eligible units

    #[test]
    fn unit_already_activated_this_round() {
        // A: X=0, Y=1. B: 2, 3.
        let mut game = start(rounds(5), &units(2, 2, 1), A);
        ok(&mut game, step(A, 0));
        ok(&mut game, step(B, 2));
        assert_eq!(game.turn(), Some(A));
        assert_eq!(
            rejected(&mut game, step(A, 0)),
            OrderError::UnitNotEligible(UnitId(0))
        );
    }

    // Scenario: Opponent's unit
    #[test]
    fn opponents_unit() {
        let mut game = start(rounds(5), &units(1, 1, 1), A);
        assert_eq!(
            rejected(&mut game, step(A, 1)),
            OrderError::UnitNotEligible(UnitId(1))
        );
    }

    #[test]
    fn destroyed_before_activating() {
        // A: X=0. B: Y=1, Z=2.
        let mut game = start(rounds(5), &units(1, 2, 1), A);
        let events = ok(&mut game, act(A, 0, destroy(1)));
        assert!(events.contains(&Event::UnitDestroyed { unit: UnitId(1) }));
        assert_eq!(game.turn(), Some(B));
        assert_eq!(
            rejected(&mut game, step(B, 1)),
            OrderError::UnitNotEligible(UnitId(1))
        );
    }

    #[test]
    fn eligible_again_next_round() {
        let mut game = start(rounds(5), &units(1, 1, 1), A);
        ok(&mut game, step(A, 0));
        // B's activation ends round 1 (both pass automatically); B goes
        // first in round 2.
        ok(&mut game, step(B, 1));
        assert_eq!((game.round(), game.turn()), (2, Some(B)));
        ok(&mut game, step(B, 1));
        assert_eq!(game.turn(), Some(A));
        assert_eq!(game.eligible_units(A), ids(&[0]));
    }

    // Requirement: Asking for options changes nothing

    #[test]
    fn repeated_questions() {
        let mut game = start(rounds(5), &units(2, 2, 2), A);
        ok(&mut game, step(A, 0));
        let before = game.clone();
        // The queries take no dice, so they cannot roll any.
        for _ in 0..10 {
            for player in [A, B] {
                let _ = game.eligible_units(player);
            }
            for unit in 0..4 {
                let _ = game.actions_for(UnitId(unit));
            }
        }
        assert_eq!(game, before);
    }

    // Requirement: A turn is one activation or one pass

    #[test]
    fn activating_takes_the_turn() {
        let mut game = start(rounds(5), &units(2, 2, 2), A);
        ok(&mut game, step(A, 0));
        assert_eq!(game.turn(), Some(A));
        let events = ok(&mut game, end(A));
        assert_eq!(
            events,
            vec![
                Event::ActivationEnded { unit: UnitId(0) },
                Event::TurnStarted { player: B },
            ]
        );
        assert_eq!(game.turn(), Some(B));
    }

    #[test]
    fn passing_takes_the_turn() {
        let mut game = start(rounds(5), &units(2, 2, 1), A);
        let events = ok(&mut game, pass(A));
        assert_eq!(
            events,
            vec![
                Event::Passed {
                    player: A,
                    automatic: false
                },
                Event::TurnStarted { player: B },
            ]
        );
        assert_eq!(game.turn(), Some(B));
        assert!(game.units().iter().all(|u| !u.activated_this_round()));
    }

    // Requirement: The first action activates a unit

    #[test]
    fn looking_commits_nothing() {
        // A: X=0, Y=1. B: 2, 3.
        let mut game = start(rounds(5), &units(2, 2, 1), A);
        assert!(!game.actions_for(UnitId(0)).is_empty());
        assert!(!game.actions_for(UnitId(1)).is_empty());
        let events = ok(&mut game, step(A, 1));
        assert_eq!(events[0], Event::UnitActivated { unit: UnitId(1) });
        assert!(game.unit(UnitId(1)).unwrap().activated_this_round());
        ok(&mut game, step(B, 2));
        assert_eq!(game.eligible_units(A), ids(&[0]));
    }

    // Requirement: One unit acts per activation

    #[test]
    fn switching_units_mid_activation() {
        let mut game = start(rounds(5), &units(2, 2, 2), A);
        ok(&mut game, step(A, 0));
        assert_eq!(
            rejected(&mut game, step(A, 1)),
            OrderError::ActivationInProgress(UnitId(0))
        );
        assert_eq!(game.active_unit(), Some(UnitId(0)));
    }

    #[test]
    fn passing_mid_activation() {
        let mut game = start(rounds(5), &units(2, 2, 2), A);
        ok(&mut game, step(A, 0));
        assert_eq!(
            rejected(&mut game, pass(A)),
            OrderError::ActivationInProgress(UnitId(0))
        );
        assert_eq!(game.active_unit(), Some(UnitId(0)));
    }

    // Requirement: Activation end

    #[test]
    fn player_ends_the_activation() {
        let mut game = start(rounds(5), &units(1, 1, 3), A);
        ok(&mut game, step(A, 0));
        assert!(!game.actions_for(UnitId(0)).is_empty());
        let events = ok(&mut game, end(A));
        assert_eq!(events[0], Event::ActivationEnded { unit: UnitId(0) });
        assert_eq!(game.active_unit(), None);
        assert_eq!(game.turn(), Some(B));
    }

    #[test]
    fn no_action_left() {
        let mut game = start(rounds(5), &units(1, 1, 1), A);
        let events = ok(&mut game, step(A, 0));
        assert_eq!(
            events,
            vec![
                Event::UnitActivated { unit: UnitId(0) },
                Event::ActionTaken {
                    unit: UnitId(0),
                    action: STEP
                },
                Event::ActivationEnded { unit: UnitId(0) },
                Event::TurnStarted { player: B },
            ]
        );
        assert_eq!(game.turn(), Some(B));
    }

    #[test]
    fn unit_destroyed_during_its_activation() {
        // A: X=0, 1. B: 2. X has actions left but destroys itself.
        let mut game = start(rounds(5), &units(2, 1, 3), A);
        let events = ok(&mut game, act(A, 0, destroy(0)));
        assert_eq!(
            events[2..],
            [
                Event::UnitDestroyed { unit: UnitId(0) },
                Event::ActivationEnded { unit: UnitId(0) },
                Event::TurnStarted { player: B },
            ]
        );
        assert_eq!(game.turn(), Some(B));
    }

    // Requirement: Turns alternate

    #[test]
    fn equal_sides() {
        // A: 0, 1. B: 2, 3.
        let mut game = start(rounds(5), &units(2, 2, 1), A);
        // Round 1's first turn started when the match was set up.
        let mut events = vec![Event::TurnStarted { player: A }];
        for (player, unit) in [(A, 0), (B, 2), (A, 1), (B, 3)] {
            events.extend(ok(&mut game, step(player, unit)));
        }
        let log = turn_log(&events);
        assert_eq!(log[..4], [(A, "act"), (B, "act"), (A, "act"), (B, "act")]);
        let activated: Vec<_> = events
            .iter()
            .filter(|e| matches!(e, Event::UnitActivated { .. }))
            .collect();
        assert_eq!(activated.len(), 4);
    }

    // Requirement: Orders out of turn are rejected

    // Scenario: Player B orders on player A's turn
    #[test]
    fn player_b_orders_on_player_as_turn() {
        let mut game = start(rounds(5), &units(1, 1, 1), A);
        assert_eq!(rejected(&mut game, pass(B)), OrderError::NotYourTurn(B));
        assert_eq!(game.turn(), Some(A));
    }

    // Requirement: Passing keeps units eligible

    #[test]
    fn pass_then_activate_later() {
        // A: X=0, Y=1. B: 2, 3.
        let mut game = start(rounds(5), &units(2, 2, 1), A);
        ok(&mut game, pass(A));
        ok(&mut game, step(B, 2));
        assert_eq!(game.turn(), Some(A));
        assert_eq!(game.eligible_units(A), ids(&[0, 1]));
    }

    // Requirement: Automatic pass

    #[test]
    fn uneven_sides() {
        // A: 0, 1, 2. B: 3 to 7.
        let mut game = start(rounds(5), &units(3, 5, 1), A);
        // Round 1's first turn started when the match was set up.
        let mut events = vec![Event::TurnStarted { player: A }];
        while game.round() == 1 {
            let player = game.turn().unwrap();
            let unit = game.eligible_units(player)[0];
            events.extend(ok(&mut game, step(player, unit.0)));
        }
        let log = turn_log(&events);
        assert_eq!(
            log[..12],
            [
                (A, "act"),
                (B, "act"),
                (A, "act"),
                (B, "act"),
                (A, "act"),
                (B, "act"),
                (A, "auto"),
                (B, "act"),
                (A, "auto"),
                (B, "act"),
                (A, "auto"),
                (B, "auto"),
            ]
        );
        let ended = events
            .iter()
            .position(|e| *e == Event::RoundEnded { round: 1 })
            .unwrap();
        assert_eq!(
            events[ended - 1],
            Event::Passed {
                player: B,
                automatic: true
            }
        );
    }

    // Requirement: Two passes in a row end the round

    #[test]
    fn both_players_pass_at_once() {
        let mut game = start(rounds(5), &units(2, 2, 1), A);
        ok(&mut game, pass(A));
        let events = ok(&mut game, pass(B));
        assert_eq!(
            events[..2],
            [
                Event::Passed {
                    player: B,
                    automatic: false
                },
                Event::RoundEnded { round: 1 },
            ]
        );
        assert_eq!(game.round(), 2);
        assert!(game.units().iter().all(|u| !u.activated_this_round()));
    }

    #[test]
    fn pass_after_an_activation_does_not_end_the_round() {
        // A: 0. B: 1, 2.
        let mut game = start(rounds(5), &units(1, 2, 1), A);
        ok(&mut game, pass(A));
        ok(&mut game, step(B, 1));
        let events = ok(&mut game, pass(A));
        assert!(!events.contains(&Event::RoundEnded { round: 1 }));
        assert_eq!((game.round(), game.turn()), (1, Some(B)));
    }

    #[test]
    fn last_unit_activates() {
        // A: 0. B: 1, 2.
        let mut game = start(rounds(5), &units(1, 2, 1), A);
        ok(&mut game, step(A, 0));
        let events = ok(&mut game, step(B, 1));
        assert_eq!(turn_log(&events), [(A, "auto")]);
        assert_eq!(game.turn(), Some(B));
        let events = ok(&mut game, step(B, 2));
        assert_eq!(
            events[2..8],
            [
                Event::ActivationEnded { unit: UnitId(2) },
                Event::TurnStarted { player: A },
                Event::Passed {
                    player: A,
                    automatic: true
                },
                Event::TurnStarted { player: B },
                Event::Passed {
                    player: B,
                    automatic: true
                },
                Event::RoundEnded { round: 1 },
            ]
        );
    }

    /// The current player passes until the round changes or the match ends.
    fn pass_round(game: &mut Match) -> Vec<Event> {
        let round = game.round();
        let mut events = Vec::new();
        while let Some(player) = game.turn() {
            if game.round() != round {
                break;
            }
            events.extend(ok(game, pass(player)));
        }
        events
    }

    /// Passes every round until the match ends.
    fn pass_to_the_end(game: &mut Match) -> Vec<Event> {
        let mut events = Vec::new();
        while game.turn().is_some() {
            events.extend(pass_round(game));
        }
        events
    }

    fn rounds_started(events: &[Event]) -> Vec<(u32, Player)> {
        events
            .iter()
            .filter_map(|e| match *e {
                Event::RoundStarted {
                    round,
                    first_player,
                } => Some((round, first_player)),
                _ => None,
            })
            .collect()
    }

    // Requirement: First player alternates each round

    #[test]
    fn five_round_alternation() {
        let mut game = start(rounds(5), &units(1, 1, 0), A);
        assert_eq!(game.first_player(), A);
        let events = pass_to_the_end(&mut game);
        assert_eq!(rounds_started(&events), [(2, B), (3, A), (4, B), (5, A)]);
    }

    #[test]
    fn alternation_ignores_how_the_round_ended() {
        let mut game = start(rounds(5), &units(1, 1, 1), A);
        ok(&mut game, step(A, 0));
        ok(&mut game, step(B, 1));
        assert_eq!((game.round(), game.first_player()), (2, B));
        ok(&mut game, pass(B));
        let events = ok(&mut game, pass(A));
        assert_eq!(rounds_started(&events), [(3, A)]);
        assert_eq!(game.turn(), Some(A));
    }

    // Requirement: Round end is reported

    #[test]
    fn report_between_rounds() {
        let mut game = start(rounds(5), &units(1, 1, 1), A);
        pass_round(&mut game);
        let events = pass_round(&mut game);
        assert!(events.windows(2).any(|pair| pair
            == [
                Event::RoundEnded { round: 2 },
                Event::RoundStarted {
                    round: 3,
                    first_player: A
                }
            ]));
    }

    #[test]
    fn report_before_the_match_ends() {
        let mut game = start(rounds(5), &units(1, 1, 1), A);
        let events = pass_to_the_end(&mut game);
        assert_eq!(
            events[events.len() - 2..],
            [
                Event::RoundEnded { round: 5 },
                Event::MatchEnded {
                    result: MatchResult { winner: None }
                },
            ]
        );
    }

    // Requirement: Fixed number of rounds

    #[test]
    fn last_round_ends_the_match() {
        let mut game = start(rounds(5), &units(2, 2, 1), A);
        let events = pass_to_the_end(&mut game);
        assert_eq!(game.round(), 5);
        assert_eq!(game.turn(), None);
        assert!(game.result().is_some());
        assert!(!rounds_started(&events).iter().any(|&(r, _)| r == 6));
    }

    #[test]
    fn one_round_match() {
        let mut game = start(rounds(1), &units(1, 1, 1), A);
        ok(&mut game, pass(A));
        let events = ok(&mut game, pass(B));
        assert_eq!(
            events[1..],
            [
                Event::RoundEnded { round: 1 },
                Event::MatchEnded {
                    result: MatchResult { winner: None }
                },
            ]
        );
        assert_eq!(game.round(), 1);
    }

    // Requirement: Higher score wins at match end is tested in
    // `objective_tests`, which replaces "Match end without a winner".

    // Requirement: A side with no units left loses

    #[test]
    fn last_unit_destroyed_mid_round() {
        // A: X=0 can destroy. B: 1 and 2 cannot act.
        let setup = [
            UnitSetup::with_test_actions(A, 3, true),
            UnitSetup::with_test_actions(B, 0, false),
            UnitSetup::with_test_actions(B, 0, false),
        ];
        let mut game = start(rounds(5), &setup, A);
        ok(&mut game, act(A, 0, destroy(2)));
        ok(&mut game, end(A));
        pass_round(&mut game);
        pass_round(&mut game);
        assert_eq!((game.round(), game.turn()), (3, Some(A)));
        let events = ok(&mut game, act(A, 0, destroy(1)));
        assert!(!events.contains(&Event::RoundEnded { round: 3 }));
        assert_eq!(
            events[events.len() - 3..],
            [
                Event::UnitDestroyed { unit: UnitId(1) },
                Event::ActivationEnded { unit: UnitId(0) },
                Event::MatchEnded {
                    result: MatchResult { winner: Some(A) }
                },
            ]
        );
        assert_eq!(game.result(), Some(MatchResult { winner: Some(A) }));
        assert_eq!(game.turn(), None);
    }

    #[test]
    fn both_sides_wiped_out_together() {
        let mut game = start(rounds(5), &units(1, 1, 1), A);
        let blast = Action::Test(TestAction::DestroyWithSelf(UnitId(1)));
        let events = ok(&mut game, act(A, 0, blast));
        assert!(events.contains(&Event::UnitDestroyed { unit: UnitId(0) }));
        assert!(events.contains(&Event::UnitDestroyed { unit: UnitId(1) }));
        assert_eq!(
            events.last(),
            Some(&Event::MatchEnded {
                result: MatchResult { winner: None }
            })
        );
        assert_eq!(game.result(), Some(MatchResult { winner: None }));
    }

    // Requirement: No orders after the match ends

    #[test]
    fn pass_after_the_end() {
        let mut game = start(rounds(1), &units(1, 1, 1), A);
        pass_to_the_end(&mut game);
        let result = game.result();
        assert!(result.is_some());
        for player in [A, B] {
            assert_eq!(rejected(&mut game, pass(player)), OrderError::MatchOver);
        }
        assert_eq!(game.result(), result);
    }
}
