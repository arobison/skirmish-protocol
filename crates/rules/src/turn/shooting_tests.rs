//! Scenario tests for shooting (spec: `shooting`).
//!
//! Each test stands models exactly where its scenario says on an open
//! 60 m by 44 m battlefield, then gives orders. Positions are in tenths of
//! a meter, so (30, 10) in a scenario is (300, 100) here. Every model has a
//! 1 m base and a Height of 2 m. Most scenarios share one shooter at
//! (10, 10) and one target at (30, 10): 19 m apart edge to edge.

use super::*;
use crate::army::{WeaponKind, WeaponProfile};
use crate::attack::Step;
use crate::battlefield::{TerrainPiece, Zone};
use crate::dice::ScriptedDice;
use crate::sight::LineResult;

const A: Player = Player::A;
const B: Player = Player::B;

/// A ranged weapon with Accuracy 4+, Power 4, no Penetration, Damage 1.
fn gun(name: &str, attacks: i32, range: i32) -> WeaponProfile {
    WeaponProfile::new(name, attacks, 4, 4, 0, 1)
        .unwrap()
        .with_range(Tenths(range))
        .unwrap()
}

fn rifle() -> WeaponProfile {
    gun("Rifle", 1, 240)
}

fn launcher() -> WeaponProfile {
    gun("Launcher", 1, 240).with_heavy(true)
}

fn blade() -> WeaponProfile {
    WeaponProfile::new("Blade", 3, 3, 4, 0, 1)
        .unwrap()
        .with_kind(WeaponKind::Close)
}

/// A model with Resilience 4, Armor 4+, a 1 m base, Move 6 m, Height 2 m,
/// and these Health and weapons.
fn trooper(health: i32, weapons: Vec<WeaponProfile>) -> ModelProfile {
    ModelProfile::new(
        4,
        4,
        None,
        health,
        Tenths(10),
        Tenths(60),
        Tenths(20),
        weapons,
    )
    .unwrap()
}

/// One unit: its owner and, for each model, its profile and position.
struct Spot {
    owner: Player,
    models: Vec<(ModelProfile, (i32, i32))>,
}

/// A unit of identical models with 1 Health and these weapons.
fn armed(owner: Player, at: &[(i32, i32)], weapons: Vec<WeaponProfile>) -> Spot {
    Spot {
        owner,
        models: at
            .iter()
            .map(|&p| (trooper(1, weapons.clone()), p))
            .collect(),
    }
}

/// A unit of unarmed models with 3 Health, so a few misses don't matter.
fn target(owner: Player, at: &[(i32, i32)]) -> Spot {
    Spot {
        owner,
        models: at.iter().map(|&p| (trooper(3, vec![]), p)).collect(),
    }
}

/// A terrain piece covering the rectangle from `min` to `max`.
fn wall(min: (i32, i32), max: (i32, i32), height: i32) -> TerrainPiece {
    let corners = [
        (min.0, min.1),
        (max.0, min.1),
        (max.0, max.1),
        (min.0, max.1),
    ]
    .iter()
    .map(|&(x, y)| Position::new(x, y))
    .collect();
    TerrainPiece::new("Wall", corners, Tenths(height)).unwrap()
}

/// A match in round 1, player A's turn, every unit standing where `spots`
/// says, on an open battlefield.
fn standing(spots: Vec<Spot>) -> Match {
    standing_among(spots, vec![])
}

/// [`standing`], with these terrain pieces. Unit ids follow `spots`.
fn standing_among(spots: Vec<Spot>, terrain: Vec<TerrainPiece>) -> Match {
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
        .map(|(i, spot)| {
            let models = spot.models.iter().map(|(p, _)| p.clone()).collect();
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
    for (u, spot) in game.units.iter_mut().zip(&spots) {
        for (m, &(_, (x, y))) in u.models.iter_mut().zip(&spot.models) {
            m.position = Some(Position::new(x, y));
        }
        u.placed = true;
    }
    game.placing = None;
    game.start_first_round(&mut Vec::new());
    assert_eq!(game.turn(), Some(A));
    game
}

fn act(player: Player, unit: u32, action: Action) -> Order {
    Order::Act {
        player,
        unit: UnitId(unit),
        action,
    }
}

fn shoot(player: Player, unit: u32, target: u32) -> Order {
    act(
        player,
        unit,
        Action::Shoot {
            target: UnitId(target),
        },
    )
}

fn move_order(unit: u32, model: u32, to: (i32, i32)) -> Order {
    act(
        A,
        unit,
        Action::Move {
            paths: vec![(model, vec![Position::new(to.0, to.1)])],
        },
    )
}

/// Applies an order with exactly these dice, all of which must be used.
fn ok(game: &mut Match, order: Order, script: &[u8]) -> Vec<Event> {
    let mut dice = ScriptedDice::new(script);
    let events = game
        .apply(order.clone(), &mut dice)
        .unwrap_or_else(|e| panic!("{order:?} rejected: {e}"));
    assert_eq!(dice.rolls_made(), script.len(), "not every die was rolled");
    events
}

/// Applies an order that must be rejected with no dice rolled, and checks
/// nothing changed.
fn rejected(game: &mut Match, order: Order) -> OrderError {
    let before = game.clone();
    let err = game
        .apply(order, &mut ScriptedDice::new(&[]))
        .expect_err("order should be rejected");
    assert_eq!(*game, before, "a rejected order changed the match");
    err
}

fn actions_taken(game: &Match) -> u8 {
    game.activation.map_or(0, |a| a.actions_taken)
}

/// The volley of the one shoot in `events`, with its unit and target.
fn volley(events: &[Event]) -> (UnitId, UnitId, &Volley) {
    let mut shots = events.iter().filter_map(|e| match e {
        Event::UnitShot {
            unit,
            target,
            volley,
        } => Some((*unit, *target, volley)),
        _ => None,
    });
    let shot = shots.next().expect("a shoot");
    assert!(shots.next().is_none(), "more than one shoot");
    shot
}

/// (model, weapon) of each hit roll, in order.
fn hit_rolls(v: &Volley) -> Vec<(ModelIndex, &str)> {
    v.log
        .iter()
        .filter(|r| r.roll.step == Step::Hit)
        .map(|r| (r.model, r.weapon.as_str()))
        .collect()
}

fn clear_lines(game: &Match, shooter: (u32, u32), target: (u32, u32)) -> usize {
    let id = |(unit, model): (u32, u32)| ModelId {
        unit: UnitId(unit),
        model,
    };
    game.sight(id(shooter), id(target))
        .unwrap()
        .lines
        .iter()
        .filter(|l| l.result == LineResult::Clear)
        .count()
}

// Requirement: A shoot action targets one enemy unit

#[test]
fn whole_unit_fires_at_one_target() {
    // X (unit 0): 3 models with a 1-Attack Rifle, range 24 m. Y (unit 1).
    let mut game = standing(vec![
        armed(A, &[(100, 100), (100, 120), (100, 140)], vec![rifle()]),
        target(B, &[(300, 120)]),
    ]);
    let events = ok(&mut game, shoot(A, 0, 1), &[1, 1, 1]);
    let (unit, at, v) = volley(&events);
    assert_eq!((unit, at), (UnitId(0), UnitId(1)));
    assert_eq!(
        hit_rolls(v),
        [(0, "Rifle"), (1, "Rifle"), (2, "Rifle")],
        "3 hit rolls, one per model"
    );
    assert_eq!(v.targets, [0], "every roll is against unit Y");
}

#[test]
fn shooting_a_friendly_unit() {
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![rifle()]),
        target(A, &[(300, 100)]),
        target(B, &[(300, 300)]),
    ]);
    assert_eq!(
        rejected(&mut game, shoot(A, 0, 1)),
        OrderError::NotAnEnemy(UnitId(1))
    );
    assert_eq!(game.active_unit(), None, "no action is used");
}

// Requirement: Each model fires all its ranged weapons

#[test]
fn two_ranged_weapons_and_a_blade() {
    let weapons = vec![gun("Rifle", 2, 240), gun("Launcher", 1, 240), blade()];
    let mut game = standing(vec![
        armed(A, &[(100, 100)], weapons),
        target(B, &[(300, 100)]),
    ]);
    let events = ok(&mut game, shoot(A, 0, 1), &[1, 1, 1]);
    let (_, _, v) = volley(&events);
    assert_eq!(
        hit_rolls(v),
        [(0, "Rifle"), (0, "Rifle"), (0, "Launcher")],
        "2 with the Rifle and 1 with the Launcher, none with the Blade"
    );
}

// Requirement: Weapons fire only at visible models in range

#[test]
fn exactly_at_range() {
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![gun("Gun", 1, 190)]),
        target(B, &[(300, 100)]),
    ]);
    let events = ok(&mut game, shoot(A, 0, 1), &[1]);
    assert_eq!(hit_rolls(volley(&events).2), [(0, "Gun")]);
}

#[test]
fn just_out_of_range() {
    let short = trooper(1, vec![gun("Short", 1, 189)]);
    let long = trooper(1, vec![gun("Long", 1, 240)]);
    let mut game = standing(vec![
        Spot {
            owner: A,
            models: vec![(short, (100, 100)), (long, (100, 120))],
        },
        target(B, &[(300, 100)]),
    ]);
    let events = ok(&mut game, shoot(A, 0, 1), &[1]);
    let (_, _, v) = volley(&events);
    assert_eq!(hit_rolls(v), [(1, "Long")], "only the squadmate fires");
    assert_eq!(
        v.shooters,
        [Shooter {
            model: 1,
            weapon: "Long".to_owned()
        }]
    );
}

#[test]
fn only_the_nearer_model_is_in_range() {
    // Model 1 stands 19 m away behind a 1.5 m wall that leaves only its
    // head line clear; model 2 stands 25 m away in the open.
    let mut game = standing_among(
        vec![
            armed(A, &[(100, 100)], vec![gun("Gun", 2, 200)]),
            target(B, &[(300, 100), (340, 200)]),
        ],
        vec![wall((280, 80), (290, 120), 15)],
    );
    assert_eq!(clear_lines(&game, (0, 0), (1, 0)), 1);
    assert_eq!(clear_lines(&game, (0, 0), (1, 1)), 5);
    let events = ok(&mut game, shoot(A, 0, 1), &[1, 1]);
    let (_, _, v) = volley(&events);
    let targets: Vec<ModelIndex> = v.log.iter().map(|r| r.target).collect();
    assert_eq!(targets, [0, 0], "every attack goes to model 1");
}

#[test]
fn one_model_can_t_see() {
    // A 5 m wall right in front of the second model hides the target from
    // it; the first model's view is open.
    let mut game = standing_among(
        vec![
            armed(A, &[(100, 100), (100, 120)], vec![rifle()]),
            target(B, &[(300, 100)]),
        ],
        vec![wall((106, 115), (110, 140), 50)],
    );
    assert_eq!(clear_lines(&game, (0, 1), (1, 0)), 0);
    let events = ok(&mut game, shoot(A, 0, 1), &[1]);
    let (_, _, v) = volley(&events);
    assert_eq!(hit_rolls(v), [(0, "Rifle")], "only the first model fires");
}

// Requirement: A unit shoots at most once per activation

#[test]
fn shoot_twice() {
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![rifle()]),
        target(B, &[(300, 100)]),
    ]);
    ok(&mut game, shoot(A, 0, 1), &[1]);
    assert_eq!(
        rejected(&mut game, shoot(A, 0, 1)),
        OrderError::AlreadyShot(UnitId(0))
    );
    assert_eq!(actions_taken(&game), 1, "unit X still has 1 action");
}

#[test]
fn shoot_again_next_round() {
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![rifle()]),
        target(B, &[(300, 100)]),
    ]);
    ok(&mut game, shoot(A, 0, 1), &[1]);
    ok(&mut game, Order::EndActivation { player: A }, &[]);
    // Player B passes; player A has no unit left, so the round ends.
    ok(&mut game, Order::Pass { player: B }, &[]);
    assert_eq!(game.round(), 2);
    // Round 2 starts with player B, who passes again.
    ok(&mut game, Order::Pass { player: B }, &[]);
    assert_eq!(game.turn(), Some(A));
    ok(&mut game, shoot(A, 0, 1), &[1]);
}

// Requirement: Units in combat cannot shoot

#[test]
fn shooting_from_combat() {
    // X (unit 0) has enemy unit 1 within reach; Z (unit 2) is far away.
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![rifle()]),
        target(B, &[(115, 100)]),
        target(B, &[(300, 300)]),
    ]);
    assert!(game.in_combat(UnitId(0)));
    assert!(!game.in_combat(UnitId(2)));
    assert_eq!(
        rejected(&mut game, shoot(A, 0, 2)),
        OrderError::InCombat(UnitId(0))
    );
}

// Requirement: Units in combat cannot be shot

#[test]
fn shooting_into_a_fight() {
    // X (unit 0) shoots at Y (unit 1), in combat with player A's W (2).
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![rifle()]),
        target(B, &[(300, 100)]),
        target(A, &[(315, 100)]),
    ]);
    assert!(game.in_combat(UnitId(1)));
    assert!(!game.in_combat(UnitId(0)));
    assert_eq!(
        rejected(&mut game, shoot(A, 0, 1)),
        OrderError::TargetInCombat(UnitId(1))
    );
}

// Requirement: Heavy weapons need a unit that has not moved

#[test]
fn moved_then_shot() {
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![launcher(), rifle()]),
        target(B, &[(300, 100)]),
    ]);
    ok(&mut game, move_order(0, 0, (100, 110)), &[]);
    let events = ok(&mut game, shoot(A, 0, 1), &[1]);
    assert_eq!(
        hit_rolls(volley(&events).2),
        [(0, "Rifle")],
        "the Rifle fires and the Launcher does not"
    );
}

#[test]
fn shot_then_moved() {
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![launcher(), rifle()]),
        target(B, &[(300, 100)]),
    ]);
    let events = ok(&mut game, shoot(A, 0, 1), &[1, 1]);
    assert_eq!(
        hit_rolls(volley(&events).2),
        [(0, "Launcher"), (0, "Rifle")],
        "both weapons fire"
    );
    ok(&mut game, move_order(0, 0, (100, 110)), &[]);
    assert_eq!(actions_taken(&game), 0, "the activation ended after 2");
}

// Requirement: A shoot action that fires nothing is rejected

#[test]
fn target_hidden() {
    // A 5 m wall across the whole view.
    let mut game = standing_among(
        vec![
            armed(A, &[(100, 100), (100, 120)], vec![rifle()]),
            target(B, &[(300, 100)]),
        ],
        vec![wall((200, 0), (210, 440), 50)],
    );
    let err = rejected(&mut game, shoot(A, 0, 1));
    assert_eq!(err, OrderError::NothingToShoot(UnitId(1)));
    assert!(err.to_string().contains("unit 1"), "{err}");
    assert_eq!(game.active_unit(), None, "the unit's actions are unchanged");
}

#[test]
fn only_heavy_weapons_after_moving() {
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![launcher()]),
        target(B, &[(300, 100)]),
    ]);
    ok(&mut game, move_order(0, 0, (100, 110)), &[]);
    assert_eq!(
        rejected(&mut game, shoot(A, 0, 1)),
        OrderError::NothingToShoot(UnitId(1))
    );
    assert_eq!(actions_taken(&game), 1, "the unit still has 1 action");
}

// Requirement: Shooting is reported

#[test]
fn report_of_a_shoot_action() {
    // X (unit 0): 2 models with a Rifle (4+, Power 4). Y (unit 1): 2
    // models with Resilience 4, Armor 4+ and 1 Health, 6 m apart.
    let mut game = standing(vec![
        armed(A, &[(100, 100), (100, 120)], vec![rifle()]),
        armed(B, &[(300, 100), (300, 160)], vec![]),
    ]);
    // Model 0: hit 5, harm 4, save 2 fails: Y's model 0 is destroyed.
    // Model 1: hit 3 misses Y's model 1.
    let events = ok(&mut game, shoot(A, 0, 1), &[5, 4, 2, 3]);
    let (unit, at, v) = volley(&events);
    assert_eq!((unit, at), (UnitId(0), UnitId(1)), "names both units");
    let log: Vec<(ModelIndex, &str, ModelIndex, Step, u8, bool)> = v
        .log
        .iter()
        .map(|r| {
            let roll = r.roll;
            (
                r.model,
                r.weapon.as_str(),
                r.target,
                roll.step,
                roll.natural,
                roll.success,
            )
        })
        .collect();
    assert_eq!(
        log,
        [
            (0, "Rifle", 0, Step::Hit, 5, true),
            (0, "Rifle", 0, Step::Harm, 4, true),
            (0, "Rifle", 0, Step::Save, 2, false),
            (1, "Rifle", 1, Step::Hit, 3, false),
        ]
    );
    assert_eq!((v.totals.hits, v.totals.models_destroyed), (1, 1));
    let y = game.unit(UnitId(1)).unwrap();
    assert_eq!((y.models()[0].health(), y.models()[1].health()), (0, 1));
}

// Not a scenario: shooting the last model destroys the unit.

#[test]
fn shooting_the_last_model_destroys_the_unit() {
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![rifle()]),
        armed(B, &[(300, 100)], vec![]),
        armed(B, &[(300, 300)], vec![]),
    ]);
    let events = ok(&mut game, shoot(A, 0, 1), &[6, 6, 1]);
    assert!(events.contains(&Event::UnitDestroyed { unit: UnitId(1) }));
    assert!(game.unit(UnitId(1)).unwrap().destroyed());
}
