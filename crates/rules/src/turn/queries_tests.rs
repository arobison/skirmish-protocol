//! Tests for the read-only planning queries (ADR 0026): each answers from
//! the rules' own checks and leaves the match exactly as it was.
//!
//! Positions are in tenths of a meter on an open 60 m by 44 m battlefield;
//! every model has a 1 m base and Move 6 m.

use super::*;
use crate::army::{WeaponKind, WeaponProfile};
use crate::battlefield::{TerrainPiece, Zone};
use crate::dice::ScriptedDice;

const A: Player = Player::A;
const B: Player = Player::B;

fn trooper(weapons: Vec<WeaponProfile>) -> ModelProfile {
    ModelProfile::new(4, 4, None, 1, Tenths(10), Tenths(60), Tenths(20), weapons).unwrap()
}

fn rifle() -> WeaponProfile {
    WeaponProfile::new("Rifle", 1, 4, 4, 0, 1)
        .unwrap()
        .with_range(Tenths::meters(24))
        .unwrap()
}

fn blade() -> WeaponProfile {
    WeaponProfile::new("Blade", 2, 3, 4, 0, 1)
        .unwrap()
        .with_kind(WeaponKind::Close)
}

/// A match in round 1, player A's turn, each unit's models standing at
/// the given points with rifles and blades, on a field with the given
/// terrain. Unit ids follow `spots`.
fn standing(spots: &[(Player, &[(i32, i32)])], terrain: Vec<TerrainPiece>) -> Match {
    let field = Battlefield::new(
        "Open Field",
        Tenths::meters(60),
        Tenths::meters(44),
        Zone::new(Position::new(0, 0), Position::new(600, 120)),
        Zone::new(Position::new(0, 320), Position::new(600, 440)),
    )
    .unwrap()
    .with_terrain(terrain)
    .unwrap();
    let setups: Vec<UnitSetup> = spots
        .iter()
        .enumerate()
        .map(|(i, (owner, at))| {
            let models = vec![trooper(vec![rifle(), blade()]); at.len()];
            let profile = UnitProfile::new(format!("Unit {i}"), models).unwrap();
            UnitSetup::from_profile(*owner, &profile)
        })
        .collect();
    let (mut game, _) = Match::setup(
        MatchSettings::default(),
        Some(&field),
        &setups,
        &mut ScriptedDice::new(&[6, 1]),
    )
    .unwrap();
    for (u, (_, at)) in game.units.iter_mut().zip(spots) {
        for (m, &(x, y)) in u.models.iter_mut().zip(*at) {
            m.position = Some(Position::new(x, y));
        }
        u.placed = true;
    }
    game.placing = None;
    game.start_first_round(&mut Vec::new());
    assert_eq!(game.turn(), Some(A));
    game
}

fn points(list: &[(i32, i32)]) -> Vec<Position> {
    list.iter().map(|&(x, y)| Position::new(x, y)).collect()
}

/// A: unit 0 in combat with B's unit 2; unit 1 free, 10 m from B's unit 3.
fn skirmish() -> Match {
    standing(
        &[
            (A, &[(100, 100), (120, 100)]),
            (A, &[(300, 100)]),
            (B, &[(100, 115)]),
            (B, &[(300, 200)]),
        ],
        vec![],
    )
}

/// Every query, asked of every unit.
fn ask_everything(game: &Match) {
    for unit in game.units().iter().map(|u| u.id()) {
        let _ = game.path_cost(unit, 0, &points(&[(200, 200)]));
        let _ = game.targets(unit, TargetKind::Shoot);
        let _ = game.targets(unit, TargetKind::Fight);
        let _ = game.can_charge(unit);
        let _ = game.can_withdraw(unit);
        let _ = game.can_move(unit);
        let _ = game.check(&Order::Act {
            player: A,
            unit,
            action: Action::Shoot { target: UnitId(3) },
        });
    }
    let _ = game.actions_left_in_activation();
}

#[test]
fn queries_leave_the_match_unchanged() {
    let mut game = skirmish();
    let before = game.clone();
    ask_everything(&game);
    assert_eq!(game, before);

    // And in the middle of an activation.
    let order = Order::Act {
        player: A,
        unit: UnitId(1),
        action: Action::Move {
            paths: vec![(0, points(&[(300, 120)]))],
        },
    };
    game.apply(order, &mut ScriptedDice::new(&[])).unwrap();
    let before = game.clone();
    ask_everything(&game);
    assert_eq!(game, before);
}

#[test]
fn check_agrees_with_apply() {
    let game = skirmish();
    let refused = Order::Act {
        player: A,
        unit: UnitId(1),
        action: Action::Move {
            paths: vec![(0, points(&[(300, 161)]))],
        },
    };
    let mut copy = game.clone();
    let error = copy.apply(refused.clone(), &mut ScriptedDice::new(&[]));
    assert_eq!(game.check(&refused), error.map(|_| ()));
    assert_eq!(
        game.check(&refused),
        Err(OrderError::PathTooLong(ModelId {
            unit: UnitId(1),
            model: 0
        }))
    );
}

#[test]
fn path_cost_on_flat_ground() {
    let game = skirmish();
    assert_eq!(
        game.path_cost(UnitId(1), 0, &points(&[(300, 142)])),
        Some(Tenths(42))
    );
    // Two legs: 4 m then 4 m.
    assert_eq!(
        game.path_cost(UnitId(1), 0, &points(&[(340, 100), (340, 140)])),
        Some(Tenths(80))
    );
    // No such model, no such unit.
    assert_eq!(game.path_cost(UnitId(1), 5, &points(&[(300, 140)])), None);
    assert_eq!(game.path_cost(UnitId(9), 0, &points(&[(300, 140)])), None);
}

#[test]
fn path_cost_counts_climbs() {
    // A 1 m tall block across the path, from y 11.5 to 12.5.
    let block = TerrainPiece::new(
        "Block",
        points(&[(250, 115), (350, 115), (350, 125), (250, 125)]),
        Tenths(10),
    )
    .unwrap();
    let game = standing(&[(A, &[(300, 100)]), (B, &[(300, 400)])], vec![block]);
    // 4 m along the ground, 1 m up and 1 m down.
    assert_eq!(
        game.path_cost(UnitId(0), 0, &points(&[(300, 140)])),
        Some(Tenths(60))
    );
}

#[test]
fn shoot_targets_leave_out_units_in_combat() {
    let game = skirmish();
    assert_eq!(game.targets(UnitId(1), TargetKind::Shoot), vec![UnitId(3)]);
    // The unit in combat can't shoot at all.
    assert!(game.targets(UnitId(0), TargetKind::Shoot).is_empty());
}

#[test]
fn fight_targets_are_the_units_within_reach() {
    let game = skirmish();
    assert_eq!(game.targets(UnitId(0), TargetKind::Fight), vec![UnitId(2)]);
    assert!(game.targets(UnitId(1), TargetKind::Fight).is_empty());
    // B's units can't act on A's turn.
    assert!(game.targets(UnitId(2), TargetKind::Fight).is_empty());
}

#[test]
fn charge_and_withdraw_follow_combat() {
    let mut game = skirmish();
    assert!(!game.can_charge(UnitId(0)));
    assert!(game.can_withdraw(UnitId(0)));
    assert!(game.can_charge(UnitId(1)));
    assert!(!game.can_withdraw(UnitId(1)));
    assert!(!game.can_charge(UnitId(3)), "not B's turn");
    assert_eq!(game.actions_left_in_activation(), None);

    // After a first action, withdrawing is no longer open.
    let fight = Order::Act {
        player: A,
        unit: UnitId(0),
        action: Action::Fight { target: UnitId(2) },
    };
    // One model of each side is within reach; every hit roll misses.
    let mut dice = ScriptedDice::new(&[1; 4]);
    game.apply(fight, &mut dice).unwrap();
    assert_eq!(dice.rolls_made(), 4);
    assert_eq!(game.active_unit(), Some(UnitId(0)));
    assert_eq!(game.actions_left_in_activation(), Some(1));
    assert!(!game.can_withdraw(UnitId(0)));
    assert!(game.in_combat(UnitId(0)));
}
