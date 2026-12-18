//! Map files: the battlefield's size, deployment zones and objectives
//! (specs: `battlefield`, `objectives`).

use rules::battlefield::{
    Battlefield, InvalidTerrain, MIN_BATTLEFIELD_SIZE, MIN_TERRAIN_HEIGHT, Objective, Position,
    Tenths, TerrainPiece, Zone,
};
use rules::turn::Player;
use toml::{Table, Value};

use crate::{Problem, Walk, malformed};

const MAP_KEYS: &[&str] = &["name", "width", "depth", "zones", "objectives", "terrain"];
const ZONES_KEYS: &[&str] = &["a", "b"];
const ZONE_KEYS: &[&str] = &["min", "max"];
const OBJECTIVE_KEYS: &[&str] = &["name", "at"];
const TERRAIN_KEYS: &[&str] = &["name", "corners", "height"];

/// Reads one map file into its battlefield.
///
/// Works like [`crate::parse_faction`]: `file_name` only labels problems,
/// and a file with any problem produces no battlefield but every problem
/// it has, or one problem naming the line where it stops being readable.
pub fn parse_map(file_name: &str, text: &str) -> Result<Battlefield, Vec<Problem>> {
    let table = match text.parse::<Table>() {
        Ok(table) => table,
        Err(e) => return Err(vec![malformed(file_name, text, &e)]),
    };
    let mut walk = Walk {
        file: file_name,
        problems: Vec::new(),
    };
    let battlefield = walk.map(&table);
    match battlefield {
        Some(battlefield) if walk.problems.is_empty() => Ok(battlefield),
        _ => Err(walk.problems),
    }
}

/// How a zone is named in problems.
fn zone_name(player: Player) -> String {
    match player {
        Player::A => "zone a (player A)".to_owned(),
        Player::B => "zone b (player B)".to_owned(),
    }
}

impl Walk<'_> {
    fn map(&mut self, top: &Table) -> Option<Battlefield> {
        let explained = self.unknown_keys_suggesting(&[], top, MAP_KEYS);
        let name = if explained.contains(&"name") {
            None
        } else {
            self.text(&[], top, "name", "the map's name")
        };
        let size = |walk: &mut Self, key: &'static str| {
            if explained.contains(&key) {
                None
            } else {
                walk.length_field(&[], top, key, key, MIN_BATTLEFIELD_SIZE)
            }
        };
        let width = size(self, "width");
        let depth = size(self, "depth");
        let zones = self.zones(top.get("zones"), explained.contains(&"zones"), width, depth);
        let objectives = self.objectives(
            top.get("objectives"),
            explained.contains(&"objectives"),
            width,
            depth,
        );
        let terrain = self.terrain(
            top.get("terrain"),
            explained.contains(&"terrain"),
            width,
            depth,
        );
        let [zone_a, zone_b] = zones;
        let (zone_a, zone_b) = (zone_a?, zone_b?);
        if zone_a.overlaps(&zone_b) {
            self.problem(
                &["zones".to_owned()],
                format!(
                    "{} and {} overlap",
                    zone_name(Player::A),
                    zone_name(Player::B)
                ),
            );
            return None;
        }
        let objectives = objectives?;
        let terrain = terrain?;
        Battlefield::new(name?, width?, depth?, zone_a, zone_b)
            .and_then(|field| field.with_objectives(objectives))
            .and_then(|field| field.with_terrain(terrain))
            .map_err(|e| self.problem(&[], e.to_string()))
            .ok()
    }

    /// Every terrain piece, or `None` if any has a problem. A map may list
    /// none. `explained` is true when a misspelled key already accounts for
    /// the whole list being missing.
    fn terrain(
        &mut self,
        value: Option<&Value>,
        explained: bool,
        width: Option<Tenths>,
        depth: Option<Tenths>,
    ) -> Option<Vec<TerrainPiece>> {
        let tables = match value {
            None if explained => return None,
            None => Vec::new(),
            Some(value) => self.table_list(&["terrain".to_owned()], "terrain", value)?,
        };
        let mut pieces = Some(Vec::new());
        for (i, fields) in tables.into_iter().enumerate() {
            let piece = self.terrain_piece(i + 1, fields, width, depth);
            pieces = pieces.zip(piece).map(|(mut list, piece)| {
                list.push(piece);
                list
            });
        }
        pieces
    }

    /// One terrain piece, numbered from 1 in problems.
    fn terrain_piece(
        &mut self,
        number: usize,
        fields: &Table,
        width: Option<Tenths>,
        depth: Option<Tenths>,
    ) -> Option<TerrainPiece> {
        let location = [match fields.get("name") {
            Some(Value::String(name)) => format!("terrain piece {number} {name:?}"),
            _ => format!("terrain piece {number}"),
        }];
        let explained = self.unknown_keys_suggesting(&location, fields, TERRAIN_KEYS);
        let name = if explained.contains(&"name") {
            None
        } else {
            self.text(&location, fields, "name", "the terrain piece's name")
        };
        let corners = match fields.get("corners") {
            None if explained.contains(&"corners") => None,
            None => {
                self.problem(&location, "corners is missing");
                None
            }
            Some(value) => self.outline(&location, value, width, depth),
        };
        let height = if explained.contains(&"height") {
            None
        } else {
            self.length_field(&location, fields, "height", "height", MIN_TERRAIN_HEIGHT)
        };
        TerrainPiece::new(name?, corners?, height?)
            .map_err(|e| self.problem(&location, e.to_string()))
            .ok()
    }

    /// A terrain piece's corners, or `None` after reporting a problem with
    /// them: a corner that is not a length pair, fewer than 3 corners, an
    /// outline that is not convex, or a corner off the battlefield.
    fn outline(
        &mut self,
        location: &[String],
        value: &Value,
        width: Option<Tenths>,
        depth: Option<Tenths>,
    ) -> Option<Vec<Position>> {
        let Some(items) = value.as_array() else {
            self.problem(location, "corners must be a list of corners [x, y]");
            return None;
        };
        let mut corners = Some(Vec::new());
        for (i, item) in items.iter().enumerate() {
            let corner = self.point(location, &format!("corner {}", i + 1), item);
            corners = corners.zip(corner).map(|(mut list, corner)| {
                list.push(corner);
                list
            });
        }
        let corners = corners?;
        // Checked here, with any height, so the outline's problem is
        // reported even when the height has one too.
        if let Err(e) = TerrainPiece::new("", corners.clone(), MIN_TERRAIN_HEIGHT) {
            match e {
                InvalidTerrain::TooFewCorners(_) | InvalidTerrain::NotConvex => {
                    self.problem(location, e.to_string());
                    return None;
                }
                InvalidTerrain::TooLow(_) => {}
            }
        }
        if let (Some(width), Some(depth)) = (width, depth) {
            let origin = Tenths(0);
            let outside = corners
                .iter()
                .find(|c| c.x < origin || c.y < origin || c.x > width || c.y > depth);
            if let Some(corner) = outside {
                self.problem(
                    location,
                    format!(
                        "the corner at {corner} lies outside the battlefield; the battlefield is {width} by {depth}"
                    ),
                );
                return None;
            }
        }
        Some(corners)
    }

    /// Every objective, or `None` if any has a problem or there are none.
    /// `explained` is true when a misspelled key already accounts for the
    /// whole list being missing.
    fn objectives(
        &mut self,
        value: Option<&Value>,
        explained: bool,
        width: Option<Tenths>,
        depth: Option<Tenths>,
    ) -> Option<Vec<Objective>> {
        let list_location = ["objectives".to_owned()];
        let tables = match value {
            None if explained => return None,
            None => Vec::new(),
            Some(value) => self.table_list(&list_location, "objectives", value)?,
        };
        if tables.is_empty() {
            self.problem(&list_location, "the map has no objectives");
            return None;
        }
        let mut objectives = Some(Vec::new());
        let mut names: Vec<&str> = Vec::new();
        for (i, fields) in tables.into_iter().enumerate() {
            let objective = self.objective(i + 1, fields, &names, width, depth);
            if let Some(Value::String(name)) = fields.get("name") {
                names.push(name);
            }
            objectives = objectives.zip(objective).map(|(mut list, objective)| {
                list.push(objective);
                list
            });
        }
        objectives
    }

    /// One objective, numbered from 1 in problems. `earlier` holds the
    /// names of the objectives listed before it.
    fn objective(
        &mut self,
        number: usize,
        fields: &Table,
        earlier: &[&str],
        width: Option<Tenths>,
        depth: Option<Tenths>,
    ) -> Option<Objective> {
        let location = [match fields.get("name") {
            Some(Value::String(name)) => format!("objective {number} {name:?}"),
            _ => format!("objective {number}"),
        }];
        let explained = self.unknown_keys_suggesting(&location, fields, OBJECTIVE_KEYS);
        let name = if explained.contains(&"name") {
            None
        } else {
            self.text(&location, fields, "name", "the objective's name")
        };
        let mut duplicate = false;
        if let Some(name) = name.as_deref().filter(|n| earlier.contains(n)) {
            duplicate = true;
            self.problem(
                &location,
                format!("another objective is already named {name:?}; each name must differ"),
            );
        }
        let at = match fields.get("at") {
            None if explained.contains(&"at") => None,
            None => {
                self.problem(&location, "at is missing");
                None
            }
            Some(value) => self.point(&location, "at", value),
        }?;
        if let (Some(width), Some(depth)) = (width, depth) {
            let origin = Tenths(0);
            if at.x < origin || at.y < origin || at.x > width || at.y > depth {
                self.problem(
                    &location,
                    format!(
                        "the objective at {at} lies outside the battlefield; the battlefield is {width} by {depth}"
                    ),
                );
                return None;
            }
        }
        if duplicate {
            return None;
        }
        Some(Objective::new(name?, at))
    }

    /// Both zones, each `None` if it has a problem. `explained` is true when
    /// a misspelled key already accounts for the whole table being missing.
    fn zones(
        &mut self,
        value: Option<&Value>,
        explained: bool,
        width: Option<Tenths>,
        depth: Option<Tenths>,
    ) -> [Option<Zone>; 2] {
        let empty = Table::new();
        let table = match value {
            None if explained => return [None, None],
            None => &empty,
            Some(value) => match self.as_table(&["zones".to_owned()], value) {
                Some(table) => table,
                None => return [None, None],
            },
        };
        let explained = self.unknown_keys_suggesting(&["zones".to_owned()], table, ZONES_KEYS);
        [(Player::A, "a"), (Player::B, "b")].map(|(player, key)| {
            let location = [zone_name(player)];
            match table.get(key) {
                None if explained.contains(&key) => None,
                None => {
                    self.problem(&location, "the zone is missing");
                    None
                }
                Some(value) => self.zone(&location, value, width, depth),
            }
        })
    }

    fn zone(
        &mut self,
        location: &[String],
        value: &Value,
        width: Option<Tenths>,
        depth: Option<Tenths>,
    ) -> Option<Zone> {
        let fields = self.as_table(location, value)?;
        let explained = self.unknown_keys_suggesting(location, fields, ZONE_KEYS);
        let [min, max] = ["min", "max"].map(|key| match fields.get(key) {
            None if explained.contains(&key) => None,
            None => {
                self.problem(location, format!("{key} is missing"));
                None
            }
            Some(value) => self.point(location, key, value),
        });
        let zone = Zone::new(min?, max?);
        if !zone.has_area() {
            self.problem(
                location,
                "the zone has no area: max must be above and right of min",
            );
            return None;
        }
        if let (Some(width), Some(depth)) = (width, depth) {
            let origin = Tenths(0);
            if zone.min.x < origin
                || zone.min.y < origin
                || zone.max.x > width
                || zone.max.y > depth
            {
                self.problem(
                    location,
                    format!(
                        "the zone {zone} reaches past the battlefield edge; the battlefield is {width} by {depth}"
                    ),
                );
                return None;
            }
        }
        Some(zone)
    }

    /// A corner given as `[x, y]` in meters.
    fn point(&mut self, location: &[String], key: &str, value: &Value) -> Option<Position> {
        let pair = value.as_array().filter(|items| items.len() == 2);
        let Some(pair) = pair else {
            self.problem(location, format!("{key} must be a pair of lengths [x, y]"));
            return None;
        };
        let x = self.length(location, &format!("{key} x"), &pair[0], Tenths(i32::MIN));
        let y = self.length(location, &format!("{key} y"), &pair[1], Tenths(i32::MIN));
        Some(Position { x: x?, y: y? })
    }

    /// Reports every key of `table` not in `allowed`, like
    /// [`Walk::unknown_keys`]. An unknown key that is a likely misspelling
    /// of a missing allowed key is reported as one problem suggesting it;
    /// the allowed keys it accounts for are returned, so the caller does not
    /// also report them as missing.
    fn unknown_keys_suggesting(
        &mut self,
        location: &[String],
        table: &Table,
        allowed: &[&'static str],
    ) -> Vec<&'static str> {
        let mut explained = Vec::new();
        for key in table.keys().filter(|k| !allowed.contains(&k.as_str())) {
            let suggestion = allowed.iter().copied().find(|a| {
                !table.contains_key(*a) && !explained.contains(a) && likely_misspelling(key, a)
            });
            match suggestion {
                Some(meant) => {
                    explained.push(meant);
                    self.problem(
                        location,
                        format!("unknown field {key:?}; did you mean {meant:?}?"),
                    );
                }
                None => self.problem(location, format!("unknown field {key:?}")),
            }
        }
        explained
    }
}

/// Whether `typed` is at most two single-letter edits (insert, delete,
/// change, or swap two neighbors) from `meant`.
fn likely_misspelling(typed: &str, meant: &str) -> bool {
    let a: Vec<char> = typed.chars().collect();
    let b: Vec<char> = meant.chars().collect();
    // Optimal string alignment distance.
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = best;
        }
    }
    d[a.len()][b.len()] <= 2
}

#[cfg(test)]
mod tests {
    use super::likely_misspelling;

    #[test]
    fn misspellings() {
        assert!(likely_misspelling("widht", "width"));
        assert!(likely_misspelling("dept", "depth"));
        assert!(likely_misspelling("zone", "zones"));
        assert!(!likely_misspelling("colour", "width"));
        assert!(!likely_misspelling("terrain", "name"));
    }
}
