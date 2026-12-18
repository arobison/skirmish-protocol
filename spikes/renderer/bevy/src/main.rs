//! SPIKE ONLY: the battlefield drawn with Bevy. Throwaway code.

use bevy::asset::RenderAssetUsages;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::picking::mesh_picking::MeshPickingPlugin;
use bevy::prelude::*;
use rules::turn::Player;
use spike_scene::Scene;

/// Tenths of a meter to world units (meters). Battlefield y runs along world -z.
fn m(t: rules::battlefield::Tenths) -> f32 {
    t.0 as f32 / 10.0
}

#[derive(Resource)]
struct SceneRes(Scene);

#[derive(Resource, Default)]
struct Ui {
    selected: Option<usize>,
    hovered: Option<usize>,
}

#[derive(Component)]
struct ModelId(usize);

#[derive(Resource)]
struct Mats {
    a: Handle<StandardMaterial>,
    b: Handle<StandardMaterial>,
    selected: Handle<StandardMaterial>,
}

#[derive(Component)]
struct Orbit {
    focus: Vec3,
    yaw: f32,
    pitch: f32,
    dist: f32,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Skirmish Protocol renderer spike (Bevy)".into(),
                canvas: Some("#bevy".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(MeshPickingPlugin)
        .insert_resource(SceneRes(spike_scene::load()))
        .init_resource::<Ui>()
        .insert_resource(ClearColor(Color::srgb(0.08, 0.09, 0.11)))
        .add_systems(Startup, setup)
        .add_systems(Update, (orbit_camera, update_highlight, update_hud))
        .run();
}

fn setup(
    mut commands: Commands,
    scene: Res<SceneRes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let s = &scene.0;
    let (w, d) = (m(s.battlefield.width()), m(s.battlefield.depth()));
    let center = Vec3::new(w / 2.0, 0.0, -d / 2.0);

    commands.spawn((
        Camera3d::default(),
        Orbit { focus: center, yaw: 0.0, pitch: 0.9, dist: 60.0 },
        Transform::default(),
    ));
    commands.spawn((
        DirectionalLight { illuminance: 8000.0, shadow_maps_enabled: true, ..default() },
        Transform::from_xyz(20.0, 40.0, 10.0).looking_at(center, Vec3::Y),
    ));
    commands.insert_resource(GlobalAmbientLight { brightness: 400.0, ..default() });

    // Table.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(w, d))),
        MeshMaterial3d(materials.add(Color::srgb(0.32, 0.36, 0.28))),
        Transform::from_translation(center),
    ));
    // Deployment zones: thin translucent slabs.
    for (player, color) in [(Player::A, Color::srgba(0.2, 0.4, 1.0, 0.25)), (Player::B, Color::srgba(1.0, 0.3, 0.2, 0.25))] {
        let z = s.battlefield.zone(player);
        let (x0, y0, x1, y1) = (m(z.min.x), m(z.min.y), m(z.max.x), m(z.max.y));
        commands.spawn((
            Mesh3d(meshes.add(Plane3d::default().mesh().size(x1 - x0, y1 - y0))),
            MeshMaterial3d(materials.add(StandardMaterial { base_color: color, alpha_mode: AlphaMode::Blend, unlit: true, ..default() })),
            Transform::from_xyz((x0 + x1) / 2.0, 0.01, -(y0 + y1) / 2.0),
            Pickable::IGNORE,
        ));
    }
    // Terrain: raised footprint prisms.
    let stone = materials.add(Color::srgb(0.55, 0.52, 0.48));
    for t in &s.terrain {
        let pts: Vec<Vec2> = t.corners.iter().map(|p| Vec2::new(m(p.x), -m(p.y))).collect();
        commands.spawn((
            Mesh3d(meshes.add(prism(&pts, m(t.height)))),
            MeshMaterial3d(stone.clone()),
            Pickable::IGNORE,
        ));
    }
    // Models: cylinders on round bases.
    let mats = Mats {
        a: materials.add(Color::srgb(0.25, 0.45, 0.95)),
        b: materials.add(Color::srgb(0.9, 0.3, 0.2)),
        selected: materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.9, 0.3), emissive: LinearRgba::rgb(0.6, 0.5, 0.1), ..default() }),
    };
    for model in &s.models {
        let (r, h) = (m(model.footprint.base) / 2.0, m(model.height));
        let mat = if model.player == Player::A { mats.a.clone() } else { mats.b.clone() };
        commands
            .spawn((
                Mesh3d(meshes.add(Cylinder::new(r, h))),
                MeshMaterial3d(mat),
                Transform::from_xyz(m(model.footprint.center.x), h / 2.0, -m(model.footprint.center.y)),
                ModelId(model.id),
            ))
            .observe(|ev: On<PointerClick>, q: Query<&ModelId>, mut ui: ResMut<Ui>| {
                if let Ok(id) = q.get(ev.entity) { ui.selected = Some(id.0); }
            })
            .observe(|ev: On<PointerOver>, q: Query<&ModelId>, mut ui: ResMut<Ui>| {
                if let Ok(id) = q.get(ev.entity) { ui.hovered = Some(id.0); }
            })
            .observe(|_: On<PointerOut>, mut ui: ResMut<Ui>| ui.hovered = None);
    }
    commands.insert_resource(mats);
}

/// A flat-topped prism over a simple polygon (counter-clockwise in battlefield
/// coordinates). Top is ear-clipped; walls are one quad per edge.
fn prism(pts: &[Vec2], h: f32) -> Mesh {
    let (mut pos, mut nor, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    // Top face. Battlefield y maps to world -z, so winding flips: reverse.
    let top: Vec<Vec2> = pts.iter().rev().copied().collect();
    let base = pos.len() as u32;
    for p in &top {
        pos.push([p.x, h, p.y]);
        nor.push([0.0, 1.0, 0.0]);
    }
    for [a, b, c] in ear_clip(&top) {
        idx.extend([base + a, base + c, base + b]);
    }
    // Walls.
    let n = top.len();
    for i in 0..n {
        let (p, q) = (top[i], top[(i + 1) % n]);
        let e = (q - p).normalize();
        let normal = [e.y, 0.0, -e.x];
        let b = pos.len() as u32;
        for (v, y) in [(p, 0.0), (q, 0.0), (q, h), (p, h)] {
            pos.push([v.x, y, v.y]);
            nor.push(normal);
        }
        idx.extend([b, b + 2, b + 1, b, b + 3, b + 2]);
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_indices(Indices::U32(idx))
}

/// Ear clipping for a simple polygon wound counter-clockwise in (x, z) seen from above.
fn ear_clip(pts: &[Vec2]) -> Vec<[u32; 3]> {
    let cross = |o: Vec2, a: Vec2, b: Vec2| (a - o).perp_dot(b - o);
    let area: f32 = (0..pts.len()).map(|i| pts[i].perp_dot(pts[(i + 1) % pts.len()])).sum();
    let sign = area.signum();
    let mut rest: Vec<usize> = (0..pts.len()).collect();
    let mut out = Vec::new();
    while rest.len() > 3 {
        let n = rest.len();
        let ear = (0..n).find(|&i| {
            let (a, b, c) = (pts[rest[(i + n - 1) % n]], pts[rest[i]], pts[rest[(i + 1) % n]]);
            cross(a, b, c) * sign > 0.0
                && rest.iter().all(|&j| {
                    let p = pts[j];
                    p == a || p == b || p == c
                        || !(cross(a, b, p) * sign >= 0.0 && cross(b, c, p) * sign >= 0.0 && cross(c, a, p) * sign >= 0.0)
                })
        });
        let i = ear.unwrap_or(0);
        out.push([rest[(i + n - 1) % n] as u32, rest[i] as u32, rest[(i + 1) % n] as u32]);
        rest.remove(i);
    }
    out.push([rest[0] as u32, rest[1] as u32, rest[2] as u32]);
    if sign < 0.0 { out.iter_mut().for_each(|t| t.swap(1, 2)); }
    out
}

fn orbit_camera(
    mut q: Query<(&mut Orbit, &mut Transform)>,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
) {
    let Ok((mut o, mut t)) = q.single_mut() else { return };
    let d = motion.delta;
    if buttons.pressed(MouseButton::Left) {
        o.yaw -= d.x * 0.005;
        o.pitch = (o.pitch + d.y * 0.005).clamp(0.1, 1.55);
    }
    if buttons.pressed(MouseButton::Right) {
        let right = Vec3::new(o.yaw.cos(), 0.0, -o.yaw.sin());
        let fwd = Vec3::new(-o.yaw.sin(), 0.0, -o.yaw.cos());
        let k = o.dist * 0.0015;
        o.focus += (-d.x * right + d.y * fwd) * k;
    }
    o.dist = (o.dist * (1.0 - scroll.delta.y * 0.1)).clamp(5.0, 150.0);
    if keys.just_pressed(KeyCode::KeyT) {
        o.yaw = 0.0;
        o.pitch = 1.55;
    }
    let offset = Vec3::new(o.yaw.sin() * o.pitch.cos(), o.pitch.sin(), o.yaw.cos() * o.pitch.cos()) * o.dist;
    *t = Transform::from_translation(o.focus + offset).looking_at(o.focus, Vec3::Y);
}

fn update_highlight(
    ui: Res<Ui>,
    mats: Res<Mats>,
    scene: Res<SceneRes>,
    mut q: Query<(&ModelId, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    if !ui.is_changed() { return; }
    for (id, mut mat) in &mut q {
        mat.0 = if ui.selected == Some(id.0) {
            mats.selected.clone()
        } else if scene.0.models[id.0].player == Player::A {
            mats.a.clone()
        } else {
            mats.b.clone()
        };
    }
}

fn update_hud(ui: Res<Ui>, scene: Res<SceneRes>) {
    if !ui.is_changed() { return; }
    let s = &scene.0;
    let mut html = format!("<b>{}</b> · {} × {}<br>", s.battlefield.name(), s.battlefield.width(), s.battlefield.depth());
    match ui.selected {
        None => html.push_str("Click a model to select it."),
        Some(a) => {
            let m = &s.models[a];
            html.push_str(&format!("Selected: {} ({:?}) at {}", m.unit, m.player, m.footprint.center));
            if let Some(b) = ui.hovered.filter(|&b| b != a) {
                html.push_str(&format!("<br>Distance to {}: <b>{}</b>", s.models[b].unit, spike_scene::distance(s, a, b)));
            }
        }
    }
    set_hud(&html);
}

#[cfg(target_arch = "wasm32")]
fn set_hud(html: &str) {
    if let Some(el) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("hud")) {
        el.set_inner_html(html);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn set_hud(html: &str) {
    info!("HUD: {html}");
}
