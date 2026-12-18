//! Scenario tests for charging, fighting and withdrawing (spec:
//! `close-combat`).
//!
//! Each test stands models exactly where its scenario says on an open
//! 60 m by 44 m battlefield, then gives orders. Positions are in tenths of
//! a meter, so (17, 10) in a scenario is (170, 100) here. Every model has a
//! 1 m base.

use super::*;
use crate::army::{WeaponKind, WeaponProfile};
use crate::attack::Step;
use crate::battlefield::Zone;
use crate::dice::ScriptedDice;

const A: Player = Player::A;
const B: Player = Player::B;

fn close(name: &str, attacks: i32, accuracy: i32, power: i32) -> WeaponProfile {
    WeaponProfile::new(name, attacks, accuracy, power, 0, 1)
        .unwrap()
        .with_kind(WeaponKind::Close)
}

fn blade() -> WeaponProfile {
    close("Blade", 3, 3, 4)
}

fn ranged(name: &str) -> WeaponProfile {
    WeaponProfile::new(name, 1, 4, 4, 0, 1).unwrap()
}

/// A model with Resilience 4, Armor 4+, a 1 m base, Move 6 m and these
/// Health and weapons.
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

/// A unit of unarmed models with 1 Health.
fn unit(owner: Player, at: &[(i32, i32)]) -> Spot {
    armed(owner, at, vec![])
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

/// A match in round 1, player A's turn, every unit standing where `spots`
/// says. Unit ids follow `spots`.
fn standing(spots: Vec<Spot>) -> Match {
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

fn paths(list: &[(u32, &[(i32, i32)])]) -> Vec<(ModelIndex, Vec<Position>)> {
    list.iter()
        .map(|&(model, points)| {
            let points = points.iter().map(|&(x, y)| Position::new(x, y)).collect();
            (model, points)
        })
        .collect()
}

fn act(player: Player, unit: u32, action: Action) -> Order {
    Order::Act {
        player,
        unit: UnitId(unit),
        action,
    }
}

fn charge(unit: u32, target: u32, list: &[(u32, &[(i32, i32)])]) -> Order {
    act(
        A,
        unit,
        Action::Charge {
            target: UnitId(target),
            paths: paths(list),
        },
    )
}

fn fight(unit: u32, target: u32) -> Order {
    act(
        A,
        unit,
        Action::Fight {
            target: UnitId(target),
        },
    )
}

fn withdraw(unit: u32, list: &[(u32, &[(i32, i32)])]) -> Order {
    act(A, unit, Action::Withdraw { paths: paths(list) })
}

fn move_order(unit: u32, list: &[(u32, &[(i32, i32)])]) -> Order {
    act(A, unit, Action::Move { paths: paths(list) })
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

fn actions_taken(game: &Match) -> u8 {
    game.activation.map_or(0, |a| a.actions_taken)
}

fn charge_roll(events: &[Event]) -> ([u8; 2], bool) {
    events
        .iter()
        .find_map(|e| match e {
            Event::ChargeRolled { dice, landed, .. } => Some((*dice, *landed)),
            _ => None,
        })
        .expect("a charge roll")
}

fn the_fight(events: &[Event]) -> (Strikes, Option<Strikes>) {
    events
        .iter()
        .find_map(|e| match e {
            Event::Fight {
                strikes,
                strike_back,
                ..
            } => Some((strikes.clone(), strike_back.clone())),
            _ => None,
        })
        .expect("a fight")
}

fn hit_rolls(strikes: &Strikes) -> usize {
    strikes.log.iter().filter(|e| e.step == Step::Hit).count()
}

/// A player B unit far away, so player B always has a unit left.
fn far_enemy() -> Spot {
    unit(B, &[(500, 400)])
}

// Requirement: Units within reach are in combat

#[test]
fn exactly_1_m_apart() {
    let game = standing(vec![unit(A, &[(180, 100)]), unit(B, &[(200, 100)])]);
    assert!(game.in_combat(UnitId(0)));
    assert!(game.in_combat(UnitId(1)));
}

// Scenario: 1.1 m apart
#[test]
fn just_over_1_m_apart() {
    let game = standing(vec![unit(A, &[(179, 100)]), unit(B, &[(200, 100)])]);
    assert!(!game.in_combat(UnitId(0)));
    assert!(!game.in_combat(UnitId(1)));
}

// Requirement: Units in combat cannot move or charge

#[test]
fn move_while_in_combat() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(110, 100)])]);
    assert_eq!(
        rejected(&mut game, move_order(0, &[(0, &[(50, 100)])])),
        OrderError::InCombat(UnitId(0))
    );
    assert_eq!(actions_taken(&game), 0);
}

#[test]
fn charge_while_in_combat() {
    let mut game = standing(vec![
        unit(A, &[(100, 100)]),
        unit(B, &[(110, 100)]),
        unit(B, &[(100, 200)]),
    ]);
    assert_eq!(
        rejected(&mut game, charge(0, 2, &[(0, &[(100, 180)])])),
        OrderError::InCombat(UnitId(0))
    );
}

// Requirement: A charge order gives a target and paths

#[test]
fn paths_end_within_reach() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(170, 100)])]);
    let events = ok(&mut game, charge(0, 1, &[(0, &[(160, 100)])]), &[6, 6]);
    assert_eq!(charge_roll(&events), ([6, 6], true));
}

#[test]
fn no_path_ends_within_reach() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(170, 100)])]);
    assert_eq!(
        rejected(&mut game, charge(0, 1, &[(0, &[(149, 100)])])),
        OrderError::ChargeOutOfReach(UnitId(1))
    );
}

// Requirement: Charges end within reach of the target only

#[test]
fn charge_ends_near_a_second_enemy_unit() {
    let mut game = standing(vec![
        unit(A, &[(100, 100)]),
        unit(B, &[(170, 100)]),
        unit(B, &[(160, 120)]),
    ]);
    assert_eq!(
        rejected(&mut game, charge(0, 1, &[(0, &[(160, 100)])])),
        OrderError::TooCloseToEnemy(model(0, 0), model(2, 0))
    );
}

// Requirement: Charge paths follow the move rules

#[test]
fn charge_through_a_screening_enemy() {
    let mut game = standing(vec![
        unit(A, &[(100, 100)]),
        unit(B, &[(170, 100)]),
        unit(B, &[(130, 100)]),
    ]);
    assert_eq!(
        rejected(&mut game, charge(0, 1, &[(0, &[(160, 100)])])),
        OrderError::CrossesEnemy(model(0, 0), model(2, 0))
    );
}

// Requirement: Charge paths are impossible past 12 m

// Scenario: Path of 12.1 m
#[test]
fn path_of_12_point_1_m() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(231, 100)])]);
    let err = rejected(&mut game, charge(0, 1, &[(0, &[(221, 100)])]));
    assert_eq!(err, OrderError::ChargeTooLong(model(0, 0)));
    assert!(err.to_string().contains("unit 0 model 0"));
}

// Requirement: The charge roll decides whether the charge lands

#[test]
fn roll_exactly_the_longest_path() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(180, 100)])]);
    let events = ok(&mut game, charge(0, 1, &[(0, &[(170, 100)])]), &[3, 4]);
    assert_eq!(charge_roll(&events), ([3, 4], true));
    assert_eq!(position(&game, 0, 0), Position::new(170, 100));
}

#[test]
fn roll_one_tenth_short() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(171, 100)])]);
    let events = ok(&mut game, charge(0, 1, &[(0, &[(161, 100)])]), &[2, 4]);
    assert_eq!(charge_roll(&events), ([2, 4], false));
}

#[test]
fn double_1() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(130, 100)])]);
    let events = ok(&mut game, charge(0, 1, &[(0, &[(120, 100)])]), &[1, 1]);
    assert_eq!(charge_roll(&events), ([1, 1], true));
}

// Requirement: A failed charge moves nothing

#[test]
fn failed_charge_as_the_first_action() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(171, 100)])]);
    ok(&mut game, charge(0, 1, &[(0, &[(161, 100)])]), &[2, 4]);
    assert_eq!(position(&game, 0, 0), Position::new(100, 100));
    assert_eq!(game.active_unit(), Some(UnitId(0)));
    assert_eq!(actions_taken(&game), 1);
    assert!(!game.has_moved_this_activation(UnitId(0)));
}

// Requirement: A landed charge fights at once

#[test]
fn move_then_charge_and_fight() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(220, 100)])]);
    ok(&mut game, move_order(0, &[(0, &[(150, 100)])]), &[]);
    let events = ok(&mut game, charge(0, 1, &[(0, &[(210, 100)])]), &[6, 6]);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Fight { attacker, defender, .. }
                if *attacker == UnitId(0) && *defender == UnitId(1)))
    );
    assert!(events.contains(&Event::ActivationEnded { unit: UnitId(0) }));
    assert_eq!(game.turn(), Some(B));
}

// Requirement: Charges count as moving

#[test]
fn charge_then_asked() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(170, 100)])]);
    ok(&mut game, charge(0, 1, &[(0, &[(160, 100)])]), &[6, 6]);
    assert_eq!(game.active_unit(), Some(UnitId(0)));
    assert!(game.has_moved_this_activation(UnitId(0)));
}

// Requirement: A unit fights an enemy unit within its reach

#[test]
fn fight_a_unit_within_reach() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(110, 100)])]);
    let events = ok(&mut game, fight(0, 1), &[]);
    the_fight(&events);
    assert_eq!(actions_taken(&game), 1);
    assert_eq!(game.active_unit(), Some(UnitId(0)));
}

#[test]
fn fight_a_unit_out_of_reach() {
    let mut game = standing(vec![
        unit(A, &[(100, 100)]),
        unit(B, &[(110, 100)]),
        unit(B, &[(160, 100)]),
    ]);
    assert_eq!(
        rejected(&mut game, fight(0, 2)),
        OrderError::NotWithinReach(UnitId(2))
    );
    assert_eq!(actions_taken(&game), 0);
}

#[test]
fn fight_twice() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(110, 100)])]);
    ok(&mut game, fight(0, 1), &[]);
    let events = ok(&mut game, fight(0, 1), &[]);
    the_fight(&events);
    assert!(events.contains(&Event::ActivationEnded { unit: UnitId(0) }));
}

// Requirement: Models within reach strike

#[test]
fn front_two_of_five_strike() {
    // Two models in front within reach of the target; three behind more
    // than 1 m from it.
    let mut game = standing(vec![
        armed(
            A,
            &[(100, 100), (100, 110), (88, 100), (88, 110), (76, 105)],
            vec![blade()],
        ),
        unit(B, &[(110, 105)]),
        far_enemy(),
    ]);
    let events = ok(&mut game, fight(0, 1), &[1, 1, 1, 1, 1, 1]);
    let (strikes, _) = the_fight(&events);
    assert_eq!(strikes.strikers, vec![0, 1]);
    assert_eq!(hit_rolls(&strikes), 6);
}

// Requirement: Models strike with their first close-combat weapon

#[test]
fn first_of_two_close_combat_weapons() {
    let weapons = vec![ranged("Pistol"), blade(), close("Maul", 2, 3, 5)];
    let mut game = standing(vec![
        armed(A, &[(100, 100)], weapons),
        unit(B, &[(110, 100)]),
    ]);
    let events = ok(&mut game, fight(0, 1), &[1, 1, 1]);
    let (strikes, _) = the_fight(&events);
    assert_eq!(hit_rolls(&strikes), 3);
}

#[test]
fn model_with_only_a_ranged_weapon() {
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![ranged("Rifle")]),
        unit(B, &[(110, 100)]),
    ]);
    let events = ok(&mut game, fight(0, 1), &[]);
    let (strikes, _) = the_fight(&events);
    assert!(strikes.strikers.is_empty());
    assert_eq!(hit_rolls(&strikes), 0);
}

// Requirement: Close combat ignores cover and high ground

#[test]
fn fighting_into_cover() {
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![close("Knife", 1, 3, 4)]),
        unit(B, &[(110, 100)]),
    ]);
    let events = ok(&mut game, fight(0, 1), &[3, 1]);
    let (strikes, _) = the_fight(&events);
    let hit = strikes.log[0];
    assert_eq!((hit.step, hit.natural, hit.modifier), (Step::Hit, 3, 0));
    assert!(hit.success);
}

// Requirement: Close-combat hits go to the nearest model

/// The model of the struck unit that the first hit in `strikes` went to.
fn first_hit_model(strikes: &Strikes) -> ModelIndex {
    strikes.targets[strikes.log[0].target]
}

#[test]
fn nearest_of_two() {
    // Enemy model 1 (index 0) is 0.5 m away; enemy model 2 (index 1)
    // touches the striker.
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![close("Knife", 1, 3, 4)]),
        unit(B, &[(115, 100), (100, 110)]),
    ]);
    let events = ok(&mut game, fight(0, 1), &[6, 1]);
    let (strikes, _) = the_fight(&events);
    assert_eq!(first_hit_model(&strikes), 1);
}

/// Enemy models 1 and 3 (indices 0 and 2) both touch the striker; model 2
/// stands further off. Each enemy model has 2 Health on its stat line.
fn equally_near(health_left: [i32; 3]) -> Match {
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![close("Knife", 1, 3, 4)]),
        Spot {
            owner: B,
            models: [(110, 100), (130, 100), (90, 100)]
                .into_iter()
                .map(|p| (trooper(2, vec![]), p))
                .collect(),
        },
    ]);
    for (m, h) in game.units[1].models.iter_mut().zip(health_left) {
        m.health = h;
    }
    game
}

// Scenario: Two equally near, one damaged
#[test]
fn two_equally_near_one_damaged() {
    let mut game = equally_near([2, 2, 1]);
    let events = ok(&mut game, fight(0, 1), &[6, 1]);
    assert_eq!(first_hit_model(&the_fight(&events).0), 2);
}

#[test]
fn two_equally_near_and_equally_damaged() {
    let mut game = equally_near([2, 2, 2]);
    let events = ok(&mut game, fight(0, 1), &[6, 1]);
    assert_eq!(first_hit_model(&the_fight(&events).0), 0);
}

// Requirement: The opposing unit strikes back

#[test]
fn survivor_strikes_back() {
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![blade()]),
        Spot {
            owner: B,
            models: vec![(trooper(3, vec![blade()]), (110, 100))],
        },
    ]);
    let events = ok(&mut game, fight(0, 1), &[1, 1, 1, 1, 1, 1]);
    let (strikes, strike_back) = the_fight(&events);
    assert_eq!(hit_rolls(&strikes), 3);
    let strike_back = strike_back.expect("unit 1 strikes back");
    assert_eq!(strike_back.unit, UnitId(1));
    assert_eq!(hit_rolls(&strike_back), 3);
}

#[test]
fn destroyed_models_do_not_strike_back() {
    // An axe that always harms: hit 6, harm 6, save 1 destroys the nearer
    // enemy model.
    let axe = close("Axe", 1, 2, 8);
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![axe]),
        armed(B, &[(110, 100), (100, 110)], vec![blade()]),
    ]);
    game.units[1].models[1].position = Some(Position::new(105, 109));
    let events = ok(&mut game, fight(0, 1), &[6, 6, 1, 1, 1, 1]);
    let (strikes, strike_back) = the_fight(&events);
    assert_eq!(strikes.totals.models_destroyed, 1);
    let destroyed = first_hit_model(&strikes);
    let strike_back = strike_back.expect("the survivor strikes back");
    assert_eq!(strike_back.strikers.len(), 1);
    assert_ne!(strike_back.strikers[0], destroyed);
}

#[test]
fn target_wiped_out() {
    let axe = close("Axe", 1, 2, 8);
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![axe]),
        armed(B, &[(110, 100)], vec![blade()]),
        far_enemy(),
    ]);
    let events = ok(&mut game, fight(0, 1), &[6, 6, 1]);
    let (_, strike_back) = the_fight(&events);
    assert_eq!(strike_back, None);
    assert!(events.contains(&Event::UnitDestroyed { unit: UnitId(1) }));
}

// Requirement: Striking back does not use an activation

#[test]
fn strike_back_before_activating() {
    let mut game = standing(vec![
        unit(A, &[(100, 100)]),
        armed(B, &[(110, 100)], vec![blade()]),
    ]);
    ok(&mut game, fight(0, 1), &[1, 1, 1]);
    ok(&mut game, Order::EndActivation { player: A }, &[]);
    assert!(!game.unit(UnitId(1)).unwrap().activated_this_round());
    assert!(game.eligible_units(B).contains(&UnitId(1)));
}

#[test]
fn strike_back_after_activating() {
    let mut game = standing(vec![
        unit(A, &[(100, 100)]),
        armed(B, &[(110, 100)], vec![blade()]),
    ]);
    game.units[1].activated_this_round = true;
    let events = ok(&mut game, fight(0, 1), &[1, 1, 1]);
    let (_, strike_back) = the_fight(&events);
    assert_eq!(hit_rolls(&strike_back.expect("strike back")), 3);
}

// Requirement: Withdraw leaves combat

#[test]
fn withdraw_clear_of_the_enemy() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(110, 100)])]);
    ok(&mut game, withdraw(0, &[(0, &[(50, 100)])]), &[]);
    assert_eq!(position(&game, 0, 0), Position::new(50, 100));
    assert!(!game.in_combat(UnitId(0)));
}

#[test]
fn withdraw_ends_within_1_m() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(110, 100)])]);
    assert_eq!(
        rejected(&mut game, withdraw(0, &[(0, &[(90, 100)])])),
        OrderError::TooCloseToEnemy(model(0, 0), model(1, 0))
    );
    assert_eq!(actions_taken(&game), 0);
}

#[test]
fn withdraw_after_fighting() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(110, 100)])]);
    ok(&mut game, fight(0, 1), &[]);
    assert_eq!(
        rejected(&mut game, withdraw(0, &[(0, &[(50, 100)])])),
        OrderError::ActionNotAvailable(UnitId(0))
    );
}

#[test]
fn withdraw_when_not_in_combat() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(200, 100)])]);
    assert_eq!(
        rejected(&mut game, withdraw(0, &[(0, &[(50, 100)])])),
        OrderError::NotInCombat(UnitId(0))
    );
    assert_eq!(actions_taken(&game), 0);
}

// Requirement: Withdraw ends the activation

#[test]
fn nothing_after_a_withdraw() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(110, 100)])]);
    let events = ok(&mut game, withdraw(0, &[(0, &[(50, 100)])]), &[]);
    assert!(events.contains(&Event::ActivationEnded { unit: UnitId(0) }));
    assert_eq!(game.turn(), Some(B));
}

// Requirement: Charges, fights and withdrawals are reported

#[test]
fn report_of_a_failed_charge() {
    let mut game = standing(vec![unit(A, &[(100, 100)]), unit(B, &[(170, 100)])]);
    let events = ok(&mut game, charge(0, 1, &[(0, &[(160, 100)])]), &[2, 3]);
    assert!(events.contains(&Event::ChargeRolled {
        unit: UnitId(0),
        target: UnitId(1),
        dice: [2, 3],
        landed: false,
    }));
    assert!(!events.iter().any(|e| matches!(e, Event::UnitMoved { .. })));
}

#[test]
fn report_of_a_fight_with_strike_back() {
    let mut game = standing(vec![
        armed(A, &[(100, 100)], vec![close("Knife", 1, 3, 4)]),
        Spot {
            owner: B,
            models: vec![(trooper(3, vec![close("Club", 1, 3, 4)]), (110, 100))],
        },
    ]);
    // Unit 0: hit 4, harm 2 (fails). Unit 1: hit 5, harm 1 (fails).
    let events = ok(&mut game, fight(0, 1), &[4, 2, 5, 1]);
    let (strikes, strike_back) = the_fight(&events);
    let strike_back = strike_back.expect("strike back");
    let naturals = |s: &Strikes| s.log.iter().map(|e| e.natural).collect::<Vec<_>>();
    assert_eq!((strikes.unit, naturals(&strikes)), (UnitId(0), vec![4, 2]));
    assert_eq!(
        (strike_back.unit, naturals(&strike_back)),
        (UnitId(1), vec![5, 1])
    );
}

// Requirement: Unit spread (modified: casualties may split a unit)

#[test]
fn casualty_splits_a_line() {
    let axe = close("Axe", 1, 2, 8);
    let mut game = standing(vec![
        armed(A, &[(130, 110)], vec![axe]),
        unit(B, &[(100, 100), (130, 100), (160, 100)]),
    ]);
    ok(&mut game, fight(0, 1), &[6, 6, 1]);
    let line = game.unit(UnitId(1)).unwrap();
    assert!(!line.destroyed());
    assert_eq!(line.models()[1].health(), 0);
    assert_eq!(position(&game, 1, 0), Position::new(100, 100));
    assert_eq!(position(&game, 1, 2), Position::new(160, 100));
}

/// Player A's unit split by a casualty: models at (10, 10) and (16, 10)
/// with the middle one destroyed.
fn split_unit() -> Match {
    let mut game = standing(vec![
        unit(A, &[(100, 100), (130, 100), (160, 100)]),
        far_enemy(),
    ]);
    game.units[0].models[1].health = 0;
    game
}

#[test]
fn split_unit_rejoins() {
    let mut game = split_unit();
    ok(&mut game, move_order(0, &[(2, &[(120, 100)])]), &[]);
    assert_eq!(position(&game, 0, 2), Position::new(120, 100));
}

#[test]
fn split_unit_stays_split() {
    let mut game = split_unit();
    assert_eq!(
        rejected(&mut game, move_order(0, &[(2, &[(170, 100)])])),
        OrderError::UnitSpread(UnitId(0))
    );
}
