//! The battlefield, positions and distance (spec: `battlefield`, ADR 0016).
//!
//! Every length is a whole number of tenths of a meter ([`Tenths`]). Inside
//! this module lengths are doubled into half-tenths, so a base's radius
//! (half its diameter) is always a whole number. Every rules decision
//! compares squared distances in integers; nothing takes a square root or
//! rounds, except [`distance`], which is only for showing a number.
//! Distances between models are 3D (ADR 0021): each base is a flat disc at
//! its model's elevation.

use std::cmp::Ordering;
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

/// The smallest Height a model can have: 0.1 m.
pub const MIN_HEIGHT: Tenths = Tenths(1);

/// The shortest range a weapon can have: 0.1 m.
pub const MIN_RANGE: Tenths = Tenths(1);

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

/// A round base: where its center stands, its diameter, and the
/// elevation of its bottom above the ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Footprint {
    pub center: Position,
    pub base: Tenths,
    pub elevation: Tenths,
}

impl Footprint {
    /// A base on the ground.
    pub const fn new(center: Position, base: Tenths) -> Self {
        Self {
            center,
            base,
            elevation: Tenths(0),
        }
    }

    /// This base at `elevation` instead.
    pub const fn raised(self, elevation: Tenths) -> Self {
        Self { elevation, ..self }
    }

    /// Squared center-to-center distance across the battlefield, in
    /// half-tenths.
    fn center_distance_squared(self, other: Self) -> i128 {
        let dx = i128::from(self.center.x.halves() - other.center.x.halves());
        let dy = i128::from(self.center.y.halves() - other.center.y.halves());
        dx * dx + dy * dy
    }

    /// The two radii added up, in half-tenths. A diameter in tenths is the
    /// radius in half-tenths.
    fn radii(self, other: Self) -> i128 {
        i128::from(self.base.0) + i128::from(other.base.0)
    }

    /// The shortest distance between the two bases, as flat discs at their
    /// elevations, compared exactly with `length` (ADR 0021). The plan gap
    /// `g` between the edges and the height gap `dz` make the distance
    /// `sqrt(g² + dz²)`; it is compared without square roots.
    pub fn compare_distance(self, other: Self, length: Tenths) -> Ordering {
        let l = i128::from(length.halves());
        if l < 0 {
            return Ordering::Greater;
        }
        let dz = (i128::from(self.elevation.halves()) - i128::from(other.elevation.halves())).abs();
        if dz > l {
            return Ordering::Greater;
        }
        // The whole distance is within `l` exactly when the plan gap is
        // within `s = sqrt(l² - dz²)`.
        let s_squared = l * l - dz * dz;
        let d_squared = self.center_distance_squared(other);
        let r = self.radii(other);
        if d_squared <= r * r {
            // The bases touch or overlap in plan: the distance is the
            // height gap.
            return if s_squared == 0 {
                Ordering::Equal
            } else {
                Ordering::Less
            };
        }
        if r == 0 {
            return d_squared.cmp(&s_squared);
        }
        // Compare (d - r)² with s², where d = sqrt(d²) > r > 0: the sign of
        // d² + r² - s² - 2rd, so compare t = d² + r² - s² with 2rd.
        let t = d_squared + r * r - s_squared;
        if t <= 0 {
            return Ordering::Less;
        }
        let t = t as u128;
        wide_mul(t, t).cmp(&wide_mul((4 * r * r) as u128, d_squared as u128))
    }

    /// Whether the two bases are no more than `d` apart, counting the
    /// height gap (ADR 0021). Exactly `d` counts as within.
    pub fn within(self, other: Self, d: Tenths) -> bool {
        self.compare_distance(other, d) != Ordering::Greater
    }

    /// Whether the two bases overlap in plan. Touching bases do not.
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

/// Whether `a` or `b` is nearer to `from`, measured edge to edge with the
/// height gap as [`Footprint::within`] measures it, compared exactly with
/// no rounding (ADR 0016). `Less` means `a` is nearer.
///
/// Each squared distance is `P + Q·√D` in half-tenths, so the comparison is
/// the sign of `c + u·√m + v·√n`, found by squaring with care. Exact for
/// bases on a battlefield up to 1000 m across.
pub fn compare_nearness(from: Footprint, a: Footprint, b: Footprint) -> Ordering {
    let (pa, qa, da) = squared_gap_terms(from, a);
    let (pb, qb, db) = squared_gap_terms(from, b);
    sign_of_two_roots(pa - pb, qa, da, -qb, db)
}

/// The squared distance between two bases as `P + Q·√D`, in half-tenths.
fn squared_gap_terms(x: Footprint, y: Footprint) -> (i128, i128, i128) {
    let d = x.center_distance_squared(y);
    let r = x.radii(y);
    let dz = i128::from(x.elevation.halves()) - i128::from(y.elevation.halves());
    if d <= r * r {
        // Touching or overlapping in plan: only the height gap is left.
        (dz * dz, 0, 0)
    } else {
        // (√d - r)² + dz² = d + r² + dz² - 2r√d.
        (d + r * r + dz * dz, -2 * r, d)
    }
}

/// The sign of `e + t·√k`, for `k >= 0`.
fn sign_of_root_sum(e: i128, t: i128, k: i128) -> Ordering {
    let root_sign = if k == 0 { Ordering::Equal } else { t.cmp(&0) };
    let e_sign = e.cmp(&0);
    if root_sign == Ordering::Equal || root_sign == e_sign {
        return if e_sign == Ordering::Equal {
            root_sign
        } else {
            e_sign
        };
    }
    if e_sign == Ordering::Equal {
        return root_sign;
    }
    // Opposite signs: the larger magnitude wins. Compare e² with t²·k.
    let e2 = wide_mul(e.unsigned_abs(), e.unsigned_abs());
    let t2k = wide_mul(t.unsigned_abs() * t.unsigned_abs(), k as u128);
    match e2.cmp(&t2k) {
        Ordering::Greater => e_sign,
        Ordering::Less => root_sign,
        Ordering::Equal => Ordering::Equal,
    }
}

/// The sign of `c + u·√m + v·√n`, for `m, n >= 0`.
fn sign_of_two_roots(c: i128, u: i128, m: i128, v: i128, n: i128) -> Ordering {
    // The sign of w = u·√m + v·√n.
    let w_sign = match (sign_of_root_sum(0, u, m), sign_of_root_sum(0, v, n)) {
        (Ordering::Equal, s) | (s, Ordering::Equal) => s,
        (s, t) if s == t => s,
        (s, _) => match (u * u * m).cmp(&(v * v * n)) {
            Ordering::Greater => s,
            Ordering::Less => s.reverse(),
            Ordering::Equal => Ordering::Equal,
        },
    };
    let c_sign = c.cmp(&0);
    if w_sign == Ordering::Equal || c_sign == Ordering::Equal || w_sign == c_sign {
        return if c_sign == Ordering::Equal {
            w_sign
        } else {
            c_sign
        };
    }
    // Opposite signs: compare c² with w² = u²m + v²n + 2uv·√(mn).
    let bigger = sign_of_root_sum(c * c - u * u * m - v * v * n, -2 * u * v, m * n);
    match bigger {
        Ordering::Greater => c_sign,
        Ordering::Less => w_sign,
        Ordering::Equal => Ordering::Equal,
    }
}

/// The distance between two bases, counting the height gap, rounded down
/// to a tenth: 0 if they touch or overlap at the same elevation. For
/// showing to players only: rules decisions use [`Footprint::within`],
/// which is exact.
pub fn distance(a: Footprint, b: Footprint) -> Tenths {
    // The largest whole number of tenths the distance reaches, found by
    // halving a range whose top, the plan gap plus the height gap, is
    // above it.
    let plan = (a.center_distance_squared(b).isqrt() - a.radii(b)).max(0) / 2 + 1;
    let height = (i128::from(a.elevation.0) - i128::from(b.elevation.0)).abs();
    let (mut lo, mut hi) = (0_i128, (plan + height).min(i128::from(i32::MAX)));
    while lo < hi {
        let mid = lo + (hi - lo + 1) / 2;
        if a.compare_distance(b, Tenths(mid as i32)) == Ordering::Less {
            hi = mid - 1;
        } else {
            lo = mid;
        }
    }
    Tenths(lo as i32)
}

/// The length of a path from `start` through each of `points` in turn, in
/// tenths of a meter, with each straight leg rounded up to the next tenth
/// (ADR 0017). Every rule that measures a path uses this function. Exact
/// for any positions: the arithmetic is in `i128`.
pub fn path_length(start: Position, points: &[Position]) -> i128 {
    let mut from = start;
    let mut total: i128 = 0;
    for &to in points {
        total += leg_length(from, to);
        from = to;
    }
    total
}

/// One straight leg's length in tenths, rounded up to the next tenth.
fn leg_length(from: Position, to: Position) -> i128 {
    let dx = i128::from(to.x.0) - i128::from(from.x.0);
    let dy = i128::from(to.y.0) - i128::from(from.y.0);
    let squared = dx * dx + dy * dy;
    let root = squared.isqrt();
    if root * root == squared {
        root
    } else {
        root + 1
    }
}

/// Whether a base of diameter `base`, moving in a straight line with its
/// center from `from` to `to`, passes through any part of `other`.
/// Touching `other` on the way is not crossing it.
///
/// Exact for any positions and bases: it compares squared distances in
/// half-tenths, widening to 256 bits where a product could pass `i128`.
pub fn leg_crosses(base: Tenths, from: Position, to: Position, other: Footprint) -> bool {
    // A diameter in tenths is the radius in half-tenths.
    let reach = i128::from(base.0) + i128::from(other.base.0);
    segment_nearer_than(halves(from), halves(to), halves(other.center), reach)
}

/// A position in half-tenths.
pub(crate) fn halves(at: Position) -> (i128, i128) {
    (2 * i128::from(at.x.0), 2 * i128::from(at.y.0))
}

/// Whether the point `c` is less than `reach` from the segment from `a` to
/// `b`, all in half-tenths, with coordinates no bigger than an `i32` in
/// tenths allows. A segment of no length is the point `a`.
pub(crate) fn segment_nearer_than(
    (ax, ay): (i128, i128),
    (bx, by): (i128, i128),
    (cx, cy): (i128, i128),
    reach: i128,
) -> bool {
    let reach_squared = (reach * reach) as u128;
    let (dx, dy) = (bx - ax, by - ay);
    let (wx, wy) = (cx - ax, cy - ay);
    let length_squared = dx * dx + dy * dy;
    let along = wx * dx + wy * dy;
    if along <= 0 {
        // The nearest point of the leg is its start.
        return ((wx * wx + wy * wy) as u128) < reach_squared;
    }
    if along >= length_squared {
        // The nearest point of the leg is its end.
        let (vx, vy) = (cx - bx, cy - by);
        return ((vx * vx + vy * vy) as u128) < reach_squared;
    }
    // The nearest point is inside the leg: the squared distance to the line
    // is cross² / length², so compare cross² with reach² × length².
    let cross = (dx * wy - dy * wx).unsigned_abs();
    wide_mul(cross, cross) < wide_mul(reach_squared, length_squared as u128)
}

/// The full 256-bit product of two `u128`s, as (high, low) halves, which
/// compare in the right order as a tuple.
pub(crate) fn wide_mul(a: u128, b: u128) -> (u128, u128) {
    const LOW: u128 = u64::MAX as u128;
    let (a_hi, a_lo) = (a >> 64, a & LOW);
    let (b_hi, b_lo) = (b >> 64, b & LOW);
    let lo_lo = a_lo * b_lo;
    let hi_lo = a_hi * b_lo;
    let lo_hi = a_lo * b_hi;
    let hi_hi = a_hi * b_hi;
    let middle = (lo_lo >> 64) + (hi_lo & LOW) + (lo_hi & LOW);
    let low = (lo_lo & LOW) | (middle << 64);
    let high = hi_hi + (hi_lo >> 64) + (lo_hi >> 64) + (middle >> 64);
    (high, low)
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

/// How close a model's base must be to an objective to count toward it:
/// 3 m (spec: `objectives`).
pub const CONTROL_RANGE: Tenths = Tenths::meters(3);

/// Identifies an objective: its place in the battlefield's list of
/// objectives, counting from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectiveId(pub u32);

impl fmt::Display for ObjectiveId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "objective {}", self.0)
    }
}

/// A named point on the battlefield that players score for controlling.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Objective {
    pub name: String,
    pub at: Position,
}

impl Objective {
    pub fn new(name: impl Into<String>, at: Position) -> Self {
        Self {
            name: name.into(),
            at,
        }
    }

    /// Whether a base counts as within [`CONTROL_RANGE`] of the objective:
    /// the objective is a base of no size, measured edge to edge as any
    /// other distance (ADR 0016). Exactly 3 m counts.
    pub fn in_range(&self, footprint: Footprint) -> bool {
        Footprint::new(self.at, Tenths(0)).within(footprint, CONTROL_RANGE)
    }
}

/// The lowest a terrain piece can be: 0.1 m.
pub const MIN_TERRAIN_HEIGHT: Tenths = Tenths(1);

/// Identifies a terrain piece: its place in the battlefield's list of
/// terrain pieces, counting from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TerrainId(pub u32);

impl fmt::Display for TerrainId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "terrain piece {}", self.0)
    }
}

/// A solid on the battlefield: a convex outline on the ground, raised
/// straight up to its height (spec: `line-of-sight`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TerrainPiece {
    name: String,
    corners: Vec<Position>,
    height: Tenths,
}

/// Why a terrain piece could not be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvalidTerrain {
    /// The outline has fewer than 3 corners.
    TooFewCorners(usize),
    /// The outline is not convex, or a corner is not a real turn.
    NotConvex,
    /// The height is below [`MIN_TERRAIN_HEIGHT`].
    TooLow(Tenths),
}

impl fmt::Display for InvalidTerrain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::TooFewCorners(n) => {
                write!(f, "the outline has {n} corners; it needs at least 3")
            }
            Self::NotConvex => write!(
                f,
                "the outline is not convex: every corner must turn the same way and \
                 the outline must go around once; build other shapes from several pieces"
            ),
            Self::TooLow(h) => write!(f, "height {h} is below {MIN_TERRAIN_HEIGHT}"),
        }
    }
}

impl std::error::Error for InvalidTerrain {}

impl TerrainPiece {
    /// A terrain piece, if its outline has at least 3 corners, is convex
    /// with every corner a real turn, and it is at least
    /// [`MIN_TERRAIN_HEIGHT`] tall. Corners may run either way round; they
    /// are kept counterclockwise.
    pub fn new(
        name: impl Into<String>,
        corners: Vec<Position>,
        height: Tenths,
    ) -> Result<Self, InvalidTerrain> {
        if corners.len() < 3 {
            return Err(InvalidTerrain::TooFewCorners(corners.len()));
        }
        let mut corners = corners;
        match convex_turn(&corners) {
            Some(turn) if turn < 0 => corners.reverse(),
            Some(_) => {}
            None => return Err(InvalidTerrain::NotConvex),
        }
        if height < MIN_TERRAIN_HEIGHT {
            return Err(InvalidTerrain::TooLow(height));
        }
        Ok(Self {
            name: name.into(),
            corners,
            height,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The outline's corners, counterclockwise.
    pub fn corners(&self) -> &[Position] {
        &self.corners
    }

    /// How tall the piece stands above the ground.
    pub fn height(&self) -> Tenths {
        self.height
    }
}

/// The sign of every turn of a closed outline (1 counterclockwise, -1
/// clockwise), if every corner turns the same way and the outline goes
/// around exactly once, so it is convex; `None` otherwise.
fn convex_turn(corners: &[Position]) -> Option<i128> {
    let n = corners.len();
    // In i128, so the cross products of any two edges fit.
    let edge = |i: usize| {
        let (a, b) = (corners[i], corners[(i + 1) % n]);
        (
            i128::from(b.x.0) - i128::from(a.x.0),
            i128::from(b.y.0) - i128::from(a.y.0),
        )
    };
    let mut sign = 0;
    for i in 0..n {
        let ((ax, ay), (bx, by)) = (edge(i), edge((i + 1) % n));
        let turn = (ax * by - ay * bx).signum();
        if turn == 0 || (sign != 0 && turn != sign) {
            return None;
        }
        sign = turn;
    }
    // Turning the same way at every corner still allows a star that winds
    // around twice; going around once, the edges change direction across
    // the battlefield exactly twice and up it exactly twice.
    let changes = |part: fn((i128, i128)) -> i128| {
        let signs: Vec<i128> = (0..n)
            .map(|i| part(edge(i)).signum())
            .filter(|&s| s != 0)
            .collect();
        (0..signs.len())
            .filter(|&i| signs[i] != signs[(i + 1) % signs.len()])
            .count()
    };
    (changes(|e| e.0) == 2 && changes(|e| e.1) == 2).then_some(sign)
}

/// Who controls an objective, from how many models of player A and of
/// player B count toward it: the player with more, or nobody if the
/// counts are equal.
pub fn controller(a: usize, b: usize) -> Option<Player> {
    match a.cmp(&b) {
        std::cmp::Ordering::Greater => Some(Player::A),
        std::cmp::Ordering::Less => Some(Player::B),
        std::cmp::Ordering::Equal => None,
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
    /// The battlefield was given an empty list of objectives.
    NoObjectives,
    /// This objective lies outside the battlefield.
    ObjectiveOffBattlefield(ObjectiveId),
    /// This objective has the same name as an earlier one.
    DuplicateObjectiveName(ObjectiveId),
    /// A corner of this terrain piece lies outside the battlefield.
    TerrainOffBattlefield(TerrainId),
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
            Self::NoObjectives => write!(f, "the battlefield has no objectives"),
            Self::ObjectiveOffBattlefield(id) => {
                write!(f, "{id} lies outside the battlefield")
            }
            Self::DuplicateObjectiveName(id) => {
                write!(f, "{id} has the same name as an earlier objective")
            }
            Self::TerrainOffBattlefield(id) => {
                write!(f, "a corner of {id} lies outside the battlefield")
            }
        }
    }
}

impl std::error::Error for InvalidBattlefield {}

/// The battlefield a match is played on: its name, size, one deployment
/// zone per player, its objectives and its terrain pieces. The lower-left
/// corner is (0, 0).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Battlefield {
    name: String,
    width: Tenths,
    depth: Tenths,
    zones: [Zone; 2],
    objectives: Vec<Objective>,
    terrain: Vec<TerrainPiece>,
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
            objectives: Vec::new(),
            terrain: Vec::new(),
        })
    }

    /// This battlefield with `terrain`, if every corner of every piece lies
    /// on the battlefield (its edges included). Pieces may overlap each
    /// other and the deployment zones, and the list may be empty.
    pub fn with_terrain(mut self, terrain: Vec<TerrainPiece>) -> Result<Self, InvalidBattlefield> {
        for (i, piece) in terrain.iter().enumerate() {
            if piece.corners.iter().any(|&c| !self.has_point(c)) {
                return Err(InvalidBattlefield::TerrainOffBattlefield(TerrainId(
                    i as u32,
                )));
            }
        }
        self.terrain = terrain;
        Ok(self)
    }

    /// The terrain pieces, in the order the map lists them; a
    /// [`TerrainId`] is a place in this list.
    pub fn terrain(&self) -> &[TerrainPiece] {
        &self.terrain
    }

    /// Whether a point lies on the battlefield, its edges included.
    fn has_point(&self, at: Position) -> bool {
        at.x.0 >= 0 && at.y.0 >= 0 && at.x <= self.width && at.y <= self.depth
    }

    /// This battlefield with `objectives`, if there is at least one, each
    /// lies on the battlefield (its edges included) and no two share a
    /// name. A battlefield built only with [`Battlefield::new`] has no
    /// objectives, so nothing scores on it.
    pub fn with_objectives(
        mut self,
        objectives: Vec<Objective>,
    ) -> Result<Self, InvalidBattlefield> {
        if objectives.is_empty() {
            return Err(InvalidBattlefield::NoObjectives);
        }
        for (i, objective) in objectives.iter().enumerate() {
            let id = ObjectiveId(i as u32);
            if !self.has_point(objective.at) {
                return Err(InvalidBattlefield::ObjectiveOffBattlefield(id));
            }
            if objectives[..i].iter().any(|o| o.name == objective.name) {
                return Err(InvalidBattlefield::DuplicateObjectiveName(id));
            }
        }
        self.objectives = objectives;
        Ok(self)
    }

    /// The objectives, in the order the map lists them; an [`ObjectiveId`]
    /// is a place in this list.
    pub fn objectives(&self) -> &[Objective] {
        &self.objectives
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
    fn down_from_a_roof() {
        let (a, b) = (trooper(100, 50), trooper(140, 50).raised(Tenths::meters(4)));
        assert_eq!(distance(a, b), Tenths::meters(5));
        assert!(a.within(b, Tenths::meters(5)));
        assert!(!a.within(b, Tenths(49)));
        assert!(!b.within(a, Tenths(49)));
    }

    #[test]
    fn beside_a_3_m_roof_edge() {
        let (a, b) = (trooper(100, 50), trooper(110, 50).raised(Tenths::meters(3)));
        assert_eq!(distance(a, b), Tenths::meters(3));
        assert!(a.within(b, Tenths::meters(3)));
        assert!(!a.within(b, SPREAD_DISTANCE));
        assert!(!unit_is_spread_legally(&[a, b]));
        // Even standing over each other, the height gap alone is 3 m.
        assert!(!a.within(trooper(100, 50).raised(Tenths::meters(3)), SPREAD_DISTANCE));
    }

    #[test]
    fn three_d_distance_mixes_plan_and_height_gaps() {
        // Edges 0.3 m apart in plan and 0.4 m apart in height: 0.5 m.
        let a = trooper(0, 0).raised(Tenths(4));
        let b = trooper(13, 0);
        assert!(a.within(b, Tenths(5)));
        assert!(!a.within(b, Tenths(4)));
        assert_eq!(distance(a, b), Tenths(5));
        // sqrt(0.1² + 0.1²) = 0.141...: within 0.2 m, not 0.1 m, shown 0.1.
        let c = trooper(11, 0).raised(Tenths(1));
        let d = trooper(0, 0);
        assert!(c.within(d, Tenths(2)) && !c.within(d, Tenths(1)));
        assert_eq!(distance(c, d), Tenths(1));
        assert!(!c.within(d, Tenths(-1)));
    }

    #[test]
    fn three_d_distance_has_no_overflow_at_the_extremes() {
        let (min, max) = (i32::MIN, i32::MAX);
        let low = Footprint::new(Position::new(min, min), Tenths(max)).raised(Tenths(min));
        let high = Footprint::new(Position::new(max, max), Tenths(max)).raised(Tenths(max));
        assert!(!low.within(high, Tenths(max)));
        assert_eq!(distance(low, high), Tenths(max));
        let wide = Footprint::new(Position::new(max, min), Tenths(1));
        let far = Footprint::new(Position::new(min, max), Tenths(1));
        assert!(!wide.within(far, Tenths(max)));
        assert!(wide.within(wide.raised(Tenths(max)), Tenths(max)));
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

    // Requirement: Objectives in a map file are checked (the map file side
    // is tested in `crates/content/tests/map_files.rs`).

    fn center(x: i32) -> Vec<Objective> {
        vec![Objective::new("Center", Position::new(x, 220))]
    }

    #[test]
    fn objective_on_the_edge() {
        let field = test_field().with_objectives(center(600)).unwrap();
        assert_eq!(field.objectives(), center(600));
        let corner = vec![Objective::new("Corner", Position::new(0, 0))];
        assert!(test_field().with_objectives(corner).is_ok());
    }

    #[test]
    fn objective_past_the_edge() {
        let err = test_field().with_objectives(center(601)).unwrap_err();
        assert_eq!(
            err,
            InvalidBattlefield::ObjectiveOffBattlefield(ObjectiveId(0))
        );
        assert_eq!(err.to_string(), "objective 0 lies outside the battlefield");
        let below = vec![Objective::new("Low", Position::new(300, -1))];
        assert!(test_field().with_objectives(below).is_err());
    }

    #[test]
    fn objective_list_checks() {
        assert_eq!(
            test_field().with_objectives(vec![]),
            Err(InvalidBattlefield::NoObjectives)
        );
        let twice = vec![
            Objective::new("Center", Position::new(300, 220)),
            Objective::new("North", Position::new(300, 80)),
            Objective::new("Center", Position::new(300, 360)),
        ];
        assert_eq!(
            test_field().with_objectives(twice),
            Err(InvalidBattlefield::DuplicateObjectiveName(ObjectiveId(2)))
        );
        assert!(test_field().objectives().is_empty());
    }

    // Requirement: Models within control range count (destroyed models are
    // tested with the match, in `turn/objective_tests.rs`).

    fn objective() -> Objective {
        Objective::new("Center", Position::new(300, 220))
    }

    #[test]
    fn exactly_3_m() {
        // A 1 m base whose center is 3.5 m away: its edge is 3 m away.
        assert!(objective().in_range(trooper(335, 220)));
        // The same distance on a diagonal: 2.1 m across and 2.8 m up.
        assert!(objective().in_range(trooper(321, 248)));
        assert_eq!(CONTROL_RANGE, Tenths(30));
    }

    #[test]
    fn just_outside() {
        assert!(!objective().in_range(trooper(336, 220)));
        assert!(!objective().in_range(trooper(300, 184)));
    }

    #[test]
    fn base_over_the_objective() {
        assert!(objective().in_range(trooper(302, 220)));
        assert!(objective().in_range(trooper(300, 220)));
    }

    #[test]
    fn roof_3_m_above_the_objective() {
        assert!(objective().in_range(trooper(302, 220).raised(Tenths::meters(3))));
    }

    #[test]
    fn roof_3_1_m_above_the_objective() {
        assert!(!objective().in_range(trooper(302, 220).raised(Tenths(31))));
        // Height and plan gaps add up: 0.3 m across the edge and 2.9 m up
        // is sqrt(0.09 + 8.41) = 2.915... m, which counts.
        assert!(objective().in_range(trooper(308, 220).raised(Tenths(29))));
    }

    // Requirement: More models controls an objective (unit by unit, with
    // the match, in `turn/objective_tests.rs`).

    #[test]
    fn three_against_two() {
        assert_eq!(controller(3, 2), Some(Player::A));
    }

    #[test]
    fn equal_counts() {
        assert_eq!(controller(2, 2), None);
    }

    #[test]
    fn nobody_near() {
        assert_eq!(controller(0, 0), None);
    }

    #[test]
    fn one_model_alone() {
        assert_eq!(controller(0, 1), Some(Player::B));
    }

    #[test]
    fn path_legs_round_up_one_at_a_time() {
        let at = |x, y| Position::new(x, y);
        // 3-4-5 legs are exact; a 1 m by 1 m diagonal (1.414... m) counts
        // as 1.5 m.
        assert_eq!(path_length(at(100, 100), &[at(130, 140), at(140, 140)]), 60);
        assert_eq!(path_length(at(100, 100), &[at(110, 110)]), 15);
        // Two diagonals round up twice: 1.5 + 1.5, not 2.9 rounded once.
        assert_eq!(path_length(at(0, 0), &[at(10, 10), at(20, 20)]), 30);
        assert_eq!(path_length(at(50, 50), &[]), 0);
    }

    #[test]
    fn crossing_and_touching_on_a_leg() {
        let enemy = trooper(120, 100);
        let one = Tenths::meters(1);
        let crosses = |from: (i32, i32), to: (i32, i32), other| {
            leg_crosses(
                one,
                Position::new(from.0, from.1),
                Position::new(to.0, to.1),
                other,
            )
        };
        assert!(crosses((100, 100), (160, 100), enemy));
        // Passing 1 m from its center: the bases touch, which is allowed.
        assert!(!crosses((100, 110), (160, 110), enemy));
        assert!(crosses((100, 109), (160, 109), enemy));
        // Stopping short, so the nearest point is the end of the leg.
        assert!(!crosses((100, 100), (110, 100), enemy));
        assert!(crosses((100, 100), (111, 100), enemy));
        // A leg of no length is a base standing still.
        assert!(!crosses((100, 100), (100, 100), enemy));
    }

    // The `i128` worst case from the design: the largest positions and
    // bases the types allow, where squared terms pass `i128` and the
    // comparison has to widen.
    #[test]
    fn crossing_math_has_no_overflow_at_the_extremes() {
        let (min, max) = (i32::MIN, i32::MAX);
        let long = (Position::new(min, 0), Position::new(max, 0));
        let huge = |y| Footprint::new(Position::new(0, y), Tenths(max - 1));
        // Reach is 1 + (max - 1) diameters = 2,147,483,656 half-tenths, so
        // a center 1,073,741,828 tenths off the leg touches it exactly.
        let base = Tenths(10);
        assert!(!leg_crosses(base, long.0, long.1, huge(1_073_741_828)));
        assert!(leg_crosses(base, long.0, long.1, huge(1_073_741_827)));
        assert!(!leg_crosses(base, long.0, long.1, huge(min)));
        let corner_to_corner = (Position::new(min, min), Position::new(max, max));
        let far = Footprint::new(Position::new(max, min), Tenths(1));
        assert!(!leg_crosses(
            Tenths(1),
            corner_to_corner.0,
            corner_to_corner.1,
            far
        ));
        assert!(leg_crosses(
            Tenths(max),
            corner_to_corner.0,
            corner_to_corner.1,
            trooper(0, 0)
        ));
        // The longest single leg: its length is the exact square root,
        // rounded up.
        let length = path_length(corner_to_corner.0, &[corner_to_corner.1]);
        let side = i128::from(max) - i128::from(min);
        let squared = 2 * side * side;
        assert!((length - 1) * (length - 1) < squared && squared <= length * length);
    }

    #[test]
    fn wide_products_compare_in_order() {
        assert_eq!(wide_mul(u128::MAX, u128::MAX), (u128::MAX - 1, 1));
        assert_eq!(wide_mul(1 << 64, 1 << 64), (1, 0));
        assert_eq!(wide_mul(3, 5), (0, 15));
        assert!(wide_mul(u128::MAX, 2) > wide_mul(u128::MAX, 1));
    }

    // Requirement: Terrain pieces in a map file are checked (the map file
    // side is tested in `crates/content/tests/map_files.rs`).

    fn outline(points: &[(i32, i32)]) -> Vec<Position> {
        points.iter().map(|&(x, y)| Position::new(x, y)).collect()
    }

    #[test]
    fn terrain_outlines_must_be_convex() {
        let square = outline(&[(0, 0), (10, 0), (10, 10), (0, 10)]);
        let piece = TerrainPiece::new("Box", square.clone(), Tenths(1)).unwrap();
        assert_eq!(piece.corners(), square);
        let mut clockwise = square.clone();
        clockwise.reverse();
        let piece = TerrainPiece::new("Box", clockwise, Tenths(1)).unwrap();
        assert_eq!(piece.corners(), square);
        let not = |points: &[(i32, i32)]| TerrainPiece::new("X", outline(points), Tenths(10));
        let l_shape = [(0, 0), (40, 0), (40, 10), (10, 10), (10, 40), (0, 40)];
        assert_eq!(not(&l_shape), Err(InvalidTerrain::NotConvex));
        // Every turn is a left turn, but the star winds around twice.
        let star = [(0, 100), (60, -80), (-90, 30), (90, 30), (-60, -80)];
        assert_eq!(not(&star), Err(InvalidTerrain::NotConvex));
        let straight_corner = [(0, 0), (10, 0), (20, 0), (20, 10)];
        assert_eq!(not(&straight_corner), Err(InvalidTerrain::NotConvex));
        let repeated = [(0, 0), (10, 0), (10, 0), (10, 10)];
        assert_eq!(not(&repeated), Err(InvalidTerrain::NotConvex));
        assert_eq!(
            not(&[(0, 0), (10, 0)]),
            Err(InvalidTerrain::TooFewCorners(2))
        );
        assert_eq!(
            TerrainPiece::new("Flat", square, Tenths(0)),
            Err(InvalidTerrain::TooLow(Tenths(0)))
        );
    }

    #[test]
    fn convexity_has_no_overflow_at_the_extremes() {
        let (min, max) = (i32::MIN, i32::MAX);
        let square = outline(&[(min, min), (max, min), (max, max), (min, max)]);
        assert!(TerrainPiece::new("Huge", square, Tenths(max)).is_ok());
        let bent = outline(&[(min, min), (max, min), (min + 1, min + 1), (min, max)]);
        assert_eq!(
            TerrainPiece::new("Bent", bent, Tenths(1)),
            Err(InvalidTerrain::NotConvex)
        );
    }

    #[test]
    fn terrain_corners_stay_on_the_battlefield() {
        let piece = |x| {
            TerrainPiece::new("P", outline(&[(580, 50), (x, 50), (x, 70)]), Tenths(20)).unwrap()
        };
        let field = test_field().with_terrain(vec![piece(600)]).unwrap();
        assert_eq!(field.terrain().len(), 1);
        let err = test_field()
            .with_terrain(vec![piece(600), piece(601)])
            .unwrap_err();
        assert_eq!(err, InvalidBattlefield::TerrainOffBattlefield(TerrainId(1)));
        assert_eq!(
            err.to_string(),
            "a corner of terrain piece 1 lies outside the battlefield"
        );
        assert!(
            test_field()
                .with_terrain(vec![])
                .unwrap()
                .terrain()
                .is_empty()
        );
    }

    #[test]
    fn lengths_display_in_meters() {
        assert_eq!(Tenths(600).to_string(), "60.0 m");
        assert_eq!(Tenths(5).to_string(), "0.5 m");
        assert_eq!(Tenths(-12).to_string(), "-1.2 m");
    }
}

#[cfg(test)]
mod nearness_tests {
    use super::*;
    use crate::dice::{Dice, SeededDice};

    fn random_footprint(dice: &mut SeededDice) -> Footprint {
        let mut n =
            |max: i32| (0..4).fold(0, |acc, _| acc * 6 + i32::from(dice.roll_d6()) - 1) % max;
        Footprint::new(Position::new(n(600), n(440)), Tenths(1 + n(30))).raised(Tenths(n(4) * 10))
    }

    #[test]
    fn nearness_agrees_with_rounded_distance() {
        // Distances rounded down to a tenth that differ order the bases the
        // same way as the exact comparison.
        let mut dice = SeededDice::new(11);
        let mut checked = 0;
        for _ in 0..20_000 {
            let from = random_footprint(&mut dice);
            let (a, b) = (random_footprint(&mut dice), random_footprint(&mut dice));
            let (da, db) = (distance(from, a), distance(from, b));
            if da != db {
                checked += 1;
                assert_eq!(
                    compare_nearness(from, a, b),
                    da.cmp(&db),
                    "{from:?} {a:?} {b:?}"
                );
                assert_eq!(compare_nearness(from, b, a), db.cmp(&da));
            }
            assert_eq!(compare_nearness(from, a, a), Ordering::Equal);
        }
        assert!(checked > 15_000, "only {checked} pairs checked");
    }

    #[test]
    fn equal_distances_in_different_directions_tie() {
        let from = Footprint::new(Position::new(100, 100), Tenths(10));
        let east = Footprint::new(Position::new(130, 100), Tenths(10));
        let north = Footprint::new(Position::new(100, 130), Tenths(10));
        let diagonal = Footprint::new(Position::new(118, 124), Tenths(10));
        assert_eq!(compare_nearness(from, east, north), Ordering::Equal);
        assert_eq!(compare_nearness(from, east, diagonal), Ordering::Equal);
        // A bigger base farther away, with the same gap.
        let big = Footprint::new(Position::new(140, 100), Tenths(30));
        assert_eq!(compare_nearness(from, east, big), Ordering::Equal);
    }
}
