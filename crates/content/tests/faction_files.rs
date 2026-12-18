//! Scenario tests for the `army-data` capability: loading faction files.

use content::{Problem, parse_faction};
use rules::army::{Army, WeaponKind, WeaponProfile};
use rules::battlefield::Tenths;
use rules::dice::SeededDice;
use rules::turn::{Match, MatchSettings, Player};

const FACTION_A: &str = include_str!("fixtures/test-faction-a.toml");
const FACTION_B: &str = include_str!("fixtures/test-faction-b.toml");
const TEST_FIELD: &str = include_str!("fixtures/test-field.toml");

fn load(name: &str, text: &str) -> Army {
    parse_faction(name, text).unwrap_or_else(|problems| {
        let list: Vec<String> = problems.iter().map(ToString::to_string).collect();
        panic!("{name} should load, got:\n{}", list.join("\n"))
    })
}

fn rejected(text: &str) -> Vec<Problem> {
    parse_faction("test.toml", text).expect_err("the file should be rejected")
}

/// Asserts there is exactly one problem and that it mentions every one of
/// `parts`, and returns its text.
fn one_problem(text: &str, parts: &[&str]) -> String {
    let problems = rejected(text);
    assert_eq!(problems.len(), 1, "expected one problem, got {problems:?}");
    let shown = problems[0].to_string();
    assert!(
        shown.starts_with("test.toml: "),
        "{shown} does not name the file"
    );
    for part in parts {
        assert!(shown.contains(part), "{shown:?} does not mention {part:?}");
    }
    shown
}

/// A small valid file to break in tests: one weapon "Rifle" and the unit
/// "Line Squad" with one model entry of 5 models.
const SMALL: &str = r#"
name = "Small"

[weapons.Rifle]
kind = "ranged"
range = 24.0
attacks = 2
accuracy = 4
power = 4
penetration = 0
damage = 1

[[units]]
name = "Line Squad"

  [[units.models]]
  count = 5
  resilience = 4
  armor = 4
  health = 1
  base = 1.0
  move = 6.0
  height = 2.0
  weapons = ["Rifle"]
"#;

/// `SMALL` with `from` replaced by `to`, which must occur exactly once.
fn small_with(from: &str, to: &str) -> String {
    assert_eq!(SMALL.matches(from).count(), 1, "{from:?} must occur once");
    SMALL.replace(from, to)
}

// --- A faction file describes one army ---

#[test]
fn two_unit_army_in_file_order() {
    let army = load("test-faction-a.toml", FACTION_A);
    assert_eq!(army.faction(), "Test Faction A");
    let units: Vec<(&str, usize)> = army
        .units()
        .iter()
        .map(|u| (u.name(), u.models().len()))
        .collect();
    assert_eq!(units, [("Line Squad", 5), ("Command Team", 3)]);
}

// --- Each model keeps its own stat line ---

#[test]
fn leader_with_a_ward_among_troops_without_one() {
    let army = load("test-faction-a.toml", FACTION_A);
    let models = army.units()[1].models();
    assert_eq!(models.len(), 3);
    let leader = &models[0];
    assert_eq!(leader.resilience(), 4);
    assert_eq!(leader.armor(), 3);
    assert_eq!(leader.ward(), Some(5));
    assert_eq!(leader.health(), 3);
    let names: Vec<&str> = leader.weapons().iter().map(|w| w.name()).collect();
    assert_eq!(names, ["Pistol", "Blade"]);
    for trooper in &models[1..] {
        assert_eq!(trooper.resilience(), 4);
        assert_eq!(trooper.armor(), 4);
        assert_eq!(trooper.ward(), None);
        assert_eq!(trooper.health(), 1);
        let names: Vec<&str> = trooper.weapons().iter().map(|w| w.name()).collect();
        assert_eq!(names, ["Rifle"]);
    }
}

// --- Model counts ---

#[test]
fn ten_identical_models() {
    let army = load("test-faction-b.toml", FACTION_B);
    let swarm = &army.units()[1];
    assert_eq!(swarm.name(), "Swarm");
    assert_eq!(swarm.models().len(), 10);
    assert!(swarm.models().iter().all(|m| m == &swarm.models()[0]));
    assert_eq!(swarm.models()[0].weapons()[0].name(), "Carbine");
}

#[test]
fn entry_without_a_count() {
    let army = load("small.toml", &small_with("  count = 5\n", ""));
    assert_eq!(army.units()[0].models().len(), 1);
}

// --- Weapons are defined once and referred to by name ---

#[test]
fn shared_weapon() {
    let army = load("test-faction-a.toml", FACTION_A);
    let mut rifles = 0;
    for unit in army.units() {
        for model in unit.models() {
            for weapon in model.weapons().iter().filter(|w| w.name() == "Rifle") {
                assert_eq!(weapon.attacks(), 2);
                rifles += 1;
            }
        }
    }
    // 5 in "Line Squad" and 2 in "Command Team".
    assert_eq!(rifles, 7);
}

#[test]
fn misspelled_weapon_name() {
    one_problem(
        &small_with(r#"weapons = ["Rifle"]"#, r#"weapons = ["Rilfe"]"#),
        &[r#"unit "Line Squad""#, "model entry 1", r#""Rilfe""#],
    );
}

// --- Weapon names are unique ---

#[test]
fn weapon_defined_twice() {
    let text = small_with(
        "\n[[units]]",
        "\n[weapons.Rifle]\nkind = \"ranged\"\nattacks = 2\naccuracy = 4\npower = 5\npenetration = 0\ndamage = 1\n\n[[units]]",
    );
    one_problem(&text, &["Rifle"]);
}

// --- Values must be in range ---

#[test]
fn accuracy_of_1_plus() {
    one_problem(
        &small_with("accuracy = 4", "accuracy = 1"),
        &[r#"weapon "Rifle""#, "Accuracy"],
    );
}

#[test]
fn ward_of_7_plus() {
    one_problem(
        &small_with("  armor = 4\n", "  armor = 4\n  ward = 7\n"),
        &["model entry 1", "Ward"],
    );
}

#[test]
fn model_with_0_health() {
    let shown = one_problem(
        &small_with("health = 1", "health = 0"),
        &["model entry 1", "Health"],
    );
    assert_eq!(
        shown,
        r#"test.toml: unit "Line Squad", model entry 1: Health 0 is below 1"#
    );
}

#[test]
fn count_of_0() {
    one_problem(
        &small_with("count = 5", "count = 0"),
        &["model entry 1", "count"],
    );
}

// --- Unit size limit ---

/// `SMALL` with the unit renamed "Horde", its entry's count line replaced by
/// `first` and a second Rifle model entry with the count line `second`.
fn horde(first: &str, second: &str) -> String {
    let second_entry = format!(
        "\n  [[units.models]]\n{second}  resilience = 4\n  armor = 4\n  health = 1\n  base = 1.0\n  move = 6.0\n  height = 2.0\n  weapons = [\"Rifle\"]\n"
    );
    small_with("  count = 5\n", first).replace(r#"name = "Line Squad""#, r#"name = "Horde""#)
        + &second_entry
}

#[test]
fn exactly_20_models() {
    let army = load("horde.toml", &horde("  count = 19\n", ""));
    let unit = &army.units()[0];
    assert_eq!(unit.name(), "Horde");
    assert_eq!(unit.models().len(), 20);
}

// Scenario: 21 models across two entries
#[test]
fn twenty_one_models_across_two_entries() {
    let shown = one_problem(
        &horde("  count = 15\n", "  count = 6\n"),
        &[r#"unit "Horde""#, "21 models"],
    );
    assert_eq!(
        shown,
        r#"test.toml: unit "Horde": the unit has 21 models, more than 20"#
    );
}

#[test]
fn mistyped_count() {
    let shown = one_problem(
        &small_with("count = 5", "count = 2000000000"),
        &[r#"unit "Line Squad""#, "2000000000 models"],
    );
    assert_eq!(
        shown,
        r#"test.toml: unit "Line Squad": the unit has 2000000000 models, more than 20"#
    );
}

#[test]
fn oversized_unit_is_reported_with_other_problems() {
    let text = small_with("count = 5", "count = 21").replace("health = 1", "health = 0");
    let shown: Vec<String> = rejected(&text).iter().map(ToString::to_string).collect();
    assert_eq!(
        shown,
        [
            r#"test.toml: unit "Line Squad", model entry 1: Health 0 is below 1"#,
            r#"test.toml: unit "Line Squad": the unit has 21 models, more than 20"#,
        ]
    );
}

#[test]
fn negative_penetration() {
    one_problem(
        &small_with("penetration = 0", "penetration = -1"),
        &[r#"weapon "Rifle""#, "Penetration"],
    );
}

#[test]
fn fractional_power() {
    one_problem(
        &small_with("power = 4", "power = 4.5"),
        &[r#"weapon "Rifle""#, "Power", "whole number"],
    );
}

// Scenario: Range limits are accepted
#[test]
fn range_limits_load_unchanged() {
    let text = r#"
name = "Limits"

[weapons.Sharp]
kind = "ranged"
range = 24.0
attacks = 1
accuracy = 2
power = 1
penetration = 0
damage = 1

[weapons.Blunt]
kind = "ranged"
range = 24.0
attacks = 1
accuracy = 6
power = 1
penetration = 0
damage = 1

[[units]]
name = "Edge"

  [[units.models]]
  resilience = 1
  armor = 6
  ward = 2
  health = 1
  base = 1.0
  move = 6.0
  height = 2.0
  weapons = ["Sharp", "Blunt"]
"#;
    let army = load("limits.toml", text);
    let model = &army.units()[0].models()[0];
    assert_eq!(
        (model.armor(), model.ward(), model.health()),
        (6, Some(2), 1)
    );
    let weapons = model.weapons();
    assert_eq!((weapons[0].accuracy(), weapons[0].penetration()), (2, 0));
    assert_eq!(weapons[1].accuracy(), 6);
}

#[test]
fn numbers_too_large_for_the_rules_are_rejected() {
    one_problem(
        &small_with("attacks = 2", "attacks = 99999999999"),
        &[r#"weapon "Rifle""#, "Attacks"],
    );
}

// --- Required values must be present ---

#[test]
fn weapon_without_penetration() {
    one_problem(
        &small_with("penetration = 0\n", ""),
        &[r#"weapon "Rifle""#, "Penetration", "missing"],
    );
}

#[test]
fn model_without_armor() {
    one_problem(
        &small_with("  armor = 4\n", ""),
        &["model entry 1", "Armor", "missing"],
    );
}

#[test]
fn missing_names_are_rejected() {
    one_problem(&small_with("name = \"Small\"\n", ""), &["faction's name"]);
    one_problem(
        &small_with("name = \"Line Squad\"\n", ""),
        &["unit 1", "unit's name"],
    );
}

// --- Each model has a base size ---

#[test]
fn trooper_and_vehicle_bases() {
    let vehicle = "\n  [[units.models]]\n  resilience = 7\n  armor = 3\n  health = 6\n  base = 3.5\n  move = 6.0\n  height = 2.0\n";
    let army = load("small.toml", &format!("{SMALL}{vehicle}"));
    let bases: Vec<Tenths> = army.units()[0].models().iter().map(|m| m.base()).collect();
    assert_eq!(
        bases,
        [Tenths(10); 5]
            .into_iter()
            .chain([Tenths(35)])
            .collect::<Vec<_>>()
    );
}

#[test]
fn whole_and_tenth_meter_bases() {
    for (text, tenths) in [("1", 10), ("0.1", 1), ("2.3", 23), ("60.7", 607)] {
        let army = load(
            "small.toml",
            &small_with("base = 1.0", &format!("base = {text}")),
        );
        assert_eq!(army.units()[0].models()[0].base(), Tenths(tenths), "{text}");
    }
}

#[test]
fn missing_base() {
    one_problem(
        &small_with("  base = 1.0\n", ""),
        &[r#"unit "Line Squad""#, "model entry 1", "base", "missing"],
    );
}

#[test]
fn base_too_small_or_too_precise() {
    let second = "\n  [[units.models]]\n  resilience = 4\n  armor = 4\n  health = 1\n  base = 1.25\n  move = 6.0\n  height = 2.0\n";
    let text = format!("{}{second}", small_with("base = 1.0", "base = 0"));
    let shown: Vec<String> = rejected(&text).iter().map(ToString::to_string).collect();
    assert_eq!(
        shown,
        [
            r#"test.toml: unit "Line Squad", model entry 1: base 0.0 m is below 0.1 m"#,
            r#"test.toml: unit "Line Squad", model entry 2: base 1.25 m has more than one decimal place"#,
        ]
    );
}

#[test]
fn base_that_is_not_a_number() {
    one_problem(
        &small_with("base = 1.0", "base = \"large\""),
        &["model entry 1", "base", "not a length"],
    );
}

// --- Each model has a Move ---

#[test]
fn trooper_and_leader_speeds() {
    let leader = "\n  [[units.models]]\n  resilience = 4\n  armor = 3\n  health = 3\n  base = 1.2\n  move = 7.5\n  height = 2.0\n";
    let army = load("small.toml", &format!("{SMALL}{leader}"));
    let moves: Vec<Tenths> = army.units()[0]
        .models()
        .iter()
        .map(|m| m.move_distance())
        .collect();
    assert_eq!(
        moves,
        [Tenths(60); 5]
            .into_iter()
            .chain([Tenths(75)])
            .collect::<Vec<_>>()
    );
    // The fixtures load each model's own Move too.
    let b = load("test-faction-b.toml", FACTION_B);
    assert_eq!(b.units()[0].models()[0].move_distance(), Tenths(75));
    assert_eq!(b.units()[1].models()[0].move_distance(), Tenths(60));
}

#[test]
fn missing_move() {
    let shown = one_problem(
        &small_with("  move = 6.0\n", ""),
        &[r#"unit "Line Squad""#, "model entry 1", "Move", "missing"],
    );
    assert_eq!(
        shown,
        r#"test.toml: unit "Line Squad", model entry 1: Move is missing"#
    );
}

// Scenario: Move of 0 or too precise
#[test]
fn move_of_0_or_too_precise() {
    let second = "\n  [[units.models]]\n  resilience = 4\n  armor = 4\n  health = 1\n  base = 1.0\n  move = 6.25\n  height = 2.0\n";
    let text = format!("{}{second}", small_with("move = 6.0", "move = 0"));
    let shown: Vec<String> = rejected(&text).iter().map(ToString::to_string).collect();
    assert_eq!(
        shown,
        [
            r#"test.toml: unit "Line Squad", model entry 1: Move 0.0 m is below 0.1 m"#,
            r#"test.toml: unit "Line Squad", model entry 2: Move 6.25 m has more than one decimal place"#,
        ]
    );
}

// --- Each model has a Height ---

#[test]
fn trooper_and_walker_heights() {
    let walker = "\n  [[units.models]]\n  resilience = 7\n  armor = 3\n  health = 6\n  base = 3.5\n  move = 6.0\n  height = 4.5\n";
    let army = load("small.toml", &format!("{SMALL}{walker}"));
    let heights: Vec<Tenths> = army.units()[0]
        .models()
        .iter()
        .map(|m| m.height())
        .collect();
    assert_eq!(
        heights,
        [Tenths(20); 5]
            .into_iter()
            .chain([Tenths(45)])
            .collect::<Vec<_>>()
    );
}

#[test]
fn missing_height() {
    let shown = one_problem(
        &small_with("  height = 2.0\n", ""),
        &[r#"unit "Line Squad""#, "model entry 1", "Height", "missing"],
    );
    assert_eq!(
        shown,
        r#"test.toml: unit "Line Squad", model entry 1: Height is missing"#
    );
}

#[test]
fn height_of_0_or_too_precise() {
    let second = "\n  [[units.models]]\n  resilience = 4\n  armor = 4\n  health = 1\n  base = 1.0\n  move = 6.0\n  height = 2.25\n";
    let text = format!("{}{second}", small_with("height = 2.0", "height = 0"));
    let shown: Vec<String> = rejected(&text).iter().map(ToString::to_string).collect();
    assert_eq!(
        shown,
        [
            r#"test.toml: unit "Line Squad", model entry 1: Height 0.0 m is below 0.1 m"#,
            r#"test.toml: unit "Line Squad", model entry 2: Height 2.25 m has more than one decimal place"#,
        ]
    );
}

// --- Ward and weapons are optional ---

#[test]
fn model_without_a_ward() {
    let army = load("small.toml", SMALL);
    assert_eq!(army.units()[0].models()[0].ward(), None);
}

#[test]
fn model_without_weapons() {
    let army = load("small.toml", &small_with("  weapons = [\"Rifle\"]\n", ""));
    assert!(army.units()[0].models()[0].weapons().is_empty());
    let army = load("test-faction-b.toml", FACTION_B);
    assert!(army.units()[2].models()[1].weapons().is_empty());
}

// --- Unknown fields are rejected ---

#[test]
fn misspelled_stat_name() {
    let problems = rejected(&small_with("  armor = 4\n", "  armour = 4\n"));
    let shown: Vec<String> = problems.iter().map(ToString::to_string).collect();
    assert!(
        shown
            .iter()
            .any(|p| p.contains("model entry 1") && p.contains(r#""armour""#)),
        "{shown:?}"
    );
}

#[test]
fn unknown_fields_at_every_level() {
    let text = small_with("name = \"Small\"", "name = \"Small\"\ncolour = \"red\"")
        .replace("damage = 1", "damage = 1\nspread = 24")
        .replace(
            "name = \"Line Squad\"",
            "name = \"Line Squad\"\nleader = true",
        );
    let shown: Vec<String> = rejected(&text).iter().map(ToString::to_string).collect();
    assert_eq!(
        shown,
        [
            r#"test.toml: unknown field "colour""#,
            r#"test.toml: weapon "Rifle": unknown field "spread""#,
            r#"test.toml: unit "Line Squad": unknown field "leader""#,
        ]
    );
}

// --- Armies and units cannot be empty ---

#[test]
fn army_with_no_units() {
    let text = SMALL.split("[[units]]").next().unwrap();
    one_problem(text, &["army", "no units"]);
    let empty_list = text.replace("name = \"Small\"\n", "name = \"Small\"\nunits = []\n");
    one_problem(&empty_list, &["army", "no units"]);
}

#[test]
fn unit_with_no_models() {
    let text = SMALL.split("  [[units.models]]").next().unwrap();
    one_problem(text, &[r#"unit "Line Squad""#, "no models"]);
}

// --- Every problem is reported with its location ---

#[test]
fn two_problems_in_one_file() {
    let text = format!(
        "{}\n[[units]]\nname = \"Guards\"\n\n  [[units.models]]\n  resilience = 4\n  armor = 4\n  health = 0\n  base = 1.0\n  move = 6.0\n  height = 2.0\n",
        small_with("accuracy = 4", "accuracy = 7")
    );
    let shown: Vec<String> = rejected(&text).iter().map(ToString::to_string).collect();
    assert_eq!(
        shown,
        [
            r#"test.toml: weapon "Rifle": Accuracy 7+ is outside 2+ to 6+"#,
            r#"test.toml: unit "Guards", model entry 1: Health 0 is below 1"#,
        ]
    );
}

// --- Malformed files ---

#[test]
fn unclosed_quote() {
    let text = "# A broken file\nname = \"Broken\"\n[weapons.Rifle]\nattacks = 2\n\n[[units]]\nname = \"Line Squad\n\n  [[units.models]]\n  resilience = 4\n";
    assert_eq!(text.lines().nth(7 - 1), Some("name = \"Line Squad"));
    let shown = one_problem(text, &["line 7"]);
    assert!(!shown.contains("line 8"), "{shown}");
}

#[test]
fn malformed_file_with_other_problems_reports_only_the_line() {
    // Health 0 is never reached: the file can't be read past line 3.
    let text = "name = \"Broken\"\nhealth = 0\n[[units]\n";
    one_problem(text, &["line 3"]);
}

// --- A rejected file loads nothing ---

#[test]
fn one_bad_unit_among_good_ones() {
    let text = format!(
        "{FACTION_A}\n[[units]]\nname = \"Third\"\n\n  [[units.models]]\n  resilience = 0\n  armor = 4\n  health = 1\n  base = 1.0\n  move = 6.0\n  height = 2.0\n"
    );
    let problems = rejected(&text);
    assert_eq!(problems.len(), 1);
    assert_eq!(
        problems[0].to_string(),
        r#"test.toml: unit "Third", model entry 1: Resilience 0 is below 1"#
    );
}

// --- A match from two faction files ---

#[test]
fn match_from_two_faction_files() {
    let a = load("test-faction-a.toml", FACTION_A);
    let b = load("test-faction-b.toml", FACTION_B);
    let field = content::parse_map("test-field.toml", TEST_FIELD).unwrap();
    let (game, _) = Match::from_armies(
        MatchSettings::default(),
        &field,
        &a,
        &b,
        &mut SeededDice::new(7),
    )
    .unwrap();
    assert_eq!(game.battlefield().unwrap().name(), "Test Field");
    let roster: Vec<(Player, &str)> = game.units().iter().map(|u| (u.owner(), u.name())).collect();
    assert_eq!(
        roster,
        [
            (Player::A, "Line Squad"),
            (Player::A, "Command Team"),
            (Player::B, "Scouts"),
            (Player::B, "Swarm"),
            (Player::B, "Gun Crew"),
        ]
    );
    let health: Vec<i32> = game.units()[1]
        .models()
        .iter()
        .map(|m| m.health())
        .collect();
    assert_eq!(health, [3, 1, 1]);
}

// --- Weapon kinds (add-close-combat) ---

#[test]
fn one_of_each_kind() {
    let army = load("test.toml", FACTION_A);
    let kind_of = |name: &str| {
        army.units()
            .iter()
            .flat_map(|u| u.models())
            .flat_map(|m| m.weapons())
            .find(|w| w.name() == name)
            .unwrap()
            .kind()
    };
    assert_eq!(kind_of("Rifle"), WeaponKind::Ranged);
    assert_eq!(kind_of("Blade"), WeaponKind::Close);
}

#[test]
fn weapon_without_a_kind() {
    one_problem(
        &small_with("kind = \"ranged\"\n", ""),
        &[r#"weapon "Rifle""#, "kind", "missing"],
    );
}

#[test]
fn unknown_kind() {
    one_problem(
        &small_with("kind = \"ranged\"", "kind = \"thrown\""),
        &[r#"weapon "Rifle""#, "thrown"],
    );
}

// --- Ranged weapons have a range ---

/// The weapon called `name` in `army`.
fn weapon<'a>(army: &'a Army, name: &str) -> &'a WeaponProfile {
    army.units()
        .iter()
        .flat_map(|u| u.models())
        .flat_map(|m| m.weapons())
        .find(|w| w.name() == name)
        .unwrap_or_else(|| panic!("no weapon {name:?}"))
}

#[test]
fn rifle_and_pistol_ranges() {
    let army = load("test-faction-a.toml", FACTION_A);
    assert_eq!(weapon(&army, "Rifle").range(), Some(Tenths(240)));
    assert_eq!(weapon(&army, "Pistol").range(), Some(Tenths(120)));
    assert_eq!(weapon(&army, "Blade").range(), None);
}

#[test]
fn ranged_weapon_without_a_range() {
    one_problem(
        &small_with("range = 24.0\n", ""),
        &[r#"weapon "Rifle""#, "range", "missing"],
    );
}

#[test]
fn blade_with_a_range() {
    let text = small_with(
        "\n[[units]]",
        "\n[weapons.Blade]\nkind = \"close\"\nrange = 2.0\nattacks = 3\naccuracy = 3\npower = 4\npenetration = 1\ndamage = 1\n\n[[units]]",
    );
    one_problem(&text, &[r#"weapon "Blade""#, "range 2.0 m"]);
}

#[test]
fn range_of_0_or_too_precise() {
    one_problem(
        &small_with("range = 24.0", "range = 0.0"),
        &[r#"weapon "Rifle""#, "range 0.0 m is below 0.1 m"],
    );
    one_problem(
        &small_with("range = 24.0", "range = 24.05"),
        &[r#"weapon "Rifle""#, "range", "more than one decimal place"],
    );
    let army = load("small.toml", &small_with("range = 24.0", "range = 0.1"));
    assert_eq!(weapon(&army, "Rifle").range(), Some(Tenths(1)));
}

// --- Weapons may be heavy ---

#[test]
fn heavy_launcher() {
    let text = small_with(
        "\n[[units]]",
        "\n[weapons.Launcher]\nkind = \"ranged\"\nrange = 36.0\nheavy = true\nattacks = 1\naccuracy = 4\npower = 8\npenetration = 2\ndamage = 2\n\n[[units]]",
    );
    let text = text.replace(
        r#"weapons = ["Rifle"]"#,
        r#"weapons = ["Rifle", "Launcher"]"#,
    );
    let army = load("small.toml", &text);
    assert!(weapon(&army, "Launcher").heavy());
    assert!(!weapon(&army, "Rifle").heavy());
}

#[test]
fn heavy_that_is_not_true_or_false() {
    one_problem(
        &small_with("range = 24.0", "range = 24.0\nheavy = \"yes\""),
        &[r#"weapon "Rifle""#, "heavy", "not true or false"],
    );
}
