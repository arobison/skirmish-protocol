//! The starter content in `data/` (#67) loads and sets up a match. These are
//! content checks, not scenario tests: the rules they rely on are covered by
//! the `army-data` and `battlefield` scenario tests.

use content::parse_faction;
use rules::army::Army;
use rules::battlefield::{Battlefield, Position, Tenths};
use rules::dice::SeededDice;
use rules::turn::{Match, MatchSettings, Player};

const NINTH_BASTION: &str = include_str!("../../../data/factions/ninth-bastion.toml");
const CINDER_HOST: &str = include_str!("../../../data/factions/cinder-host.toml");
const FOUNDRY_CROSSING: &str = include_str!("../../../data/maps/foundry-crossing.toml");

fn faction(file: &str, text: &str) -> Army {
    parse_faction(file, text).unwrap_or_else(|problems| {
        let list: Vec<String> = problems.iter().map(ToString::to_string).collect();
        panic!("{file} should load, got:\n{}", list.join("\n"))
    })
}

fn map() -> Battlefield {
    content::parse_map("foundry-crossing.toml", FOUNDRY_CROSSING).unwrap_or_else(|problems| {
        let list: Vec<String> = problems.iter().map(ToString::to_string).collect();
        panic!(
            "foundry-crossing.toml should load, got:\n{}",
            list.join("\n")
        )
    })
}

/// (units, models) in an army.
fn size(army: &Army) -> (usize, usize) {
    let models = army.units().iter().map(|u| u.models().len()).sum();
    (army.units().len(), models)
}

#[test]
fn starter_factions_load_with_the_sizes_their_comments_give() {
    let bastion = faction("ninth-bastion.toml", NINTH_BASTION);
    let host = faction("cinder-host.toml", CINDER_HOST);
    assert_eq!(bastion.faction(), "Ninth Bastion");
    assert_eq!(host.faction(), "Cinder Host");
    assert_eq!(size(&bastion), (5, 17));
    assert_eq!(size(&host), (6, 37));
}

#[test]
fn starter_map_loads() {
    let field = map();
    assert_eq!(field.name(), "Foundry Crossing");
    assert_eq!((field.width(), field.depth()), (Tenths(600), Tenths(440)));
    assert_eq!(field.objectives().len(), 3);
    assert_eq!(field.terrain().len(), 16);
}

/// Fairness: every objective and terrain piece has a twin mirrored through the
/// center, and the zones mirror each other, so neither side starts ahead.
#[test]
fn starter_map_is_mirrored_through_its_center() {
    let field = map();
    let (w, d) = (field.width().0, field.depth().0);
    let mirror = |p: Position| Position::new(w - p.x.0, d - p.y.0);

    let zone_a = field.zone(Player::A);
    let zone_b = field.zone(Player::B);
    assert_eq!(
        (mirror(zone_a.min), mirror(zone_a.max)),
        (zone_b.max, zone_b.min)
    );

    for objective in field.objectives() {
        assert!(
            field
                .objectives()
                .iter()
                .any(|o| o.at == mirror(objective.at)),
            "objective {:?} has no mirror",
            objective.name
        );
    }

    for piece in field.terrain() {
        let mut mirrored: Vec<Position> = piece.corners().iter().map(|&c| mirror(c)).collect();
        mirrored.sort_by_key(|p| (p.x.0, p.y.0));
        let twin = field.terrain().iter().any(|other| {
            let mut corners = other.corners().to_vec();
            corners.sort_by_key(|p| (p.x.0, p.y.0));
            other.height() == piece.height() && corners == mirrored
        });
        assert!(twin, "terrain piece {:?} has no mirror", piece.name());
    }
}

#[test]
fn starter_match_sets_up_with_either_faction_as_player_a() {
    let bastion = faction("ninth-bastion.toml", NINTH_BASTION);
    let host = faction("cinder-host.toml", CINDER_HOST);
    let field = map();
    for (a, b) in [(&bastion, &host), (&host, &bastion)] {
        let (game, _) = Match::from_armies(
            MatchSettings::default(),
            &field,
            a,
            b,
            &mut SeededDice::new(7),
        )
        .expect("the starter match should set up");
        assert_eq!(game.units().len(), 11);
    }
}
