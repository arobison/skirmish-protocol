//! Scenario tests for the sight query (spec: `line-of-sight`).
//!
//! Every model has a 1 m base. Models start off the battlefield; each test
//! puts the ones it needs where its scenario says, so models it doesn't
//! put block nothing.

use super::*;
use crate::battlefield::{Tenths, TerrainPiece, Zone};
use crate::dice::ScriptedDice;
use crate::sight::{LineResult, Point3};

const CLEAR: LineResult = LineResult::Clear;
const TERRAIN: LineResult = LineResult::BlockedByTerrain;
const MODELS: LineResult = LineResult::BlockedByModels;

/// The shooter's unit (player A): the shooter, Height 2 m, and a
/// squadmate, Height 2.5 m.
const SHOOTER_UNIT: u32 = 0;
/// The target's unit (player B): the target, Height 2 m, and a squadmate,
/// Height 2.5 m.
const TARGET_UNIT: u32 = 1;
/// Another enemy unit (player B) of one model, Height 1.5 m.
const SHORT_ENEMY: u32 = 2;
/// Another enemy unit (player B) of one model, Height 2.5 m.
const TALL_ENEMY: u32 = 3;

const SHOOTER: ModelId = ModelId {
    unit: UnitId(SHOOTER_UNIT),
    model: 0,
};
const TARGET: ModelId = ModelId {
    unit: UnitId(TARGET_UNIT),
    model: 0,
};

/// A model with a 1 m base and Height `height` tenths.
fn trooper(height: i32) -> ModelProfile {
    ModelProfile::new(
        4,
        4,
        None,
        1,
        Tenths(10),
        Tenths(60),
        Tenths(height),
        vec![],
    )
    .unwrap()
}

/// A match on a 60 m by 44 m battlefield with `terrain` and the units
/// above, none of them placed.
fn game_with(terrain: Vec<TerrainPiece>) -> Match {
    let field = Battlefield::new(
        "Test Field",
        Tenths::meters(60),
        Tenths::meters(44),
        Zone::new(Position::new(0, 0), Position::new(600, 120)),
        Zone::new(Position::new(0, 320), Position::new(600, 440)),
    )
    .unwrap()
    .with_terrain(terrain)
    .unwrap();
    let unit = |owner, heights: &[i32]| {
        let models = heights.iter().map(|&h| trooper(h)).collect();
        UnitSetup::from_profile(owner, &UnitProfile::new("", models).unwrap())
    };
    let units = [
        unit(Player::A, &[20, 25]),
        unit(Player::B, &[20, 25]),
        unit(Player::B, &[15]),
        unit(Player::B, &[25]),
    ];
    let mut dice = ScriptedDice::new(&[6, 1]);
    Match::setup(MatchSettings::default(), Some(&field), &units, &mut dice)
        .unwrap()
        .0
}

/// The wall from the scenarios: corners (19, 5), (21, 5), (21, 15) and
/// (19, 15), `height` tenths tall.
fn wall(height: i32) -> TerrainPiece {
    let corners = [(190, 50), (210, 50), (210, 150), (190, 150)]
        .map(|(x, y)| Position::new(x, y))
        .to_vec();
    TerrainPiece::new("Wall", corners, Tenths(height)).unwrap()
}

/// Puts model `model` of `unit` with its center at (x, y) tenths.
fn put(game: &mut Match, unit: u32, model: u32, x: i32, y: i32) {
    game.units[unit as usize].models[model as usize].position = Some(Position::new(x, y));
}

/// A match with `terrain`, the shooter on the ground at (10, 10) and the
/// target at (30, 10).
fn facing(terrain: Vec<TerrainPiece>) -> Match {
    let mut game = game_with(terrain);
    put(&mut game, SHOOTER_UNIT, 0, 100, 100);
    put(&mut game, TARGET_UNIT, 0, 300, 100);
    game
}

fn sight(game: &Match) -> SightReport {
    game.sight(SHOOTER, TARGET)
        .expect("both models are on the battlefield")
}

fn results(report: &SightReport) -> [LineResult; 5] {
    report.lines.map(|l| l.result)
}

// Requirement: Models block sight

#[test]
fn hidden_behind_an_enemy_model() {
    let mut game = facing(vec![]);
    put(&mut game, TALL_ENEMY, 0, 120, 100);
    let report = sight(&game);
    assert_eq!(results(&report), [MODELS; 5]);
    assert!(!report.visible);
}

#[test]
fn hidden_behind_the_target_s_squadmate() {
    let mut game = facing(vec![]);
    put(&mut game, TARGET_UNIT, 1, 280, 100);
    let report = sight(&game);
    assert_eq!(results(&report), [MODELS; 5]);
    assert!(!report.visible);
}

// Requirement: The shooter's own unit never blocks its sight

#[test]
fn squadmate_in_front() {
    let mut game = facing(vec![]);
    put(&mut game, SHOOTER_UNIT, 1, 120, 100);
    let report = sight(&game);
    assert_eq!(results(&report), [CLEAR; 5]);
    assert!(report.visible);
}

// Requirement: Models block sight as upright cylinders (through the match)

#[test]
fn line_passes_over_a_short_model() {
    let mut game = facing(vec![]);
    put(&mut game, SHORT_ENEMY, 0, 200, 100);
    let report = sight(&game);
    assert_eq!(results(&report), [CLEAR, MODELS, MODELS, MODELS, MODELS]);
}

// Requirement: A target model is visible when any line is clear

#[test]
fn open_ground() {
    let report = sight(&facing(vec![]));
    assert_eq!(results(&report), [CLEAR; 5]);
    assert!(report.visible);
    assert!(!report.in_cover);
}

#[test]
fn only_the_head_shows() {
    let report = sight(&facing(vec![wall(19)]));
    assert_eq!(
        results(&report),
        [CLEAR, TERRAIN, TERRAIN, TERRAIN, TERRAIN]
    );
    assert!(report.visible);
}

// Requirement: A visible target partly hidden by terrain is in cover

#[test]
fn head_over_a_low_wall() {
    let report = sight(&facing(vec![wall(19)]));
    assert!(report.visible);
    assert!(report.in_cover);
}

#[test]
fn hidden_target_has_no_cover_result() {
    let report = sight(&facing(vec![wall(30)]));
    assert!(!report.visible);
    assert!(!report.in_cover);
}

// Requirement: Models never give cover

#[test]
fn partly_hidden_by_a_model_only() {
    let mut game = facing(vec![]);
    put(&mut game, SHORT_ENEMY, 0, 200, 100);
    let report = sight(&game);
    assert!(report.visible);
    assert!(!report.in_cover);
}

// Requirement: High ground

/// The shooter at elevation `shooter` and the target at `target`, in
/// tenths, facing each other across open ground.
fn raised(shooter: i32, target: i32) -> SightReport {
    let mut game = facing(vec![]);
    game.units[SHOOTER_UNIT as usize].models[0].elevation = Tenths(shooter);
    game.units[TARGET_UNIT as usize].models[0].elevation = Tenths(target);
    sight(&game)
}

#[test]
fn exactly_2_m_higher() {
    assert!(raised(20, 0).high_ground);
}

#[test]
fn just_under_2_m_higher() {
    assert!(!raised(19, 0).high_ground);
}

#[test]
fn target_higher_than_the_shooter() {
    assert!(!raised(0, 30).high_ground);
}

#[test]
fn raised_models_see_from_their_elevation() {
    // On a 2 m platform the eye is at 4 m, and the target's points stand
    // on its own elevation.
    let report = raised(20, 10);
    assert_eq!(report.eye, Point3::new(100, 100, 40));
    assert_eq!(report.lines[0].point, Point3::new(300, 100, 30));
    assert_eq!(report.lines[2].point, Point3::new(295, 100, 10));
}

// Requirement: Sight checks report each line

#[test]
fn report_of_a_low_wall() {
    let report = sight(&facing(vec![wall(19)]));
    assert_eq!(report.eye, Point3::new(100, 100, 20));
    let lines: Vec<(Point3, LineResult)> =
        report.lines.iter().map(|l| (l.point, l.result)).collect();
    assert_eq!(
        lines,
        [
            (Point3::new(300, 100, 20), CLEAR),
            (Point3::new(300, 100, 10), TERRAIN),
            (Point3::new(295, 100, 0), TERRAIN),
            (Point3::new(300, 95, 0), TERRAIN),
            (Point3::new(300, 105, 0), TERRAIN),
        ]
    );
    assert!(report.visible);
    assert!(report.in_cover);
    assert!(!report.high_ground);
}

// Which models take part.

#[test]
fn terrain_wins_when_both_block() {
    let mut game = facing(vec![wall(30)]);
    put(&mut game, TALL_ENEMY, 0, 120, 100);
    assert_eq!(results(&sight(&game)), [TERRAIN; 5]);
}

#[test]
fn destroyed_and_unplaced_models_do_not_block() {
    let mut game = facing(vec![]);
    put(&mut game, TALL_ENEMY, 0, 120, 100);
    game.units[TALL_ENEMY as usize].models[0].health = 0;
    assert_eq!(results(&sight(&game)), [CLEAR; 5]);
    game.units[TALL_ENEMY as usize].models[0].health = 1;
    game.units[TALL_ENEMY as usize].destroyed = true;
    assert_eq!(results(&sight(&game)), [CLEAR; 5]);
    // The squadmate of the target is not placed at all.
    assert_eq!(game.units[TARGET_UNIT as usize].models[1].position, None);
}

#[test]
fn no_report_without_both_models_on_the_battlefield() {
    let mut game = facing(vec![]);
    let squadmate = ModelId {
        unit: UnitId(TARGET_UNIT),
        model: 1,
    };
    assert_eq!(game.sight(SHOOTER, squadmate), None);
    assert_eq!(game.sight(SHOOTER, SHOOTER), None);
    let missing = ModelId {
        unit: UnitId(9),
        model: 0,
    };
    assert_eq!(game.sight(SHOOTER, missing), None);
    // Asking changes nothing.
    let before = game.clone();
    assert!(game.sight(TARGET, SHOOTER).is_some());
    assert_eq!(game, before);
    game.units[TARGET_UNIT as usize].models[0].health = 0;
    assert_eq!(game.sight(SHOOTER, TARGET), None);
}
