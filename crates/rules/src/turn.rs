//! Running a match as rounds of alternating unit activations (spec:
//! `turn-sequence`).
//!
//! A [`Match`] is a state machine. It is created with [`Match::new`], which
//! makes the first-player roll and starts round 1. Later state changes will
//! come only through validated orders (ADR 0011).

use std::fmt;

use crate::dice::Dice;

/// The number of rounds in a match unless its settings say otherwise.
///
/// Moves into match data when scenario data exists.
pub const DEFAULT_ROUNDS: u32 = 5;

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnitSetup {
    /// The player the unit belongs to.
    pub owner: Player,
    #[cfg(test)]
    test_budget: TestBudget,
}

impl UnitSetup {
    /// A unit belonging to `owner`.
    pub fn new(owner: Player) -> Self {
        Self {
            owner,
            #[cfg(test)]
            test_budget: TestBudget::default(),
        }
    }
}

/// A unit in a match.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Unit {
    id: UnitId,
    owner: Player,
    destroyed: bool,
    activated_this_round: bool,
    #[cfg(test)]
    test_budget: TestBudget,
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

/// Something that happened in a match, in the order it happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Event {
    /// One attempt at the first-player roll: each player's die.
    FirstPlayerRoll { a: u8, b: u8 },
    /// A round started, and `first_player` takes its first turn.
    RoundStarted { round: u32, first_player: Player },
    /// A player's turn started.
    TurnStarted { player: Player },
}

/// A match in progress or finished.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Match {
    settings: MatchSettings,
    units: Vec<Unit>,
    round: u32,
    first_player: Player,
    turn: Player,
}

impl Match {
    /// Sets up a match: validates the settings and units, makes the
    /// first-player roll with `dice` and starts round 1.
    ///
    /// Returns the match, waiting for the first player's order, and the
    /// events so far. Unit ids are positions in `units`.
    pub fn new(
        settings: MatchSettings,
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
                destroyed: false,
                activated_this_round: false,
                #[cfg(test)]
                test_budget: setup.test_budget,
            })
            .collect();
        let mut game = Self {
            settings,
            units,
            round: 1,
            first_player,
            turn: first_player,
        };
        events.push(Event::RoundStarted {
            round: 1,
            first_player,
        });
        game.start_turn(first_player, &mut events);
        Ok((game, events))
    }

    /// The match settings.
    pub fn settings(&self) -> MatchSettings {
        self.settings
    }

    /// The current round, counting from 1.
    pub fn round(&self) -> u32 {
        self.round
    }

    /// The player who took the first turn of the current round.
    pub fn first_player(&self) -> Player {
        self.first_player
    }

    /// Whose turn it is.
    pub fn turn(&self) -> Player {
        self.turn
    }

    /// Every unit in the match, in id order.
    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    /// The unit with this id, if there is one.
    pub fn unit(&self, id: UnitId) -> Option<&Unit> {
        self.units.get(id.0 as usize)
    }

    fn start_turn(&mut self, player: Player, events: &mut Vec<Event>) {
        self.turn = player;
        events.push(Event::TurnStarted { player });
    }
}

/// What the test action may do for one unit. Exists only in tests.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct TestBudget {
    /// Test actions the unit can still take this round.
    actions: u32,
    /// Whether the unit may use the `Destroy` form.
    can_destroy: bool,
}

#[cfg(test)]
impl UnitSetup {
    /// A test unit with `actions` test actions per round.
    pub(crate) fn with_test_actions(owner: Player, actions: u32, can_destroy: bool) -> Self {
        Self {
            owner,
            test_budget: TestBudget {
                actions,
                can_destroy,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dice::ScriptedDice;

    fn units(a: usize, b: usize) -> Vec<UnitSetup> {
        let mut list = vec![UnitSetup::with_test_actions(Player::A, 2, true); a];
        list.extend(vec![UnitSetup::with_test_actions(Player::B, 2, true); b]);
        list
    }

    fn rounds(n: u32) -> MatchSettings {
        MatchSettings { rounds: n }
    }

    // Requirement: Match setup is validated

    #[test]
    fn zero_rounds() {
        let mut dice = ScriptedDice::new(&[]);
        let err = Match::new(rounds(0), &units(1, 1), &mut dice).unwrap_err();
        assert_eq!(err, SetupError::RoundCount(0));
        assert!(err.to_string().contains("round count"));
        assert_eq!(dice.rolls_made(), 0);
    }

    #[test]
    fn player_without_units() {
        let mut dice = ScriptedDice::new(&[]);
        let err = Match::new(rounds(5), &units(2, 0), &mut dice).unwrap_err();
        assert_eq!(err, SetupError::NoUnits(Player::B));
        assert!(err.to_string().contains("player B"));
        assert_eq!(dice.rolls_made(), 0);
    }

    // Requirement: First-player roll decides round 1

    #[test]
    fn higher_roll_goes_first() {
        let mut dice = ScriptedDice::new(&[5, 3]);
        let (game, events) = Match::new(rounds(5), &units(1, 1), &mut dice).unwrap();
        assert_eq!(game.turn(), Player::A);
        assert_eq!(game.first_player(), Player::A);
        assert_eq!(
            events,
            vec![
                Event::FirstPlayerRoll { a: 5, b: 3 },
                Event::RoundStarted {
                    round: 1,
                    first_player: Player::A
                },
                Event::TurnStarted { player: Player::A },
            ]
        );
    }

    #[test]
    fn tie_is_rolled_again() {
        let mut dice = ScriptedDice::new(&[4, 4, 2, 6]);
        let (game, events) = Match::new(rounds(5), &units(1, 1), &mut dice).unwrap();
        assert_eq!(game.turn(), Player::B);
        assert_eq!(dice.rolls_made(), 4);
        assert_eq!(
            events[..2],
            [
                Event::FirstPlayerRoll { a: 4, b: 4 },
                Event::FirstPlayerRoll { a: 2, b: 6 },
            ]
        );
    }

    #[test]
    fn natural_6_against_natural_1() {
        let mut dice = ScriptedDice::new(&[1, 6]);
        let (game, _) = Match::new(rounds(5), &units(1, 1), &mut dice).unwrap();
        assert_eq!(game.turn(), Player::B);
        assert_eq!(game.round(), 1);
    }
}
