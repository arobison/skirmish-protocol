//! Tests for the bridge's scenarios (spec: `battlefield-view`) and the
//! generated TypeScript types.

use rules::battlefield::Footprint;
use rules::turn::Player;

use super::*;

const STARTER_MAP: &str = include_str!("../../../data/maps/foundry-crossing.toml");
const STARTER_A: &str = include_str!("../../../data/factions/ninth-bastion.toml");
const STARTER_B: &str = include_str!("../../../data/factions/cinder-host.toml");

fn problems(result: StartResult) -> Vec<LoadProblem> {
    match result {
        StartResult::Rejected { problems } => problems,
        StartResult::Started { .. } => panic!("expected the files to be rejected"),
    }
}

// Scenario: Both armies on the table
#[test]
fn both_armies_on_the_table() {
    let session = BattlefieldSession::start(STARTER_MAP, STARTER_A, STARTER_B).unwrap();
    let game = session.game();
    let battlefield = game.battlefield().unwrap();
    assert!(game.placing().is_none(), "deployment has ended");

    let mut footprints = Vec::new();
    for player in [Player::A, Player::B] {
        let units: Vec<_> = game
            .units()
            .iter()
            .filter(|u| u.owner() == player)
            .collect();
        assert!(!units.is_empty());
        for unit in units {
            assert!(unit.placed(), "{} is placed", unit.name());
            for model in unit.models() {
                let footprint = Footprint::new(model.position().unwrap(), model.profile().base());
                assert!(
                    battlefield.zone(player).contains(footprint),
                    "{} of {player} stands wholly inside {player}'s zone",
                    unit.name()
                );
                footprints.push(footprint);
            }
        }
    }
    for (i, a) in footprints.iter().enumerate() {
        for b in &footprints[i + 1..] {
            assert!(
                !a.overlaps(*b),
                "bases at {} and {} overlap",
                a.center,
                b.center
            );
        }
    }

    // The snapshot shows every model on the battlefield.
    let snapshot = session.snapshot();
    assert_eq!(snapshot.models.len(), footprints.len());
    assert!(snapshot.models.iter().all(|m| m.on_battlefield));
}

// Scenario: Same layout every time
#[test]
fn same_layout_every_time() {
    let first = start_match(STARTER_MAP, STARTER_A, STARTER_B);
    let second = start_match(STARTER_MAP, STARTER_A, STARTER_B);
    assert!(matches!(first, StartResult::Started { .. }));
    assert_eq!(first, second);
    assert_eq!(
        start_match_json(STARTER_MAP, STARTER_A, STARTER_B),
        start_match_json(STARTER_MAP, STARTER_A, STARTER_B)
    );
}

// Scenario: Map with a zone past the edge
#[test]
fn map_with_a_zone_past_the_edge() {
    let map = STARTER_MAP.replace(
        "[zones.b]\nmin = [0, 34]\nmax = [60, 44]",
        "[zones.b]\nmin = [0, 32]\nmax = [60, 46]",
    );
    assert_ne!(map, STARTER_MAP, "the starter map's zone b was rewritten");
    let problems = problems(start_match(&map, STARTER_A, STARTER_B));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].file, MAP_FILE);
    assert_eq!(problems[0].location, vec!["zone b (player B)".to_owned()]);
    assert!(problems[0].message.contains("past the battlefield edge"));
}

// Scenario: Two problems in one army file
#[test]
fn two_problems_in_one_army_file() {
    let army = r#"
name = "Test Faction"

[weapons.Rifle]
kind = "ranged"
attacks = 2
accuracy = 4
power = 4
penetration = 0
damage = 1

[[units]]
name = "Line Squad"

  [[units.models]]
  count = 5
  resilence = 4
  armor = 4
  health = 1
  base = 1.0
  move = 6.0
  height = 2.0
  weapons = ["Rifle"]

[[units]]
name = "Empty Team"
models = []
"#;
    let problems = problems(start_match(STARTER_MAP, army, STARTER_B));
    // Every problem the army file has is passed on (the misspelling also
    // leaves Resilience missing, which the file reader reports as well).
    let reported = content::parse_faction(ARMY_A_FILE, army).unwrap_err();
    assert_eq!(
        problems,
        reported
            .into_iter()
            .map(LoadProblem::from)
            .collect::<Vec<_>>()
    );
    assert!(problems.iter().all(|p| p.file == ARMY_A_FILE));
    assert!(
        problems
            .iter()
            .any(|p| p.message.contains("resilence") && p.location[0] == r#"unit "Line Squad""#),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|p| p.message.contains("no models") && p.location[0] == r#"unit "Empty Team""#),
        "{problems:?}"
    );
}

#[test]
fn a_refused_placement_names_the_unit() {
    // A 2 m deep zone can't hold two rows of models.
    let map = STARTER_MAP.replace(
        "[zones.a]\nmin = [0, 0]\nmax = [60, 10]",
        "[zones.a]\nmin = [0, 0]\nmax = [60, 2]",
    );
    let problems = problems(start_match(&map, STARTER_A, STARTER_B));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].file, DEPLOYMENT);
    assert!(problems[0].location[0].contains("player A"), "{problems:?}");
}

#[test]
fn snapshot_carries_the_map_and_stat_lines() {
    let snapshot = BattlefieldSession::start(STARTER_MAP, STARTER_A, STARTER_B)
        .unwrap()
        .snapshot();
    assert_eq!((snapshot.width, snapshot.depth), (600, 440));
    assert_eq!(snapshot.terrain.len(), 16);
    assert_eq!(snapshot.objectives.len(), 3);
    assert!(snapshot.objectives.iter().all(|o| o.control_range == 30));
    let unit = &snapshot.units[0];
    assert_eq!(unit.owner, Owner::A);
    assert_eq!(unit.models_left, unit.starting_models);
    let json = start_match_json(STARTER_MAP, STARTER_A, STARTER_B);
    assert!(json.starts_with(r#"{"result":"started","snapshot":{"width":600,"#));
    assert!(json.contains(r#""move":"#) && json.contains(r#""startingHealth":"#));
}

/// The TypeScript types the page imports, generated from the snapshot
/// types. Writes `web/src/bridge-types.ts`; CI fails if the committed file
/// differs (ADR 0025).
#[test]
fn generated_typescript_types_are_current() {
    use ts_rs::TS;
    let decls = [
        StartResult::decl(),
        LoadProblem::decl(),
        Snapshot::decl(),
        Point::decl(),
        Owner::decl(),
        TerrainView::decl(),
        ObjectiveView::decl(),
        UnitView::decl(),
        ModelView::decl(),
        WeaponKindView::decl(),
        WeaponView::decl(),
        OrderJson::decl(),
        ActionJson::decl(),
        PathJson::decl(),
        OrderResult::decl(),
        CheckResult::decl(),
        OpenActions::decl(),
        MoveUsed::decl(),
        EventJson::decl(),
        StrikesJson::decl(),
        VolleyJson::decl(),
        ShooterJson::decl(),
        ShotRollJson::decl(),
        RollJson::decl(),
        StepJson::decl(),
        DamageJson::decl(),
        TotalsJson::decl(),
        ControlJson::decl(),
    ];
    let mut text = String::from(
        "// Generated by `cargo test -p web-bridge` from crates/web-bridge/src/snapshot.rs\n\
         // and crates/web-bridge/src/orders.rs.\n\
         // Do not edit by hand. Lengths are whole tenths of a meter.\n",
    );
    for decl in decls {
        text.push_str("\nexport ");
        text.push_str(&decl);
        text.push('\n');
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../web/src/bridge-types.ts");
    if std::fs::read_to_string(path).ok().as_deref() != Some(text.as_str()) {
        std::fs::write(path, &text).expect("web/src exists");
    }
}
