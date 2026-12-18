//! The battlefield, positions and distance (spec: `battlefield`, ADR 0016).
//!
//! Every length is a whole number of tenths of a meter ([`Tenths`]). Inside
//! this module lengths are doubled into half-tenths, so a base's radius
//! (half its diameter) is always a whole number. Every rules decision
//! compares squared distances in `i64`; nothing takes a square root or
//! rounds, except [`distance`], which is only for showing a number.

use std::fmt;

use crate::turn::Player;

/// A length in tenths of a meter: `Tenths(15)` is 1.5 m.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Tenths(pub i32);

impl Tenths {
    /// A length of `n` whole meters.
    pub const fn meters(n: i32) -> Self {
        Self(n * 10)
    }

    /// This length in half-tenths, as used by the checks below.
    fn halves(self) -> i64 {
        2 * i64::from(self.0)
    }
}

impl fmt::Display for Tenths {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        write!(f, "{sign}{}.{} m", abs / 10, abs % 10)
    }
}

/// How close each model must be to another model of its unit: 2 m.
pub const SPREAD_DISTANCE: Tenths = Tenths::meters(2);

/// The smallest battlefield width or depth: 1 m.
pub const MIN_BATTLEFIELD_SIZE: Tenths = Tenths::meters(1);

/// The smallest base diameter: 0.1 m.
pub const MIN_BASE: Tenths = Tenths(1);

/// The smallest Move a model can have: 0.1 m.
pub const MIN_MOVE: Tenths = Tenths(1);

/// A point on the battlefield, in tenths of a meter from the corner where
/// player A's side begins: `x` across, `y` up the battlefield.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Position {
    pub x: Tenths,
    pub y: Tenths,
}

impl Position {
    /// The point `x` tenths across and `y` tenths up.
    pub const fn new(x: i32, y: i32) -> Self {
        Self {
            x: Tenths(x),
            y: Tenths(y),
        }
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

/// A round base: where its center stands and its diameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Footprint {
    pub center: Position,
    pub base: Tenths,
}

impl Footprint {
    pub const fn new(center: Position, base: Tenths) -> Self {
        Self { center, base }
    }

    /// Squared center-to-center distance, in half-tenths.
    fn center_distance_squared(self, other: Self) -> i64 {
        let dx = self.center.x.halves() - other.center.x.halves();
        let dy = self.center.y.halves() - other.center.y.halves();
        dx * dx + dy * dy
    }

    /// The two radii added up, in half-tenths. A diameter in tenths is the
    /// radius in half-tenths.
    fn radii(self, other: Self) -> i64 {
        i64::from(self.base.0) + i64::from(other.base.0)
    }

    /// Whether the edges of the two bases are no more than `d` apart.
    /// Exactly `d` counts as within.
    pub fn within(self, other: Self, d: Tenths) -> bool {
        let reach = d.halves() + self.radii(other);
        reach >= 0 && self.center_distance_squared(other) <= reach * reach
    }

    /// Whether the two bases overlap. Touching bases do not.
    pub fn overlaps(self, other: Self) -> bool {
        let radii = self.radii(other);
        self.center_distance_squared(other) < radii * radii
    }

    /// Whether the whole base lies inside the rectangle from `min` to
    /// `max`. Touching its edge is inside.
    pub fn inside(self, min: Position, max: Position) -> bool {
        let r = i64::from(self.base.0);
        let (x, y) = (self.center.x.halves(), self.center.y.halves());
        x - r >= min.x.halves()
            && x + r <= max.x.halves()
            && y - r >= min.y.halves()
            && y + r <= max.y.halves()
    }
}

/// The distance between the edges of two bases, rounded down to a tenth,
/// and 0 if they touch or overlap. For showing to players only: rules
/// decisions use [`Footprint::within`], which is exact.
pub fn distance(a: Footprint, b: Footprint) -> Tenths {
    let gap = a.center_distance_squared(b).isqrt() - a.radii(b);
    let tenths = gap.max(0).div_euclid(2);
    Tenths(i32::try_from(tenths).unwrap_or(i32::MAX))
}

/// Whether a unit's models form one connected group, where two models are
/// connected when they are within [`SPREAD_DISTANCE`] of each other. A unit
/// of one model (or none) always does.
pub fn unit_is_spread_legally(models: &[Footprint]) -> bool {
    if models.is_empty() {
        return true;
    }
    let mut reached = vec![false; models.len()];
    reached[0] = true;
    let mut queue = vec![0];
    while let Some(i) = queue.pop() {
        for j in 0..models.len() {
            if !reached[j] && models[i].within(models[j], SPREAD_DISTANCE) {
                reached[j] = true;
                queue.push(j);
            }
        }
    }
    reached.iter().all(|&r| r)
}

/// A rectangle of the battlefield, from its lower corner `min` to its upper
/// corner `max`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Zone {
    pub min: Position,
    pub max: Position,
}

impl Zone {
    pub const fn new(min: Position, max: Position) -> Self {
        Self { min, max }
    }

    /// Whether the zone has area: its upper corner is above and to the
    /// right of its lower corner.
    pub fn has_area(&self) -> bool {
        self.min.x < self.max.x && self.min.y < self.max.y
    }

    /// Whether the two zones share any area. Zones that only share an edge
    /// do not overlap.
    pub fn overlaps(&self, other: &Zone) -> bool {
        self.min.x < other.max.x
            && other.min.x < self.max.x
            && self.min.y < other.max.y
            && other.min.y < self.max.y
    }

    /// Whether the whole base lies inside the zone.
    pub fn contains(&self, footprint: Footprint) -> bool {
        footprint.inside(self.min, self.max)
    }
}

impl fmt::Display for Zone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} to {}", self.min, self.max)
    }
}

/// Why a battlefield could not be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvalidBattlefield {
    /// The width is below [`MIN_BATTLEFIELD_SIZE`].
    Width(Tenths),
    /// The depth is below [`MIN_BATTLEFIELD_SIZE`].
    Depth(Tenths),
    /// This player's zone has no area.
    ZoneHasNoArea(Player),
    /// This player's zone reaches past the battlefield edge.
    ZoneOffBattlefield(Player),
    /// The two zones overlap.
    ZonesOverlap,
}

impl fmt::Display for InvalidBattlefield {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Width(w) => write!(f, "width {w} is below {MIN_BATTLEFIELD_SIZE}"),
            Self::Depth(d) => write!(f, "depth {d} is below {MIN_BATTLEFIELD_SIZE}"),
            Self::ZoneHasNoArea(p) => write!(f, "{p}'s zone has no area"),
            Self::ZoneOffBattlefield(p) => {
                write!(f, "{p}'s zone reaches past the battlefield edge")
            }
            Self::ZonesOverlap => write!(f, "the two zones overlap"),
        }
    }
}

impl std::error::Error for InvalidBattlefield {}

/// The battlefield a match is played on: its name, size and one deployment
/// zone per player. The lower-left corner is (0, 0).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Battlefield {
    name: String,
    width: Tenths,
    depth: Tenths,
    zones: [Zone; 2],
}

impl Battlefield {
    /// A battlefield, if it is at least 1 m each way and each zone has area,
    /// lies on the battlefield and does not overlap the other.
    pub fn new(
        name: impl Into<String>,
        width: Tenths,
        depth: Tenths,
        zone_a: Zone,
        zone_b: Zone,
    ) -> Result<Self, InvalidBattlefield> {
        if width < MIN_BATTLEFIELD_SIZE {
            return Err(InvalidBattlefield::Width(width));
        }
        if depth < MIN_BATTLEFIELD_SIZE {
            return Err(InvalidBattlefield::Depth(depth));
        }
        let whole = Zone::new(Position::default(), Position { x: width, y: depth });
        for (player, zone) in [(Player::A, zone_a), (Player::B, zone_b)] {
            if !zone.has_area() {
                return Err(InvalidBattlefield::ZoneHasNoArea(player));
            }
            if zone.min.x < whole.min.x
                || zone.min.y < whole.min.y
                || zone.max.x > whole.max.x
                || zone.max.y > whole.max.y
            {
                return Err(InvalidBattlefield::ZoneOffBattlefield(player));
            }
        }
        if zone_a.overlaps(&zone_b) {
            return Err(InvalidBattlefield::ZonesOverlap);
        }
        Ok(Self {
            name: name.into(),
            width,
            depth,
            zones: [zone_a, zone_b],
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Size across, along x.
    pub fn width(&self) -> Tenths {
        self.width
    }

    /// Size up the battlefield, along y.
    pub fn depth(&self) -> Tenths {
        self.depth
    }

    /// The deployment zone of `player`.
    pub fn zone(&self, player: Player) -> Zone {
        match player {
            Player::A => self.zones[0],
            Player::B => self.zones[1],
        }
    }

    /// Whether the whole base lies on the battlefield.
    pub fn holds(&self, footprint: Footprint) -> bool {
        footprint.inside(
            Position::default(),
            Position {
                x: self.width,
                y: self.depth,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_METER: Tenths = Tenths::meters(1);

    /// A model with a 1 m base at (x, y) tenths.
    fn trooper(x: i32, y: i32) -> Footprint {
        Footprint::new(Position::new(x, y), ONE_METER)
    }

    fn test_field() -> Battlefield {
        Battlefield::new(
            "Test Field",
            Tenths::meters(60),
            Tenths::meters(44),
            Zone::new(Position::new(0, 0), Position::new(600, 120)),
            Zone::new(Position::new(0, 320), Position::new(600, 440)),
        )
        .unwrap()
    }

    // Requirement: Positions are free and measured in tenths of a meter

    #[test]
    fn position_between_whole_meters() {
        let p = Position::new(123, 47);
        assert_eq!((p.x, p.y), (Tenths(123), Tenths(47)));
        assert_eq!(p.to_string(), "(12.3 m, 4.7 m)");
        assert!(test_field().holds(trooper(123, 47)));
    }

    // Requirement: Distance is measured between base edges

    #[test]
    fn exactly_2_m_apart() {
        let (a, b) = (trooper(100, 50), trooper(130, 50));
        assert_eq!(distance(a, b), Tenths::meters(2));
        assert!(a.within(b, Tenths::meters(2)));
        assert!(b.within(a, SPREAD_DISTANCE));
    }

    #[test]
    fn just_over() {
        let (a, b) = (trooper(100, 50), trooper(131, 50));
        assert!(!a.within(b, Tenths::meters(2)));
        assert_eq!(distance(a, b), Tenths(21));
    }

    #[test]
    fn diagonal_measured_exactly() {
        let (a, b) = (trooper(100, 50), trooper(130, 90));
        assert_eq!(distance(a, b), Tenths::meters(4));
        assert!(a.within(b, Tenths::meters(4)));
        assert!(!a.within(b, Tenths(39)));
    }

    #[test]
    fn mixed_bases_and_rounding_down() {
        // 1 m and 0.5 m bases (radii 0.5 and 0.25), centers 1 m and 1 m
        // apart: sqrt(2) - 0.75 = 0.664..., shown as 0.6.
        let a = trooper(0, 0);
        let b = Footprint::new(Position::new(10, 10), Tenths(5));
        assert_eq!(distance(a, b), Tenths(6));
        assert!(a.within(b, Tenths(7)));
        assert!(!a.within(b, Tenths(6)));
    }

    // Requirement: Bases cannot overlap

    #[test]
    fn touching_bases() {
        let (a, b) = (trooper(100, 50), trooper(110, 50));
        assert!(!a.overlaps(b));
        assert_eq!(distance(a, b), Tenths(0));
    }

    #[test]
    fn overlapping_bases() {
        let (a, b) = (trooper(100, 50), trooper(109, 50));
        assert!(a.overlaps(b));
        assert!(b.overlaps(a));
    }

    // Requirement: Bases stay on the battlefield

    #[test]
    fn base_on_the_edge() {
        assert!(test_field().holds(trooper(5, 30)));
        assert!(test_field().holds(trooper(595, 435)));
    }

    #[test]
    fn base_over_the_edge() {
        assert!(!test_field().holds(trooper(4, 30)));
        assert!(!test_field().holds(trooper(596, 30)));
        assert!(!test_field().holds(trooper(300, 436)));
    }

    // Requirement: Unit spread

    #[test]
    fn line_of_five() {
        // 1 m bases with centers 3 m apart leave 2 m between neighbors.
        let line: Vec<Footprint> = (0..5).map(|i| trooper(50 + 30 * i, 50)).collect();
        assert!(unit_is_spread_legally(&line));
        // One more tenth between the last two breaks the chain.
        let mut stretched = line.clone();
        stretched[4] = trooper(50 + 30 * 4 + 1, 50);
        assert!(!unit_is_spread_legally(&stretched));
    }

    #[test]
    fn two_separate_groups() {
        // Two touching pairs with 5 m between the pairs.
        let unit = [
            trooper(50, 50),
            trooper(60, 50),
            trooper(120, 50),
            trooper(130, 50),
        ];
        assert!(!unit_is_spread_legally(&unit));
    }

    #[test]
    fn single_model_unit() {
        assert!(unit_is_spread_legally(&[trooper(300, 60)]));
    }

    #[test]
    fn battlefield_checks() {
        let zone_a = Zone::new(Position::new(0, 0), Position::new(600, 120));
        let zone_b = Zone::new(Position::new(0, 320), Position::new(600, 440));
        let field = |w, d, a, b| Battlefield::new("F", Tenths(w), Tenths(d), a, b);
        assert_eq!(
            field(9, 440, zone_a, zone_b),
            Err(InvalidBattlefield::Width(Tenths(9)))
        );
        assert_eq!(
            field(600, 0, zone_a, zone_b),
            Err(InvalidBattlefield::Depth(Tenths(0)))
        );
        let past = Zone::new(Position::new(0, 320), Position::new(600, 460));
        assert_eq!(
            field(600, 440, zone_a, past),
            Err(InvalidBattlefield::ZoneOffBattlefield(Player::B))
        );
        let flat = Zone::new(Position::new(0, 120), Position::new(600, 120));
        assert_eq!(
            field(600, 440, flat, zone_b),
            Err(InvalidBattlefield::ZoneHasNoArea(Player::A))
        );
        let deep_a = Zone::new(Position::new(0, 0), Position::new(600, 200));
        let deep_b = Zone::new(Position::new(0, 150), Position::new(600, 440));
        assert_eq!(
            field(600, 440, deep_a, deep_b),
            Err(InvalidBattlefield::ZonesOverlap)
        );
        let sharing_an_edge = Zone::new(Position::new(0, 120), Position::new(600, 440));
        assert!(field(600, 440, zone_a, sharing_an_edge).is_ok());
        let ok = test_field();
        assert_eq!(ok.zone(Player::B), zone_b);
        assert!(ok.zone(Player::A).contains(trooper(5, 115)));
        assert!(!ok.zone(Player::A).contains(trooper(5, 116)));
    }

    #[test]
    fn lengths_display_in_meters() {
        assert_eq!(Tenths(600).to_string(), "60.0 m");
        assert_eq!(Tenths(5).to_string(), "0.5 m");
        assert_eq!(Tenths(-12).to_string(), "-1.2 m");
    }
}
