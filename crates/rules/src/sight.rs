//! What one model can see of another, in 3D (spec: `line-of-sight`,
//! ADR 0020).
//!
//! A sight check draws five lines from the shooter's eye to the target's
//! sight points and tests each against every terrain piece (a convex prism)
//! and every model that may block it (an upright cylinder). A line is
//! blocked only when it passes strictly inside a solid; touching is clear.
//!
//! Every test is exact. Inside this module lengths are doubled into
//! half-tenths, as in `battlefield`, so a base's radius is whole. A point
//! along a line is `A + t (B - A)` for a rational `t` in `[0, 1]`, and every
//! comparison of rationals is done on integer products, widened to 256 bits
//! where they could pass `i128`. The only rounding is each base point's
//! coordinates, to the nearest tenth, ties away from the base center.

use std::cmp::Ordering;
use std::fmt;

use crate::battlefield::{Position, Tenths, TerrainPiece, wide_mul};

/// How far above the target's base the shooter's base must stand for high
/// ground: 2 m.
pub const HIGH_GROUND: Tenths = Tenths::meters(2);

/// A point in 3D, in tenths of a meter: `x` across, `y` up the battlefield
/// and `z` above the ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Point3 {
    pub x: Tenths,
    pub y: Tenths,
    pub z: Tenths,
}

impl Point3 {
    /// The point `x` tenths across, `y` tenths up and `z` tenths high.
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self {
            x: Tenths(x),
            y: Tenths(y),
            z: Tenths(z),
        }
    }

    /// The point at `at` on the battlefield, `z` above the ground.
    const fn at(at: Position, z: Tenths) -> Self {
        Self {
            x: at.x,
            y: at.y,
            z,
        }
    }
}

impl fmt::Display for Point3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

/// What happened to one sight line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineResult {
    /// Nothing blocks it.
    Clear,
    /// A terrain piece blocks it (whether or not a model does too).
    BlockedByTerrain,
    /// Only models block it.
    BlockedByModels,
}

/// One of the five lines of a sight check: the sight point it runs to from
/// the eye, and whether it is blocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SightLine {
    pub point: Point3,
    pub result: LineResult,
}

/// Everything a sight check found, for the rules and for showing the
/// player why.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SightReport {
    /// The shooter's eye: the top center of its cylinder.
    pub eye: Point3,
    /// The lines to the target's head, chest, the base point nearest the
    /// shooter, then the two base points at right angles.
    pub lines: [SightLine; 5],
    /// At least one line is clear.
    pub visible: bool,
    /// Visible, and terrain blocks at least one line. Always false when
    /// not visible.
    pub in_cover: bool,
    /// The shooter's base stands at least [`HIGH_GROUND`] above the
    /// target's.
    pub high_ground: bool,
}

/// A model as a solid for sight: the upright cylinder of its base, from its
/// elevation up to its elevation plus its Height.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cylinder {
    /// Where the center of the base stands.
    pub center: Position,
    /// The base diameter.
    pub base: Tenths,
    /// How high the bottom of the base stands.
    pub elevation: Tenths,
    /// The model's Height.
    pub height: Tenths,
}

impl Cylinder {
    /// The height of the cylinder's top above the ground.
    fn top(self) -> Tenths {
        Tenths(self.elevation.0.saturating_add(self.height.0))
    }

    /// The eye of a shooter: the top center.
    pub fn eye(self) -> Point3 {
        Point3::at(self.center, self.top())
    }

    /// The five sight points of this model as a target of a shooter whose
    /// base center is at `from`: head, chest, the base point nearest `from`,
    /// then the two base points at right angles to the line between the
    /// centers (the first a quarter turn counterclockwise from the nearest
    /// point).
    pub fn sight_points(self, from: Position) -> [Point3; 5] {
        let head = self.top();
        let chest = Tenths(self.elevation.0.saturating_add(self.height.0.div_euclid(2)));
        let dx = i64::from(from.x.0) - i64::from(self.center.x.0);
        let dy = i64::from(from.y.0) - i64::from(self.center.y.0);
        let length_squared =
            (i128::from(dx) * i128::from(dx) + i128::from(dy) * i128::from(dy)).unsigned_abs();
        let offset = |part: i64| base_offset(self.base, part, length_squared);
        let (nx, ny) = (offset(dx), offset(dy));
        // A quarter turn counterclockwise of (dx, dy) is (-dy, dx).
        let (sx, sy) = (offset(-dy), offset(dx));
        let base_point = |ox: i64, oy: i64| Point3 {
            x: shift(self.center.x, ox),
            y: shift(self.center.y, oy),
            z: self.elevation,
        };
        [
            Point3::at(self.center, head),
            Point3::at(self.center, chest),
            base_point(nx, ny),
            base_point(sx, sy),
            base_point(-sx, -sy),
        ]
    }
}

/// `at` moved by `by` tenths, held to the range of [`Tenths`].
fn shift(at: Tenths, by: i64) -> Tenths {
    let moved = (i64::from(at.0) + by).clamp(i64::from(i32::MIN), i64::from(i32::MAX));
    Tenths(moved as i32)
}

/// One coordinate of a base point, from the base center, in tenths: the
/// radius (`base / 2`) times `part / sqrt(length_squared)`, rounded to the
/// nearest tenth with halves away from the center. 0 when the two centers
/// are the same point.
///
/// Exact: with `v` the unrounded value, the rounded size `k` is the largest
/// whole number with `|v| >= k - 1/2`, that is `(2k - 1)^2 * length_squared
/// <= base^2 * part^2`. So `k = (q + 1) / 2` where `q` is the integer
/// square root of `base^2 * part^2 / length_squared`, rounded down.
fn base_offset(base: Tenths, part: i64, length_squared: u128) -> i64 {
    if length_squared == 0 || part == 0 {
        return 0;
    }
    let base = u128::from(base.0.unsigned_abs());
    let part_abs = u128::from(part.unsigned_abs());
    let scaled = base * base * part_abs * part_abs;
    let q = (scaled / length_squared).isqrt();
    let k = q.div_ceil(2) as i64;
    if part < 0 { -k } else { k }
}

/// A point in half-tenths.
#[derive(Debug, Clone, Copy)]
struct Half {
    x: i128,
    y: i128,
    z: i128,
}

impl Half {
    fn of(p: Point3) -> Self {
        Self {
            x: 2 * i128::from(p.x.0),
            y: 2 * i128::from(p.y.0),
            z: 2 * i128::from(p.z.0),
        }
    }
}

/// A rational number `num / den` with `den > 0`.
#[derive(Debug, Clone, Copy)]
struct Ratio {
    num: i128,
    den: i128,
}

impl Ratio {
    const ZERO: Self = Self { num: 0, den: 1 };
    const ONE: Self = Self { num: 1, den: 1 };

    /// `num / den`, for any nonzero `den`.
    fn new(num: i128, den: i128) -> Self {
        if den < 0 {
            Self {
                num: -num,
                den: -den,
            }
        } else {
            Self { num, den }
        }
    }

    /// Compares exactly: `a/b` against `c/d` is `a*d` against `c*b`.
    fn cmp(self, other: Self) -> Ordering {
        compare_products(self.num, other.den, other.num, self.den)
    }

    fn lt(self, other: Self) -> bool {
        self.cmp(other) == Ordering::Less
    }
}

/// Compares `a * b` with `c * d`, exactly, where `b` and `d` are positive.
fn compare_products(a: i128, b: i128, c: i128, d: i128) -> Ordering {
    debug_assert!(b > 0 && d > 0);
    match (a.signum(), c.signum()) {
        (x, y) if x != y => x.cmp(&y),
        (0, _) => Ordering::Equal,
        (sign, _) => {
            let left = wide_mul(a.unsigned_abs(), b.unsigned_abs());
            let right = wide_mul(c.unsigned_abs(), d.unsigned_abs());
            if sign > 0 {
                left.cmp(&right)
            } else {
                right.cmp(&left)
            }
        }
    }
}

/// The sum of two 256-bit numbers given as (high, low) halves.
pub(crate) fn wide_add(a: (u128, u128), b: (u128, u128)) -> (u128, u128) {
    let (low, carry) = a.1.overflowing_add(b.1);
    (a.0 + b.0 + u128::from(carry), low)
}

/// The values of `t` in `[0, 1]` that pass a set of strict linear
/// constraints `c0 + c1 t > 0`, kept as an interval from `lo` to `hi`.
/// The set is empty unless `lo < hi`: every constraint is strict, so an
/// interval of one point never survives.
struct Interval {
    lo: Ratio,
    hi: Ratio,
    empty: bool,
}

impl Interval {
    fn new() -> Self {
        Self {
            lo: Ratio::ZERO,
            hi: Ratio::ONE,
            empty: false,
        }
    }

    /// Keeps only the `t` with `c0 + c1 t > 0`.
    fn keep(&mut self, c0: i128, c1: i128) {
        match c1.signum() {
            0 => self.empty |= c0 <= 0,
            1 => {
                let bound = Ratio::new(-c0, c1);
                if self.lo.lt(bound) {
                    self.lo = bound;
                }
            }
            _ => {
                let bound = Ratio::new(-c0, c1);
                if bound.lt(self.hi) {
                    self.hi = bound;
                }
            }
        }
    }

    fn is_empty(&self) -> bool {
        self.empty || !self.lo.lt(self.hi)
    }
}

/// Whether the line from `a` to `b` passes strictly inside `piece`: the
/// prism of its outline from the ground up to its height.
fn blocked_by_terrain(a: Point3, b: Point3, piece: &TerrainPiece) -> bool {
    let (a, b) = (Half::of(a), Half::of(b));
    let (dx, dy, dz) = (b.x - a.x, b.y - a.y, b.z - a.z);
    let top = 2 * i128::from(piece.height().0);
    let mut t = Interval::new();
    // Above the ground and below the top.
    t.keep(a.z, dz);
    t.keep(top - a.z, -dz);
    // Strictly left of every edge of the counterclockwise outline.
    let corners = piece.corners();
    for (i, &corner) in corners.iter().enumerate() {
        let next = corners[(i + 1) % corners.len()];
        let (cx, cy) = (2 * i128::from(corner.x.0), 2 * i128::from(corner.y.0));
        let ex = 2 * i128::from(next.x.0) - cx;
        let ey = 2 * i128::from(next.y.0) - cy;
        t.keep(ex * (a.y - cy) - ey * (a.x - cx), ex * dy - ey * dx);
        if t.is_empty() {
            return false;
        }
    }
    !t.is_empty()
}

/// Whether the line from `a` to `b` passes strictly inside `model`'s
/// cylinder.
fn blocked_by_model(a: Point3, b: Point3, model: Cylinder) -> bool {
    let (a, b) = (Half::of(a), Half::of(b));
    let (dx, dy, dz) = (b.x - a.x, b.y - a.y, b.z - a.z);
    let bottom = 2 * i128::from(model.elevation.0);
    let top = 2 * i128::from(model.top().0);
    let mut t = Interval::new();
    t.keep(a.z - bottom, dz);
    t.keep(top - a.z, -dz);
    if t.is_empty() {
        return false;
    }
    // A diameter in tenths is the radius in half-tenths.
    let r = i128::from(model.base.0);
    let wx = a.x - 2 * i128::from(model.center.x.0);
    let wy = a.y - 2 * i128::from(model.center.y.0);
    // Squared distance from the axis minus r², as a function of t:
    // qa t² + qb t + qc. It is convex, so its smallest value on the
    // interval is at its vertex, or else at an end.
    let qa = dx * dx + dy * dy;
    let qb = 2 * (wx * dx + wy * dy);
    let qc = wx * wx + wy * wy - r * r;
    if qa == 0 {
        // A vertical line keeps one distance from the axis.
        return qc < 0;
    }
    let vertex = Ratio::new(-qb, 2 * qa);
    if t.lo.lt(vertex) && vertex.lt(t.hi) {
        // The smallest value is qc - qb² / (4 qa): below 0 when
        // 4 qa qc < qb².
        if qc < 0 {
            return true;
        }
        let four_ac = wide_mul((4 * qa).unsigned_abs(), qc.unsigned_abs());
        return four_ac < wide_mul(qb.unsigned_abs(), qb.unsigned_abs());
    }
    let inside_at = |at: Ratio| {
        // At t = p / q the offset from the axis is (q W + p D) / q.
        let vx = at.den * wx + at.num * dx;
        let vy = at.den * wy + at.num * dy;
        let distance = wide_add(
            wide_mul(vx.unsigned_abs(), vx.unsigned_abs()),
            wide_mul(vy.unsigned_abs(), vy.unsigned_abs()),
        );
        let reach = (r * at.den).unsigned_abs();
        distance < wide_mul(reach, reach)
    };
    inside_at(t.lo) || inside_at(t.hi)
}

/// What blocks the line from `eye` to `point`. Terrain wins when both
/// terrain and models block it. Adds the number of solids tested to
/// `tests`.
fn line_result(
    eye: Point3,
    point: Point3,
    terrain: &[TerrainPiece],
    blockers: &[Cylinder],
    tests: &mut u64,
) -> LineResult {
    for piece in terrain {
        *tests += 1;
        if blocked_by_terrain(eye, point, piece) {
            return LineResult::BlockedByTerrain;
        }
    }
    for &model in blockers {
        *tests += 1;
        if blocked_by_model(eye, point, model) {
            return LineResult::BlockedByModels;
        }
    }
    LineResult::Clear
}

/// The sight check from `shooter` to `target`, with every terrain piece and
/// every model that may block the lines (the caller leaves out the shooter,
/// the target, the shooter's unit and models not on the battlefield). Also
/// returns how many solids were tested, so tests can check the cost.
pub(crate) fn check(
    shooter: Cylinder,
    target: Cylinder,
    terrain: &[TerrainPiece],
    blockers: &[Cylinder],
) -> (SightReport, u64) {
    let eye = shooter.eye();
    let mut tests = 0;
    let lines = target.sight_points(shooter.center).map(|point| SightLine {
        point,
        result: line_result(eye, point, terrain, blockers, &mut tests),
    });
    let visible = lines.iter().any(|l| l.result == LineResult::Clear);
    let in_cover = visible
        && lines
            .iter()
            .any(|l| l.result == LineResult::BlockedByTerrain);
    let rise = i64::from(shooter.elevation.0) - i64::from(target.elevation.0);
    let report = SightReport {
        eye,
        lines,
        visible,
        in_cover,
        high_ground: rise >= i64::from(HIGH_GROUND.0),
    };
    (report, tests)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A model with a 1 m base and Height `height` tenths on the ground at
    /// (x, y) tenths.
    fn model(x: i32, y: i32, height: i32) -> Cylinder {
        Cylinder {
            center: Position::new(x, y),
            base: Tenths(10),
            elevation: Tenths(0),
            height: Tenths(height),
        }
    }

    fn wall(height: i32) -> TerrainPiece {
        let corners = [(190, 50), (210, 50), (210, 150), (190, 150)]
            .map(|(x, y)| Position::new(x, y))
            .to_vec();
        TerrainPiece::new("Wall", corners, Tenths(height)).unwrap()
    }

    fn results(report: &SightReport) -> [LineResult; 5] {
        report.lines.map(|l| l.result)
    }

    const CLEAR: LineResult = LineResult::Clear;
    const TERRAIN: LineResult = LineResult::BlockedByTerrain;
    const MODELS: LineResult = LineResult::BlockedByModels;

    // Requirement: Sight is checked along five lines

    #[test]
    fn points_of_a_2_m_model_straight_ahead() {
        let (report, _) = check(model(100, 100, 20), model(300, 100, 20), &[], &[]);
        assert_eq!(report.eye, Point3::new(100, 100, 20));
        let points = report.lines.map(|l| l.point);
        assert_eq!(
            points,
            [
                Point3::new(300, 100, 20),
                Point3::new(300, 100, 10),
                Point3::new(295, 100, 0),
                Point3::new(300, 95, 0),
                Point3::new(300, 105, 0),
            ]
        );
    }

    #[test]
    fn chest_of_a_2_5_m_model() {
        let points = model(300, 100, 25).sight_points(Position::new(100, 100));
        assert_eq!(points[1].z, Tenths(12));
        assert_eq!(points[0].z, Tenths(25));
    }

    // Requirement: Base points round to the nearest tenth

    #[test]
    fn diagonal_target() {
        let points = model(200, 200, 20).sight_points(Position::new(100, 100));
        let mut base: Vec<(Tenths, Tenths)> = points[2..].iter().map(|p| (p.x, p.y)).collect();
        base.sort();
        let expected = [(196, 196), (196, 204), (204, 196)].map(|(x, y)| (Tenths(x), Tenths(y)));
        assert_eq!(base, expected);
        // The point nearest the shooter is listed first.
        assert_eq!(points[2], Point3::new(196, 196, 0));
    }

    #[test]
    fn base_points_round_halves_away_from_the_center() {
        // A 0.5 m base straight ahead: the radius is 0.25 m, exactly half a
        // tenth past 0.2, so the point goes out to 0.3.
        let small = Cylinder {
            base: Tenths(5),
            ..model(300, 100, 20)
        };
        let points = small.sight_points(Position::new(100, 100));
        assert_eq!(points[2], Point3::new(297, 100, 0));
        assert_eq!(points[3], Point3::new(300, 97, 0));
        assert_eq!(points[4], Point3::new(300, 103, 0));
        let points = small.sight_points(Position::new(500, 100));
        assert_eq!(points[2], Point3::new(303, 100, 0));
        // A 3-4-5 direction: 0.5 m × 3/5 = 0.3 and 0.5 m × 4/5 = 0.4, exact.
        let points = model(0, 0, 20).sight_points(Position::new(30, 40));
        assert_eq!(points[2], Point3::new(3, 4, 0));
        assert_eq!(points[3], Point3::new(-4, 3, 0));
        // A shallow angle: 0.5 m × 1/sqrt(101) = 0.0497..., rounds to 0.0.
        let points = model(0, 0, 20).sight_points(Position::new(100, 10));
        assert_eq!(points[2], Point3::new(5, 0, 0));
        // The same center: every base point is the center.
        let points = model(50, 50, 20).sight_points(Position::new(50, 50));
        assert_eq!(points[2], Point3::new(50, 50, 0));
    }

    // Requirement: Terrain blocks sight

    #[test]
    fn behind_a_tall_wall() {
        let (report, _) = check(model(100, 100, 20), model(300, 100, 20), &[wall(30)], &[]);
        assert_eq!(results(&report), [TERRAIN; 5]);
        assert!(!report.visible);
    }

    // Requirement: A line that only touches a surface is not blocked

    #[test]
    fn wall_exactly_at_eye_height() {
        let (report, _) = check(model(100, 100, 20), model(300, 100, 20), &[wall(20)], &[]);
        assert_eq!(
            results(&report),
            [CLEAR, TERRAIN, TERRAIN, TERRAIN, TERRAIN]
        );
    }

    #[test]
    fn touching_a_corner_or_a_face_is_clear() {
        let piece = wall(30);
        let at = |x, y, z| Point3::new(x, y, z);
        // Through the corner (19, 5) exactly, on a diagonal.
        assert!(!blocked_by_terrain(
            at(140, 100, 10),
            at(240, 0, 10),
            &piece
        ));
        // One tenth further in crosses the inside.
        assert!(blocked_by_terrain(at(140, 101, 10), at(240, 1, 10), &piece));
        // Along the face x = 19.
        assert!(!blocked_by_terrain(
            at(190, 0, 10),
            at(190, 200, 10),
            &piece
        ));
        assert!(blocked_by_terrain(at(191, 0, 10), at(191, 200, 10), &piece));
        // Along the top face, and along the ground.
        assert!(!blocked_by_terrain(
            at(100, 100, 30),
            at(300, 100, 30),
            &piece
        ));
        assert!(!blocked_by_terrain(
            at(100, 100, 0),
            at(300, 100, 0),
            &piece
        ));
        assert!(blocked_by_terrain(
            at(100, 100, 29),
            at(300, 100, 29),
            &piece
        ));
        // Grazing the top edge from above: the line meets the edge x = 19,
        // z = 3 and goes on above the piece.
        assert!(!blocked_by_terrain(
            at(170, 100, 50),
            at(190, 100, 30),
            &piece
        ));
        // Stopping at the face, and starting on it going away.
        assert!(!blocked_by_terrain(
            at(100, 100, 10),
            at(190, 100, 10),
            &piece
        ));
        assert!(!blocked_by_terrain(
            at(190, 100, 10),
            at(100, 100, 10),
            &piece
        ));
        assert!(blocked_by_terrain(
            at(100, 100, 10),
            at(191, 100, 10),
            &piece
        ));
        // A line of no length inside the piece.
        assert!(blocked_by_terrain(
            at(200, 100, 10),
            at(200, 100, 10),
            &piece
        ));
    }

    // Requirement: Models block sight as upright cylinders

    #[test]
    fn line_passes_over_a_short_model() {
        let blocker = model(200, 100, 15);
        let (report, _) = check(model(100, 100, 20), model(300, 100, 20), &[], &[blocker]);
        assert_eq!(results(&report), [CLEAR, MODELS, MODELS, MODELS, MODELS]);
    }

    #[test]
    fn touching_a_model_is_clear() {
        let m = model(200, 100, 20);
        let at = |x, y, z| Point3::new(x, y, z);
        // Tangent to the side of the base, and one tenth inside it.
        assert!(!blocked_by_model(at(100, 105, 10), at(300, 105, 10), m));
        assert!(blocked_by_model(at(100, 104, 10), at(300, 104, 10), m));
        // Along the top, and just below it.
        assert!(!blocked_by_model(at(100, 100, 20), at(300, 100, 20), m));
        assert!(blocked_by_model(at(100, 100, 19), at(300, 100, 19), m));
        // Stopping at the side, from outside.
        assert!(!blocked_by_model(at(100, 100, 10), at(195, 100, 10), m));
        assert!(blocked_by_model(at(100, 100, 10), at(196, 100, 10), m));
        // Straight down beside the model, and through it.
        assert!(!blocked_by_model(at(205, 100, 50), at(205, 100, 0), m));
        assert!(blocked_by_model(at(204, 100, 50), at(204, 100, 0), m));
        // Passing over the top on a slope, meeting the rim exactly: from
        // (17, 10, 3) down to (19.5, 10, 2), then on down to (23, 10, 0.6).
        assert!(!blocked_by_model(at(170, 100, 30), at(195, 100, 20), m));
        // A model standing higher up.
        let raised = Cylinder {
            elevation: Tenths(30),
            ..m
        };
        assert!(!blocked_by_model(
            at(100, 100, 29),
            at(300, 100, 29),
            raised
        ));
        assert!(blocked_by_model(at(100, 100, 31), at(300, 100, 31), raised));
    }

    // The worst case for overflow: the largest positions, bases and
    // heights the types allow, where products pass `i128` and the
    // comparisons have to widen.
    #[test]
    fn sight_math_has_no_overflow_at_the_extremes() {
        let (min, max) = (i32::MIN, i32::MAX);
        let at = |x, y, z| Point3::new(x, y, z);
        // A 1 m base far along a line spanning every x: tangent at 0.5 m.
        let m = |y| model(0, y, 20);
        assert!(!blocked_by_model(at(min, 0, 10), at(max, 0, 10), m(5)));
        assert!(blocked_by_model(at(min, 0, 10), at(max, 0, 10), m(4)));
        // The largest base, and the tallest model.
        let huge = Cylinder {
            center: Position::new(0, max),
            base: Tenths(max),
            elevation: Tenths(0),
            height: Tenths(max),
        };
        assert!(blocked_by_model(
            at(min, max, max - 1),
            at(max, max, 1),
            huge
        ));
        assert!(!blocked_by_model(
            at(min, min, max),
            at(max, min, max),
            huge
        ));
        // A line of no length is a point inside or outside.
        assert!(blocked_by_model(at(0, 0, 10), at(0, 0, 10), m(0)));
        assert!(!blocked_by_model(at(0, 5, 10), at(0, 5, 10), m(0)));
        // The largest terrain piece: through it, along its edge and over
        // its top.
        let corners = [(min, min), (max, min), (max, max), (min, max)]
            .map(|(x, y)| Position::new(x, y))
            .to_vec();
        let block = TerrainPiece::new("Block", corners, Tenths(max)).unwrap();
        assert!(blocked_by_terrain(at(min, min, 1), at(max, max, 1), &block));
        assert!(!blocked_by_terrain(
            at(min, min, 1),
            at(max, min, 1),
            &block
        ));
        assert!(!blocked_by_terrain(
            at(min, 0, max),
            at(max, 0, max),
            &block
        ));
        assert!(blocked_by_terrain(
            at(min, 0, max - 1),
            at(max, 0, max),
            &block
        ));
        // Base points of the largest base, seen from the far corner: the
        // radius times 1/sqrt(2), about 759,250,124.6 tenths each way,
        // rounded to the nearest tenth.
        let far = Cylinder {
            center: Position::new(max, max),
            base: Tenths(max),
            elevation: Tenths(max),
            height: Tenths(max),
        };
        let points = far.sight_points(Position::new(min, min));
        let offset = i64::from(max) - i64::from(points[2].x.0);
        assert_eq!(offset, 759_250_125);
        assert_eq!(points[2].x, points[2].y);
        assert_eq!(points[0].z, Tenths(max));
        assert_eq!(points[1].z, Tenths(max));
    }

    #[test]
    fn rationals_compare_exactly() {
        assert_eq!(Ratio::new(1, 3).cmp(Ratio::new(2, 6)), Ordering::Equal);
        assert!(Ratio::new(-1, 2).lt(Ratio::new(1, -3)));
        assert!(Ratio::new(i128::MAX / 2, 3).lt(Ratio::new(i128::MAX / 2, 2)));
        assert!(Ratio::new(-(i128::MAX / 2), 2).lt(Ratio::new(-(i128::MAX / 2), 3)));
        assert_eq!(wide_add((0, u128::MAX), (0, 1)), (1, 0));
    }
}
