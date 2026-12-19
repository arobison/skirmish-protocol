//! Tests for orders across the bridge (ADR 0026, spec: `order-input`):
//! JSON round trips, the rules' reasons, and every preview value the page
//! shows, each from a rules query.
//!
//! Each test stands units on an open 60 m by 44 m battlefield through the
//! deployment rules. Player A's zone is the strip y 0 to 10 m and player
//! B's everything above it, so the two sides can stand within reach.
//! Positions are in tenths of a meter.

use rules::army::{Army, ModelProfile, UnitProfile, WeaponKind, WeaponProfile};
use rules::battlefield::{Battlefield, Position, Tenths, TerrainPiece, Zone};
use rules::dice::Dice;
use rules::turn::Player;

use super::*;

/// Dice that roll the given numbers in order.
struct Script(Vec<u8>);

impl Dice for Script {
    fn roll_d6(&mut self) -> u8 {
        self.0.remove(0)
    }
}

/// One unit to stand on the battlefield.
struct Spot {
    owner: Player,
    name: &'static str,
    /// Each model's Move in tenths and where it stands.
    models: Vec<(i32, (i32, i32))>,
}

fn spot(owner: Player, name: &'static str, at: &[(i32, i32)]) -> Spot {
    Spot {
        owner,
        name,
        models: at.iter().map(|&p| (60, p)).collect(),
    }
}

fn rifle() -> WeaponProfile {
    WeaponProfile::new("Rifle", 2, 4, 4, 0, 1)
        .unwrap()
        .with_range(Tenths::meters(24))
        .unwrap()
}

fn blade() -> WeaponProfile {
    WeaponProfile::new("Blade", 2, 3, 4, 0, 1)
        .unwrap()
        .with_kind(WeaponKind::Close)
}

fn army(spots: &[Spot], owner: Player) -> Army {
    let units = spots
        .iter()
        .filter(|s| s.owner == owner)
        .map(|s| {
            let models = s
                .models
                .iter()
                .map(|&(move_tenths, _)| {
                    ModelProfile::new(
                        4,
                        4,
                        None,
                        1,
                        Tenths(10),
                        Tenths(move_tenths),
                        Tenths(20),
                        vec![rifle(), blade()],
                    )
                    .unwrap()
                })
                .collect();
            UnitProfile::new(s.name, models).unwrap()
        })
        .collect();
    Army::new("Test", units).unwrap()
}

/// A session in round 1, player A's turn, with every unit standing where
/// `spots` says. Player A's spots come first; unit ids follow `spots`.
fn session(spots: &[Spot], terrain: Vec<TerrainPiece>) -> MatchSession {
    let field = Battlefield::new(
        "Open Field",
        Tenths::meters(60),
        Tenths::meters(44),
        Zone::new(Position::new(0, 0), Position::new(600, 100)),
        Zone::new(Position::new(0, 100), Position::new(600, 440)),
    )
    .unwrap()
    .with_terrain(terrain)
    .unwrap();
    let (mut game, _) = Match::from_armies(
        MatchSettings::default(),
        &field,
        &army(spots, Player::A),
        &army(spots, Player::B),
        &mut Script(vec![6, 1]),
    )
    .unwrap();
    while let Some(player) = game.placing() {
        let unit = game.unplaced_units(player)[0];
        let positions = spots[unit.0 as usize]
            .models
            .iter()
            .map(|&(_, (x, y))| Position::new(x, y))
            .collect();
        game.apply(
            Order::Place {
                player,
                unit,
                positions,
            },
            &mut Script(vec![]),
        )
        .unwrap();
    }
    assert_eq!(game.turn(), Some(Player::A));
    MatchSession::of(game, 7)
}

fn pt(x: i32, y: i32) -> Point {
    Point { x, y }
}

fn path(model: u32, points: &[(i32, i32)]) -> PathJson {
    PathJson {
        model,
        points: points.iter().map(|&(x, y)| pt(x, y)).collect(),
    }
}

fn act(unit: u32, action: ActionJson) -> OrderJson {
    OrderJson::Act {
        player: Owner::A,
        unit,
        action,
    }
}

fn mv(unit: u32, paths: Vec<PathJson>) -> OrderJson {
    act(unit, ActionJson::Move { paths })
}

fn reason(check: CheckResult) -> String {
    assert!(!check.ok, "expected the rules to refuse the order");
    check.reason.unwrap()
}

/// A's "Line Squad" at y 5 m, B's "Raiders" far off.
fn squad_and_far_enemy() -> MatchSession {
    session(
        &[
            spot(Player::A, "Line Squad", &[(100, 50), (115, 50), (130, 50)]),
            spot(Player::B, "Raiders", &[(500, 400)]),
        ],
        vec![],
    )
}

#[test]
fn orders_read_from_the_page_json() {
    let json = r#"{"kind":"act","player":"A","unit":0,"action":{"kind":"move","paths":[{"model":0,"points":[{"x":100,"y":90}]}]}}"#;
    let order: OrderJson = serde_json::from_str(json).unwrap();
    assert_eq!(order, mv(0, vec![path(0, &[(100, 90)])]));
    let back = serde_json::to_string(&order).unwrap();
    assert_eq!(back, json);
    for json in [
        r#"{"kind":"endActivation","player":"A"}"#,
        r#"{"kind":"pass","player":"B"}"#,
        r#"{"kind":"act","player":"A","unit":1,"action":{"kind":"shoot","target":2}}"#,
        r#"{"kind":"act","player":"A","unit":1,"action":{"kind":"charge","target":2,"paths":[]}}"#,
    ] {
        let order: OrderJson = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_string(&order).unwrap(), json);
    }
}

#[test]
fn an_accepted_order_returns_the_new_snapshot_and_events() {
    let mut s = squad_and_far_enemy();
    let json = s.apply_order_json(
        r#"{"kind":"act","player":"A","unit":0,"action":{"kind":"move","paths":[{"model":0,"points":[{"x":100,"y":65}]}]}}"#,
    );
    assert!(
        json.starts_with(r#"{"result":"accepted","snapshot":{"#),
        "{json}"
    );
    assert!(json.contains(r#"{"kind":"unitMoved","unit":0,"paths":[{"model":0,"points":[{"x":100,"y":50},{"x":100,"y":65}]}]}"#), "{json}");
    let snapshot = s.snapshot();
    assert_eq!(snapshot.models[0].at, Some(pt(100, 65)));
    assert_eq!(snapshot.active_unit, Some(0));
    assert_eq!(snapshot.actions_left, Some(1));
    assert!(snapshot.units[0].activated_this_round);
    assert!(snapshot.units[0].has_moved);
}

#[test]
fn a_refused_order_returns_the_rules_reason() {
    let mut s = squad_and_far_enemy();
    let before = s.snapshot();
    let result = s.apply(mv(0, vec![path(0, &[(100, 111)])]));
    assert_eq!(
        result,
        OrderResult::Rejected {
            reason: "unit 0 model 0's path is longer than its Move".to_owned()
        }
    );
    assert_eq!(s.snapshot(), before, "a refused order changes nothing");
    let json = s.apply_order_json("not an order");
    assert!(
        json.starts_with(r#"{"result":"rejected","reason":"the page sent something unreadable"#)
    );
}

#[test]
fn checking_changes_nothing() {
    let s = squad_and_far_enemy();
    let before = s.game().clone();
    let check = s.check(mv(0, vec![path(0, &[(100, 65)])]));
    assert_eq!(
        check,
        CheckResult {
            ok: true,
            reason: None
        }
    );
    let _ = s.check_order_json(r#"{"kind":"pass","player":"A"}"#);
    let _ = s.open_actions(0);
    let _ = s.move_used(0, &[path(0, &[(100, 90)])]);
    let _ = s.charge_needs(0, &[path(0, &[(100, 90)])]);
    assert_eq!(*s.game(), before);
}

#[test]
fn snapshot_shows_whose_turn_and_who_can_act() {
    let s = squad_and_far_enemy();
    let snapshot = s.snapshot();
    assert_eq!(snapshot.turn, Some(Owner::A));
    assert_eq!(snapshot.active_unit, None);
    assert_eq!(snapshot.actions_left, None);
    assert_eq!(snapshot.eligible_units, vec![0]);
    assert!(!snapshot.units[0].activated_this_round);
    let json = serde_json::to_string(&snapshot).unwrap();
    assert!(
        json.contains(r#""turn":"A","activeUnit":null,"actionsLeft":null,"eligibleUnits":[0]"#)
    );
}

#[test]
fn end_activation_and_pass_hand_the_turn_over() {
    let mut s = squad_and_far_enemy();
    s.apply(mv(0, vec![path(0, &[(100, 65)])]));
    let OrderResult::Accepted { snapshot, events } =
        s.apply(OrderJson::EndActivation { player: Owner::A })
    else {
        panic!("end activation refused");
    };
    assert_eq!(snapshot.turn, Some(Owner::B));
    assert_eq!(snapshot.active_unit, None);
    assert!(events.contains(&EventJson::TurnStarted { player: Owner::B }));

    let OrderResult::Accepted { events, .. } = s.apply(OrderJson::Pass { player: Owner::B }) else {
        panic!("pass refused");
    };
    assert_eq!(
        events[0],
        EventJson::Passed {
            player: Owner::B,
            automatic: false
        }
    );
    // A has no unit left to activate, so A passes too and the round ends.
    assert!(events.contains(&EventJson::RoundEnded { round: 1 }));
}

#[test]
fn a_second_action_ends_the_activation() {
    let mut s = squad_and_far_enemy();
    s.apply(mv(0, vec![path(0, &[(100, 65)])]));
    let OrderResult::Accepted { snapshot, events } = s.apply(mv(0, vec![path(0, &[(100, 50)])]))
    else {
        panic!("second move refused");
    };
    assert!(events.contains(&EventJson::ActivationEnded { unit: 0 }));
    assert_eq!(snapshot.active_unit, None);
    assert_ne!(snapshot.turn, Some(Owner::A));
}

#[test]
fn move_used_on_flat_ground() {
    let s = squad_and_far_enemy();
    // The longest path is 4.2 m.
    let used = s.move_used(0, &[path(0, &[(100, 92)]), path(1, &[(115, 80)])]);
    assert_eq!(
        used,
        Some(MoveUsed {
            model: 0,
            used: 42,
            of: 60
        })
    );
}

#[test]
fn move_used_over_a_block_counts_the_climbs() {
    // A 1 m tall block across the path, from y 6.5 to 7.5.
    let block = TerrainPiece::new(
        "Block",
        vec![
            Position::new(50, 65),
            Position::new(150, 65),
            Position::new(150, 75),
            Position::new(50, 75),
        ],
        Tenths(10),
    )
    .unwrap();
    let s = session(
        &[
            spot(Player::A, "Line Squad", &[(100, 50)]),
            spot(Player::B, "Raiders", &[(500, 400)]),
        ],
        vec![block],
    );
    let used = s.move_used(0, &[path(0, &[(100, 90)])]).unwrap();
    assert_eq!((used.used, used.of), (60, 60), "4 m, 1 m up and 1 m down");
    assert_eq!(s.path_cost(0, 0, &[pt(100, 90)]), Some(60));
}

#[test]
fn move_used_picks_the_largest_share() {
    let s = session(
        &[
            Spot {
                owner: Player::A,
                name: "Mixed",
                models: vec![(50, (100, 50)), (80, (120, 50))],
            },
            spot(Player::B, "Raiders", &[(500, 400)]),
        ],
        vec![],
    );
    // 4 of 5 m is a larger share than 6 of 8 m.
    let used = s.move_used(0, &[path(0, &[(100, 90)]), path(1, &[(120, 110)])]);
    assert_eq!(
        used,
        Some(MoveUsed {
            model: 0,
            used: 40,
            of: 50
        })
    );
}

#[test]
fn ending_too_close_to_an_enemy_is_refused_with_the_reason() {
    let s = session(
        &[
            spot(Player::A, "Line Squad", &[(150, 95)]),
            spot(Player::B, "Raiders", &[(200, 120)]),
        ],
        vec![],
    );
    // Ends with its base 0.5 m from the enemy's.
    let why = reason(s.check(mv(0, vec![path(0, &[(185, 120)])])));
    assert_eq!(
        why,
        "unit 0 model 0 would end within 1.0 m of enemy unit 1 model 0"
    );
}

#[test]
fn charge_needs_rounds_the_longest_path_up() {
    let s = squad_and_far_enemy();
    let charge = |len: i32| s.charge_needs(0, &[path(0, &[(100, 50 + len)])]);
    assert_eq!(charge(70), Some(7), "7 m needs 7");
    assert_eq!(charge(61), Some(7), "6.1 m needs 7");
    assert_eq!(charge(60), Some(6));
    assert_eq!(charge(121), None, "12.1 m is past what 2 dice roll");
    assert_eq!(charge(120), Some(12));
    // The longest of several paths decides.
    assert_eq!(
        s.charge_needs(0, &[path(0, &[(100, 80)]), path(1, &[(115, 101)])]),
        Some(6)
    );
}

#[test]
fn a_charge_past_12_m_is_refused_with_the_reason() {
    let s = session(
        &[
            spot(Player::A, "Line Squad", &[(100, 50)]),
            spot(Player::B, "Raiders", &[(100, 185)]),
        ],
        vec![],
    );
    let order = act(
        0,
        ActionJson::Charge {
            target: 1,
            paths: vec![path(0, &[(100, 171)])],
        },
    );
    assert_eq!(
        reason(s.check(order)),
        "unit 0 model 0's charge path is longer than 12.0 m"
    );
    assert_eq!(s.charge_needs(0, &[path(0, &[(100, 171)])]), None);
}

/// A's "Line Squad" in combat with B's "Brutes"; A's "Gunners" free; B's
/// "Raiders" 15 m from the Gunners.
fn skirmish() -> MatchSession {
    session(
        &[
            spot(Player::A, "Line Squad", &[(100, 90)]),
            spot(Player::A, "Gunners", &[(300, 50)]),
            spot(Player::B, "Brutes", &[(100, 105)]),
            spot(Player::B, "Raiders", &[(300, 200)]),
        ],
        vec![],
    )
}

#[test]
fn a_unit_in_combat_can_fight_or_withdraw() {
    let s = skirmish();
    assert_eq!(
        s.open_actions(0),
        OpenActions {
            unit: 0,
            can_move: false,
            can_charge: false,
            can_withdraw: true,
            shoot: vec![],
            fight: vec![2],
        }
    );
}

#[test]
fn shoot_targets_leave_out_a_unit_in_combat() {
    let s = skirmish();
    let open = s.open_actions(1);
    assert_eq!(open.shoot, vec![3]);
    assert!(open.can_move && open.can_charge && !open.can_withdraw);
    assert!(open.fight.is_empty());
    assert_eq!(
        reason(s.check(act(1, ActionJson::Shoot { target: 2 }))),
        "unit 2 is in combat; units in combat can't be shot"
    );
}

#[test]
fn a_unit_that_shot_can_still_move_or_charge() {
    let mut s = skirmish();
    let OrderResult::Accepted { .. } = s.apply(act(1, ActionJson::Shoot { target: 3 })) else {
        panic!("shot refused");
    };
    let open = s.open_actions(1);
    assert!(open.can_move && open.can_charge);
    assert!(open.shoot.is_empty());
}

#[test]
fn nothing_to_shoot_at_beyond_range() {
    let s = squad_and_far_enemy();
    assert!(s.open_actions(0).shoot.is_empty());
}

#[test]
fn a_withdrawal_ending_too_close_is_refused() {
    let s = skirmish();
    // Ends 0.8 m from the Brutes model, base edge to base edge.
    let order = act(
        0,
        ActionJson::Withdraw {
            paths: vec![path(0, &[(100, 87)])],
        },
    );
    assert_eq!(
        reason(s.check(order)),
        "unit 0 model 0 would end within 1.0 m of enemy unit 2 model 0"
    );
    let order = act(
        0,
        ActionJson::Withdraw {
            paths: vec![path(0, &[(100, 60)])],
        },
    );
    assert!(s.check(order).ok);
}

#[test]
fn events_mirror_a_fight() {
    let mut s = skirmish();
    let OrderResult::Accepted { events, .. } = s.apply(act(0, ActionJson::Fight { target: 2 }))
    else {
        panic!("fight refused");
    };
    let fight = events
        .iter()
        .find(|e| matches!(e, EventJson::Fight { .. }))
        .unwrap();
    let json = serde_json::to_string(fight).unwrap();
    assert!(json.starts_with(r#"{"kind":"fight","attacker":0,"defender":2,"strikes":{"unit":0,"strikers":[0],"targets":[0],"log":["#), "{json}");
    assert!(json.contains(r#""totals":{"hits":"#) && json.contains(r#""failedSaves":"#));
}
