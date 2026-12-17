//! A throwaway random-order player, used only as a test tool (design.md of
//! `add-turn-sequence`). It is not the AI opponent.
//!
//! On its turn it picks uniformly among every legal order, using its own
//! dice so its choices never shift the match's rolls. The property test
//! plays thousands of random matches and checks the turn rules after every
//! order; the replay test checks a match replays from its seed and orders.

use std::collections::BTreeSet;

use super::*;
use crate::dice::{Dice, SeededDice};

/// Picks uniformly among the legal orders of the player whose turn it is.
struct RandomPlayer {
    dice: SeededDice,
}

impl RandomPlayer {
    fn new(seed: u64) -> Self {
        Self {
            dice: SeededDice::new(seed),
        }
    }

    /// Every order the player whose turn it is could give now, built from
    /// the same queries a person would see.
    fn legal_orders(game: &Match) -> Vec<Order> {
        let Some(player) = game.turn() else {
            return Vec::new();
        };
        let units = match game.active_unit() {
            Some(unit) => vec![unit],
            None => game.eligible_units(player),
        };
        let mut orders = Vec::new();
        for unit in units {
            for action in game.actions_for(unit) {
                orders.push(Order::Act {
                    player,
                    unit,
                    action,
                });
            }
        }
        orders.push(match game.active_unit() {
            Some(_) => Order::EndActivation { player },
            None => Order::Pass { player },
        });
        orders
    }

    fn choose(&mut self, game: &Match) -> Option<Order> {
        let orders = Self::legal_orders(game);
        if orders.is_empty() {
            return None;
        }
        Some(orders[pick(&mut self.dice, orders.len())])
    }
}

/// A uniform whole number from 0 to `n - 1`, built from d6 rolls read as
/// base-6 digits, rejecting the top of the range that would bias it.
fn pick(dice: &mut impl Dice, n: usize) -> usize {
    assert!(n > 0, "nothing to pick from");
    let n = n as u64;
    if n == 1 {
        return 0;
    }
    let mut span = 1u64;
    while span < n {
        span *= 6;
    }
    let limit = span - span % n;
    loop {
        let mut value = 0u64;
        let mut size = 1u64;
        while size < span {
            value = value * 6 + u64::from(dice.roll_d6() - 1);
            size *= 6;
        }
        if value < limit {
            return (value % n) as usize;
        }
    }
}

/// Everything needed to replay a match, and what it produced.
struct Record {
    settings: MatchSettings,
    units: Vec<UnitSetup>,
    seed: u64,
    orders: Vec<Order>,
    events: Vec<Event>,
    end: Match,
}

/// Checks the turn rules over a match's events as they arrive.
struct Checker {
    unit_count: u32,
    activated_this_round: BTreeSet<UnitId>,
    destroyed: BTreeSet<UnitId>,
    turns_this_round: u32,
}

impl Checker {
    fn new(unit_count: usize) -> Self {
        Self {
            unit_count: unit_count as u32,
            activated_this_round: BTreeSet::new(),
            destroyed: BTreeSet::new(),
            turns_this_round: 0,
        }
    }

    fn check(&mut self, events: &[Event], context: &str) {
        for event in events {
            match *event {
                Event::RoundStarted { .. } => {
                    self.activated_this_round.clear();
                    self.turns_this_round = 0;
                }
                Event::TurnStarted { .. } => {
                    self.turns_this_round += 1;
                    let bound = 2 * self.unit_count + 2;
                    assert!(
                        self.turns_this_round <= bound,
                        "{context}: a round took more than {bound} turns"
                    );
                }
                Event::UnitActivated { unit } => {
                    assert!(
                        self.activated_this_round.insert(unit),
                        "{context}: {unit} activated twice in a round"
                    );
                    assert!(
                        !self.destroyed.contains(&unit),
                        "{context}: destroyed {unit} activated"
                    );
                }
                Event::UnitDestroyed { unit } => {
                    self.destroyed.insert(unit);
                }
                _ => {}
            }
        }
    }
}

/// Plays one match to its end with random orders, checking the rules after
/// every order.
fn play(settings: MatchSettings, units: Vec<UnitSetup>, seed: u64, player_seed: u64) -> Record {
    const MAX_ORDERS: usize = 10_000;
    let context = format!("seed {seed}");
    let mut dice = SeededDice::new(seed);
    let (mut game, mut events) = Match::new(settings, &units, &mut dice).unwrap();
    let mut checker = Checker::new(units.len());
    checker.check(&events, &context);
    let mut player = RandomPlayer::new(player_seed);
    let mut orders = Vec::new();
    while let Some(order) = player.choose(&game) {
        assert!(
            orders.len() < MAX_ORDERS,
            "{context}: the match did not end after {MAX_ORDERS} orders"
        );
        let new_events = game
            .apply(order, &mut dice)
            .unwrap_or_else(|e| panic!("{context}: legal order {order:?} rejected: {e}"));
        checker.check(&new_events, &context);
        orders.push(order);
        events.extend(new_events);
    }
    assert!(game.result().is_some(), "{context}: no legal order left");
    Record {
        settings,
        units,
        seed,
        orders,
        events,
        end: game,
    }
}

/// Plays a recorded match again from its setup, seed and orders.
fn replay(record: &Record) -> (Match, Vec<Event>) {
    let mut dice = SeededDice::new(record.seed);
    let (mut game, mut events) = Match::new(record.settings, &record.units, &mut dice).unwrap();
    for &order in &record.orders {
        events.extend(game.apply(order, &mut dice).unwrap());
    }
    (game, events)
}

/// A random setup: 1 to 6 rounds and 1 to 8 units a side, each with 0 to 3
/// test actions, a quarter of them able to destroy.
fn random_setup(dice: &mut impl Dice) -> (MatchSettings, Vec<UnitSetup>) {
    let settings = MatchSettings {
        rounds: 1 + pick(dice, 6) as u32,
    };
    let mut units = Vec::new();
    for owner in [Player::A, Player::B] {
        for _ in 0..1 + pick(dice, 8) {
            let actions = pick(dice, 4) as u32;
            let can_destroy = pick(dice, 4) == 0;
            units.push(UnitSetup::with_test_actions(owner, actions, can_destroy));
        }
    }
    (settings, units)
}

#[test]
fn pick_is_in_range_and_reaches_every_value() {
    let mut dice = SeededDice::new(3);
    for n in [1, 2, 5, 6, 7, 36, 37] {
        let mut seen = vec![false; n];
        for _ in 0..2_000 {
            seen[pick(&mut dice, n)] = true;
        }
        assert!(seen.iter().all(|&s| s), "pick({n}) missed a value");
    }
}

#[test]
fn random_matches_follow_the_turn_rules() {
    let mut setup_dice = SeededDice::new(20_261_216);
    let mut by_winner = [0u32; 3];
    for seed in 1..=2_000u64 {
        let (settings, units) = random_setup(&mut setup_dice);
        let record = play(settings, units, seed, seed + 1_000_000);
        let (end, events) = replay(&record);
        assert_eq!(events, record.events, "seed {seed}: replay differs");
        assert_eq!(end, record.end, "seed {seed}: replay ends differently");
        by_winner[match record.end.result().unwrap().winner {
            Some(Player::A) => 0,
            Some(Player::B) => 1,
            None => 2,
        }] += 1;
    }
    // The random setups reach every kind of ending.
    assert!(by_winner.iter().all(|&n| n > 0), "endings: {by_winner:?}");
}

// Requirement: Matches replay from seed and orders

#[test]
fn replay_a_whole_match() {
    let settings = MatchSettings { rounds: 5 };
    let mut units = vec![UnitSetup::with_test_actions(Player::A, 2, false); 4];
    units.extend(vec![UnitSetup::with_test_actions(Player::B, 2, false); 4]);
    let record = play(settings, units, 42, 7);
    assert_eq!(record.end.round(), 5);
    assert!(matches!(record.events[0], Event::FirstPlayerRoll { .. }));

    let (end, events) = replay(&record);
    assert_eq!(events, record.events);
    assert_eq!(end, record.end);
}
