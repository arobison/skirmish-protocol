//! Scenario tests for the move action (spec: `movement`) and the two-action
//! budget (spec: `turn-sequence`).
//!
//! Each test builds a match on an open 60 m by 44 m battlefield and stands
//! models exactly where its scenario says, then gives orders.

use super::*;
use crate::army::Army;
use crate::battlefield::{Tenths, Zone};
use crate::dice::ScriptedDice;

const A: Player = Player::A;
const B: Player = Player::B;

/// A model with a 1 m base and this Move, in tenths.
fn model_with_move(move_tenths: i32) -> ModelProfile {
    ModelProfile::new(
        4,
        4,
        None,
        1,
        Tenths(10),
        Tenths(move_tenths),
        Tenths(20),
        vec![],
    )
    .unwrap()
}

/// One unit to stand on the battlefield: its owner, its models' Move in
/// tenths, and where each model stands, in tenths.
struct Spot {
    owner: Player,
    move_tenths: i32,
    at: Vec<(i32, i32)>,
}

fn unit(owner: Player, move_tenths: i32, at: &[(i32, i32)]) -> Spot {
    Spot {
        owner,
        move_tenths,
        at: at.to_vec(),
    }
}

/// A match in round 1, player A's turn, with every unit standing where
/// `spots` says. Unit ids follow `spots`; each player needs a unit.
fn standing(spots: &[Spot]) -> Match {
    let field = Battlefield::new(
        "Open Field",
        Tenths::meters(60),
        Tenths::meters(44),
        Zone::new(Position::new(0, 0), Position::new(600, 120)),
        Zone::new(Position::new(0, 320), Position::new(600, 440)),
    )
    .unwrap();
    let setups: Vec<UnitSetup> = spots
        .iter()
        .enumerate()
        .map(|(i, spot)| {
            let models = vec![model_with_move(spot.move_tenths); spot.at.len()];
            let profile = UnitProfile::new(format!("Unit {i}"), models).unwrap();
            UnitSetup::from_profile(spot.owner, &profile)
        })
        .collect();
    let (mut game, _) = Match::setup(
        MatchSettings::default(),
        Some(&field),
        &setups,
        &mut ScriptedDice::new(&[6, 1]),
    )
    .unwrap();
    // Stand the models directly: deployment zones would keep the two
    // sides apart.
    for (u, spot) in game.units.iter_mut().zip(spots) {
        for (m, &(x, y)) in u.models.iter_mut().zip(&spot.at) {
            m.position = Some(Position::new(x, y));
        }
        u.placed = true;
    }
    game.placing = None;
    game.start_first_round(&mut Vec::new());
    assert_eq!(game.turn(), Some(A));
    game
}

/// A move order for `unit` of player `player`: each model with the points
/// of its path, in tenths.
fn move_order(player: Player, unit: u32, paths: &[(u32, &[(i32, i32)])]) -> Order {
    let paths = paths
        .iter()
        .map(|&(model, points)| {
            let points = points.iter().map(|&(x, y)| Position::new(x, y)).collect();
            (model, points)
        })
        .collect();
    Order::Act {
        player,
        unit: UnitId(unit),
        action: Action::Move { paths },
    }
}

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

fn model(unit: u32, model: u32) -> ModelId {
    ModelId {
        unit: UnitId(unit),
        model,
    }
}

fn position(game: &Match, unit: u32, model: usize) -> Position {
    game.unit(UnitId(unit)).unwrap().models()[model]
        .position()
        .unwrap()
}

/// Player B's unit far away, so it never matters to the move tested.
fn far_enemy() -> Spot {
    unit(B, 60, &[(300, 400)])
}

// Requirement: A move action moves some or all of a unit's models

#[test]
fn move_part_of_a_unit() {
    let line = [(100, 100), (115, 100), (130, 100), (145, 100), (160, 100)];
    let mut game = standing(&[unit(A, 60, &line), far_enemy()]);
    ok(
        &mut game,
        move_order(A, 0, &[(0, &[(100, 120)]), (1, &[(115, 120)])]),
    );
    assert_eq!(position(&game, 0, 0), Position::new(100, 120));
    assert_eq!(position(&game, 0, 1), Position::new(115, 120));
    for (i, &(x, y)) in line.iter().enumerate().skip(2) {
        assert_eq!(position(&game, 0, i), Position::new(x, y));
    }
}

#[test]
fn move_that_moves_nothing() {
    let mut game = standing(&[unit(A, 60, &[(100, 100), (115, 100)]), far_enemy()]);
    let err = rejected(&mut game, move_order(A, 0, &[]));
    assert_eq!(err, OrderError::NothingMoves(UnitId(0)));
    assert!(err.to_string().contains("unit 0"));
    let in_place = move_order(A, 0, &[(0, &[(100, 100)]), (1, &[])]);
    assert_eq!(
        rejected(&mut game, in_place),
        OrderError::NothingMoves(UnitId(0))
    );
    // No action was used: the unit has not activated, and can still take
    // two actions.
    assert_eq!(game.active_unit(), None);
    assert!(!game.unit(UnitId(0)).unwrap().activated_this_round());
    ok(&mut game, move_order(A, 0, &[(0, &[(100, 110)])]));
    ok(&mut game, move_order(A, 0, &[(0, &[(100, 120)])]));
    assert_eq!(game.turn(), Some(B));
}

#[test]
fn models_named_must_be_the_units_and_once_each() {
    let mut game = standing(&[unit(A, 60, &[(100, 100), (115, 100)]), far_enemy()]);
    assert_eq!(
        rejected(&mut game, move_order(A, 0, &[(2, &[(100, 110)])])),
        OrderError::NoSuchModel(model(0, 2))
    );
    assert_eq!(
        rejected(
            &mut game,
            move_order(A, 0, &[(0, &[(100, 110)]), (0, &[(100, 120)])])
        ),
        OrderError::ModelListedTwice(model(0, 0))
    );
}

// Requirement: Path length

#[test]
fn exactly_the_full_move() {
    let mut game = standing(&[unit(A, 60, &[(100, 100)]), far_enemy()]);
    ok(
        &mut game,
        move_order(A, 0, &[(0, &[(130, 140), (140, 140)])]),
    );
    assert_eq!(position(&game, 0, 0), Position::new(140, 140));
    assert_eq!(
        path_length(
            Position::new(100, 100),
            &[Position::new(130, 140), Position::new(140, 140)]
        ),
        60
    );
}

#[test]
fn one_tenth_too_far() {
    let mut game = standing(&[unit(A, 60, &[(100, 100)]), far_enemy()]);
    let err = rejected(&mut game, move_order(A, 0, &[(0, &[(161, 100)])]));
    assert_eq!(err, OrderError::PathTooLong(model(0, 0)));
    assert!(err.to_string().contains("unit 0 model 0"));
}

#[test]
fn diagonal_leg_rounds_up() {
    let mut game = standing(&[unit(A, 14, &[(100, 100)]), far_enemy()]);
    assert_eq!(
        path_length(Position::new(100, 100), &[Position::new(110, 110)]),
        15
    );
    assert_eq!(
        rejected(&mut game, move_order(A, 0, &[(0, &[(110, 110)])])),
        OrderError::PathTooLong(model(0, 0))
    );
}

// Requirement: Paths cross friends but not enemies

#[test]
fn through_a_friendly_model() {
    let mut game = standing(&[
        unit(A, 60, &[(100, 100)]),
        unit(A, 60, &[(120, 100)]),
        far_enemy(),
    ]);
    ok(&mut game, move_order(A, 0, &[(0, &[(140, 100)])]));
    assert_eq!(position(&game, 0, 0), Position::new(140, 100));
}

#[test]
fn through_an_enemy_model() {
    let mut game = standing(&[unit(A, 60, &[(100, 100)]), unit(B, 60, &[(120, 100)])]);
    let err = rejected(&mut game, move_order(A, 0, &[(0, &[(160, 100)])]));
    assert_eq!(err, OrderError::CrossesEnemy(model(0, 0), model(1, 0)));
    let shown = err.to_string();
    assert!(shown.contains("unit 0 model 0") && shown.contains("unit 1 model 0"));
}

#[test]
fn around_an_enemy_model() {
    let mut game = standing(&[unit(A, 80, &[(100, 100)]), unit(B, 60, &[(120, 100)])]);
    ok(
        &mut game,
        move_order(A, 0, &[(0, &[(100, 110), (160, 110)])]),
    );
    assert_eq!(position(&game, 0, 0), Position::new(160, 110));
}

// Requirement: Moves keep 1 m from enemies

#[test]
fn ending_exactly_1_m_away() {
    let mut game = standing(&[unit(A, 60, &[(140, 100)]), unit(B, 60, &[(200, 100)])]);
    assert_eq!(
        rejected(&mut game, move_order(A, 0, &[(0, &[(180, 100)])])),
        OrderError::TooCloseToEnemy(model(0, 0), model(1, 0))
    );
}

#[test]
fn ending_1_1_m_away() {
    let mut game = standing(&[unit(A, 60, &[(140, 100)]), unit(B, 60, &[(200, 100)])]);
    ok(&mut game, move_order(A, 0, &[(0, &[(179, 100)])]));
    assert_eq!(position(&game, 0, 0), Position::new(179, 100));
}

// Requirement: Battlefield rules hold after a move

#[test]
fn move_breaks_unit_spread() {
    let mut game = standing(&[unit(A, 60, &[(100, 100), (110, 100)]), far_enemy()]);
    let err = rejected(&mut game, move_order(A, 0, &[(1, &[(160, 100)])]));
    assert_eq!(err, OrderError::UnitSpread(UnitId(0)));
    assert!(err.to_string().contains("unit 0"));
}

#[test]
fn ending_on_a_friendly_model() {
    let mut game = standing(&[
        unit(A, 60, &[(100, 100)]),
        unit(A, 60, &[(140, 100)]),
        far_enemy(),
    ]);
    let err = rejected(&mut game, move_order(A, 0, &[(0, &[(145, 100)])]));
    assert_eq!(err, OrderError::Overlap(model(0, 0), model(1, 0)));
    // Overlapping a model of its own unit is rejected too.
    let mut game = standing(&[unit(A, 60, &[(100, 100), (115, 100)]), far_enemy()]);
    assert_eq!(
        rejected(&mut game, move_order(A, 0, &[(0, &[(110, 100)])])),
        OrderError::Overlap(model(0, 0), model(0, 1))
    );
}

#[test]
fn ending_off_the_battlefield() {
    let mut game = standing(&[unit(A, 60, &[(100, 40)]), far_enemy()]);
    assert_eq!(
        rejected(&mut game, move_order(A, 0, &[(0, &[(100, 4)])])),
        OrderError::OffBattlefield(model(0, 0))
    );
}

// Requirement: Moves are reported

#[test]
fn report_of_a_two_leg_move() {
    let mut game = standing(&[unit(A, 60, &[(100, 100)]), far_enemy()]);
    let events = ok(
        &mut game,
        move_order(A, 0, &[(0, &[(130, 140), (140, 140)])]),
    );
    let path = vec![
        Position::new(100, 100),
        Position::new(130, 140),
        Position::new(140, 140),
    ];
    assert!(events.contains(&Event::UnitMoved {
        unit: UnitId(0),
        paths: vec![(0, path)],
    }));
}

// Requirement: The match remembers moving in this activation

#[test]
fn moved_then_asked() {
    let mut game = standing(&[unit(A, 60, &[(100, 100)]), far_enemy()]);
    assert!(!game.has_moved_this_activation(UnitId(0)));
    ok(&mut game, move_order(A, 0, &[(0, &[(100, 120)])]));
    assert!(game.has_moved_this_activation(UnitId(0)));
    assert!(!game.has_moved_this_activation(UnitId(1)));
}

#[test]
fn new_activation_next_round() {
    let mut game = standing(&[unit(A, 60, &[(100, 100)]), far_enemy()]);
    ok(&mut game, move_order(A, 0, &[(0, &[(100, 120)])]));
    ok(&mut game, Order::EndActivation { player: A });
    assert!(!game.has_moved_this_activation(UnitId(0)));
    // Player B passes and player A has no unit left, so round 1 ends.
    ok(&mut game, Order::Pass { player: B });
    assert_eq!(game.round(), 2);
    // Player B goes first in round 2 and passes; unit X may act again.
    ok(&mut game, Order::Pass { player: B });
    assert_eq!(game.turn(), Some(A));
    assert!(game.can_move(UnitId(0)));
    assert!(!game.has_moved_this_activation(UnitId(0)));
    // Unit X activates with an action that is not a move: still no.
    game.units[0].test_budget.actions = 1;
    let step = Order::Act {
        player: A,
        unit: UnitId(0),
        action: Action::Test(TestAction::Step),
    };
    ok(&mut game, step);
    assert_eq!(game.active_unit(), Some(UnitId(0)));
    assert!(!game.has_moved_this_activation(UnitId(0)));
}

// Requirement: Two actions per activation

#[test]
fn move_twice() {
    let mut game = standing(&[unit(A, 60, &[(100, 100)]), far_enemy()]);
    let first = ok(&mut game, move_order(A, 0, &[(0, &[(100, 160)])]));
    assert!(!first.contains(&Event::ActivationEnded { unit: UnitId(0) }));
    assert_eq!(game.active_unit(), Some(UnitId(0)));
    let second = ok(&mut game, move_order(A, 0, &[(0, &[(100, 220)])]));
    assert_eq!(position(&game, 0, 0), Position::new(100, 220));
    let moves = [&first, &second]
        .iter()
        .flat_map(|events| events.iter())
        .filter(|e| matches!(e, Event::UnitMoved { .. }))
        .count();
    assert_eq!(moves, 2);
    assert_eq!(
        second[second.len() - 2..],
        [
            Event::ActivationEnded { unit: UnitId(0) },
            Event::TurnStarted { player: B },
        ]
    );
    assert_eq!(game.turn(), Some(B));
    assert!(!game.can_move(UnitId(0)));
}

#[test]
fn one_action_then_end() {
    let mut game = standing(&[unit(A, 60, &[(100, 100)]), far_enemy()]);
    ok(&mut game, move_order(A, 0, &[(0, &[(100, 160)])]));
    let events = ok(&mut game, Order::EndActivation { player: A });
    assert_eq!(
        events,
        [
            Event::ActivationEnded { unit: UnitId(0) },
            Event::TurnStarted { player: B },
        ]
    );
    assert_eq!(game.turn(), Some(B));
    assert!(game.unit(UnitId(0)).unwrap().activated_this_round());
}

#[test]
fn test_actions_count_against_the_budget() {
    let mut game = standing(&[unit(A, 60, &[(100, 100)]), far_enemy()]);
    game.units[0].test_budget.actions = 3;
    let step = Order::Act {
        player: A,
        unit: UnitId(0),
        action: Action::Test(TestAction::Step),
    };
    ok(&mut game, step);
    ok(&mut game, move_order(A, 0, &[(0, &[(100, 160)])]));
    assert_eq!(game.turn(), Some(B), "two actions end the activation");
}

#[test]
fn no_move_without_a_battlefield() {
    let army = Army::new(
        "Test",
        vec![UnitProfile::new("Solo", vec![model_with_move(60)]).unwrap()],
    )
    .unwrap();
    let units: Vec<UnitSetup> = [A, B]
        .iter()
        .map(|&p| UnitSetup::from_profile(p, &army.units()[0]))
        .collect();
    let (mut game, _) = Match::new(
        MatchSettings::default(),
        &units,
        &mut ScriptedDice::new(&[6, 1]),
    )
    .unwrap();
    assert!(!game.can_move(UnitId(0)));
    assert_eq!(
        rejected(&mut game, move_order(A, 0, &[(0, &[(100, 100)])])),
        OrderError::ActionNotAvailable(UnitId(0))
    );
}
