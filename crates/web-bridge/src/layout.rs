//! The fixed row layout the page uses to deploy every unit until players
//! deploy by hand (change `add-battlefield-view`).
//!
//! Each unit's models stand in rows across the zone, starting from the zone
//! edge nearest the table edge and working inward. Models in a row are one
//! base apart (the larger of the two neighbours' bases, at most the spread
//! distance, so the unit stays in one group). Rows are centered across the
//! zone, a row that would be wider than the zone wraps, and each unit starts
//! its own row. The layout only proposes positions: every placement still
//! goes through `Order::Place`, which may refuse it.

use rules::battlefield::{Position, SPREAD_DISTANCE, Tenths, Zone};

/// Which way rows advance from the zone's starting edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    /// From the zone's low y edge upward.
    Up,
    /// From the zone's high y edge downward.
    Down,
}

/// Proposes positions for units placed one after another in `zone` on a
/// battlefield `depth` deep. `units` holds each unit's model bases, in
/// model order; the result holds each unit's positions in the same order.
pub fn rows(zone: Zone, depth: Tenths, units: &[Vec<Tenths>]) -> Vec<Vec<Position>> {
    // The zone edge nearest a table edge; ties go to the low edge.
    let below = zone.min.y.0;
    let above = depth.0 - zone.max.y.0;
    let (direction, mut edge) = if below <= above {
        (Direction::Up, zone.min.y.0)
    } else {
        (Direction::Down, zone.max.y.0)
    };
    let width = zone.max.x.0 - zone.min.x.0;

    let mut placed = Vec::with_capacity(units.len());
    for bases in units {
        // Whole-tenth radii, rounded up, so centers land on whole tenths and
        // rounding never makes bases overlap.
        let radii: Vec<i32> = bases.iter().map(|b| (b.0 + 1) / 2).collect();
        let gap = bases
            .iter()
            .map(|b| b.0)
            .max()
            .unwrap_or(0)
            .min(SPREAD_DISTANCE.0);

        let mut positions = Vec::with_capacity(bases.len());
        for row in split_rows(&radii, gap, width) {
            let row_width: i32 =
                row.iter().map(|&i| 2 * radii[i]).sum::<i32>() + gap * (row.len() as i32 - 1);
            let row_radius = row.iter().map(|&i| radii[i]).max().unwrap_or(0);
            let center_y = match direction {
                Direction::Up => edge + row_radius,
                Direction::Down => edge - row_radius,
            };
            let mut x = zone.min.x.0 + (width - row_width) / 2;
            for &i in &row {
                positions.push((i, Position::new(x + radii[i], center_y)));
                x += 2 * radii[i] + gap;
            }
            edge = match direction {
                Direction::Up => edge + 2 * row_radius,
                Direction::Down => edge - 2 * row_radius,
            };
        }
        positions.sort_by_key(|&(i, _)| i);
        placed.push(positions.into_iter().map(|(_, p)| p).collect());
    }
    placed
}

/// Splits models into rows no wider than `width`. Every row holds at least
/// one model, so a model wider than the zone gets a row of its own (and the
/// rules then refuse it).
fn split_rows(radii: &[i32], gap: i32, width: i32) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut used = 0;
    for (i, &r) in radii.iter().enumerate() {
        let needed = 2 * r;
        match rows.last_mut() {
            Some(row) if used + gap + needed <= width => {
                row.push(i);
                used += gap + needed;
            }
            _ => {
                rows.push(vec![i]);
                used = needed;
            }
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone(min: (i32, i32), max: (i32, i32)) -> Zone {
        Zone::new(
            Position::new(min.0 * 10, min.1 * 10),
            Position::new(max.0 * 10, max.1 * 10),
        )
    }

    #[test]
    fn rows_start_at_the_table_edge_and_center_across_the_zone() {
        let placed = rows(
            zone((0, 0), (60, 10)),
            Tenths::meters(44),
            &[vec![Tenths(10), Tenths(10)]],
        );
        // Two 1 m bases one base apart: 3 m wide, centered on x 30.
        assert_eq!(
            placed,
            vec![vec![Position::new(290, 5), Position::new(310, 5)]]
        );
    }

    #[test]
    fn a_zone_at_the_far_edge_fills_downward() {
        let placed = rows(
            zone((0, 34), (60, 44)),
            Tenths::meters(44),
            &[vec![Tenths(10)], vec![Tenths(16)]],
        );
        assert_eq!(
            placed,
            vec![vec![Position::new(300, 435)], vec![Position::new(300, 422)]]
        );
    }

    #[test]
    fn a_row_wider_than_the_zone_wraps() {
        let placed = rows(
            zone((0, 0), (5, 10)),
            Tenths::meters(44),
            &[vec![Tenths(10); 4]],
        );
        // 1 m bases 1 m apart: three fit in 5 m, the fourth starts a new row.
        assert_eq!(
            placed,
            vec![vec![
                Position::new(5, 5),
                Position::new(25, 5),
                Position::new(45, 5),
                Position::new(25, 15),
            ]]
        );
    }
}
