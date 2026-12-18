//! Unit, model and weapon profiles (spec: `army-data`).
//!
//! Every profile checks its values when it is built, so a profile that
//! exists always holds values the rules accept. The ranges are defined once
//! here, by [`Stat`], and attack resolution uses the same ranges, so a loaded
//! army can never cause a rejected attack.

use std::fmt;

use crate::battlefield::{MIN_BASE, MIN_HEIGHT, MIN_MOVE, MIN_RANGE, Tenths};

/// Lowest target number a roll can need: 2 means 2+.
pub const TARGET_NUMBER_MIN: i32 = 2;
/// Highest target number a roll can need: 6 means 6+.
pub const TARGET_NUMBER_MAX: i32 = 6;
/// Lowest value for Attacks, Power, Resilience, Damage, Health and model
/// counts.
pub const AT_LEAST_ONE_MIN: i32 = 1;
/// Lowest Penetration.
pub const PENETRATION_MIN: i32 = 0;

/// A stat or count whose value has a range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stat {
    Attacks,
    Accuracy,
    Power,
    Penetration,
    Damage,
    Resilience,
    Armor,
    Ward,
    Health,
    /// How many models a model entry adds, or how many models attack.
    Count,
}

impl Stat {
    /// Whether this is a target number, written 3+.
    pub fn is_target_number(self) -> bool {
        matches!(self, Self::Accuracy | Self::Armor | Self::Ward)
    }

    /// The lowest value the rules accept.
    pub fn min(self) -> i32 {
        match self {
            Self::Accuracy | Self::Armor | Self::Ward => TARGET_NUMBER_MIN,
            Self::Penetration => PENETRATION_MIN,
            Self::Attacks
            | Self::Power
            | Self::Damage
            | Self::Resilience
            | Self::Health
            | Self::Count => AT_LEAST_ONE_MIN,
        }
    }

    /// The highest value the rules accept, if there is one.
    pub fn max(self) -> Option<i32> {
        self.is_target_number().then_some(TARGET_NUMBER_MAX)
    }

    /// Whether the rules accept `value` for this stat.
    pub fn accepts(self, value: i32) -> bool {
        value >= self.min() && self.max().is_none_or(|max| value <= max)
    }

    /// `Ok(value)` if the rules accept it, otherwise the problem.
    pub fn check(self, value: i32) -> Result<i32, InvalidStat> {
        if self.accepts(value) {
            Ok(value)
        } else {
            Err(InvalidStat::OutOfRange { stat: self, value })
        }
    }
}

impl fmt::Display for Stat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Attacks => "Attacks",
            Self::Accuracy => "Accuracy",
            Self::Power => "Power",
            Self::Penetration => "Penetration",
            Self::Damage => "Damage",
            Self::Resilience => "Resilience",
            Self::Armor => "Armor",
            Self::Ward => "Ward",
            Self::Health => "Health",
            Self::Count => "count",
        };
        f.write_str(name)
    }
}

/// Why a profile could not be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvalidStat {
    /// A stat is outside the range the rules accept.
    OutOfRange { stat: Stat, value: i32 },
    /// A unit was given no models.
    UnitHasNoModels,
    /// An army was given no units.
    ArmyHasNoUnits,
    /// A base diameter is below [`MIN_BASE`].
    BaseTooSmall(Tenths),
    /// A Move is below [`MIN_MOVE`].
    MoveTooSmall(Tenths),
    /// A unit has more models than [`MAX_UNIT_MODELS`]; holds its model total.
    UnitTooLarge(usize),
    /// A Height is below [`MIN_HEIGHT`].
    HeightTooSmall(Tenths),
    /// A weapon's range is below [`MIN_RANGE`].
    RangeTooSmall(Tenths),
}

impl fmt::Display for InvalidStat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::OutOfRange { stat, value } if stat.is_target_number() => write!(
                f,
                "{stat} {value}+ is outside {TARGET_NUMBER_MIN}+ to {TARGET_NUMBER_MAX}+"
            ),
            Self::OutOfRange { stat, value } => {
                write!(f, "{stat} {value} is below {}", stat.min())
            }
            Self::UnitHasNoModels => write!(f, "the unit has no models"),
            Self::ArmyHasNoUnits => write!(f, "the army has no units"),
            Self::BaseTooSmall(base) => write!(f, "base {base} is below {MIN_BASE}"),
            Self::MoveTooSmall(distance) => write!(f, "Move {distance} is below {MIN_MOVE}"),
            Self::UnitTooLarge(models) => {
                write!(
                    f,
                    "the unit has {models} models, more than {MAX_UNIT_MODELS}"
                )
            }
            Self::HeightTooSmall(height) => write!(f, "Height {height} is below {MIN_HEIGHT}"),
            Self::RangeTooSmall(range) => write!(f, "range {range} is below {MIN_RANGE}"),
        }
    }
}

impl std::error::Error for InvalidStat {}

/// Whether a weapon is used in fights or for shooting (ADR 0018). A
/// weapon is never both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeaponKind {
    /// Used in fights (spec: `close-combat`).
    Close,
    /// Used for shooting.
    Ranged,
}

/// A weapon's name, kind, stat line, range and whether it is heavy.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WeaponProfile {
    name: String,
    kind: WeaponKind,
    range: Option<Tenths>,
    heavy: bool,
    attacks: i32,
    accuracy: i32,
    power: i32,
    penetration: i32,
    damage: i32,
}

impl WeaponProfile {
    /// A ranged weapon, if every value is in range. Accuracy is the target
    /// number: 3 means 3+. Use [`WeaponProfile::with_kind`] for a
    /// close-combat weapon; faction files always state the kind. It has no
    /// range, so it can't fire until [`WeaponProfile::with_range`] gives
    /// one, and it is not heavy.
    pub fn new(
        name: impl Into<String>,
        attacks: i32,
        accuracy: i32,
        power: i32,
        penetration: i32,
        damage: i32,
    ) -> Result<Self, InvalidStat> {
        Ok(Self {
            name: name.into(),
            kind: WeaponKind::Ranged,
            range: None,
            heavy: false,
            attacks: Stat::Attacks.check(attacks)?,
            accuracy: Stat::Accuracy.check(accuracy)?,
            power: Stat::Power.check(power)?,
            penetration: Stat::Penetration.check(penetration)?,
            damage: Stat::Damage.check(damage)?,
        })
    }

    /// This weapon with `kind` instead.
    pub fn with_kind(self, kind: WeaponKind) -> Self {
        Self { kind, ..self }
    }

    /// This weapon with `range`, if it is at least [`MIN_RANGE`]. Faction
    /// files give a range to every ranged weapon and to no close-combat
    /// weapon (spec: `army-data`).
    pub fn with_range(self, range: Tenths) -> Result<Self, InvalidStat> {
        if range < MIN_RANGE {
            return Err(InvalidStat::RangeTooSmall(range));
        }
        Ok(Self {
            range: Some(range),
            ..self
        })
    }

    /// This weapon, heavy or not. A heavy weapon doesn't fire after its
    /// unit has moved in the same activation (spec: `shooting`).
    pub fn with_heavy(self, heavy: bool) -> Self {
        Self { heavy, ..self }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// How far the weapon shoots, base edge to base edge, or `None` for a
    /// weapon that never shoots.
    pub fn range(&self) -> Option<Tenths> {
        self.range
    }

    /// Whether the weapon is heavy.
    pub fn heavy(&self) -> bool {
        self.heavy
    }

    /// Whether the weapon is used in fights or for shooting.
    pub fn kind(&self) -> WeaponKind {
        self.kind
    }

    /// Attacks each model makes with this weapon.
    pub fn attacks(&self) -> i32 {
        self.attacks
    }

    /// Target number on the hit roll: 3 means 3+.
    pub fn accuracy(&self) -> i32 {
        self.accuracy
    }

    /// Compared with the target's Resilience on the harm roll.
    pub fn power(&self) -> i32 {
        self.power
    }

    /// How much the weapon worsens Armor.
    pub fn penetration(&self) -> i32 {
        self.penetration
    }

    /// Health removed from a model per failed save.
    pub fn damage(&self) -> i32 {
        self.damage
    }
}

/// One model's stat line, base, Height and weapons.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModelProfile {
    resilience: i32,
    armor: i32,
    ward: Option<i32>,
    health: i32,
    base: Tenths,
    move_distance: Tenths,
    height: Tenths,
    weapons: Vec<WeaponProfile>,
}

impl ModelProfile {
    /// A model, if every value is in range. Armor and Ward are target
    /// numbers: 3 means 3+. `base` is the diameter of its round base, at
    /// least [`MIN_BASE`]. `move_distance` is its Move, at least
    /// [`MIN_MOVE`]. `height` is its Height, at least [`MIN_HEIGHT`].
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        resilience: i32,
        armor: i32,
        ward: Option<i32>,
        health: i32,
        base: Tenths,
        move_distance: Tenths,
        height: Tenths,
        weapons: Vec<WeaponProfile>,
    ) -> Result<Self, InvalidStat> {
        let resilience = Stat::Resilience.check(resilience)?;
        let armor = Stat::Armor.check(armor)?;
        let ward = ward.map(|w| Stat::Ward.check(w)).transpose()?;
        let health = Stat::Health.check(health)?;
        if base < MIN_BASE {
            return Err(InvalidStat::BaseTooSmall(base));
        }
        if move_distance < MIN_MOVE {
            return Err(InvalidStat::MoveTooSmall(move_distance));
        }
        if height < MIN_HEIGHT {
            return Err(InvalidStat::HeightTooSmall(height));
        }
        Ok(Self {
            resilience,
            armor,
            ward,
            health,
            base,
            move_distance,
            height,
            weapons,
        })
    }

    /// How tall the model stands, from the bottom of its base to its top.
    pub fn height(&self) -> Tenths {
        self.height
    }

    /// The diameter of the model's round base.
    pub fn base(&self) -> Tenths {
        self.base
    }

    /// The model's Move: how far it may go in one move action.
    pub fn move_distance(&self) -> Tenths {
        self.move_distance
    }

    /// How hard the model is to harm.
    pub fn resilience(&self) -> i32 {
        self.resilience
    }

    /// Normal save target number: 3 means 3+.
    pub fn armor(&self) -> i32 {
        self.armor
    }

    /// Save target number that Penetration never worsens, if any.
    pub fn ward(&self) -> Option<i32> {
        self.ward
    }

    /// Full Health.
    pub fn health(&self) -> i32 {
        self.health
    }

    /// The weapons the model carries, possibly none.
    pub fn weapons(&self) -> &[WeaponProfile] {
        &self.weapons
    }
}

/// The most models a unit may have. Why: under alternating activation, one
/// activation of an oversized unit moves a large part of an army while the
/// other player waits.
pub const MAX_UNIT_MODELS: usize = 20;

/// A unit's name and its models, one entry per model.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnitProfile {
    name: String,
    models: Vec<ModelProfile>,
}

impl UnitProfile {
    /// A unit, if it has at least one model and at most [`MAX_UNIT_MODELS`].
    pub fn new(name: impl Into<String>, models: Vec<ModelProfile>) -> Result<Self, InvalidStat> {
        if models.is_empty() {
            return Err(InvalidStat::UnitHasNoModels);
        }
        if models.len() > MAX_UNIT_MODELS {
            return Err(InvalidStat::UnitTooLarge(models.len()));
        }
        Ok(Self {
            name: name.into(),
            models,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The unit's models in order.
    pub fn models(&self) -> &[ModelProfile] {
        &self.models
    }
}

/// A faction's name and its ready-made army.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Army {
    faction: String,
    units: Vec<UnitProfile>,
}

impl Army {
    /// An army, if it has at least one unit.
    pub fn new(faction: impl Into<String>, units: Vec<UnitProfile>) -> Result<Self, InvalidStat> {
        if units.is_empty() {
            return Err(InvalidStat::ArmyHasNoUnits);
        }
        Ok(Self {
            faction: faction.into(),
            units,
        })
    }

    /// The faction's name.
    pub fn faction(&self) -> &str {
        &self.faction
    }

    /// The army's units in order.
    pub fn units(&self) -> &[UnitProfile] {
        &self.units
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attack::{
        Attack, Attacker, InvalidInput, Reach, TargetModel, Weapon, resolve_attack,
    };
    use crate::battlefield::{Battlefield, Position, Zone};
    use crate::dice::ScriptedDice;
    use crate::turn::{Match, MatchSettings, Player, UnitId};

    fn out_of_range(stat: Stat, value: i32) -> InvalidStat {
        InvalidStat::OutOfRange { stat, value }
    }

    fn rifle() -> WeaponProfile {
        WeaponProfile::new("Rifle", 2, 4, 4, 0, 1).unwrap()
    }

    fn trooper() -> ModelProfile {
        ModelProfile::new(
            4,
            4,
            None,
            1,
            Tenths(10),
            Tenths(60),
            Tenths(20),
            vec![rifle()],
        )
        .unwrap()
    }

    fn leader() -> ModelProfile {
        let pistol = WeaponProfile::new("Pistol", 1, 3, 4, 0, 1).unwrap();
        let blade = WeaponProfile::new("Blade", 3, 3, 4, 1, 1).unwrap();
        ModelProfile::new(
            4,
            3,
            Some(5),
            3,
            Tenths(12),
            Tenths(60),
            Tenths(20),
            vec![pistol, blade],
        )
        .unwrap()
    }

    fn squad(name: &str, troopers: usize) -> UnitProfile {
        UnitProfile::new(name, vec![trooper(); troopers]).unwrap()
    }

    fn command_team() -> UnitProfile {
        UnitProfile::new("Command Team", vec![leader(), trooper(), trooper()]).unwrap()
    }

    /// Two units: "Line Squad" (5 models), then "Command Team" (3).
    fn army_a() -> Army {
        Army::new(
            "Test Faction A",
            vec![squad("Line Squad", 5), command_team()],
        )
        .unwrap()
    }

    /// Three units.
    fn army_b() -> Army {
        Army::new(
            "Test Faction B",
            vec![
                squad("Scouts", 3),
                squad("Wardens", 4),
                squad("Sentries", 2),
            ],
        )
        .unwrap()
    }

    fn test_field() -> Battlefield {
        Battlefield::new(
            "Test Field",
            Tenths(600),
            Tenths(440),
            Zone::new(Position::new(0, 0), Position::new(600, 120)),
            Zone::new(Position::new(0, 320), Position::new(600, 440)),
        )
        .unwrap()
    }

    fn start(a: &Army, b: &Army) -> Match {
        Match::from_armies(
            MatchSettings::default(),
            &test_field(),
            a,
            b,
            &mut ScriptedDice::new(&[6, 1]),
        )
        .unwrap()
        .0
    }

    /// (owner, name, model count) of every unit, in unit id order.
    fn roster(game: &Match) -> Vec<(Player, String, usize)> {
        game.units()
            .iter()
            .map(|u| (u.owner(), u.name().to_owned(), u.models().len()))
            .collect()
    }

    #[test]
    fn two_different_factions() {
        let game = start(&army_a(), &army_b());
        assert_eq!(
            game.battlefield().map(Battlefield::name),
            Some("Test Field")
        );
        let expected = [
            (Player::A, "Line Squad", 5),
            (Player::A, "Command Team", 3),
            (Player::B, "Scouts", 3),
            (Player::B, "Wardens", 4),
            (Player::B, "Sentries", 2),
        ]
        .map(|(p, n, m)| (p, n.to_owned(), m));
        assert_eq!(roster(&game), expected);
    }

    #[test]
    fn mirror_match() {
        let army = army_a();
        let game = start(&army, &army);
        assert_eq!(
            game.battlefield().map(Battlefield::name),
            Some("Test Field")
        );
        let units = game.units();
        assert_eq!(units.len(), 4);
        let owners: Vec<Player> = units.iter().map(|u| u.owner()).collect();
        assert_eq!(owners, [Player::A, Player::A, Player::B, Player::B]);
        for i in 0..2 {
            let (a, b) = (&units[i], &units[i + 2]);
            assert_eq!(a.name(), b.name());
            assert_eq!(a.models(), b.models(), "same stat lines");
        }
        let ids: Vec<UnitId> = units.iter().map(|u| u.id()).collect();
        assert_eq!(ids, [UnitId(0), UnitId(1), UnitId(2), UnitId(3)]);
    }

    #[test]
    fn leader_and_troops_at_start() {
        let game = start(&army_a(), &army_b());
        let team = &game.units()[1];
        assert_eq!(team.name(), "Command Team");
        let health: Vec<i32> = team.models().iter().map(|m| m.health()).collect();
        assert_eq!(health, [3, 1, 1]);
        assert_eq!(team.models()[0].profile(), &leader());
        assert_eq!(team.models()[1].profile(), &trooper());
    }

    #[test]
    fn range_limits_are_accepted() {
        let sharp = WeaponProfile::new("Sharp", 1, 2, 1, 0, 1).unwrap();
        let blunt = WeaponProfile::new("Blunt", 1, 6, 1, 0, 1).unwrap();
        assert_eq!(sharp.accuracy(), 2);
        assert_eq!(sharp.penetration(), 0);
        assert_eq!(blunt.accuracy(), 6);
        let model = ModelProfile::new(
            1,
            6,
            Some(2),
            1,
            Tenths(10),
            Tenths(60),
            Tenths(20),
            vec![sharp, blunt],
        )
        .unwrap();
        assert_eq!(model.armor(), 6);
        assert_eq!(model.ward(), Some(2));
        assert_eq!(model.health(), 1);
        assert_eq!(model.resilience(), 1);
    }

    #[test]
    fn out_of_range_values_are_rejected() {
        let w = |a, acc, p, pen, d| WeaponProfile::new("W", a, acc, p, pen, d).unwrap_err();
        assert_eq!(w(0, 4, 4, 0, 1), out_of_range(Stat::Attacks, 0));
        assert_eq!(w(1, 1, 4, 0, 1), out_of_range(Stat::Accuracy, 1));
        assert_eq!(w(1, 7, 4, 0, 1), out_of_range(Stat::Accuracy, 7));
        assert_eq!(w(1, 4, 0, 0, 1), out_of_range(Stat::Power, 0));
        assert_eq!(w(1, 4, 4, -1, 1), out_of_range(Stat::Penetration, -1));
        assert_eq!(w(1, 4, 4, 0, 0), out_of_range(Stat::Damage, 0));
        let m = |r, a, ward, h| {
            ModelProfile::new(r, a, ward, h, Tenths(10), Tenths(60), Tenths(20), vec![])
                .unwrap_err()
        };
        assert_eq!(m(0, 4, None, 1), out_of_range(Stat::Resilience, 0));
        assert_eq!(m(4, 1, None, 1), out_of_range(Stat::Armor, 1));
        assert_eq!(m(4, 7, None, 1), out_of_range(Stat::Armor, 7));
        assert_eq!(m(4, 4, Some(1), 1), out_of_range(Stat::Ward, 1));
        assert_eq!(m(4, 4, Some(7), 1), out_of_range(Stat::Ward, 7));
        assert_eq!(m(4, 4, None, 0), out_of_range(Stat::Health, 0));
        assert_eq!(Stat::Count.check(0), Err(out_of_range(Stat::Count, 0)));
    }

    #[test]
    fn bases_below_a_tenth_are_rejected() {
        let model =
            |base| ModelProfile::new(4, 4, None, 1, Tenths(base), Tenths(60), Tenths(20), vec![]);
        assert_eq!(model(1).unwrap().base(), Tenths(1));
        assert_eq!(model(35).unwrap().base(), Tenths(35));
        assert_eq!(model(0), Err(InvalidStat::BaseTooSmall(Tenths(0))));
        assert_eq!(model(-5), Err(InvalidStat::BaseTooSmall(Tenths(-5))));
        assert_eq!(
            InvalidStat::BaseTooSmall(Tenths(0)).to_string(),
            "base 0.0 m is below 0.1 m"
        );
    }

    #[test]
    fn moves_below_a_tenth_are_rejected() {
        let model = |m| ModelProfile::new(4, 4, None, 1, Tenths(10), Tenths(m), Tenths(20), vec![]);
        assert_eq!(model(1).unwrap().move_distance(), Tenths(1));
        assert_eq!(model(75).unwrap().move_distance(), Tenths(75));
        assert_eq!(model(0), Err(InvalidStat::MoveTooSmall(Tenths(0))));
        assert_eq!(
            InvalidStat::MoveTooSmall(Tenths(0)).to_string(),
            "Move 0.0 m is below 0.1 m"
        );
    }

    #[test]
    fn heights_below_a_tenth_are_rejected() {
        let model = |h| ModelProfile::new(4, 4, None, 1, Tenths(10), Tenths(60), Tenths(h), vec![]);
        assert_eq!(model(1).unwrap().height(), Tenths(1));
        assert_eq!(model(45).unwrap().height(), Tenths(45));
        assert_eq!(model(0), Err(InvalidStat::HeightTooSmall(Tenths(0))));
        assert_eq!(
            InvalidStat::HeightTooSmall(Tenths(0)).to_string(),
            "Height 0.0 m is below 0.1 m"
        );
    }

    #[test]
    fn empty_units_and_armies_are_rejected() {
        assert_eq!(
            UnitProfile::new("Empty", vec![]),
            Err(InvalidStat::UnitHasNoModels)
        );
        assert_eq!(
            Army::new("Nobody", vec![]),
            Err(InvalidStat::ArmyHasNoUnits)
        );
    }

    #[test]
    fn units_are_limited_to_20_models() {
        assert_eq!(MAX_UNIT_MODELS, 20);
        assert_eq!(squad("Horde", 20).models().len(), 20);
        assert_eq!(
            UnitProfile::new("Horde", vec![trooper(); 21]),
            Err(InvalidStat::UnitTooLarge(21))
        );
        assert_eq!(
            InvalidStat::UnitTooLarge(21).to_string(),
            "the unit has 21 models, more than 20"
        );
    }

    #[test]
    fn messages_name_the_stat_and_value() {
        assert_eq!(
            out_of_range(Stat::Health, 0).to_string(),
            "Health 0 is below 1"
        );
        assert_eq!(
            out_of_range(Stat::Ward, 7).to_string(),
            "Ward 7+ is outside 2+ to 6+"
        );
        assert_eq!(
            out_of_range(Stat::Penetration, -1).to_string(),
            "Penetration -1 is below 0"
        );
    }

    /// Attack resolution and the profile types accept exactly the same
    /// values, so a loaded army can never cause a rejected attack.
    #[test]
    fn attack_resolution_agrees_on_boundaries() {
        fn attack_accepts(stat: Stat, value: i32) -> bool {
            let mut weapon = Weapon {
                attacks: 1,
                accuracy: 4,
                power: 4,
                penetration: 0,
                damage: 1,
            };
            let mut model = TargetModel {
                resilience: 4,
                armor: 4,
                ward: None,
                health: 1,
            };
            let mut attacking_models = 1;
            match stat {
                Stat::Attacks => weapon.attacks = value,
                Stat::Accuracy => weapon.accuracy = value,
                Stat::Power => weapon.power = value,
                Stat::Penetration => weapon.penetration = value,
                Stat::Damage => weapon.damage = value,
                Stat::Resilience => model.resilience = value,
                Stat::Armor => model.armor = value,
                Stat::Ward => model.ward = Some(value),
                Stat::Health => model.health = value,
                Stat::Count => attacking_models = value,
            }
            let reach = vec![Reach {
                target: 0,
                clear_lines: 5,
                nearness: 0,
                in_cover: false,
                high_ground: false,
            }];
            let a = Attack {
                attackers: (0..attacking_models.max(0))
                    .map(|_| Attacker {
                        weapon: weapon.clone(),
                        reach: reach.clone(),
                    })
                    .collect(),
                target: vec![model],
                extra_hit_modifiers: vec![],
                extra_harm_modifiers: vec![],
            };
            // Enough dice for any valid attack built here.
            let mut dice = ScriptedDice::new(&[1; 128]);
            match resolve_attack(&a, &mut dice) {
                Ok(_) => true,
                Err(
                    InvalidInput::TargetModelOutOfHealth { .. }
                    | InvalidInput::NoAttackingModels
                    | InvalidInput::Attacks { .. }
                    | InvalidInput::Accuracy { .. }
                    | InvalidInput::Power { .. }
                    | InvalidInput::Penetration { .. }
                    | InvalidInput::Damage { .. }
                    | InvalidInput::Resilience { .. }
                    | InvalidInput::Armor { .. }
                    | InvalidInput::Ward { .. },
                ) => false,
                Err(e) => panic!("unexpected rejection: {e}"),
            }
        }

        let stats = [
            Stat::Attacks,
            Stat::Accuracy,
            Stat::Power,
            Stat::Penetration,
            Stat::Damage,
            Stat::Resilience,
            Stat::Armor,
            Stat::Ward,
            Stat::Health,
            Stat::Count,
        ];
        for stat in stats {
            for value in -2..=9 {
                assert_eq!(
                    attack_accepts(stat, value),
                    stat.accepts(value),
                    "{stat} {value}: attack resolution and profiles disagree"
                );
            }
        }
    }
}
