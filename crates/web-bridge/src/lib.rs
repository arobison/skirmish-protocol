//! The one crate the browser page calls (ADR 0021, ADR 0025).
//!
//! A plain-Rust core, [`BattlefieldSession`], loads the files, sets up the
//! match and places every unit through the deployment rules; the
//! `#[wasm_bindgen]` functions at the bottom only turn its results into
//! JSON for the page. The page never works out a rules value itself: it
//! draws and formats the [`Snapshot`].

mod layout;
mod snapshot;

use rules::dice::SeededDice;
use rules::turn::{Match, MatchSettings, Order, Player, UnitId};
use wasm_bindgen::prelude::wasm_bindgen;

pub use snapshot::{
    LoadProblem, ModelView, ObjectiveView, Owner, Point, Snapshot, StartResult, TerrainView,
    UnitView, WeaponKindView, WeaponView,
};

/// How problems name the map file.
pub const MAP_FILE: &str = "map";
/// How problems name player A's army file.
pub const ARMY_A_FILE: &str = "player A's army";
/// How problems name player B's army file.
pub const ARMY_B_FILE: &str = "player B's army";
/// How problems name a placement the deployment rules refused.
pub const DEPLOYMENT: &str = "deployment";

/// The seed for the first-player roll. Fixed, so opening the page twice
/// gives the same match; the layout doesn't depend on who places first.
const SETUP_SEED: u64 = 0;

/// A match the page shows.
#[derive(Debug, Clone)]
pub struct BattlefieldSession {
    game: Match,
}

impl BattlefieldSession {
    /// Loads a map and two army files (player A's, then player B's) and
    /// places every unit in its owner's zone in the fixed row layout, each
    /// placement through `Order::Place`. Returns every problem found
    /// instead if a file is rejected or a placement is refused.
    pub fn start(map: &str, army_a: &str, army_b: &str) -> Result<Self, Vec<LoadProblem>> {
        let battlefield = content::parse_map(MAP_FILE, map);
        let a = content::parse_faction(ARMY_A_FILE, army_a);
        let b = content::parse_faction(ARMY_B_FILE, army_b);
        let (battlefield, a, b) = match (battlefield, a, b) {
            (Ok(battlefield), Ok(a), Ok(b)) => (battlefield, a, b),
            (battlefield, a, b) => {
                return Err([battlefield.err(), a.err(), b.err()]
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(LoadProblem::from)
                    .collect());
            }
        };

        let mut dice = SeededDice::new(SETUP_SEED);
        let (mut game, _) =
            Match::from_armies(MatchSettings::default(), &battlefield, &a, &b, &mut dice).map_err(
                |e| {
                    vec![LoadProblem {
                        file: DEPLOYMENT.to_owned(),
                        location: Vec::new(),
                        message: e.to_string(),
                    }]
                },
            )?;

        // Every unit's positions, worked out per player up front.
        let mut planned: Vec<Vec<rules::battlefield::Position>> =
            vec![Vec::new(); game.units().len()];
        for player in [Player::A, Player::B] {
            let ids: Vec<UnitId> = game
                .units()
                .iter()
                .filter(|u| u.owner() == player)
                .map(|u| u.id())
                .collect();
            let bases: Vec<_> = ids
                .iter()
                .map(|&id| {
                    game.units()[id.0 as usize]
                        .models()
                        .iter()
                        .map(|m| m.profile().base())
                        .collect()
                })
                .collect();
            let rows = layout::rows(battlefield.zone(player), battlefield.depth(), &bases);
            for (id, positions) in ids.into_iter().zip(rows) {
                planned[id.0 as usize] = positions;
            }
        }

        // Place in the order deployment asks for: whoever is placing puts
        // down their next unplaced unit.
        while let Some(player) = game.placing() {
            let unit = game.unplaced_units(player)[0];
            let order = Order::Place {
                player,
                unit,
                positions: planned[unit.0 as usize].clone(),
            };
            if let Err(e) = game.apply(order, &mut dice) {
                let name = game.units()[unit.0 as usize].name().to_owned();
                return Err(vec![LoadProblem {
                    file: DEPLOYMENT.to_owned(),
                    location: vec![format!("unit {name:?} ({player})")],
                    message: format!("the unit could not be placed: {e}"),
                }]);
            }
        }
        Ok(Self { game })
    }

    /// The match as it stands.
    pub fn game(&self) -> &Match {
        &self.game
    }

    /// The page's view of the match.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot::of(&self.game)
    }
}

/// Starts a match from the files and returns its snapshot or its problems.
pub fn start_match(map: &str, army_a: &str, army_b: &str) -> StartResult {
    match BattlefieldSession::start(map, army_a, army_b) {
        Ok(session) => StartResult::Started {
            snapshot: session.snapshot(),
        },
        Err(problems) => StartResult::Rejected { problems },
    }
}

/// The page's entry point: [`start_match`] as JSON (a `StartResult`).
#[wasm_bindgen(js_name = startMatch)]
pub fn start_match_json(map: &str, army_a: &str, army_b: &str) -> String {
    serde_json::to_string(&start_match(map, army_a, army_b))
        .expect("the snapshot is plain data and always serializes")
}

#[cfg(test)]
mod tests;
