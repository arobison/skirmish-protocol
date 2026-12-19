//! Scenario tests for objectives, control and scoring (spec: `objectives`)
//! and the match end by score (spec: `turn-sequence`).
//!
//! Movement does not exist yet, so these tests skip deployment and put
//! models where each scenario needs them (design.md of `add-objectives`).

use super::*;
use crate::battlefield::{Tenths, Zone};
use crate::dice::ScriptedDice;

const A: Player = Player::A;
const B: Player = Player::B;
const NORTH: usize = 0;
const CENTER: usize = 1;
const SOUTH: usize = 2;

/// The test map: 60 m by 44 m, with North at (30, 8), Center at (30, 22)
/// and South at (30, 36).
fn field() -> Battlefield {
    Battlefield::new(
        "Test Field",
        Tenths::meters(60),
        Tenths::meters(44),
        Zone::new(Position::new(0, 0), Position::new(600, 120)),
        Zone::new(Position::new(0, 320), Position::new(600, 440)),
    )
    .unwrap()
    .with_objectives(vec![
        Objective::new("North", Position::new(300, 80)),
        Objective::new("Center", Position::new(300, 220)),
        Objective::new("South", Position::new(300, 360)),
    ])
    .unwrap()
}

/// A match on [`field`] whose round 1 has started with player A first.
/// Units are player A's `a` then player B's `b`, given as model counts;
/// every model has a 1 m base, and every unit one test action a round and
/// the power to destroy. Every model stands near the left edge, more than
/// 15 m from any objective.
fn on_field(rounds: u32, a: &[usize], b: &[usize]) -> Match {
    let trooper = ModelProfile::new(
        4,
        4,
        None,
        1,
        Tenths::meters(1),
        Tenths::meters(6),
        Tenths(20),
        vec![],
    )
    .unwrap();
    let mut units = Vec::new();
    for (owner, sizes) in [(A, a), (B, b)] {
        for &n in sizes {
            let profile = UnitProfile::new("", vec![trooper.clone(); n]).unwrap();
            units.push(UnitSetup {
                profile: Some(profile),
                ..UnitSetup::with_test_actions(owner, 1, true)
            });
        }
    }
    let settings = MatchSettings { rounds };
    let mut dice = ScriptedDice::new(&[6, 1]);
    let (mut game, _) = Match::setup(settings, Some(&field()), &units, &mut dice).unwrap();
    for (u, unit) in game.units.iter_mut().enumerate() {
        unit.placed = true;
        for (m, model) in unit.models.iter_mut().enumerate() {
            let at = Position::new(20 + 12 * m as i32, 20 + 15 * u as i32);
            model.position = Some(at);
        }
    }
    game.placing = None;
    game.start_first_round(&mut Vec::new());
    game
}

/// Puts model `model` of unit `unit` with its center at (x, y) tenths.
fn put(game: &mut Match, unit: u32, model: u32, x: i32, y: i32) {
    game.units[unit as usize].models[model as usize].position = Some(Position::new(x, y));
}

/// Puts the first `count` models of `unit` within control range of
/// `objective`: player A's just below it and player B's just above.
fn crowd(game: &mut Match, unit: u32, count: u32, objective: usize) {
    let at = game.battlefield().unwrap().objectives()[objective].at;
    let dy = if game.units[unit as usize].owner == A {
        -6
    } else {
        6
    };
    for m in 0..count {
        put(game, unit, m, at.x.0 - 20 + 12 * m as i32, at.y.0 + dy);
    }
}

/// Moves every model of `unit` back near the left edge.
fn retreat(game: &mut Match, unit: u32) {
    for m in 0..game.units[unit as usize].models.len() as u32 {
        put(game, unit, m, 20 + 12 * m as i32, 20 + 15 * unit as i32);
    }
}

fn ok(game: &mut Match, order: Order) -> Vec<Event> {
    game.apply(order.clone(), &mut ScriptedDice::new(&[]))
        .unwrap_or_else(|e| panic!("{order:?} rejected: {e}"))
}

/// Ends the current round by passing (or ending the activation in
/// progress) until the round changes or the match ends.
fn finish_round(game: &mut Match) -> Vec<Event> {
    let round = game.round();
    let mut events = Vec::new();
    while let Some(player) = game.turn() {
        if game.round() != round {
            break;
        }
        let order = match game.active_unit() {
            Some(_) => Order::EndActivation { player },
            None => Order::Pass { player },
        };
        events.extend(ok(game, order));
    }
    events
}

/// Passes rounds until round `n` has started.
fn reach_round(game: &mut Match, n: u32) {
    while game.round() < n {
        finish_round(game);
    }
}

/// The scoring reported in `events`: (round, control, scores).
fn scored(events: &[Event]) -> Vec<(u32, Vec<Option<Player>>, [u32; 2])> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::RoundScored {
                round,
                control,
                scores,
            } => {
                for (i, &(id, _)) in control.iter().enumerate() {
                    assert_eq!(id, ObjectiveId(i as u32), "control out of order");
                }
                Some((*round, control.iter().map(|&(_, p)| p).collect(), *scores))
            }
            _ => None,
        })
        .collect()
}

fn objective(game: &Match, i: usize) -> Objective {
    game.battlefield().unwrap().objectives()[i].clone()
}

fn destroy(player: Player, unit: u32, target: u32) -> Order {
    Order::Act {
        player,
        unit: UnitId(unit),
        action: Action::Test(TestAction::Destroy(UnitId(target))),
    }
}

// Requirement: Models within control range count

#[test]
fn destroyed_model() {
    // A: units 0 and 1. B: unit 2.
    let mut game = on_field(5, &[1, 1], &[1]);
    // Center is at (30, 22): this base's edge is 1 m from it.
    put(&mut game, 0, 0, 315, 220);
    let center = objective(&game, CENTER);
    assert_eq!(game.models_counting(&center), [1, 0]);
    // A model whose Health is gone no longer counts.
    game.units[0].models[0].health = 0;
    assert_eq!(game.models_counting(&center), [0, 0]);
    game.units[0].models[0].health = 1;
    // Nor does one whose unit was destroyed.
    ok(&mut game, Order::Pass { player: A });
    ok(&mut game, destroy(B, 2, 0));
    assert!(game.unit(UnitId(0)).unwrap().destroyed());
    assert_eq!(game.models_counting(&center), [0, 0]);
}

// Requirement: More models controls an objective

#[test]
fn two_units_of_one_player() {
    // A: units 0 and 1 of 2 models. B: unit 2 of 3 models.
    let mut game = on_field(5, &[2, 2], &[3]);
    crowd(&mut game, 0, 2, CENTER);
    crowd(&mut game, 1, 2, CENTER);
    crowd(&mut game, 2, 3, CENTER);
    assert_eq!(game.models_counting(&objective(&game, CENTER)), [4, 3]);
    let events = finish_round(&mut game);
    assert_eq!(scored(&events), [(1, vec![None, Some(A), None], [1, 0])]);
}

// Requirement: Control is decided at round end

#[test]
fn left_before_the_round_ended() {
    // A: unit 0. B: unit 1.
    let mut game = on_field(5, &[3], &[2]);
    reach_round(&mut game, 2);
    // Player B goes first in round 2 and passes; then player A activates
    // with its models on Center.
    ok(&mut game, Order::Pass { player: B });
    crowd(&mut game, 0, 3, CENTER);
    ok(
        &mut game,
        Order::Act {
            player: A,
            unit: UnitId(0),
            action: Action::Test(TestAction::Step),
        },
    );
    assert_eq!(game.models_counting(&objective(&game, CENTER)), [3, 0]);
    // By the time the round ends, none of them count toward it.
    retreat(&mut game, 0);
    let events = finish_round(&mut game);
    assert_eq!(scored(&events), [(2, vec![None, None, None], [0, 0])]);
}

#[test]
fn held_last_round_lost_this_round() {
    // A: unit 0. B: unit 1.
    let mut game = on_field(5, &[1], &[2]);
    crowd(&mut game, 0, 1, NORTH);
    let events = finish_round(&mut game);
    assert_eq!(scored(&events), [(1, vec![Some(A), None, None], [1, 0])]);
    crowd(&mut game, 1, 2, NORTH);
    let events = finish_round(&mut game);
    assert_eq!(scored(&events), [(2, vec![Some(B), None, None], [1, 1])]);
}

// Requirement: Each controlled objective scores 1 point per round

#[test]
fn split_control() {
    // A: units 0 and 1. B: unit 2.
    let mut game = on_field(5, &[1, 1], &[1]);
    crowd(&mut game, 0, 1, NORTH);
    crowd(&mut game, 1, 1, CENTER);
    crowd(&mut game, 2, 1, SOUTH);
    let events = finish_round(&mut game);
    assert_eq!(
        scored(&events),
        [(1, vec![Some(A), Some(A), Some(B)], [2, 1])]
    );
    assert_eq!(game.scores(), [2, 1]);
}

#[test]
fn scores_add_up() {
    // A: units 0 and 1. B: unit 2.
    let mut game = on_field(5, &[1, 1], &[1]);
    crowd(&mut game, 0, 1, NORTH);
    crowd(&mut game, 1, 1, CENTER);
    crowd(&mut game, 2, 1, SOUTH);
    finish_round(&mut game);
    assert_eq!(game.scores(), [2, 1]);
    retreat(&mut game, 1);
    retreat(&mut game, 2);
    let events = finish_round(&mut game);
    assert_eq!(scored(&events), [(2, vec![Some(A), None, None], [3, 1])]);
    assert_eq!(game.scores(), [3, 1]);
}

#[test]
fn nothing_controlled() {
    let mut game = on_field(5, &[2], &[2]);
    assert_eq!(game.scores(), [0, 0]);
    let events = finish_round(&mut game);
    assert_eq!(scored(&events), [(1, vec![None, None, None], [0, 0])]);
    assert_eq!(game.scores(), [0, 0]);
}

// Requirement: Scoring is reported

#[test]
fn report_order() {
    let mut game = on_field(5, &[1], &[1]);
    crowd(&mut game, 0, 1, CENTER);
    reach_round(&mut game, 2);
    let events = finish_round(&mut game);
    let ended = events
        .iter()
        .position(|e| *e == Event::RoundEnded { round: 2 })
        .unwrap();
    let center = Some(A);
    assert_eq!(
        events[ended..],
        [
            Event::RoundEnded { round: 2 },
            Event::RoundScored {
                round: 2,
                control: vec![
                    (ObjectiveId(0), None),
                    (ObjectiveId(1), center),
                    (ObjectiveId(2), None),
                ],
                scores: [2, 0],
            },
            Event::RoundStarted {
                round: 3,
                first_player: A,
            },
            Event::TurnStarted { player: A },
        ]
    );
}

#[test]
fn no_scoring_when_a_side_is_wiped_out() {
    // A: unit 0. B: unit 1, on South.
    let mut game = on_field(5, &[1], &[1]);
    crowd(&mut game, 1, 1, SOUTH);
    reach_round(&mut game, 3);
    assert_eq!((game.turn(), game.scores()), (Some(A), [0, 2]));
    let events = ok(&mut game, destroy(A, 0, 1));
    assert_eq!(
        events.last(),
        Some(&Event::MatchEnded {
            result: MatchResult { winner: Some(A) }
        })
    );
    assert!(scored(&events).is_empty());
    assert!(!events.contains(&Event::RoundEnded { round: 3 }));
    assert_eq!(game.scores(), [0, 2]);
}

// Requirement: Higher score wins at match end (spec: `turn-sequence`)

/// A 5-round match in round 5, with these scores after round 4. A: units
/// 0 and 1. B: units 2 and 3.
fn last_round(scores: [u32; 2]) -> Match {
    let mut game = on_field(5, &[1, 1], &[1, 1]);
    reach_round(&mut game, 5);
    game.scores = scores;
    game
}

#[test]
fn higher_score_wins() {
    let mut game = last_round([6, 5]);
    crowd(&mut game, 0, 1, NORTH);
    let events = finish_round(&mut game);
    assert_eq!(scored(&events), [(5, vec![Some(A), None, None], [7, 5])]);
    assert_eq!(
        events.last(),
        Some(&Event::MatchEnded {
            result: MatchResult { winner: Some(A) }
        })
    );
    assert_eq!(game.result(), Some(MatchResult { winner: Some(A) }));
}

// Also covers "Both sides survive" until archive removes it: its
// requirement is REMOVED and its test moves here.
// Scenario: Both sides survive
#[test]
fn equal_scores() {
    let mut game = last_round([3, 3]);
    crowd(&mut game, 0, 1, NORTH);
    crowd(&mut game, 2, 1, SOUTH);
    let events = finish_round(&mut game);
    assert_eq!(scored(&events), [(5, vec![Some(A), None, Some(B)], [4, 4])]);
    assert_eq!(game.result(), Some(MatchResult { winner: None }));
    assert!(game.units().iter().all(|u| !u.destroyed()));
}

#[test]
fn last_round_decides_it() {
    let mut game = last_round([6, 5]);
    crowd(&mut game, 2, 1, CENTER);
    crowd(&mut game, 3, 1, SOUTH);
    let events = finish_round(&mut game);
    assert_eq!(scored(&events), [(5, vec![None, Some(B), Some(B)], [6, 7])]);
    assert_eq!(game.result(), Some(MatchResult { winner: Some(B) }));
}

#[test]
fn wipeout_beats_score() {
    // A: unit 0. B: units 1 and 2; unit 1 is destroyed before round 4.
    let mut game = on_field(5, &[1], &[1, 1]);
    ok(&mut game, destroy(A, 0, 1));
    reach_round(&mut game, 4);
    game.scores = [1, 8];
    // Player B goes first in round 4 and passes.
    ok(&mut game, Order::Pass { player: B });
    let events = ok(&mut game, destroy(A, 0, 2));
    assert_eq!(
        events.last(),
        Some(&Event::MatchEnded {
            result: MatchResult { winner: Some(A) }
        })
    );
    assert!(scored(&events).is_empty());
    assert_eq!(game.scores(), [1, 8]);
}

#[test]
fn a_match_without_a_battlefield_reports_no_scoring() {
    let units = [UnitSetup::new(A), UnitSetup::new(B)];
    let (mut game, _) = Match::new(
        MatchSettings { rounds: 1 },
        &units,
        &mut ScriptedDice::new(&[6, 1]),
    )
    .unwrap();
    let events = finish_round(&mut game);
    assert!(scored(&events).is_empty());
    assert_eq!(game.scores(), [0, 0]);
    assert_eq!(game.result(), Some(MatchResult { winner: None }));
}

// The live counts the page shows (`add-match-flow`).

#[test]
fn objective_counts_match_round_end_scoring() {
    // A: units 0 and 1. B: unit 2.
    let mut game = on_field(5, &[2, 2], &[3]);
    crowd(&mut game, 0, 2, NORTH);
    crowd(&mut game, 1, 1, CENTER);
    crowd(&mut game, 2, 3, CENTER);
    let counts = game.objective_counts();
    assert_eq!(counts, vec![[2, 0], [1, 3], [0, 0]]);
    for (i, &c) in counts.iter().enumerate() {
        assert_eq!(c, game.models_counting(&objective(&game, i)));
    }
    let events = finish_round(&mut game);
    assert_eq!(scored(&events), [(1, vec![Some(A), Some(B), None], [1, 1])]);
    // Asking changed nothing.
    assert_eq!(game.objective_counts(), counts);
}

#[test]
fn objective_counts_without_a_battlefield() {
    let units = [UnitSetup::new(A), UnitSetup::new(B)];
    let (game, _) = Match::new(
        MatchSettings { rounds: 1 },
        &units,
        &mut ScriptedDice::new(&[6, 1]),
    )
    .unwrap();
    assert!(game.objective_counts().is_empty());
}
