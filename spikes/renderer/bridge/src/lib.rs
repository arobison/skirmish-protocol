//! SPIKE ONLY: the TypeScript-to-rules boundary. The browser asks the rules
//! crate for the scene and for distances; it never does rules math itself.

use std::sync::OnceLock;

use rules::turn::Player;
use serde_json::json;
use spike_scene::Scene;
use wasm_bindgen::prelude::*;

struct Shared(Scene);
// SAFETY: wasm32 here is single-threaded.
unsafe impl Sync for Shared {}
unsafe impl Send for Shared {}
static SCENE: OnceLock<Shared> = OnceLock::new();

fn scene() -> &'static Scene {
    &SCENE.get_or_init(|| Shared(spike_scene::load())).0
}

fn m(t: rules::battlefield::Tenths) -> f64 {
    f64::from(t.0) / 10.0
}

/// The whole scene as JSON, in meters.
#[wasm_bindgen]
pub fn scene_json() -> String {
    let s = scene();
    let zone = |p| {
        let z = s.battlefield.zone(p);
        json!({ "min": [m(z.min.x), m(z.min.y)], "max": [m(z.max.x), m(z.max.y)] })
    };
    json!({
        "name": s.battlefield.name(),
        "width": m(s.battlefield.width()),
        "depth": m(s.battlefield.depth()),
        "zones": { "a": zone(Player::A), "b": zone(Player::B) },
        "terrain": s.terrain.iter().map(|t| json!({
            "name": t.name,
            "height": m(t.height),
            "corners": t.corners.iter().map(|p| [m(p.x), m(p.y)]).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "models": s.models.iter().map(|md| json!({
            "id": md.id,
            "player": if md.player == Player::A { "A" } else { "B" },
            "unit": md.unit,
            "x": m(md.footprint.center.x),
            "y": m(md.footprint.center.y),
            "base": m(md.footprint.base),
            "height": m(md.height),
        })).collect::<Vec<_>>(),
    })
    .to_string()
}

/// Edge-to-edge distance between two models, formatted by the rules crate.
#[wasm_bindgen]
pub fn distance_text(a: usize, b: usize) -> String {
    spike_scene::distance(scene(), a, b).to_string()
}
