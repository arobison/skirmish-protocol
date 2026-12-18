//! Scenario tests for moving over terrain (spec: `movement`), elevation
//! after a move (spec: `line-of-sight`), deploying on the ground (spec:
//! `deployment`) and distances that count the height gap in a match.
//!
//! Each test uses the scenarios' 2 m by 4 m, 1 m tall "Crate" on a 60 m by
//! 44 m battlefield, and every model has a 1 m base.

use super::*;
use crate::army::Army;
use crate::battlefield::{TerrainPiece, Zone};
use crate::dice::ScriptedDice;

const A: Player = Player::A;
const B: Player = Player::B;

fn block(name: &str, corners: [(i32, i32); 4], height: i32) -> TerrainPiece {
    let corners = corners.iter().map(|&(x, y)| Position::new(x, y)).collect();
    TerrainPiece::new(name, corners, Tenths(height)).unwrap()
}

/// "Crate": corners (12, 8), (14, 8), (14, 12) and (12, 12), 1 m tall.
fn crate_piece() -> TerrainPiece {
    block("Crate", [(120, 80), (140, 80), (140, 120), (120, 120)], 10)
}

/// Beside the crate, (14, 8) to (16, 12), with this height in tenths.
fn beside_the_crate(name: &str, height: i32) -> TerrainPiece {
    block(name, [(140, 80), (160, 80), (160, 120), (140, 120)], height)
}

/// 60 m by 44 m; zone A runs from y 0 to 12 m, zone B from 32 to 44 m.
fn field(terrain: Vec<TerrainPiece>) -> Battlefield {
    Battlefield::new(
        "Crate Yard",
        Tenths::meters(60),
        Tenths::meters(44),
        Zone::new(Position::new(0, 0), Position::new(600, 120)),
        Zone::new(Position::new(0, 320), Position::new(600, 440)),
    )
    .unwrap()
    .with_terrain(terrain)
    .unwrap()
    .with_objectives(vec![Objective::new("Yard", Position::new(300, 220))])
    .unwrap()
}

/// A model with a 1 m base and this Move, in tenths.
fn trooper(move_tenths: i32) -> ModelProfile {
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

/// A match in round 1, player A's turn, on [`field`] with `terrain`.
/// Player A's unit 0 has a model with this Move at each of `a`; player
/// B's unit 1 has one model at each of `b`. Models stand on the ground.
fn standing(
    terrain: Vec<TerrainPiece>,
    move_tenths: i32,
    a: &[(i32, i32)],
    b: &[(i32, i32)],
) -> Match {
    let setups: Vec<UnitSetup> = [(A, a), (B, b)]
        .iter()
        .map(|&(owner, at)| {
            let profile = UnitProfile::new("Squad", vec![trooper(move_tenths); at.len()]).unwrap();
            UnitSetup::from_profile(owner, &profile)
        })
        .collect();
    let (mut game, _) = Match::setup(
        MatchSettings::default(),
        Some(&field(terrain)),
        &setups,
        &mut ScriptedDice::new(&[6, 1]),
    )
    .unwrap();
    for (u, at) in game.units.iter_mut().zip([a, b]) {
        for (m, &(x, y)) in u.models.iter_mut().zip(at) {
            m.position = Some(Position::new(x, y));
        }
        u.placed = true;
    }
    game.placing = None;
    game.start_first_round(&mut Vec::new());
    game
}

/// Player A's one model with this Move at (x, y), and player B's far away.
fn one_model(terrain: Vec<TerrainPiece>, move_tenths: i32, x: i32, y: i32) -> Match {
    standing(terrain, move_tenths, &[(x, y)], &[(300, 400)])
}

/// Player A moves model 0 of unit 0 along `points`, in tenths.
fn move_one(points: &[(i32, i32)]) -> Order {
    move_models(&[(0, points)])
}

/// Player A moves unit 0's models along their paths, in tenths.
fn move_models(paths: &[(u32, &[(i32, i32)])]) -> Order {
    let paths = paths
        .iter()
        .map(|&(model, points)| {
            (
                model,
                points.iter().map(|&(x, y)| Position::new(x, y)).collect(),
            )
        })
        .collect();
    Order::Act {
        player: A,
        unit: UnitId(0),
        action: Action::Move { paths },
    }
}

fn ok(game: &mut Match, order: Order) {
    game.apply(order.clone(), &mut ScriptedDice::new(&[]))
        .unwrap_or_else(|e| panic!("{order:?} rejected: {e}"));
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

/// Where model `m` of unit `u` stands, and its elevation.
fn standing_at(game: &Match, u: u32, m: usize) -> (Position, Tenths) {
    let model = &game.unit(UnitId(u)).unwrap().models()[m];
    (model.position().unwrap(), model.elevation())
}

// Requirement: Path length

#[test]
fn climb_pushes_past_move() {
    let mut game = one_model(vec![crate_piece()], 79, 100, 100);
    let err = rejected(&mut game, move_one(&[(160, 100)]));
    assert_eq!(err, OrderError::PathTooLong(model(0, 0)));
    // With Move 8 m the same leg is exactly enough.
    let mut game = one_model(vec![crate_piece()], 80, 100, 100);
    ok(&mut game, move_one(&[(160, 100)]));
}

// Requirement: Moving models ride over terrain

#[test]
fn brushing_past_a_crate() {
    let mut game = one_model(vec![crate_piece()], 80, 115, 60);
    ok(&mut game, move_one(&[(115, 140)]));
    assert_eq!(
        standing_at(&game, 0, 0),
        (Position::new(115, 140), Tenths(0))
    );
    // One tenth closer, the base passes over the crate: 8 m plus 2 m of
    // climbing is too far.
    let mut game = one_model(vec![crate_piece()], 80, 116, 60);
    let err = rejected(&mut game, move_one(&[(116, 140)]));
    assert_eq!(err, OrderError::PathTooLong(model(0, 0)));
}

// Requirement: Each leg climbs to its tallest piece and back

#[test]
fn onto_a_crate() {
    let mut game = one_model(vec![crate_piece()], 60, 100, 100);
    ok(&mut game, move_one(&[(130, 100)]));
    assert_eq!(
        standing_at(&game, 0, 0),
        (Position::new(130, 100), Tenths(10))
    );
    // With Move 3.9 m, 3 m plus 1 m up is too far.
    let mut game = one_model(vec![crate_piece()], 39, 100, 100);
    let err = rejected(&mut game, move_one(&[(130, 100)]));
    assert_eq!(err, OrderError::PathTooLong(model(0, 0)));
}

#[test]
fn over_the_crate_and_down() {
    let mut game = one_model(vec![crate_piece()], 80, 100, 100);
    ok(&mut game, move_one(&[(160, 100)]));
    assert_eq!(
        standing_at(&game, 0, 0),
        (Position::new(160, 100), Tenths(0))
    );
}

#[test]
fn tallest_piece_sets_the_climb() {
    let terrain = || vec![crate_piece(), beside_the_crate("Box", 20)];
    let mut game = one_model(terrain(), 120, 100, 100);
    ok(&mut game, move_one(&[(180, 100)]));
    assert_eq!(
        standing_at(&game, 0, 0),
        (Position::new(180, 100), Tenths(0))
    );
    let mut game = one_model(terrain(), 119, 100, 100);
    let err = rejected(&mut game, move_one(&[(180, 100)]));
    assert_eq!(err, OrderError::PathTooLong(model(0, 0)));
}

#[test]
fn climbing_down_from_a_crate_counts() {
    // From the crate top to the ground: 3 m plus 1 m down.
    let on_crate = |move_tenths| {
        let mut game = one_model(vec![crate_piece()], move_tenths, 130, 100);
        game.units[0].models[0].elevation = Tenths(10);
        game
    };
    let mut game = on_crate(40);
    ok(&mut game, move_one(&[(100, 100)]));
    assert_eq!(
        standing_at(&game, 0, 0),
        (Position::new(100, 100), Tenths(0))
    );
    let mut game = on_crate(39);
    let err = rejected(&mut game, move_one(&[(100, 100)]));
    assert_eq!(err, OrderError::PathTooLong(model(0, 0)));
}

// Requirement: A move ends with the whole base on one level

#[test]
fn hanging_off_the_edge() {
    let mut game = one_model(vec![crate_piece()], 60, 100, 100);
    let err = rejected(&mut game, move_one(&[(123, 100)]));
    assert_eq!(err, OrderError::NotOnOneLevel(model(0, 0)));
    assert_eq!(
        err.to_string(),
        "unit 0 model 0 would not end with its whole base on one level"
    );
}

#[test]
fn straddling_two_heights() {
    let mut game = one_model(
        vec![crate_piece(), beside_the_crate("Box", 20)],
        80,
        100,
        100,
    );
    let err = rejected(&mut game, move_one(&[(140, 100)]));
    assert_eq!(err, OrderError::NotOnOneLevel(model(0, 0)));
}

#[test]
fn two_pieces_of_the_same_height() {
    let mut game = one_model(
        vec![crate_piece(), beside_the_crate("Pallet", 10)],
        80,
        100,
        100,
    );
    ok(&mut game, move_one(&[(140, 100)]));
    assert_eq!(
        standing_at(&game, 0, 0),
        (Position::new(140, 100), Tenths(10))
    );
}

#[test]
fn turning_points_may_hang_over_an_edge() {
    // Only the final position must be on one level.
    let mut game = one_model(vec![crate_piece()], 80, 100, 100);
    // 2.3 m plus 1 m up, then 2.6 m plus 1 m down: 6.9 m.
    ok(&mut game, move_one(&[(123, 100), (100, 90)]));
    assert_eq!(
        standing_at(&game, 0, 0),
        (Position::new(100, 90), Tenths(0))
    );
}

// Requirement from `line-of-sight`: Models stand at an elevation

#[test]
fn moved_onto_a_crate() {
    let mut game = one_model(vec![crate_piece()], 60, 100, 100);
    ok(&mut game, move_one(&[(130, 100)]));
    let (_, elevation) = standing_at(&game, 0, 0);
    assert_eq!(elevation, Tenths::meters(1));
    // Sight now looks from the crate top: the eye is 2 m above it.
    let report = game.sight(model(0, 0), model(1, 0)).unwrap();
    assert_eq!(report.eye.z, Tenths(30));
}

// Distances in a match count the height gap (spec: `battlefield`).

#[test]
fn a_unit_takes_a_tall_roof_together() {
    // A 3 m roof from (12, 8) to (16, 12), and a two-model unit beside it.
    let roof = || {
        vec![block(
            "Roof",
            [(120, 80), (160, 80), (160, 120), (120, 120)],
            30,
        )]
    };
    let mut game = standing(roof(), 100, &[(100, 100), (90, 100)], &[(300, 400)]);
    // One model up and the other left on the ground: more than 3 m apart.
    let err = rejected(&mut game, move_models(&[(0, &[(130, 100)])]));
    assert_eq!(err, OrderError::UnitSpread(UnitId(0)));
    // Both up together is fine.
    ok(
        &mut game,
        move_models(&[(0, &[(130, 100)]), (1, &[(145, 100)])]),
    );
    assert_eq!(standing_at(&game, 0, 1).1, Tenths(30));
}

#[test]
fn keep_away_counts_the_height_gap() {
    // An enemy on the ground at (11, 10), beside the crate.
    let mut game = standing(vec![crate_piece()], 100, &[(100, 50)], &[(110, 100)]);
    // On the ground, 0.5 m across from the enemy's base is too close.
    let err = rejected(&mut game, move_one(&[(95, 100)]));
    assert_eq!(err, OrderError::TooCloseToEnemy(model(0, 0), model(1, 0)));
    // On the crate's edge it is 0.5 m across but 1 m up:
    // sqrt(0.25 + 1) = 1.118 m, so it may end there.
    ok(&mut game, move_one(&[(125, 100)]));
    assert_eq!(standing_at(&game, 0, 0).1, Tenths(10));
}

#[test]
fn objective_counts_the_height_gap() {
    // A 3.1 m platform right over the objective at (30, 22).
    let platform = block(
        "Platform",
        [(280, 200), (320, 200), (320, 240), (280, 240)],
        31,
    );
    let mut game = standing(vec![platform], 200, &[(300, 194)], &[(300, 400)]);
    let objective = game.battlefield().unwrap().objectives()[0].clone();
    // On the ground beside the platform, 2.1 m from the objective.
    assert_eq!(game.models_counting(&objective), [1, 0]);
    // On top, right over it, but 3.1 m up.
    ok(&mut game, move_one(&[(300, 220)]));
    assert_eq!(standing_at(&game, 0, 0).1, Tenths(31));
    assert_eq!(game.models_counting(&objective), [0, 0]);
}

// Requirement from `deployment`: Units deploy on the ground

fn deploying(terrain: Vec<TerrainPiece>) -> Match {
    let squad = UnitProfile::new("Squad", vec![trooper(60)]).unwrap();
    let army = Army::new("Test", vec![squad]).unwrap();
    Match::from_armies(
        MatchSettings::default(),
        &field(terrain),
        &army,
        &army,
        &mut ScriptedDice::new(&[6, 1]),
    )
    .unwrap()
    .0
}

fn place_at(x: i32, y: i32) -> Order {
    Order::Place {
        player: A,
        unit: UnitId(0),
        positions: vec![Position::new(x, y)],
    }
}

#[test]
fn base_on_a_crate() {
    let mut game = deploying(vec![crate_piece()]);
    let err = rejected(&mut game, place_at(130, 100));
    assert_eq!(err, OrderError::OverTerrain(model(0, 0)));
    assert_eq!(
        err.to_string(),
        "unit 0 model 0's base would be over terrain; units deploy on the ground"
    );
    // Partly over the crate is rejected too.
    let err = rejected(&mut game, place_at(116, 100));
    assert_eq!(err, OrderError::OverTerrain(model(0, 0)));
}

#[test]
fn base_touching_a_crate() {
    let mut game = deploying(vec![crate_piece()]);
    ok(&mut game, place_at(115, 100));
    assert_eq!(
        standing_at(&game, 0, 0),
        (Position::new(115, 100), Tenths(0))
    );
}
