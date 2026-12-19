//! Tests for the match flow across the bridge (change `add-match-flow`):
//! starting at deployment, the first-player roll, live control, the latest
//! scoring and each way a match ends, every value from the rules.
//!
//! Matches are on an open 60 m by 44 m battlefield with player A's zone
//! along y 0 to 10 m and player B's everything above it, and objectives
//! West at (10, 8), North at (30, 8) and South at (30, 36). Orders roll
//! scripted dice. Positions are in tenths of a meter.

use rules::army::{Army, ModelProfile, UnitProfile, WeaponProfile};
use rules::battlefield::{Battlefield, Objective, Position, Tenths, TerrainPiece, Zone};
use rules::dice::Dice;
use rules::turn::Player;

use super::snapshot::reason_for;
use super::*;

const STARTER_MAP: &str = include_str!("../../../data/maps/foundry-crossing.toml");
const NINTH_BASTION: &str = include_str!("../../../data/factions/ninth-bastion.toml");
const CINDER_HOST: &str = include_str!("../../../data/factions/cinder-host.toml");

const WEST: usize = 0;
const NORTH: usize = 1;
const SOUTH: usize = 2;

/// Dice that roll the given numbers in order.
struct Script(Vec<u8>);

impl Dice for Script {
    fn roll_d6(&mut self) -> u8 {
        self.0.remove(0)
    }
}

fn field() -> Battlefield {
    Battlefield::new(
        "Open Field",
        Tenths::meters(60),
        Tenths::meters(44),
        Zone::new(Position::new(0, 0), Position::new(600, 100)),
        Zone::new(Position::new(0, 100), Position::new(600, 440)),
    )
    .unwrap()
    .with_objectives(vec![
        Objective::new("West", Position::new(100, 80)),
        Objective::new("North", Position::new(300, 80)),
        Objective::new("South", Position::new(300, 360)),
    ])
    .unwrap()
}

/// One-model units: 1 m base, Move 6 m, Health 1, Armor 4+, and a
/// one-shot rifle that reaches across the table.
fn army(count: usize) -> Army {
    let rifle = WeaponProfile::new("Long Rifle", 1, 4, 4, 0, 1)
        .unwrap()
        .with_range(Tenths::meters(60))
        .unwrap();
    let trooper = ModelProfile::new(
        4,
        4,
        None,
        1,
        Tenths(10),
        Tenths(60),
        Tenths(20),
        vec![rifle],
    )
    .unwrap();
    let units = (0..count)
        .map(|i| UnitProfile::new(format!("Trooper {i}"), vec![trooper.clone()]).unwrap())
        .collect();
    Army::new("Test", units).unwrap()
}

/// A session in round 1 with player A first: player A's one-model units
/// stand at `a` and player B's at `b`; unit ids follow `a` then `b`.
fn match_at(a: &[(i32, i32)], b: &[(i32, i32)]) -> MatchSession {
    let (game, events) = Match::from_armies(
        MatchSettings::default(),
        &field(),
        &army(a.len()),
        &army(b.len()),
        &mut Script(vec![6, 1]),
    )
    .unwrap();
    let mut session = MatchSession::of(game, 7);
    session.record(&events);
    let spots: Vec<_> = a.iter().chain(b).copied().collect();
    while let Some(player) = session.game.placing() {
        let unit = session.game.unplaced_units(player)[0];
        let (x, y) = spots[unit.0 as usize];
        ok(
            &mut session,
            Order::Place {
                player,
                unit,
                positions: vec![Position::new(x, y)],
            },
            &[],
        );
    }
    assert_eq!(session.game.turn(), Some(Player::A));
    session
}

/// Gives `order` with `dice`, as the page would, keeping its events.
fn ok(session: &mut MatchSession, order: Order, dice: &[u8]) {
    let events = session
        .game
        .apply(order.clone(), &mut Script(dice.to_vec()))
        .unwrap_or_else(|e| panic!("{order:?} refused: {e}"));
    session.record(&events);
}

/// Ends the round in progress: whoever's turn it is ends their activation
/// or passes, until the round changes or the match ends.
fn finish_round(session: &mut MatchSession) {
    let round = session.game.round();
    while let Some(player) = session.game.turn() {
        if session.game.round() != round {
            break;
        }
        let order = match session.game.active_unit() {
            Some(_) => Order::EndActivation { player },
            None => Order::Pass { player },
        };
        ok(session, order, &[]);
    }
}

/// Lets the other player pass if it is not `player`'s turn, so `player`
/// can act next.
fn turn_to(session: &mut MatchSession, player: Player) {
    if session.game.turn() != Some(player) {
        let other = player.other();
        ok(session, Order::Pass { player: other }, &[]);
    }
    assert_eq!(session.game.turn(), Some(player));
}

/// `player` moves one-model `unit` to (x, y) and ends its activation.
fn move_to(session: &mut MatchSession, player: Player, unit: u32, x: i32, y: i32) {
    turn_to(session, player);
    let action = rules::turn::Action::Move {
        paths: vec![(0, vec![Position::new(x, y)])],
    };
    ok(
        session,
        Order::Act {
            player,
            unit: UnitId(unit),
            action,
        },
        &[],
    );
    if session.game.active_unit().is_some() {
        ok(session, Order::EndActivation { player }, &[]);
    }
}

/// `player`'s `unit` shoots one-model `target` and destroys it: hit 6,
/// harm 6, save 1.
fn destroy(session: &mut MatchSession, player: Player, unit: u32, target: u32) {
    turn_to(session, player);
    let action = rules::turn::Action::Shoot {
        target: UnitId(target),
    };
    ok(
        session,
        Order::Act {
            player,
            unit: UnitId(unit),
            action,
        },
        &[6, 6, 1],
    );
    assert!(session.game.unit(UnitId(target)).unwrap().destroyed());
    if session.game.active_unit().is_some() {
        ok(session, Order::EndActivation { player }, &[]);
    }
}

fn result(session: &MatchSession) -> ResultView {
    session.snapshot().result.expect("the match has ended")
}

#[test]
fn a_started_match_stops_at_deployment() {
    let session = MatchSession::start_seeded(STARTER_MAP, NINTH_BASTION, CINDER_HOST, 42).unwrap();
    let s = session.snapshot();
    assert_eq!(s.phase, Phase::Deploying);
    assert_eq!((s.round, s.round_count), (0, 5));
    assert!(s.models.iter().all(|m| !m.on_battlefield && m.at.is_none()));
    let placing = s.placing.expect("someone places first");
    let own: Vec<u32> = s
        .units
        .iter()
        .filter(|u| u.owner == placing)
        .map(|u| u.id)
        .collect();
    assert_eq!(s.unplaced, own);
    assert!(!s.first_player_rolls.is_empty());
    let [a, b] = *s.first_player_rolls.last().unwrap();
    assert_eq!(placing, if a > b { Owner::A } else { Owner::B });
    assert_eq!(s.zones.len(), 2);
    assert_eq!(
        (s.zones[1].owner, s.zones[1].min, s.zones[1].max),
        (Owner::B, Point { x: 0, y: 340 }, Point { x: 600, y: 440 })
    );
    assert_eq!(s.spread_distance, 20);
    assert_eq!(s.scores, [0, 0]);
    assert!(s.last_scoring.is_none() && s.result.is_none());
}

#[test]
fn the_seed_decides_the_dice() {
    let start = |seed| {
        MatchSession::start_seeded(STARTER_MAP, NINTH_BASTION, CINDER_HOST, seed)
            .unwrap()
            .snapshot()
            .first_player_rolls
    };
    assert_eq!(start(42), start(42));
    // Some seed rolls differently from seed 42.
    assert!((0..20).any(|seed| start(seed) != start(42)));
}

#[test]
fn either_army_for_either_player() {
    let mirror = MatchSession::start_seeded(STARTER_MAP, CINDER_HOST, CINDER_HOST, 1).unwrap();
    let count =
        |s: &MatchSession, owner| s.game.units().iter().filter(|u| u.owner() == owner).count();
    assert_eq!(
        (count(&mirror, Player::A), count(&mirror, Player::B)),
        (6, 6)
    );
    let swapped = MatchSession::start_seeded(STARTER_MAP, CINDER_HOST, NINTH_BASTION, 1).unwrap();
    assert_eq!(
        (count(&swapped, Player::A), count(&swapped, Player::B)),
        (6, 5)
    );
    assert_eq!(swapped.game.units()[0].name(), "Host Caller");
}

// Scenario: Higher roll
#[test]
fn higher_roll() {
    let (game, events) = Match::from_armies(
        MatchSettings::default(),
        &field(),
        &army(1),
        &army(1),
        &mut Script(vec![5, 3]),
    )
    .unwrap();
    let mut session = MatchSession::of(game, 7);
    session.record(&events);
    let s = session.snapshot();
    assert_eq!(s.first_player_rolls, vec![[5, 3]]);
    assert_eq!(s.placing, Some(Owner::A));
}

// Scenario: Tie rolled again
#[test]
fn tie_rolled_again() {
    let (game, events) = Match::from_armies(
        MatchSettings::default(),
        &field(),
        &army(1),
        &army(1),
        &mut Script(vec![4, 4, 2, 6]),
    )
    .unwrap();
    let mut session = MatchSession::of(game, 7);
    session.record(&events);
    let s = session.snapshot();
    assert_eq!(s.first_player_rolls, vec![[4, 4], [2, 6]]);
    assert_eq!(s.placing, Some(Owner::B));
    assert_eq!(s.unplaced, vec![1]);
}

#[test]
fn placing_moves_through_deployment_into_round_1() {
    let (game, events) = Match::from_armies(
        MatchSettings::default(),
        &field(),
        &army(2),
        &army(1),
        &mut Script(vec![6, 1]),
    )
    .unwrap();
    let mut session = MatchSession::of(game, 7);
    session.record(&events);
    assert_eq!(session.snapshot().unplaced, vec![0, 1]);
    // Player A places their second unit first.
    let place = |unit: u32, player, x, y| OrderJson::Place {
        player,
        unit,
        positions: vec![Point { x, y }],
    };
    assert!(matches!(
        session.apply(place(1, Owner::A, 300, 50)),
        OrderResult::Accepted { .. }
    ));
    let s = session.snapshot();
    assert_eq!((s.placing, s.unplaced.clone()), (Some(Owner::B), vec![2]));
    session.apply(place(2, Owner::B, 300, 390));
    assert_eq!(session.snapshot().unplaced, vec![0]);
    session.apply(place(0, Owner::A, 200, 50));
    let s = session.snapshot();
    assert_eq!(s.phase, Phase::Playing);
    assert_eq!((s.round, s.placing, s.turn), (1, None, Some(Owner::A)));
    assert!(s.unplaced.is_empty());
}

#[test]
fn live_control_comes_from_the_rules_counts() {
    // A: 0 on North, 1 on North, 2 on West. B: 3 on North, 4 on South.
    let session = match_at(
        &[(290, 60), (310, 60), (100, 60)],
        &[(300, 110), (300, 380)],
    );
    let s = session.snapshot();
    let counts: Vec<_> = s.control.iter().map(|c| c.counts).collect();
    let expected: Vec<[u32; 2]> = session
        .game
        .objective_counts()
        .into_iter()
        .map(|[a, b]| [a as u32, b as u32])
        .collect();
    assert_eq!(counts, expected);
    assert_eq!(counts, vec![[1, 0], [2, 1], [0, 1]]);
    let controllers: Vec<_> = s.control.iter().map(|c| c.controller).collect();
    assert_eq!(
        controllers,
        vec![Some(Owner::A), Some(Owner::A), Some(Owner::B)]
    );
}

#[test]
fn equal_counts_control_nothing() {
    let session = match_at(&[(300, 60)], &[(300, 110)]);
    let north = session.snapshot().control[NORTH];
    assert_eq!((north.counts, north.controller), ([1, 1], None));
}

#[test]
fn the_latest_scoring_and_points_gained() {
    // A holds West and North, B holds South.
    let mut session = match_at(&[(100, 60), (300, 60)], &[(300, 380)]);
    finish_round(&mut session);
    let scoring = session.snapshot().last_scoring.unwrap();
    assert_eq!(scoring.round, 1);
    assert_eq!(
        scoring.control,
        vec![Some(Owner::A), Some(Owner::A), Some(Owner::B)]
    );
    assert_eq!((scoring.gained, scoring.scores), ([2, 1], [2, 1]));
    // Round 2: player B (first this round) passes, A moves off West.
    move_to(&mut session, Player::A, 0, 160, 60);
    finish_round(&mut session);
    let s = session.snapshot();
    let scoring = s.last_scoring.unwrap();
    assert_eq!(scoring.round, 2);
    assert_eq!(scoring.control[WEST], None);
    assert_eq!(scoring.control[SOUTH], Some(Owner::B));
    assert_eq!((scoring.gained, scoring.scores), ([1, 1], [3, 2]));
    assert_eq!(s.scores, [3, 2]);
    assert_eq!(s.round, 3);
}

// Scenario: Won on score
#[test]
fn won_on_score() {
    // A holds West and North for rounds 1 and 2, then North alone; B
    // holds South every round: 7 to 5.
    let mut session = match_at(&[(100, 60), (300, 60)], &[(300, 380)]);
    finish_round(&mut session);
    finish_round(&mut session);
    move_to(&mut session, Player::A, 0, 160, 60);
    for _ in 3..=5 {
        finish_round(&mut session);
    }
    let s = session.snapshot();
    assert_eq!(s.phase, Phase::Ended);
    assert_eq!(s.scores, [7, 5]);
    assert_eq!(
        result(&session),
        ResultView {
            winner: Some(Owner::A),
            reason: ResultReason::Score,
            round: 5
        }
    );
    assert_eq!(s.last_scoring.unwrap().round, 5);
}

// Scenario: Draw on score
#[test]
fn draw_on_score() {
    // Each side holds one objective for 4 rounds, then both leave: 4 to 4.
    let mut session = match_at(&[(300, 60)], &[(300, 380)]);
    for _ in 1..=4 {
        finish_round(&mut session);
    }
    move_to(&mut session, Player::B, 1, 360, 380);
    move_to(&mut session, Player::A, 0, 360, 60);
    finish_round(&mut session);
    let s = session.snapshot();
    assert_eq!(s.scores, [4, 4]);
    assert_eq!(
        result(&session),
        ResultView {
            winner: None,
            reason: ResultReason::Score,
            round: 5
        }
    );
    let json = serde_json::to_string(&s).unwrap();
    assert!(json.contains(r#""result":{"winner":null,"reason":"score","round":5}"#));
}

// Scenario: Wipeout
#[test]
fn wipeout() {
    let mut session = match_at(&[(200, 60)], &[(200, 380)]);
    finish_round(&mut session);
    finish_round(&mut session);
    destroy(&mut session, Player::A, 0, 1);
    let s = session.snapshot();
    assert_eq!(s.phase, Phase::Ended);
    assert_eq!(
        result(&session),
        ResultView {
            winner: Some(Owner::A),
            reason: ResultReason::Wipeout,
            round: 3
        }
    );
    // A wipeout ends the round unscored.
    assert_eq!(s.last_scoring.unwrap().round, 2);
}

// Scenario: Wipeout beats a higher score
#[test]
fn wipeout_beats_a_higher_score() {
    // A: shooters 0 (on West) and 1. B: 2 on North, 3 on South.
    let mut session = match_at(&[(100, 60), (200, 60)], &[(300, 110), (300, 380)]);
    for _ in 1..=3 {
        finish_round(&mut session);
    }
    assert_eq!(session.snapshot().scores, [3, 6]);
    destroy(&mut session, Player::A, 0, 2);
    destroy(&mut session, Player::A, 1, 3);
    let s = session.snapshot();
    assert_eq!(s.scores, [3, 6]);
    assert_eq!(
        result(&session),
        ResultView {
            winner: Some(Owner::A),
            reason: ResultReason::Wipeout,
            round: 4
        }
    );
}

// Scenario: Both sides wiped out
#[test]
fn both_sides_wiped_out() {
    // No order the rules have yet destroys both sides at once, so this
    // checks how the bridge names the reason when neither side has a unit.
    assert_eq!(reason_for([false, false]), ResultReason::BothWipedOut);
    assert_eq!(reason_for([true, false]), ResultReason::Wipeout);
    assert_eq!(reason_for([false, true]), ResultReason::Wipeout);
    assert_eq!(reason_for([true, true]), ResultReason::Score);
    assert_eq!(
        serde_json::to_string(&ResultReason::BothWipedOut).unwrap(),
        r#""bothWipedOut""#
    );
}

#[test]
fn load_files_names_the_factions_and_rolls_nothing() {
    let files = [
        FactionFile {
            file: "ninth-bastion.toml".to_owned(),
            text: NINTH_BASTION.to_owned(),
        },
        FactionFile {
            file: "cinder-host.toml".to_owned(),
            text: CINDER_HOST.to_owned(),
        },
    ];
    let LoadResult::Loaded { factions, table } = load_files(STARTER_MAP, &files) else {
        panic!("the starter files load");
    };
    assert_eq!(factions, vec!["Ninth Bastion", "Cinder Host"]);
    assert_eq!(table.phase, Phase::Setup);
    assert!(table.units.is_empty() && table.models.is_empty());
    assert!(table.first_player_rolls.is_empty());
    assert_eq!((table.width, table.depth, table.round_count), (600, 440, 5));
    let json = load_files_json(STARTER_MAP, &serde_json::to_string(&files).unwrap());
    assert!(json.starts_with(r#"{"result":"loaded","factions":["Ninth Bastion","Cinder Host"]"#));
}

#[test]
fn load_files_lists_every_problem() {
    let map = STARTER_MAP.replace(
        "[zones.b]\nmin = [0, 34]\nmax = [60, 44]",
        "[zones.b]\nmin = [0, 32]\nmax = [60, 46]",
    );
    let files = [
        FactionFile {
            file: "ninth-bastion.toml".to_owned(),
            text: NINTH_BASTION.to_owned(),
        },
        FactionFile {
            file: "broken.toml".to_owned(),
            text: "name = 3".to_owned(),
        },
    ];
    let LoadResult::Rejected { problems } = load_files(&map, &files) else {
        panic!("the files are rejected");
    };
    assert_eq!(problems[0].file, MAP_FILE);
    assert_eq!(problems[0].location, vec!["zone b (player B)".to_owned()]);
    assert!(
        problems.iter().any(|p| p.file == "broken.toml"),
        "{problems:?}"
    );
}

/// A session in deployment, player A placing first: player A's units of
/// `a` models each (1 m bases), then one model for player B, on [`field`]
/// with a crate from (12, 4) to (14, 8) in player A's zone.
fn deploying(a: &[usize]) -> MatchSession {
    let crate_piece = TerrainPiece::new(
        "Crate",
        vec![
            Position::new(120, 40),
            Position::new(140, 40),
            Position::new(140, 80),
            Position::new(120, 80),
        ],
        Tenths(10),
    )
    .unwrap();
    let trooper = army(1).units()[0].models()[0].clone();
    let units = a
        .iter()
        .map(|&n| UnitProfile::new(format!("Squad of {n}"), vec![trooper.clone(); n]).unwrap())
        .collect();
    let (game, events) = Match::from_armies(
        MatchSettings::default(),
        &field().with_terrain(vec![crate_piece]).unwrap(),
        &Army::new("Test", units).unwrap(),
        &army(1),
        &mut Script(vec![6, 1]),
    )
    .unwrap();
    let mut session = MatchSession::of(game, 7);
    session.record(&events);
    session
}

fn place(unit: u32, at: &[(i32, i32)]) -> OrderJson {
    OrderJson::Place {
        player: Owner::A,
        unit,
        positions: at.iter().map(|&(x, y)| Point { x, y }).collect(),
    }
}

#[test]
fn a_formation_over_the_zone_line_is_refused() {
    // Seven models clicked at (30, 9): the front row at y 10 m crosses
    // player A's zone line (page: "Front row over the zone line").
    let session = deploying(&[7]);
    let front = [(260, 100), (280, 100), (300, 100), (320, 100), (340, 100)];
    let at: Vec<_> = front.into_iter().chain([(290, 80), (310, 80)]).collect();
    let check = session.check(place(0, &at));
    assert!(!check.ok);
    let reason = check.reason.unwrap();
    assert!(
        reason.contains("model") && reason.contains("outside the deployment zone"),
        "{reason}"
    );
}

#[test]
fn a_model_on_a_crate_is_refused() {
    // Page: "Preview on a crate".
    let session = deploying(&[1]);
    let reason = session.check(place(0, &[(130, 60)])).reason.unwrap();
    assert!(
        reason.contains("unit 0 model 0") && reason.contains("over terrain"),
        "{reason}"
    );
}

#[test]
fn a_formation_inside_the_zone_is_accepted_and_placed() {
    // Page: "Valid preview" and "Confirm a valid preview".
    let mut session = deploying(&[5]);
    let at = [(260, 50), (280, 50), (300, 50), (320, 50), (340, 50)];
    assert!(session.check(place(0, &at)).ok);
    assert!(matches!(
        session.apply(place(0, &at)),
        OrderResult::Accepted { .. }
    ));
    let s = session.snapshot();
    assert_eq!(s.placing, Some(Owner::B));
    let placed: Vec<_> = s
        .models
        .iter()
        .filter(|m| m.unit == 0)
        .map(|m| m.at)
        .collect();
    let expected: Vec<_> = at.iter().map(|&(x, y)| Some(Point { x, y })).collect();
    assert_eq!(placed, expected);
}
