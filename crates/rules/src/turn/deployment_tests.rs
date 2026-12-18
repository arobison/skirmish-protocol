//! Scenario tests for deployment (spec: `deployment`), the first-player
//! roll before it (spec: `turn-sequence`) and placements checked against
//! the battlefield (spec: `battlefield`).

use super::*;
use crate::army::Army;
use crate::battlefield::{Position, Tenths, Zone};
use crate::dice::ScriptedDice;

const A: Player = Player::A;
const B: Player = Player::B;

/// 60 m by 44 m; zone A runs from y 0 to 12 m, zone B from 32 to 44 m.
fn test_field() -> Battlefield {
    Battlefield::new(
        "Test Field",
        Tenths::meters(60),
        Tenths::meters(44),
        Zone::new(Position::new(0, 0), Position::new(600, 120)),
        Zone::new(Position::new(0, 320), Position::new(600, 440)),
    )
    .unwrap()
}

/// An army of units with these model counts; every model has a 1 m base.
fn army(sizes: &[usize]) -> Army {
    let trooper =
        ModelProfile::new(4, 4, None, 1, Tenths(10), Tenths(60), Tenths(20), vec![]).unwrap();
    let units = sizes
        .iter()
        .enumerate()
        .map(|(i, &n)| UnitProfile::new(format!("Unit {i}"), vec![trooper.clone(); n]).unwrap())
        .collect();
    Army::new("Test", units).unwrap()
}

/// Dice that make `first` win the first-player roll.
fn roll_for(first: Player) -> ScriptedDice {
    ScriptedDice::new(if first == A { &[6, 1] } else { &[1, 6] })
}

/// A deploying match with these unit sizes, where `first` won the roll.
fn deploying(a: &[usize], b: &[usize], first: Player) -> Match {
    Match::from_armies(
        MatchSettings::default(),
        &test_field(),
        &army(a),
        &army(b),
        &mut roll_for(first),
    )
    .unwrap()
    .0
}

fn place(player: Player, unit: u32, positions: &[(i32, i32)]) -> Order {
    Order::Place {
        player,
        unit: UnitId(unit),
        positions: positions
            .iter()
            .map(|&(x, y)| Position::new(x, y))
            .collect(),
    }
}

fn model(unit: u32, model: u32) -> ModelId {
    ModelId {
        unit: UnitId(unit),
        model,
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

/// A legal placement for `unit`: a row along x with 0.5 m between bases,
/// one row per unit of its owner, inside the owner's zone.
fn legal_placement(game: &Match, unit: UnitId) -> Order {
    let u = game.unit(unit).unwrap();
    let row = game
        .units()
        .iter()
        .filter(|other| other.owner() == u.owner() && other.id() < unit)
        .count() as i32;
    let zone = game.battlefield().unwrap().zone(u.owner());
    let y = zone.min.y.0 + 10 + 15 * row;
    let positions = (0..u.models().len() as i32)
        .map(|i| Position::new(10 + 15 * i, y))
        .collect();
    Order::Place {
        player: u.owner(),
        unit,
        positions,
    }
}

/// Places the next unplaced unit of the player whose placement it is.
fn place_next(game: &mut Match) -> Vec<Event> {
    let player = game.placing().expect("deployment is over");
    let unit = game.unplaced_units(player)[0];
    let order = legal_placement(game, unit);
    ok(game, order)
}

/// Places every unit; returns the events, which end with round 1 starting.
fn deploy_all(game: &mut Match) -> Vec<Event> {
    let mut events = Vec::new();
    while game.placing().is_some() {
        events.extend(place_next(game));
    }
    events
}

/// Who placed each unit, in order.
fn placers(game: &Match, events: &[Event]) -> Vec<Player> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::UnitPlaced { unit, .. } => Some(game.unit(*unit).unwrap().owner()),
            _ => None,
        })
        .collect()
}

// Requirement: First-player roll decides round 1

#[test]
fn higher_roll_goes_first() {
    let mut dice = ScriptedDice::new(&[5, 3]);
    let (mut game, events) = Match::from_armies(
        MatchSettings::default(),
        &test_field(),
        &army(&[1, 1]),
        &army(&[1, 1]),
        &mut dice,
    )
    .unwrap();
    assert_eq!(
        events,
        [
            Event::FirstPlayerRoll { a: 5, b: 3 },
            Event::DeploymentStarted { first: A },
        ]
    );
    assert_eq!(game.placing(), Some(A));
    let events = deploy_all(&mut game);
    assert_eq!(placers(&game, &events)[0], A);
    assert_eq!(game.turn(), Some(A));
    assert_eq!(game.first_player(), A);
    assert!(events.contains(&Event::RoundStarted {
        round: 1,
        first_player: A
    }));
}

#[test]
fn tie_is_rolled_again() {
    let mut dice = ScriptedDice::new(&[4, 4, 2, 6]);
    let (mut game, events) = Match::from_armies(
        MatchSettings::default(),
        &test_field(),
        &army(&[1]),
        &army(&[1]),
        &mut dice,
    )
    .unwrap();
    assert_eq!(
        events,
        [
            Event::FirstPlayerRoll { a: 4, b: 4 },
            Event::FirstPlayerRoll { a: 2, b: 6 },
            Event::DeploymentStarted { first: B },
        ]
    );
    // Placing rolls no dice: the script has none left.
    for player in [B, A] {
        let unit = game.unplaced_units(player)[0];
        let order = legal_placement(&game, unit);
        game.apply(order, &mut dice).unwrap();
    }
    assert_eq!(game.turn(), Some(B));
    assert_eq!(dice.rolls_made(), 4);
}

#[test]
fn natural_6_against_natural_1() {
    let mut dice = ScriptedDice::new(&[1, 6]);
    let (mut game, _) = Match::from_armies(
        MatchSettings::default(),
        &test_field(),
        &army(&[2]),
        &army(&[2]),
        &mut dice,
    )
    .unwrap();
    assert_eq!(game.placing(), Some(B));
    deploy_all(&mut game);
    assert_eq!(game.turn(), Some(B));
    assert_eq!(game.round(), 1);
}

#[test]
fn roll_comes_before_any_placement() {
    let (game, events) = Match::from_armies(
        MatchSettings::default(),
        &test_field(),
        &army(&[3, 2]),
        &army(&[1]),
        &mut ScriptedDice::new(&[2, 5]),
    )
    .unwrap();
    assert!(matches!(events[0], Event::FirstPlayerRoll { .. }));
    assert!(!events.iter().any(|e| matches!(e, Event::UnitPlaced { .. })));
    assert!(game.units().iter().all(|u| !u.placed()));
    assert!(
        game.units()
            .iter()
            .flat_map(Unit::models)
            .all(|m| m.position().is_none())
    );
    assert_eq!((game.round(), game.turn()), (0, None));
    assert!(game.eligible_units(B).is_empty());
}

// Requirement: Deployment comes before round 1

#[test]
fn round_1_waits_for_the_last_placement() {
    let mut game = deploying(&[1, 1], &[1, 1, 1], A);
    for _ in 0..4 {
        let events = place_next(&mut game);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::RoundStarted { .. }))
        );
        assert_eq!((game.round(), game.turn()), (0, None));
    }
    let events = place_next(&mut game);
    assert!(matches!(events[0], Event::UnitPlaced { .. }));
    assert_eq!(
        events[1..],
        [
            Event::DeploymentEnded,
            Event::RoundStarted {
                round: 1,
                first_player: A
            },
            Event::TurnStarted { player: A },
        ]
    );
    assert_eq!(
        (game.round(), game.turn(), game.placing()),
        (1, Some(A), None)
    );
}

// Requirement: Players alternate placing units

#[test]
fn winner_places_first() {
    let mut game = deploying(&[1, 1], &[1, 1], B);
    let mut order = Vec::new();
    for _ in 0..3 {
        order.push(game.placing().unwrap());
        place_next(&mut game);
    }
    assert_eq!(order, [B, A, B]);
}

// Requirement: The player with units left places the rest

#[test]
fn larger_army_finishes() {
    let mut game = deploying(&[1, 1], &[1, 1, 1, 1], A);
    let events = deploy_all(&mut game);
    // A, B, then A's second unit; B places its second, third and fourth.
    assert_eq!(placers(&game, &events), [A, B, A, B, B, B]);
    let last_placed = events
        .iter()
        .rposition(|e| matches!(e, Event::UnitPlaced { .. }))
        .unwrap();
    assert_eq!(events[last_placed + 1], Event::DeploymentEnded);
    assert_eq!(game.round(), 1);
}

#[test]
fn larger_army_finishes_after_winning_the_roll() {
    let mut game = deploying(&[1, 1], &[1, 1, 1, 1], B);
    let events = deploy_all(&mut game);
    assert_eq!(placers(&game, &events), [B, A, B, A, B, B]);
}

// Requirement: A placement places the whole unit inside its zone

#[test]
fn whole_unit_in_zone() {
    let mut game = deploying(&[3], &[1], A);
    let spots = [(100, 50), (115, 50), (130, 50)];
    let events = ok(&mut game, place(A, 0, &spots));
    let expected: Vec<Position> = spots.iter().map(|&(x, y)| Position::new(x, y)).collect();
    assert_eq!(
        events,
        [Event::UnitPlaced {
            unit: UnitId(0),
            positions: expected.clone()
        }]
    );
    let unit = game.unit(UnitId(0)).unwrap();
    assert!(unit.placed());
    let placed: Vec<Option<Position>> = unit.models().iter().map(Model::position).collect();
    assert_eq!(placed, expected.into_iter().map(Some).collect::<Vec<_>>());
    assert_eq!(game.placing(), Some(B));
}

#[test]
fn one_base_over_the_zone_line() {
    let mut game = deploying(&[3], &[1], A);
    let err = rejected(
        &mut game,
        place(A, 0, &[(100, 100), (115, 100), (130, 116)]),
    );
    assert_eq!(err, OrderError::OutsideZone(model(0, 2)));
    assert!(err.to_string().contains("unit 0 model 2"));
    // Its base exactly on the line is inside.
    ok(
        &mut game,
        place(A, 0, &[(100, 100), (115, 100), (130, 115)]),
    );
}

#[test]
fn missing_a_model() {
    let mut game = deploying(&[3], &[1], A);
    assert_eq!(
        rejected(&mut game, place(A, 0, &[(100, 50), (115, 50)])),
        OrderError::WrongModelCount(UnitId(0))
    );
    assert_eq!(
        rejected(
            &mut game,
            place(A, 0, &[(100, 50), (115, 50), (130, 50), (145, 50)])
        ),
        OrderError::WrongModelCount(UnitId(0))
    );
}

#[test]
fn unit_already_placed() {
    let mut game = deploying(&[1, 1], &[1, 1], A);
    ok(&mut game, place(A, 0, &[(100, 50)]));
    place_next(&mut game);
    assert_eq!(
        rejected(&mut game, place(A, 0, &[(300, 50)])),
        OrderError::UnitAlreadyPlaced(UnitId(0))
    );
}

#[test]
fn placing_the_other_players_unit() {
    let mut game = deploying(&[1], &[1], A);
    assert_eq!(
        rejected(&mut game, place(A, 1, &[(100, 50)])),
        OrderError::NotYourUnit(UnitId(1))
    );
    assert_eq!(
        rejected(&mut game, place(A, 9, &[(100, 50)])),
        OrderError::NotYourUnit(UnitId(9))
    );
}

// Requirement: Only placements during deployment

#[test]
fn pass_during_deployment() {
    let mut game = deploying(&[1], &[1], A);
    assert_eq!(
        rejected(&mut game, Order::Pass { player: A }),
        OrderError::NotDuringDeployment
    );
    assert_eq!(
        rejected(&mut game, Order::EndActivation { player: A }),
        OrderError::NotDuringDeployment
    );
    let act = Order::Act {
        player: A,
        unit: UnitId(0),
        action: Action::Test(TestAction::Step),
    };
    assert_eq!(rejected(&mut game, act), OrderError::NotDuringDeployment);
    assert_eq!(game.placing(), Some(A));
}

#[test]
fn placing_out_of_turn() {
    let mut game = deploying(&[1], &[1, 1], B);
    assert_eq!(
        rejected(&mut game, place(A, 0, &[(100, 50)])),
        OrderError::NotYourPlacement(A)
    );
    assert_eq!(game.placing(), Some(B));
}

// Requirements from `battlefield`, checked through placements.

// Scenario: Position between whole meters
#[test]
fn placed_between_whole_meters() {
    let mut game = deploying(&[1], &[1], A);
    ok(&mut game, place(A, 0, &[(123, 47)]));
    let position = game.unit(UnitId(0)).unwrap().models()[0].position();
    assert_eq!(position, Some(Position::new(123, 47)));
}

// Requirement from `line-of-sight`: Models stand at an elevation

#[test]
fn deployed_on_the_ground() {
    let mut game = deploying(&[1], &[1], A);
    ok(&mut game, place(A, 0, &[(120, 40)]));
    let model = &game.unit(UnitId(0)).unwrap().models()[0];
    assert_eq!(model.position(), Some(Position::new(120, 40)));
    assert_eq!(model.elevation(), Tenths(0));
}

/// A match where player A has placed one 1 m base at (10, 5), and it is
/// player A's placement again.
fn one_model_at_10_5() -> Match {
    let mut game = deploying(&[1, 1], &[1, 1], A);
    ok(&mut game, place(A, 0, &[(100, 50)]));
    place_next(&mut game);
    game
}

#[test]
fn touching_bases() {
    let mut game = one_model_at_10_5();
    ok(&mut game, place(A, 1, &[(110, 50)]));
}

#[test]
fn overlapping_bases() {
    let mut game = one_model_at_10_5();
    let err = rejected(&mut game, place(A, 1, &[(109, 50)]));
    assert_eq!(err, OrderError::Overlap(model(1, 0), model(0, 0)));
    assert_eq!(
        err.to_string(),
        "unit 1 model 0's base would overlap unit 0 model 0's"
    );
}

#[test]
fn overlapping_within_one_unit() {
    let mut game = deploying(&[2], &[1], A);
    assert_eq!(
        rejected(&mut game, place(A, 0, &[(100, 50), (105, 50)])),
        OrderError::Overlap(model(0, 1), model(0, 0))
    );
}

#[test]
fn touching_an_enemy_base() {
    // Zones that share an edge let the two armies' bases touch. They can't
    // overlap during deployment: each base lies wholly in its own zone.
    let field = Battlefield::new(
        "Meeting",
        Tenths::meters(20),
        Tenths::meters(20),
        Zone::new(Position::new(0, 0), Position::new(200, 100)),
        Zone::new(Position::new(0, 100), Position::new(200, 200)),
    )
    .unwrap();
    let (mut game, _) = Match::from_armies(
        MatchSettings::default(),
        &field,
        &army(&[1]),
        &army(&[1]),
        &mut roll_for(A),
    )
    .unwrap();
    ok(&mut game, place(A, 0, &[(50, 95)]));
    ok(&mut game, place(B, 1, &[(50, 105)]));
    let a = game.units()[0].models()[0].footprint().unwrap();
    let b = game.units()[1].models()[0].footprint().unwrap();
    assert!(!a.overlaps(b) && a.within(b, Tenths(0)));
}

#[test]
fn base_on_the_edge() {
    let mut game = deploying(&[1], &[1], A);
    ok(&mut game, place(A, 0, &[(5, 30)]));
}

#[test]
fn base_over_the_edge() {
    let mut game = deploying(&[1], &[1], A);
    let err = rejected(&mut game, place(A, 0, &[(4, 30)]));
    assert_eq!(err, OrderError::OffBattlefield(model(0, 0)));
}

#[test]
fn line_of_five() {
    let mut game = deploying(&[5], &[1], A);
    let line: Vec<(i32, i32)> = (0..5).map(|i| (50 + 30 * i, 50)).collect();
    ok(&mut game, place(A, 0, &line));
}

#[test]
fn two_separate_groups() {
    let mut game = deploying(&[4], &[1], A);
    let pairs = [(50, 50), (60, 50), (120, 50), (130, 50)];
    let err = rejected(&mut game, place(A, 0, &pairs));
    assert_eq!(err, OrderError::UnitSpread(UnitId(0)));
    assert!(err.to_string().contains("unit 0"));
}

#[test]
fn single_model_unit() {
    let mut game = deploying(&[1], &[1], A);
    ok(&mut game, place(A, 0, &[(555, 77)]));
}

// Requirement: A match is set up from two faction files (`army-data`),
// on a battlefield.

#[test]
fn match_is_on_its_battlefield() {
    let game = deploying(&[1], &[1], A);
    assert_eq!(game.battlefield(), Some(&test_field()));
}
