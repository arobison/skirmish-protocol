//! A throwaway random-order player, used only as a test tool (design.md of
//! `add-turn-sequence`). It is not the AI opponent.
//!
//! On its turn it picks uniformly among every legal order, using its own
//! dice so its choices never shift the match's rolls. The property test
//! plays thousands of random matches and checks the turn rules after every
//! order; the replay test checks a match replays from its seed and orders.

use std::collections::BTreeSet;

use super::*;
use crate::army::{WeaponKind, WeaponProfile};
use crate::battlefield::{Tenths, TerrainPiece, Zone};
use crate::dice::{Dice, SeededDice};

/// Picks uniformly among the legal orders of the player whose turn it is.
struct RandomPlayer {
    dice: SeededDice,
}

impl RandomPlayer {
    fn new(seed: u64) -> Self {
        Self {
            dice: SeededDice::new(seed),
        }
    }

    /// Every order the player whose turn it is could give now, built from
    /// the same queries a person would see.
    fn legal_orders(game: &Match) -> Vec<Order> {
        let Some(player) = game.turn() else {
            return Vec::new();
        };
        let units = match game.active_unit() {
            Some(unit) => vec![unit],
            None => game.eligible_units(player),
        };
        let mut orders = Vec::new();
        for unit in units {
            for action in game.actions_for(unit) {
                orders.push(Order::Act {
                    player,
                    unit,
                    action,
                });
            }
        }
        orders.push(match game.active_unit() {
            Some(_) => Order::EndActivation { player },
            None => Order::Pass { player },
        });
        orders
    }

    fn choose(&mut self, game: &Match) -> Option<Order> {
        if let Some(player) = game.placing() {
            return Some(self.placement(game, player));
        }
        let mut orders = Self::legal_orders(game);
        if orders.is_empty() {
            return None;
        }
        // Moves can't be listed, so try a random one for a random unit that
        // could move, and offer it alongside the listed orders.
        let player = game.turn().unwrap();
        let movers: Vec<UnitId> = match game.active_unit() {
            Some(unit) => vec![unit],
            None => game.eligible_units(player),
        }
        .into_iter()
        .filter(|&u| game.can_move(u))
        .collect();
        if !movers.is_empty() {
            let unit = movers[pick(&mut self.dice, movers.len())];
            if let Some(order) = self.random_move(game, player, unit) {
                orders.push(order);
            }
            if let Some(order) = self.random_charge(game, player, unit) {
                orders.push(order);
            }
        }
        // Fights and withdrawals for a unit in combat.
        let fighters: Vec<UnitId> = match game.active_unit() {
            Some(unit) => vec![unit],
            None => game.eligible_units(player),
        }
        .into_iter()
        .filter(|&u| game.in_combat(u))
        .collect();
        for unit in fighters {
            for target in game.units().iter().map(Unit::id) {
                let order = Order::Act {
                    player,
                    unit,
                    action: Action::Fight { target },
                };
                if game.check(&order).is_ok() {
                    orders.push(order);
                }
            }
            if let Some(order) = self.random_withdraw(game, player, unit) {
                orders.push(order);
            }
        }
        orders.extend(Self::shoot_orders(game, player, orders.len()));
        Some(orders[pick(&mut self.dice, orders.len())].clone())
    }

    /// Every legal shoot for one unit that could act and carries a ranged
    /// weapon: the active unit, or else one eligible unit chosen by `turn`,
    /// so finding them stays cheap. Draws no dice, so matches whose units
    /// can't shoot play exactly as before.
    fn shoot_orders(game: &Match, player: Player, turn: usize) -> Vec<Order> {
        let shooters: Vec<UnitId> = match game.active_unit() {
            Some(unit) => vec![unit],
            None => game.eligible_units(player),
        }
        .into_iter()
        .filter(|&u| {
            game.unit(u).unwrap().models().iter().any(|m| {
                m.profile()
                    .weapons()
                    .iter()
                    .any(|w| w.kind() == WeaponKind::Ranged && w.range().is_some())
            })
        })
        .collect();
        if shooters.is_empty() {
            return Vec::new();
        }
        let unit = shooters[turn % shooters.len()];
        game.units()
            .iter()
            .map(|t| Order::Act {
                player,
                unit,
                action: Action::Shoot { target: t.id() },
            })
            .filter(|order| game.check(order).is_ok())
            .collect()
    }

    /// A random legal move for `unit`, or `None` if a few tries find none.
    /// Either the whole unit shifts by the same offset, or one model
    /// moves; the path has one leg or two, each up to the slowest Move.
    fn random_move(&mut self, game: &Match, player: Player, unit: UnitId) -> Option<Order> {
        const TRIES: usize = 6;
        let models = game.unit(unit).unwrap().models();
        let reach = models
            .iter()
            .map(|m| m.profile().move_distance().0)
            .min()
            .unwrap();
        for _ in 0..TRIES {
            let offset = |dice: &mut SeededDice| {
                let span = 2 * reach as usize + 1;
                let dx = pick(dice, span) as i32 - reach;
                let dy = pick(dice, span) as i32 - reach;
                (dx, dy)
            };
            let first = offset(&mut self.dice);
            let second = (pick(&mut self.dice, 2) == 0).then(|| offset(&mut self.dice));
            let chosen: Vec<ModelIndex> = if pick(&mut self.dice, 2) == 0 {
                (0..models.len() as ModelIndex).collect()
            } else {
                vec![pick(&mut self.dice, models.len()) as ModelIndex]
            };
            let paths = chosen
                .into_iter()
                .map(|i| {
                    let at = models[i as usize].position().unwrap();
                    let mid = Position::new(at.x.0 + first.0, at.y.0 + first.1);
                    let mut points = vec![mid];
                    if let Some((dx, dy)) = second {
                        points.push(Position::new(mid.x.0 + dx, mid.y.0 + dy));
                    }
                    (i, points)
                })
                .collect();
            let order = Order::Act {
                player,
                unit,
                action: Action::Move { paths },
            };
            if game.check(&order).is_ok() {
                return Some(order);
            }
        }
        None
    }

    /// A legal charge by `unit` at a random enemy unit, or `None`: a random
    /// lead model, alone or with the whole unit, shifts straight toward a
    /// random target model until it is 0.1 m from it.
    fn random_charge(&mut self, game: &Match, player: Player, unit: UnitId) -> Option<Order> {
        let enemies: Vec<&Unit> = game
            .units()
            .iter()
            .filter(|u| u.owner() != player && !u.destroyed())
            .collect();
        let target = enemies[pick(&mut self.dice, enemies.len())];
        let standing: Vec<&Model> = target.models().iter().filter(|m| m.health() > 0).collect();
        let aim = standing[pick(&mut self.dice, standing.len())];
        let models = game.unit(unit).unwrap().models();
        let alive: Vec<usize> = (0..models.len())
            .filter(|&i| models[i].health() > 0)
            .collect();
        let lead_index = alive[pick(&mut self.dice, alive.len())];
        let lead = &models[lead_index];
        let whole_unit = pick(&mut self.dice, 2) == 0;
        let (from, to) = (lead.position()?, aim.position()?);
        let (dx, dy) = (i64::from(to.x.0 - from.x.0), i64::from(to.y.0 - from.y.0));
        let gap = (dx * dx + dy * dy).isqrt();
        let touch = i64::from(lead.profile().base().0 + aim.profile().base().0) / 2;
        // Shift until the centers are about touch + 0.1 m apart; rounding
        // only ever makes the charge illegal.
        let keep = touch + 1;
        if gap <= keep {
            return None;
        }
        let shift = (
            (dx * (gap - keep) / gap) as i32,
            (dy * (gap - keep) / gap) as i32,
        );
        let paths = models
            .iter()
            .enumerate()
            .filter(|&(i, m)| m.health() > 0 && (whole_unit || i == lead_index))
            .map(|(i, m)| {
                let at = m.position().unwrap();
                let end = Position::new(at.x.0 + shift.0, at.y.0 + shift.1);
                (i as ModelIndex, vec![end])
            })
            .collect();
        let order = Order::Act {
            player,
            unit,
            action: Action::Charge {
                target: target.id(),
                paths,
            },
        };
        game.check(&order).is_ok().then_some(order)
    }

    /// A random legal withdraw for `unit`, or `None` if a few tries find
    /// none: the whole unit shifts by one random offset within its Move.
    fn random_withdraw(&mut self, game: &Match, player: Player, unit: UnitId) -> Option<Order> {
        const TRIES: usize = 6;
        let models = game.unit(unit).unwrap().models();
        let reach = models
            .iter()
            .map(|m| m.profile().move_distance().0)
            .min()
            .unwrap();
        for _ in 0..TRIES {
            let span = 2 * reach as usize + 1;
            let dx = pick(&mut self.dice, span) as i32 - reach;
            let dy = pick(&mut self.dice, span) as i32 - reach;
            let paths = models
                .iter()
                .enumerate()
                .filter(|(_, m)| m.health() > 0)
                .map(|(i, m)| {
                    let at = m.position().unwrap();
                    (
                        i as ModelIndex,
                        vec![Position::new(at.x.0 + dx, at.y.0 + dy)],
                    )
                })
                .collect();
            let order = Order::Act {
                player,
                unit,
                action: Action::Withdraw { paths },
            };
            if game.check(&order).is_ok() {
                return Some(order);
            }
        }
        None
    }

    /// A random legal placement of a random unplaced unit of `player`: the
    /// models in rows from a random corner in the zone, with random gaps
    /// of up to the spread distance. Retries until the match accepts it.
    fn placement(&mut self, game: &Match, player: Player) -> Order {
        const TRIES: usize = 1_000;
        let units = game.unplaced_units(player);
        let unit = units[pick(&mut self.dice, units.len())];
        let models = game.unit(unit).unwrap().models();
        let zone = game.battlefield().unwrap().zone(player);
        let span = |lo: Tenths, hi: Tenths| (hi.0 - lo.0) as usize;
        for _ in 0..TRIES {
            let mut x = zone.min.x.0 + pick(&mut self.dice, span(zone.min.x, zone.max.x)) as i32;
            let mut y = zone.min.y.0 + pick(&mut self.dice, span(zone.min.y, zone.max.y)) as i32;
            let row_start = x;
            let mut positions = Vec::new();
            for (i, model) in models.iter().enumerate() {
                let base = model.profile().base().0;
                if i > 0 {
                    x += base + pick(&mut self.dice, 21) as i32;
                    if x > zone.max.x.0 {
                        x = row_start;
                        y += base + pick(&mut self.dice, 21) as i32;
                    }
                }
                positions.push(Position::new(x, y));
            }
            let order = Order::Place {
                player,
                unit,
                positions,
            };
            if game.check(&order).is_ok() {
                return order;
            }
        }
        panic!("no legal placement for {unit} found in {TRIES} tries");
    }
}

/// A uniform whole number from 0 to `n - 1`, built from d6 rolls read as
/// base-6 digits, rejecting the top of the range that would bias it.
fn pick(dice: &mut impl Dice, n: usize) -> usize {
    assert!(n > 0, "nothing to pick from");
    let n = n as u64;
    if n == 1 {
        return 0;
    }
    let mut span = 1u64;
    while span < n {
        span *= 6;
    }
    let limit = span - span % n;
    loop {
        let mut value = 0u64;
        let mut size = 1u64;
        while size < span {
            value = value * 6 + u64::from(dice.roll_d6() - 1);
            size *= 6;
        }
        if value < limit {
            return (value % n) as usize;
        }
    }
}

/// Everything needed to replay a match, and what it produced.
struct Record {
    field: Battlefield,
    settings: MatchSettings,
    units: Vec<UnitSetup>,
    seed: u64,
    orders: Vec<Order>,
    events: Vec<Event>,
    end: Match,
    /// How many move actions were taken.
    moves: u32,
    /// How many moves left a model of the moving unit above the ground.
    raised_moves: u32,
    /// Shoot actions taken.
    shots: u32,
}

/// Checks the deployment, turn and scoring rules over a match's events as
/// they arrive.
struct Checker {
    unit_count: u32,
    placed: BTreeSet<UnitId>,
    deployment_ended: bool,
    activated_this_round: BTreeSet<UnitId>,
    destroyed: BTreeSet<UnitId>,
    turns_this_round: u32,
    /// The scores as last reported.
    scores: [u32; 2],
    /// The event before the one being checked.
    previous: Option<Event>,
    actions_this_activation: u8,
    moves: u32,
    /// Whether the activation in progress has moved, or shot.
    moved_this_activation: bool,
    shot_this_activation: bool,
    shots: u32,
}

impl Checker {
    fn new(unit_count: usize) -> Self {
        Self {
            unit_count: unit_count as u32,
            placed: BTreeSet::new(),
            deployment_ended: false,
            activated_this_round: BTreeSet::new(),
            destroyed: BTreeSet::new(),
            turns_this_round: 0,
            scores: [0, 0],
            previous: None,
            actions_this_activation: 0,
            moves: 0,
            moved_this_activation: false,
            shot_this_activation: false,
            shots: 0,
        }
    }

    fn check(&mut self, events: &[Event], context: &str) {
        for event in events {
            self.check_scoring(event, context);
            self.previous = Some(event.clone());
            match *event {
                Event::UnitPlaced { unit, .. } => {
                    assert!(!self.deployment_ended, "{context}: {unit} placed late");
                    assert!(self.placed.insert(unit), "{context}: {unit} placed twice");
                }
                Event::DeploymentEnded => {
                    assert_eq!(
                        self.placed.len() as u32,
                        self.unit_count,
                        "{context}: deployment ended with units unplaced"
                    );
                    self.deployment_ended = true;
                }
                Event::RoundStarted { .. } => {
                    assert!(
                        self.deployment_ended,
                        "{context}: a round started during deployment"
                    );
                    self.activated_this_round.clear();
                    self.turns_this_round = 0;
                }
                Event::TurnStarted { .. } => {
                    self.turns_this_round += 1;
                    let bound = 2 * self.unit_count + 2;
                    assert!(
                        self.turns_this_round <= bound,
                        "{context}: a round took more than {bound} turns"
                    );
                }
                Event::UnitActivated { unit } => {
                    assert!(
                        self.activated_this_round.insert(unit),
                        "{context}: {unit} activated twice in a round"
                    );
                    assert!(
                        !self.destroyed.contains(&unit),
                        "{context}: destroyed {unit} activated"
                    );
                    self.actions_this_activation = 0;
                    self.moved_this_activation = false;
                    self.shot_this_activation = false;
                }
                Event::ActionTaken { unit, .. } => {
                    self.actions_this_activation += 1;
                    assert!(
                        self.actions_this_activation <= MAX_ACTIONS,
                        "{context}: {unit} took more than {MAX_ACTIONS} actions"
                    );
                }
                Event::UnitMoved { .. } => {
                    self.moves += 1;
                    self.moved_this_activation = true;
                }
                Event::UnitShot {
                    unit, ref volley, ..
                } => {
                    self.shots += 1;
                    assert!(
                        !self.shot_this_activation,
                        "{context}: {unit} shot twice in one activation"
                    );
                    self.shot_this_activation = true;
                    assert!(!volley.shooters.is_empty(), "{context}: nothing fired");
                    let heavy_fired = volley.shooters.iter().any(|s| s.weapon == HEAVY_GUN);
                    assert!(
                        !(self.moved_this_activation && heavy_fired),
                        "{context}: {unit} fired a heavy weapon after moving"
                    );
                }
                Event::UnitDestroyed { unit } => {
                    self.destroyed.insert(unit);
                }
                _ => {}
            }
        }
    }

    /// Every round end is scored at once, scores never fall and rise by
    /// exactly the objectives each player controls, and a match that ends
    /// after its last round goes to the higher score.
    fn check_scoring(&mut self, event: &Event, context: &str) {
        let after_round_end = matches!(self.previous, Some(Event::RoundEnded { .. }));
        match event {
            Event::RoundScored {
                round,
                control,
                scores,
            } => {
                assert_eq!(
                    self.previous,
                    Some(Event::RoundEnded { round: *round }),
                    "{context}: round {round} scored out of place"
                );
                assert_eq!(control.len(), 3, "{context}: not every objective reported");
                let mut expected = self.scores;
                for player in control.iter().filter_map(|&(_, p)| p) {
                    expected[player_index(player)] += 1;
                }
                assert_eq!(*scores, expected, "{context}: round {round} scored wrongly");
                self.scores = *scores;
            }
            Event::MatchEnded { result } => {
                assert!(
                    !after_round_end,
                    "{context}: the last round ended without scoring"
                );
                if matches!(self.previous, Some(Event::RoundScored { .. })) {
                    let [a, b] = self.scores;
                    let by_score = match a.cmp(&b) {
                        std::cmp::Ordering::Greater => Some(Player::A),
                        std::cmp::Ordering::Less => Some(Player::B),
                        std::cmp::Ordering::Equal => None,
                    };
                    assert_eq!(
                        result.winner, by_score,
                        "{context}: the winner does not match the scores {a} to {b}"
                    );
                }
            }
            _ => assert!(!after_round_end, "{context}: a round ended without scoring"),
        }
    }
}

/// The battlefield random matches deploy on: 60 m by 44 m with 12 m deep
/// zones and three objectives, as in the test map. North and South lie in
/// the zones, so deployment alone decides who scores them.
fn field() -> Battlefield {
    Battlefield::new(
        "Random Field",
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

/// [`field`] with terrain to climb (spec: `movement`): a crate in player
/// A's zone and a wall in player B's, a low ledge just outside each zone,
/// a 3 m roof over the Center objective, steps of 1 m and 2 m side by
/// side, and a low ramp.
fn terrain_field() -> Battlefield {
    let piece = |name: &str, corners: &[(i32, i32)], height: i32| {
        let corners = corners.iter().map(|&(x, y)| Position::new(x, y)).collect();
        TerrainPiece::new(name, corners, Tenths(height)).unwrap()
    };
    let rect = |name: &str, (x0, y0): (i32, i32), (x1, y1): (i32, i32), height: i32| {
        piece(name, &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], height)
    };
    field()
        .with_terrain(vec![
            rect("Crate", (120, 80), (140, 120), 10),
            rect("Ledge A", (40, 130), (240, 170), 10),
            rect("Ledge B", (360, 270), (560, 310), 10),
            rect("Wall", (200, 360), (400, 370), 20),
            rect("Roof", (260, 180), (340, 260), 30),
            rect("Low step", (400, 140), (440, 180), 10),
            rect("High step", (440, 140), (480, 180), 20),
            piece("Ramp", &[(500, 250), (560, 250), (500, 300)], 10),
        ])
        .unwrap()
}

/// Checks every model stands with its whole base on one level, at that
/// level's elevation (spec: `movement`).
fn check_levels(game: &Match, context: &str) {
    let terrain = game.battlefield().unwrap().terrain();
    for (id, footprint) in game.standing_models() {
        assert_eq!(
            one_level(footprint.base, footprint.center, terrain),
            Some(footprint.elevation),
            "{context}: {id} is not on one level"
        );
    }
}

/// Checks the positions every model ends deployment with: on the
/// battlefield, in its owner's zone, on the ground, overlapping no other
/// base, and each unit in one group.
fn check_deployment(game: &Match, context: &str) {
    let field = game.battlefield().unwrap();
    let all: Vec<(ModelId, Footprint)> = game.standing_models().collect();
    let model_count: usize = game.units().iter().map(|u| u.models().len()).sum();
    assert_eq!(all.len(), model_count, "{context}: a model was not placed");
    for (i, &(id, footprint)) in all.iter().enumerate() {
        let owner = game.unit(id.unit).unwrap().owner();
        assert!(
            field.zone(owner).contains(footprint),
            "{context}: {id} out of zone"
        );
        assert!(
            !over_terrain(footprint.base, footprint.center, field.terrain()),
            "{context}: {id} deployed over terrain"
        );
        assert_eq!(footprint.elevation, Tenths(0), "{context}: {id} raised");
        for &(other, standing) in &all[..i] {
            assert!(
                !footprint.overlaps(standing),
                "{context}: {id} overlaps {other}"
            );
        }
    }
    for unit in game.units() {
        let footprints: Vec<Footprint> =
            unit.models().iter().filter_map(Model::footprint).collect();
        assert!(
            unit_is_spread_legally(&footprints),
            "{context}: {} is scattered",
            unit.id()
        );
    }
}

/// Checks where every model stands after a move: on the battlefield,
/// overlapping no other base, the mover in one group, and no model of
/// `mover` within 1 m of an enemy model, except models of `charged`, the
/// unit a charge ended against.
fn check_after_move(
    game: &Match,
    mover: UnitId,
    charged: Option<UnitId>,
    fought: bool,
    context: &str,
) {
    let field = game.battlefield().unwrap();
    let all: Vec<(ModelId, Footprint)> = game.standing_models().collect();
    let owner = |id: ModelId| game.unit(id.unit).unwrap().owner();
    for (i, &(id, footprint)) in all.iter().enumerate() {
        assert!(
            field.holds(footprint),
            "{context}: {id} off the battlefield"
        );
        for &(other, standing) in &all[..i] {
            assert!(
                !footprint.overlaps(standing),
                "{context}: {id} overlaps {other}"
            );
            let one_moved = id.unit == mover || other.unit == mover;
            let charge_contact = charged.is_some_and(|t| id.unit == t || other.unit == t);
            if one_moved && owner(id) != owner(other) && !charge_contact {
                assert!(
                    !footprint.within(standing, KEEP_AWAY),
                    "{context}: {id} ended within 1 m of {other}"
                );
            }
        }
    }
    // Casualties may split units, so only a mover that lost no model in
    // the same order must be in one group.
    let unit = game.unit(mover).unwrap();
    if unit.models().iter().any(|m| m.health() <= 0) && fought {
        return;
    }
    let footprints: Vec<Footprint> = unit.models().iter().filter_map(Model::footprint).collect();
    assert!(
        unit_is_spread_legally(&footprints),
        "{context}: {mover} is scattered"
    );
}

/// Plays one match to its end with random orders, deploying first on
/// [`field`], checking the rules after every order.
fn play(settings: MatchSettings, units: Vec<UnitSetup>, seed: u64, player_seed: u64) -> Record {
    play_on(field(), settings, units, seed, player_seed)
}

/// [`play`] on `field`.
fn play_on(
    field: Battlefield,
    settings: MatchSettings,
    units: Vec<UnitSetup>,
    seed: u64,
    player_seed: u64,
) -> Record {
    const MAX_ORDERS: usize = 10_000;
    let context = format!("seed {seed}");
    let mut dice = SeededDice::new(seed);
    let mut raised_moves = 0;
    let (mut game, mut events) = Match::setup(settings, Some(&field), &units, &mut dice).unwrap();
    let mut checker = Checker::new(units.len());
    checker.check(&events, &context);
    let mut player = RandomPlayer::new(player_seed);
    let mut orders = Vec::new();
    while let Some(order) = player.choose(&game) {
        assert!(
            orders.len() < MAX_ORDERS,
            "{context}: the match did not end after {MAX_ORDERS} orders"
        );
        let deploying = game.placing().is_some();
        let new_events = game
            .apply(order.clone(), &mut dice)
            .unwrap_or_else(|e| panic!("{context}: legal order {order:?} rejected: {e}"));
        checker.check(&new_events, &context);
        if deploying && game.placing().is_none() {
            check_deployment(&game, &context);
        }
        for event in &new_events {
            if let Event::UnitMoved { unit, paths } = event {
                assert!(!paths.is_empty(), "{context}: {unit} moved no model");
                let charged = match &order {
                    Order::Act {
                        action: Action::Charge { target, .. },
                        ..
                    } => Some(*target),
                    _ => None,
                };
                let fought = new_events.iter().any(|e| matches!(e, Event::Fight { .. }));
                check_after_move(&game, *unit, charged, fought, &context);
                check_levels(&game, &context);
                let mover = game.unit(*unit).unwrap();
                if mover.models().iter().any(|m| m.elevation() > Tenths(0)) {
                    raised_moves += 1;
                }
            }
        }
        orders.push(order);
        events.extend(new_events);
    }
    assert!(game.result().is_some(), "{context}: no legal order left");
    assert_eq!(game.scores(), checker.scores, "{context}: scores differ");
    Record {
        field,
        settings,
        units,
        seed,
        orders,
        events,
        end: game,
        moves: checker.moves,
        raised_moves,
        shots: checker.shots,
    }
}

/// Plays a recorded match again from its setup, seed and orders.
fn replay(record: &Record) -> (Match, Vec<Event>) {
    let mut dice = SeededDice::new(record.seed);
    let (mut game, mut events) = Match::setup(
        record.settings,
        Some(&record.field),
        &record.units,
        &mut dice,
    )
    .unwrap();
    for order in &record.orders {
        events.extend(game.apply(order.clone(), &mut dice).unwrap());
    }
    (game, events)
}

/// A random setup: 1 to 6 rounds and 1 to 8 units a side, each with 1 to 5
/// models on bases of 0.5 to 2 m, 0 to 3 test actions, and a quarter of
/// them able to destroy.
fn random_setup(dice: &mut impl Dice) -> (MatchSettings, Vec<UnitSetup>) {
    random_setup_with(dice, false)
}

/// The name of the heavy weapon [`random_setup_with`] hands out.
const HEAVY_GUN: &str = "Cannon";

/// [`random_setup`], and with `shooting` every model also carries a ranged
/// weapon with range 24 m: a heavy "Cannon" on units whose bases are a
/// whole number of 0.2 m, a "Rifle" otherwise. Draws the same dice either
/// way.
fn random_setup_with(dice: &mut impl Dice, shooting: bool) -> (MatchSettings, Vec<UnitSetup>) {
    let settings = MatchSettings {
        rounds: 1 + pick(dice, 6) as u32,
    };
    let mut units = Vec::new();
    for owner in [Player::A, Player::B] {
        for _ in 0..1 + pick(dice, 8) {
            let actions = pick(dice, 4) as u32;
            let can_destroy = pick(dice, 4) == 0;
            let base = Tenths(5 + pick(dice, 16) as i32);
            // Half the units carry a close-combat weapon, so fights happen.
            let mut weapons = if pick(dice, 2) == 0 {
                vec![
                    WeaponProfile::new("Blade", 2, 3, 4, 0, 1)
                        .unwrap()
                        .with_kind(WeaponKind::Close),
                ]
            } else {
                vec![]
            };
            if shooting {
                let heavy = base.0 % 2 == 0;
                let name = if heavy { HEAVY_GUN } else { "Rifle" };
                let gun = WeaponProfile::new(name, 1, 4, 4, 0, 1)
                    .unwrap()
                    .with_range(Tenths::meters(24))
                    .unwrap()
                    .with_heavy(heavy);
                weapons.push(gun);
            }
            let model =
                ModelProfile::new(4, 4, None, 1, base, Tenths(60), Tenths(20), weapons).unwrap();
            let profile = UnitProfile::new("", vec![model; 1 + pick(dice, 5)]).unwrap();
            units.push(UnitSetup {
                profile: Some(profile),
                ..UnitSetup::with_test_actions(owner, actions, can_destroy)
            });
        }
    }
    (settings, units)
}

#[test]
fn pick_is_in_range_and_reaches_every_value() {
    let mut dice = SeededDice::new(3);
    for n in [1, 2, 5, 6, 7, 36, 37] {
        let mut seen = vec![false; n];
        for _ in 0..2_000 {
            seen[pick(&mut dice, n)] = true;
        }
        assert!(seen.iter().all(|&s| s), "pick({n}) missed a value");
    }
}

#[test]
fn random_matches_follow_the_turn_rules() {
    let mut setup_dice = SeededDice::new(20_261_216);
    let mut by_winner = [0u32; 3];
    let mut won_on_score = 0;
    let mut moves = 0;
    for seed in 1..=2_000u64 {
        let (settings, units) = random_setup(&mut setup_dice);
        let record = play(settings, units, seed, seed + 1_000_000);
        let (end, events) = replay(&record);
        assert_eq!(events, record.events, "seed {seed}: replay differs");
        assert_eq!(end, record.end, "seed {seed}: replay ends differently");
        moves += record.moves;
        let winner = record.end.result().unwrap().winner;
        by_winner[match winner {
            Some(Player::A) => 0,
            Some(Player::B) => 1,
            None => 2,
        }] += 1;
        let scored_last = matches!(
            record.events[record.events.len() - 2],
            Event::RoundScored { .. }
        );
        if scored_last && winner.is_some() {
            won_on_score += 1;
        }
    }
    // The random setups reach every kind of ending, including a win on
    // score, and the matches move.
    assert!(by_winner.iter().all(|&n| n > 0), "endings: {by_winner:?}");
    assert!(won_on_score > 0, "no match was won on score");
    assert!(moves > 10_000, "only {moves} moves");
}

/// A battlefield with deployment zones 4 m apart, so units meet at once.
fn close_field() -> Battlefield {
    Battlefield::new(
        "Close Field",
        Tenths::meters(30),
        Tenths::meters(28),
        Zone::new(Position::new(0, 0), Position::new(300, 120)),
        Zone::new(Position::new(0, 160), Position::new(300, 280)),
    )
    .unwrap()
    .with_objectives(vec![
        Objective::new("North", Position::new(150, 60)),
        Objective::new("Center", Position::new(150, 140)),
        Objective::new("South", Position::new(150, 220)),
    ])
    .unwrap()
}

#[test]
fn random_matches_charge_fight_and_withdraw() {
    let mut setup_dice = SeededDice::new(20_261_219);
    let (mut charges, mut fights, mut withdrawals) = (0, 0, 0);
    for seed in 1..=1_000u64 {
        let (settings, units) = random_setup(&mut setup_dice);
        let record = play_on(close_field(), settings, units, seed, seed + 1_000_000);
        let (end, events) = replay(&record);
        assert_eq!(events, record.events, "seed {seed}: replay differs");
        assert_eq!(end, record.end, "seed {seed}: replay ends differently");
        for event in &record.events {
            match event {
                Event::ChargeRolled { landed: true, .. } => charges += 1,
                Event::Fight { .. } => fights += 1,
                Event::ActionTaken {
                    action: Action::Withdraw { .. },
                    ..
                } => withdrawals += 1,
                _ => {}
            }
        }
    }
    // Random legal orders charge, fight and withdraw (spec: close-combat).
    assert!(charges > 100, "only {charges} charges landed");
    assert!(fights > 200, "only {fights} fights");
    assert!(withdrawals > 20, "only {withdrawals} withdrawals");
}

#[test]
fn random_matches_climb_terrain() {
    let mut setup_dice = SeededDice::new(20_261_218);
    let (mut moves, mut raised_moves) = (0, 0);
    for seed in 1..=500u64 {
        let (settings, units) = random_setup(&mut setup_dice);
        let record = play_on(terrain_field(), settings, units, seed, seed + 1_000_000);
        assert!(record.end.result().is_some(), "seed {seed}: no result");
        let (end, events) = replay(&record);
        assert_eq!(events, record.events, "seed {seed}: replay differs");
        assert_eq!(end, record.end, "seed {seed}: replay ends differently");
        moves += record.moves;
        raised_moves += record.raised_moves;
    }
    // Random legal moves climb onto terrain, not only around it.
    assert!(moves > 2_000, "only {moves} moves");
    assert!(raised_moves >= 20, "only {raised_moves} moves climbed");
}

#[test]
fn random_matches_shoot() {
    let mut setup_dice = SeededDice::new(20_261_220);
    let (mut shots, mut destroyed_by_shooting) = (0, 0);
    for seed in 1..=300u64 {
        let (settings, units) = random_setup_with(&mut setup_dice, true);
        let field = match seed % 3 {
            0 => field(),
            1 => terrain_field(),
            _ => close_field(),
        };
        let record = play_on(field, settings, units, seed, seed + 1_000_000);
        assert!(record.end.result().is_some(), "seed {seed}: no result");
        let (end, events) = replay(&record);
        assert_eq!(events, record.events, "seed {seed}: replay differs");
        assert_eq!(end, record.end, "seed {seed}: replay ends differently");
        shots += record.shots;
        destroyed_by_shooting += record
            .events
            .windows(2)
            .filter(|pair| {
                matches!(
                    (&pair[0], &pair[1]),
                    (Event::UnitShot { .. }, Event::UnitDestroyed { .. })
                )
            })
            .count();
    }
    // Random legal orders shoot, and shooting destroys units (spec:
    // shooting).
    assert!(shots > 800, "only {shots} shoot actions");
    assert!(
        destroyed_by_shooting > 40,
        "only {destroyed_by_shooting} units destroyed by shooting"
    );
}

// Requirement: Matches replay from seed and orders

#[test]
fn replay_a_whole_match() {
    let settings = MatchSettings { rounds: 5 };
    let mut units = vec![UnitSetup::with_test_actions(Player::A, 2, false); 4];
    units.extend(vec![UnitSetup::with_test_actions(Player::B, 2, false); 4]);
    let record = play(settings, units, 42, 7);
    assert_eq!(record.end.round(), 5);
    assert!(matches!(record.events[0], Event::FirstPlayerRoll { .. }));

    let (end, events) = replay(&record);
    assert_eq!(events, record.events);
    assert_eq!(end, record.end);
}
