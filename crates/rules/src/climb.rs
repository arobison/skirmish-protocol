//! Moving over terrain (spec: `movement`, ADR 0021): which pieces a base
//! passes over, the level it stands on, and what a leg costs in climbing.
//!
//! Every check is exact. Points are in half-tenths, so a base's radius is a
//! whole number; points that are not whole (where two edges cross, or the
//! foot of a base's center on an edge) are kept as fractions, and products
//! that could pass `i128` are compared in 256 bits.

use std::cmp::Ordering;

use crate::battlefield::{
    Position, Tenths, TerrainPiece, halves, path_length, segment_nearer_than, wide_mul,
};
use crate::sight::wide_add;

/// A point or vector in half-tenths.
type Point = (i128, i128);

fn sub(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}

fn cross(a: Point, b: Point) -> i128 {
    a.0 * b.1 - a.1 * b.0
}

fn dot(a: Point, b: Point) -> i128 {
    a.0 * b.0 + a.1 * b.1
}

/// Compares `a * b` with `c * d` exactly, for any signs.
fn compare_products(a: i128, b: i128, c: i128, d: i128) -> Ordering {
    let product = |x: i128, y: i128| {
        (
            x.signum() * y.signum(),
            wide_mul(x.unsigned_abs(), y.unsigned_abs()),
        )
    };
    let ((left_sign, left), (right_sign, right)) = (product(a, b), product(c, d));
    match left_sign.cmp(&right_sign) {
        Ordering::Equal => match left_sign {
            0 => Ordering::Equal,
            1 => left.cmp(&right),
            _ => right.cmp(&left),
        },
        other => other,
    }
}

/// A piece's outline as edges: each a corner and the vector to the next
/// corner, counterclockwise, so the inside is on each edge's left.
fn edges(piece: &TerrainPiece) -> Vec<(Point, Point)> {
    let corners: Vec<Point> = piece.corners().iter().map(|&c| halves(c)).collect();
    let n = corners.len();
    (0..n)
        .map(|i| (corners[i], sub(corners[(i + 1) % n], corners[i])))
        .collect()
}

/// Whether the segments from `a` to `b` and from `p` to `q` meet, when
/// they do not lie on one line.
fn segments_cross(a: Point, b: Point, p: Point, q: Point) -> bool {
    let (ab, pq) = (sub(b, a), sub(q, p));
    let d1 = cross(ab, sub(p, a)).signum();
    let d2 = cross(ab, sub(q, a)).signum();
    let d3 = cross(pq, sub(a, p)).signum();
    let d4 = cross(pq, sub(b, p)).signum();
    !(d1 == 0 && d2 == 0) && d1 * d2 <= 0 && d3 * d4 <= 0
}

/// Whether a base of diameter `base`, its center moving straight from
/// `from` to `to`, passes over `piece`: at some point it covers part of
/// the piece's outline with some area. A base that only touches the
/// outline does not. With `from` equal to `to`, this is a base standing
/// still.
pub fn passes_over(base: Tenths, from: Position, to: Position, piece: &TerrainPiece) -> bool {
    // A diameter in tenths is the radius in half-tenths.
    let r = i128::from(base.0);
    let (a, b) = (halves(from), halves(to));
    let edges = edges(piece);
    // The swept base (every point less than `r` from the segment) covers
    // part of the outline with area exactly when the segment comes less
    // than `r` from it: it starts inside, crosses an edge, or comes near.
    if edges.iter().all(|&(p, u)| cross(u, sub(a, p)) >= 0) {
        return true;
    }
    edges.iter().any(|&(p, u)| {
        let q = (p.0 + u.0, p.1 + u.1);
        segments_cross(a, b, p, q)
            || segment_nearer_than(p, q, a, r)
            || segment_nearer_than(p, q, b, r)
            || segment_nearer_than(a, b, p, r)
            || segment_nearer_than(a, b, q, r)
    })
}

/// The level a base of diameter `base` centered `at` stands on for
/// counting climbs: the height of the tallest piece it covers part of, or
/// 0 on the ground.
pub fn level_at(base: Tenths, at: Position, terrain: &[TerrainPiece]) -> Tenths {
    terrain
        .iter()
        .filter(|piece| passes_over(base, at, at, piece))
        .map(TerrainPiece::height)
        .max()
        .unwrap_or(Tenths(0))
}

/// One leg's climb, in tenths: up from the level it starts on to its
/// highest level, then down to the level it ends on. Its highest level is
/// the tallest piece the base passes over on the way, or its start or end
/// level if higher (ADR 0021).
pub fn leg_climb(base: Tenths, from: Position, to: Position, terrain: &[TerrainPiece]) -> i128 {
    let start = i128::from(level_at(base, from, terrain).0);
    let end = i128::from(level_at(base, to, terrain).0);
    let peak = terrain
        .iter()
        .filter(|piece| passes_over(base, from, to, piece))
        .map(|piece| i128::from(piece.height().0))
        .fold(start.max(end), i128::max);
    (peak - start) + (peak - end)
}

/// What a path from `start` through each of `points` costs in Move, in
/// tenths: its length with each leg rounded up (ADR 0017), plus each leg's
/// climb (ADR 0021). Every rule that checks a path against a Move uses
/// this function.
pub fn path_cost(
    base: Tenths,
    start: Position,
    points: &[Position],
    terrain: &[TerrainPiece],
) -> i128 {
    let mut from = start;
    let mut climbs = 0;
    for &to in points {
        climbs += leg_climb(base, from, to, terrain);
        from = to;
    }
    path_length(start, points) + climbs
}

/// Whether a base of diameter `base` centered `at` covers part of any
/// terrain piece. Touching a piece's side does not count.
pub fn over_terrain(base: Tenths, at: Position, terrain: &[TerrainPiece]) -> bool {
    terrain.iter().any(|piece| passes_over(base, at, at, piece))
}

/// The one level a base of diameter `base` centered `at` stands on, if it
/// has one: 0 when it covers no terrain piece, or the height of the pieces
/// under it when they all have that height and cover the whole base.
/// `None` when part of the base hangs off its pieces or it is over pieces
/// of different heights.
pub fn one_level(base: Tenths, at: Position, terrain: &[TerrainPiece]) -> Option<Tenths> {
    let under: Vec<&TerrainPiece> = terrain
        .iter()
        .filter(|piece| passes_over(base, at, at, piece))
        .collect();
    let Some(first) = under.first() else {
        return Some(Tenths(0));
    };
    let height = first.height();
    if under.iter().any(|piece| piece.height() != height) {
        return None;
    }
    covered(i128::from(base.0), halves(at), &under).then_some(height)
}

/// A point `(x / w, y / w)` with `w > 0`, in half-tenths.
#[derive(Debug, Clone, Copy)]
struct Fraction {
    x: i128,
    y: i128,
    w: i128,
}

/// Which side of the edge line through `a` along `u` the point is on:
/// `Greater` on the left (inside the piece), `Equal` on the line.
fn side(a: Point, u: Point, p: Fraction) -> Ordering {
    compare_products(u.0, p.y - a.1 * p.w, u.1, p.x - a.0 * p.w)
}

/// Whether every point of the disc of radius `r` (half-tenths) centered `c`
/// lies in one of `pieces`.
///
/// The edges' lines cut the battlefield into open cells, and each cell is
/// wholly inside or wholly outside each piece. If some cell is uncovered
/// and meets the open disc, the point of that cell nearest the disc's
/// center is inside the disc and is the center itself, the foot of the
/// center on an edge line, or the crossing of two edge lines. So it is
/// enough to look just beside each such point, in every direction between
/// the lines through it.
fn covered(r: i128, c: Point, pieces: &[&TerrainPiece]) -> bool {
    let outlines: Vec<Vec<(Point, Point)>> = pieces.iter().map(|piece| edges(piece)).collect();
    let lines: Vec<(Point, Point)> = outlines.iter().flatten().copied().collect();
    let inside_disc = |p: Fraction| {
        let (dx, dy) = (p.x - c.0 * p.w, p.y - c.1 * p.w);
        let squared = wide_add(
            wide_mul(dx.unsigned_abs(), dx.unsigned_abs()),
            wide_mul(dy.unsigned_abs(), dy.unsigned_abs()),
        );
        let reach = (r * p.w).unsigned_abs();
        squared < wide_mul(reach, reach)
    };

    let mut points = vec![Fraction {
        x: c.0,
        y: c.1,
        w: 1,
    }];
    for &(a, u) in &lines {
        // The foot of the center on this line, if the line comes within
        // the disc.
        let off = cross(u, sub(c, a)).unsigned_abs();
        let length_squared = dot(u, u);
        if wide_mul(off, off) < wide_mul((r * r) as u128, length_squared as u128) {
            let t = dot(sub(c, a), u);
            points.push(Fraction {
                x: a.0 * length_squared + u.0 * t,
                y: a.1 * length_squared + u.1 * t,
                w: length_squared,
            });
        }
    }
    for (i, &(a1, u1)) in lines.iter().enumerate() {
        for &(a2, u2) in &lines[i + 1..] {
            let den = cross(u1, u2);
            if den == 0 {
                continue;
            }
            let num = cross(sub(a2, a1), u2);
            let (num, den) = if den < 0 { (-num, -den) } else { (num, den) };
            let crossing = Fraction {
                x: a1.0 * den + u1.0 * num,
                y: a1.1 * den + u1.1 * num,
                w: den,
            };
            if inside_disc(crossing) {
                points.push(crossing);
            }
        }
    }

    points.into_iter().all(|p| {
        let through: Vec<Point> = lines
            .iter()
            .filter(|&&(a, u)| side(a, u, p) == Ordering::Equal)
            .map(|&(_, u)| u)
            .collect();
        directions_beside(&through).into_iter().all(|d| {
            outlines.iter().any(|outline| {
                outline.iter().all(|&(a, u)| match side(a, u, p) {
                    Ordering::Greater => true,
                    Ordering::Less => false,
                    Ordering::Equal => cross(u, d) > 0,
                })
            })
        })
    })
}

/// One direction strictly inside each angle between the lines along
/// `through` (more are fine), or no direction at all, `(0, 0)`, when no
/// line passes.
fn directions_beside(through: &[Point]) -> Vec<Point> {
    if through.is_empty() {
        return vec![(0, 0)];
    }
    let both_ways: Vec<Point> = through.iter().flat_map(|&u| [u, (-u.0, -u.1)]).collect();
    let mut found: Vec<Point> = through
        .iter()
        .flat_map(|&u| [(-u.1, u.0), (u.1, -u.0)])
        .collect();
    for (i, &v) in both_ways.iter().enumerate() {
        for &w in &both_ways[i + 1..] {
            found.push((v.0 + w.0, v.1 + w.1));
        }
    }
    found.retain(|&d| through.iter().all(|&u| cross(u, d) != 0));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_METER: Tenths = Tenths::meters(1);

    fn at(x: i32, y: i32) -> Position {
        Position::new(x, y)
    }

    fn block(name: &str, corners: [(i32, i32); 4], height: i32) -> TerrainPiece {
        let corners = corners.iter().map(|&(x, y)| at(x, y)).collect();
        TerrainPiece::new(name, corners, Tenths(height)).unwrap()
    }

    /// The crate of the scenarios: 2 m by 4 m and 1 m tall.
    fn crate_piece() -> TerrainPiece {
        block("Crate", [(120, 80), (140, 80), (140, 120), (120, 120)], 10)
    }

    #[test]
    fn passing_over_touching_and_missing() {
        let piece = crate_piece();
        let over = |from: Position, to: Position| passes_over(ONE_METER, from, to, &piece);
        assert!(over(at(100, 100), at(160, 100)));
        // Brushing the side, the corner, or stopping just short.
        assert!(!over(at(115, 60), at(115, 140)));
        assert!(!over(at(100, 100), at(115, 100)));
        assert!(over(at(100, 100), at(116, 100)));
        assert!(!over(at(110, 70), at(110, 70)));
        // Past a corner diagonally: (11.6, 7.6) is 0.566 m from (12, 8).
        assert!(!over(at(116, 76), at(116, 76)));
        // A leg through the corner with both ends well away.
        assert!(over(at(100, 100), at(140, 60)));
        // Standing inside, or on an edge.
        assert!(over(at(130, 100), at(130, 100)));
        assert!(over(at(120, 100), at(120, 100)));
    }

    #[test]
    fn levels_and_one_level() {
        let crate_ = crate_piece();
        let pallet = block("Pallet", [(140, 80), (160, 80), (160, 120), (140, 120)], 10);
        let tall = block("Box", [(140, 80), (160, 80), (160, 120), (140, 120)], 20);
        let level = |x, terrain: &[TerrainPiece]| one_level(ONE_METER, at(x, 100), terrain);
        assert_eq!(level(130, std::slice::from_ref(&crate_)), Some(Tenths(10)));
        assert_eq!(level(125, std::slice::from_ref(&crate_)), Some(Tenths(10)));
        assert_eq!(level(124, std::slice::from_ref(&crate_)), None);
        assert_eq!(level(115, std::slice::from_ref(&crate_)), Some(Tenths(0)));
        assert_eq!(
            level(140, &[crate_.clone(), pallet.clone()]),
            Some(Tenths(10))
        );
        assert_eq!(level(140, &[crate_.clone(), tall.clone()]), None);
        assert_eq!(
            level_at(ONE_METER, at(140, 100), &[crate_.clone(), tall]),
            Tenths(20)
        );
        // A base too close to the crate's end is hanging over it.
        assert_eq!(
            one_level(ONE_METER, at(130, 84), std::slice::from_ref(&crate_)),
            None
        );
        assert_eq!(
            one_level(ONE_METER, at(130, 85), &[crate_]),
            Some(Tenths(10))
        );
    }

    #[test]
    fn a_hole_under_the_base_is_not_a_level() {
        // Four boxes framing a 0.4 m square hole at (10, 10).
        let frame = vec![
            block("S", [(80, 80), (120, 80), (120, 98), (80, 98)], 10),
            block("N", [(80, 102), (120, 102), (120, 120), (80, 120)], 10),
            block("W", [(80, 98), (98, 98), (98, 102), (80, 102)], 10),
            block("E", [(102, 98), (120, 98), (120, 102), (102, 102)], 10),
        ];
        // The base's edge lies on the boxes, but its middle is over the
        // hole.
        assert_eq!(one_level(Tenths(10), at(100, 100), &frame), None);
        // Filled in, the same base stands on one level.
        let mut filled = frame.clone();
        filled.push(block(
            "Plug",
            [(98, 98), (102, 98), (102, 102), (98, 102)],
            10,
        ));
        assert_eq!(
            one_level(Tenths(10), at(100, 100), &filled),
            Some(Tenths(10))
        );
        // A small base beside the hole, touching it, is on one level.
        assert_eq!(one_level(Tenths(4), at(100, 96), &frame), Some(Tenths(10)));
    }

    #[test]
    fn diagonal_seams_cover_a_base() {
        // A square cut along its diagonal into two triangles of one height.
        let left =
            TerrainPiece::new("L", vec![at(0, 0), at(40, 0), at(0, 40)], Tenths(10)).unwrap();
        let right =
            TerrainPiece::new("R", vec![at(40, 0), at(40, 40), at(0, 40)], Tenths(10)).unwrap();
        assert_eq!(
            one_level(Tenths(10), at(20, 20), &[left.clone(), right.clone()]),
            Some(Tenths(10))
        );
        assert_eq!(one_level(Tenths(10), at(20, 20), &[left]), None);
    }

    #[test]
    fn climbs_per_leg() {
        let crate_ = crate_piece();
        let tall = block("Box", [(140, 80), (160, 80), (160, 120), (140, 120)], 20);
        let terrain = [crate_, tall];
        assert_eq!(
            leg_climb(ONE_METER, at(100, 100), at(130, 100), &terrain),
            10
        );
        assert_eq!(
            leg_climb(ONE_METER, at(100, 100), at(180, 100), &terrain),
            40
        );
        // From the crate onto the box and back down to the crate.
        assert_eq!(
            leg_climb(ONE_METER, at(130, 100), at(150, 100), &terrain),
            10
        );
        assert_eq!(
            leg_climb(ONE_METER, at(150, 100), at(130, 100), &terrain),
            10
        );
        // Jumping down costs the height.
        assert_eq!(
            leg_climb(ONE_METER, at(150, 100), at(180, 100), &terrain),
            20
        );
        assert_eq!(
            path_cost(
                ONE_METER,
                at(100, 100),
                &[at(130, 100), at(160, 100)],
                &terrain
            ),
            60 + 10 + 10
        );
        assert_eq!(path_cost(ONE_METER, at(100, 100), &[], &terrain), 0);
    }

    // The `i128` worst case: the largest positions, bases and outlines the
    // types allow.
    #[test]
    fn terrain_math_has_no_overflow_at_the_extremes() {
        let (min, max) = (i32::MIN, i32::MAX);
        let huge = block(
            "Huge",
            [(min, min), (max, min), (max, max), (min, max)],
            max,
        );
        let thin = TerrainPiece::new(
            "Thin",
            vec![at(min, min), at(max, max - 1), at(max, max)],
            Tenths(1),
        )
        .unwrap();
        let big = Tenths(max);
        assert!(passes_over(big, at(min, max), at(max, min), &huge));
        assert!(passes_over(Tenths(1), at(max, min), at(min, max), &thin));
        assert!(!passes_over(Tenths(1), at(max, min), at(max, min), &thin));
        assert_eq!(
            one_level(Tenths(1), at(0, 0), std::slice::from_ref(&huge)),
            Some(big)
        );
        assert_eq!(
            one_level(big, at(0, 0), std::slice::from_ref(&huge)),
            Some(big)
        );
        assert_eq!(
            one_level(big, at(max, 0), std::slice::from_ref(&huge)),
            None
        );
        assert_eq!(
            one_level(big, at(0, 0), &[huge.clone(), thin.clone()]),
            None
        );
        assert_eq!(one_level(big, at(0, 0), std::slice::from_ref(&thin)), None);
        assert_eq!(
            one_level(big, at(max, min), std::slice::from_ref(&thin)),
            Some(Tenths(0))
        );
        assert_eq!(
            leg_climb(Tenths(1), at(min, 0), at(max, 0), &[thin]),
            2 * i128::from(1)
        );
        let a = block("A", [(min, min), (0, min), (0, max), (min, max)], max);
        let b = block("B", [(0, min), (max, min), (max, max), (0, max)], max);
        assert_eq!(one_level(Tenths(max / 2), at(0, 0), &[a, b]), Some(big));
    }
}
