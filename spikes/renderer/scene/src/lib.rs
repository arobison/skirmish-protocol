//! SPIKE ONLY. The battlefield both prototypes draw: the map comes from the
//! real map file through `crates/content`; terrain and models are made-up
//! placeholders until the line-of-sight change defines terrain for real.

use rules::battlefield::{Battlefield, Footprint, Position, Tenths};
use rules::turn::Player;

pub const MAP_FILE: &str = include_str!("../../../../crates/content/tests/fixtures/test-field.toml");

/// A terrain block: a flat-topped prism raised from a footprint polygon.
pub struct Terrain {
    pub name: &'static str,
    /// Corners in tenths of a meter, counter-clockwise, battlefield coordinates.
    pub corners: Vec<Position>,
    pub height: Tenths,
}

/// A model drawn as an upright cylinder on its round base.
pub struct Model {
    pub id: usize,
    pub player: Player,
    pub unit: &'static str,
    pub footprint: Footprint,
    pub height: Tenths,
}

pub struct Scene {
    pub battlefield: Battlefield,
    pub terrain: Vec<Terrain>,
    pub models: Vec<Model>,
}

fn rect(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<Position> {
    vec![Position::new(x0, y0), Position::new(x1, y0), Position::new(x1, y1), Position::new(x0, y1)]
}

pub fn load() -> Scene {
    let battlefield = content::parse_map("test-field.toml", MAP_FILE).expect("test map is valid");
    let terrain = vec![
        Terrain { name: "Ruined wall", corners: rect(120, 180, 260, 200), height: Tenths(30) },
        Terrain { name: "Bunker", corners: rect(270, 190, 330, 250), height: Tenths(25) },
        Terrain {
            name: "L-shaped ruin",
            corners: vec![
                Position::new(400, 140), Position::new(480, 140), Position::new(480, 160),
                Position::new(420, 160), Position::new(420, 240), Position::new(400, 240),
            ],
            height: Tenths(40),
        },
        Terrain {
            name: "Rock spur",
            corners: vec![Position::new(80, 260), Position::new(160, 250), Position::new(130, 300)],
            height: Tenths(15),
        },
        Terrain { name: "Crates", corners: rect(500, 260, 540, 280), height: Tenths(10) },
    ];
    let mut models = Vec::new();
    let mut add = |player, unit, x: i32, y: i32, base: i32, height: i32| {
        let id = models.len();
        models.push(Model {
            id, player, unit,
            footprint: Footprint::new(Position::new(x, y), Tenths(base)),
            height: Tenths(height),
        });
    };
    for i in 0..5 { add(Player::A, "Line squad", 100 + i * 15, 80, 10, 18); }
    for i in 0..5 { add(Player::A, "Strike team", 380 + i * 15, 90, 10, 18); }
    add(Player::A, "Walker", 260, 60, 30, 35);
    for i in 0..5 { add(Player::B, "Raiders", 150 + i * 15, 360, 10, 18); }
    for i in 0..3 { add(Player::B, "Brutes", 420 + i * 20, 370, 15, 24); }
    add(Player::B, "Tank", 300, 390, 35, 30);
    Scene { battlefield, terrain, models }
}

/// Edge-to-edge distance between two models, from the rules crate.
pub fn distance(scene: &Scene, a: usize, b: usize) -> Tenths {
    rules::battlefield::distance(scene.models[a].footprint, scene.models[b].footprint)
}
