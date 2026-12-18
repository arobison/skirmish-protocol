//! Scenario tests for map files (capability `battlefield`).

use content::{Problem, parse_map};
use rules::battlefield::{Battlefield, Objective, Position, Tenths, Zone};
use rules::turn::Player;

const TEST_FIELD: &str = include_str!("fixtures/test-field.toml");

fn load(text: &str) -> Battlefield {
    parse_map("map.toml", text).unwrap_or_else(|problems| {
        let list: Vec<String> = problems.iter().map(ToString::to_string).collect();
        panic!("the map should load, got:\n{}", list.join("\n"))
    })
}

/// Every problem, as shown to a person.
fn rejected(text: &str) -> Vec<String> {
    let problems: Vec<Problem> =
        parse_map("map.toml", text).expect_err("the map should be rejected");
    problems.iter().map(ToString::to_string).collect()
}

/// `TEST_FIELD` with `from` replaced by `to`, which must occur exactly once.
fn field_with(from: &str, to: &str) -> String {
    assert_eq!(
        TEST_FIELD.matches(from).count(),
        1,
        "{from:?} must occur once"
    );
    TEST_FIELD.replace(from, to)
}

fn zone(x0: i32, y0: i32, x1: i32, y1: i32) -> Zone {
    Zone::new(Position::new(x0, y0), Position::new(x1, y1))
}

// --- A map file describes the battlefield ---

#[test]
fn standard_test_map() {
    let field = load(TEST_FIELD);
    assert_eq!(field.name(), "Test Field");
    assert_eq!((field.width(), field.depth()), (Tenths(600), Tenths(440)));
    assert_eq!(field.zone(Player::A), zone(0, 0, 600, 120));
    assert_eq!(field.zone(Player::B), zone(0, 320, 600, 440));
}

#[test]
fn tenths_of_a_meter_load_exactly() {
    let text = field_with("depth = 44 ", "depth = 44.7 ").replace("[60, 12]", "[60, 12.3]");
    let field = load(&text);
    assert_eq!(field.depth(), Tenths(447));
    assert_eq!(field.zone(Player::A).max, Position::new(600, 123));
}

// --- Map files are checked like faction files ---

#[test]
fn zone_past_the_edge() {
    let shown = rejected(&field_with("max = [60, 44]", "max = [60, 46]"));
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(
        shown[0].starts_with("map.toml: zone b (player B): "),
        "{shown:?}"
    );
    assert!(shown[0].contains("past the battlefield edge"), "{shown:?}");
}

#[test]
fn zone_at_a_negative_coordinate() {
    let shown = rejected(&field_with("min = [0, 0]", "min = [-1, 0]"));
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(shown[0].contains("zone a (player A)"), "{shown:?}");
}

#[test]
fn overlapping_zones() {
    let text =
        field_with("max = [60, 12]", "max = [60, 20]").replace("min = [0, 32]", "min = [0, 15]");
    let shown = rejected(&text);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(shown[0].contains("zone a (player A)"), "{shown:?}");
    assert!(shown[0].contains("zone b (player B)"), "{shown:?}");
    assert!(shown[0].contains("overlap"), "{shown:?}");
}

#[test]
fn zones_sharing_an_edge() {
    let text = field_with("max = [60, 12]", "max = [60, 32]");
    assert!(parse_map("map.toml", &text).is_ok());
}

#[test]
fn two_decimal_places() {
    let shown = rejected(&field_with("width = 60 ", "width = 60.25 "));
    assert_eq!(
        shown,
        ["map.toml: width 60.25 m has more than one decimal place"]
    );
}

#[test]
fn missing_zone_and_misspelled_field() {
    let text = field_with("width = 60 ", "widht = 60 ");
    let text = text.split("[zones.b]").next().unwrap();
    let shown = rejected(text);
    assert_eq!(shown.len(), 2, "{shown:?}");
    assert!(shown.iter().any(|p| p.contains(r#""widht""#)), "{shown:?}");
    assert!(
        shown
            .iter()
            .any(|p| p.contains("zone b (player B)") && p.contains("missing")),
        "{shown:?}"
    );
}

#[test]
fn size_and_zone_limits() {
    let shown = rejected(&field_with("depth = 44 ", "depth = 0.9 "));
    assert!(shown[0].contains("depth 0.9 m is below 1.0 m"), "{shown:?}");
    let shown = rejected(&field_with("min = [0, 32]", "min = [0, 44]"));
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(shown[0].contains("zone b (player B)") && shown[0].contains("no area"));
    let shown = rejected(&field_with("min = [0, 32]", "min = [0]"));
    assert!(shown[0].contains("pair of lengths"), "{shown:?}");
}

#[test]
fn unknown_fields_and_missing_name() {
    let text = field_with("name = \"Test Field\"\n", "terrain = \"none\"\n")
        .replace("max = [60, 12]", "max = [60, 12]\ncolor = 3");
    let shown = rejected(&text);
    assert_eq!(
        shown,
        [
            r#"map.toml: unknown field "terrain""#,
            "map.toml: the map's name is missing",
            r#"map.toml: zone a (player A): unknown field "color""#,
        ]
    );
}

// --- A map file lists objectives (capability `objectives`) ---

#[test]
fn three_objectives() {
    let field = load(TEST_FIELD);
    assert_eq!(
        field.objectives(),
        [
            Objective::new("North", Position::new(300, 80)),
            Objective::new("Center", Position::new(300, 220)),
            Objective::new("South", Position::new(300, 360)),
        ]
    );
}

// --- Objectives in a map file are checked ---

/// `TEST_FIELD` without its objectives.
fn field_without_objectives() -> String {
    let start = TEST_FIELD.find("[[objectives]]").unwrap();
    let end = TEST_FIELD.find("[zones.a]").unwrap();
    format!("{}{}", &TEST_FIELD[..start], &TEST_FIELD[end..])
}

#[test]
fn no_objectives() {
    let shown = rejected(&field_without_objectives());
    assert_eq!(shown, ["map.toml: objectives: the map has no objectives"]);
    let empty_list = format!("objectives = []\n{}", field_without_objectives());
    assert_eq!(
        rejected(&empty_list),
        ["map.toml: objectives: the map has no objectives"]
    );
}

#[test]
fn objective_past_the_edge() {
    let shown = rejected(&field_with("at = [30, 22]", "at = [60.1, 22]"));
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(
        shown[0].starts_with(r#"map.toml: objective 2 "Center": "#),
        "{shown:?}"
    );
    assert!(shown[0].contains("outside the battlefield"), "{shown:?}");
}

#[test]
fn objective_on_the_edge() {
    let field = load(&field_with("at = [30, 22]", "at = [60, 22]"));
    assert_eq!(field.objectives()[1].at, Position::new(600, 220));
    let field = load(&field_with("at = [30, 8]", "at = [0, 0]"));
    assert_eq!(field.objectives()[0].at, Position::new(0, 0));
}

#[test]
fn duplicate_name_and_two_decimal_places() {
    let text = field_with("at = [30, 22]", "at = [30.25, 22]")
        .replace("name = \"South\"", "name = \"Center\"");
    let shown = rejected(&text);
    assert_eq!(shown.len(), 2, "{shown:?}");
    assert_eq!(
        shown[0],
        r#"map.toml: objective 2 "Center": at x 30.25 m has more than one decimal place"#
    );
    assert_eq!(
        shown[1],
        r#"map.toml: objective 3 "Center": another objective is already named "Center"; each name must differ"#
    );
}

#[test]
fn objective_fields_are_checked() {
    let text = field_with("name = \"North\"\n", "").replace("at = [30, 36]", "where = [30, 36]");
    let shown = rejected(&text);
    assert_eq!(
        shown,
        [
            "map.toml: objective 1: the objective's name is missing",
            r#"map.toml: objective 3 "South": unknown field "where""#,
            r#"map.toml: objective 3 "South": at is missing"#,
        ]
    );
    let shown = rejected(&TEST_FIELD.replace("[[objectives]]", "[[objectivs]]"));
    assert_eq!(
        shown,
        [r#"map.toml: unknown field "objectivs"; did you mean "objectives"?"#]
    );
}

#[test]
fn unreadable_map() {
    let shown = rejected("name = \"Broken\nwidth = 60\n");
    assert_eq!(shown.len(), 1);
    assert!(shown[0].contains("line 1"), "{shown:?}");
}
