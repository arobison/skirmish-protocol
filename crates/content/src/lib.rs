#![doc = include_str!("../README.md")]

use std::collections::BTreeMap;
use std::fmt;

use rules::army::{
    Army, InvalidStat, MAX_UNIT_MODELS, ModelProfile, Stat, UnitProfile, WeaponKind, WeaponProfile,
};
use rules::battlefield::{MIN_BASE, MIN_HEIGHT, MIN_MOVE, MIN_RANGE, Tenths};
use toml::{Table, Value};

mod map;

pub use map::parse_map;

/// One thing wrong with a faction or map file, and where it is.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Problem {
    /// The file name the caller passed in.
    pub file: String,
    /// Where in the file, from outermost to innermost: for example
    /// `unit "Line Squad"`, `model entry 2`. Empty for the top level.
    pub location: Vec<String>,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.file)?;
        if !self.location.is_empty() {
            write!(f, "{}: ", self.location.join(", "))?;
        }
        f.write_str(&self.message)
    }
}

impl std::error::Error for Problem {}

/// Reads one faction file into its army.
///
/// `file_name` is used only to label problems; the caller reads the file.
/// A file with any problem produces no army: every problem is returned
/// instead, or, if the file is not well-formed TOML, one problem naming the
/// line where it stops being readable.
pub fn parse_faction(file_name: &str, text: &str) -> Result<Army, Vec<Problem>> {
    let table = match text.parse::<Table>() {
        Ok(table) => table,
        Err(e) => return Err(vec![malformed(file_name, text, &e)]),
    };
    let mut walk = Walk {
        file: file_name,
        problems: Vec::new(),
    };
    let army = walk.faction(&table);
    match army {
        Some(army) if walk.problems.is_empty() => Ok(army),
        _ => Err(walk.problems),
    }
}

fn malformed(file: &str, text: &str, e: &toml::de::Error) -> Problem {
    let span = e.span().unwrap_or(0..0);
    let start = span.start.min(text.len());
    let line = text[..start].matches('\n').count() + 1;
    let mut message = e.message().to_owned();
    if let Some(found) = text.get(span).filter(|s| !s.trim().is_empty()) {
        message.push_str(&format!(" {:?}", found.trim()));
    }
    Problem {
        file: file.to_owned(),
        location: vec![format!("line {line}")],
        message: format!("the file is not readable here: {message}"),
    }
}

/// How far `value * 10` may be from a whole number and still count as one,
/// so that 0.1, 2.3 or 60.7, which floats can't hold exactly, are accepted.
const DECIMAL_TOLERANCE: f64 = 1e-9;

/// Converts a TOML number of meters to tenths of a meter. Floats are
/// allowed here, at the edge of the data; the rules crate sees only whole
/// tenths (ADR 0004, ADR 0016). The error completes "<what> ...".
fn meters_to_tenths(value: &Value) -> Result<Tenths, String> {
    let too_large = || "is too large".to_owned();
    match value {
        Value::Integer(n) => n
            .checked_mul(10)
            .and_then(|t| i32::try_from(t).ok())
            .map(Tenths)
            .ok_or_else(too_large),
        Value::Float(x) => {
            let scaled = x * 10.0;
            if !scaled.is_finite() {
                return Err(format!("{x} is not a length in meters"));
            }
            let whole = scaled.round();
            if (scaled - whole).abs() > DECIMAL_TOLERANCE {
                return Err(format!("{x} m has more than one decimal place"));
            }
            if whole < f64::from(i32::MIN) || whole > f64::from(i32::MAX) {
                return Err(too_large());
            }
            Ok(Tenths(whole as i32))
        }
        other => Err(format!("{other} is not a length in meters")),
    }
}

const FACTION_KEYS: &[&str] = &["name", "weapons", "units"];
const WEAPON_KEYS: &[&str] = &[
    "kind",
    "attacks",
    "accuracy",
    "power",
    "penetration",
    "damage",
    "range",
    "heavy",
];
const UNIT_KEYS: &[&str] = &["name", "models"];
const MODEL_KEYS: &[&str] = &[
    "count",
    "resilience",
    "armor",
    "ward",
    "health",
    "base",
    "move",
    "height",
    "weapons",
];

/// The fields of a weapon, in the order its constructor takes them.
const WEAPON_STATS: [(&str, Stat); 5] = [
    ("attacks", Stat::Attacks),
    ("accuracy", Stat::Accuracy),
    ("power", Stat::Power),
    ("penetration", Stat::Penetration),
    ("damage", Stat::Damage),
];

/// Walks a parsed faction file, collecting every problem.
struct Walk<'a> {
    file: &'a str,
    problems: Vec<Problem>,
}

impl Walk<'_> {
    fn problem(&mut self, location: &[String], message: impl Into<String>) {
        self.problems.push(Problem {
            file: self.file.to_owned(),
            location: location.to_vec(),
            message: message.into(),
        });
    }

    /// Reports every key of `table` not in `allowed`.
    fn unknown_keys(&mut self, location: &[String], table: &Table, allowed: &[&str]) {
        for key in table.keys().filter(|k| !allowed.contains(&k.as_str())) {
            self.problem(location, format!("unknown field {key:?}"));
        }
    }

    /// A table the format requires at `location`, or `None` after reporting
    /// what it is instead.
    fn as_table<'v>(&mut self, location: &[String], value: &'v Value) -> Option<&'v Table> {
        let table = value.as_table();
        if table.is_none() {
            self.problem(location, "must be a table of fields");
        }
        table
    }

    /// A list of tables, or `None` after reporting the problem.
    fn table_list<'v>(
        &mut self,
        location: &[String],
        what: &str,
        value: &'v Value,
    ) -> Option<Vec<&'v Table>> {
        let tables = value.as_array().and_then(|items| {
            items
                .iter()
                .map(Value::as_table)
                .collect::<Option<Vec<_>>>()
        });
        if tables.is_none() {
            self.problem(location, format!("{what} must be a list of tables"));
        }
        tables
    }

    /// A required text field.
    fn text(
        &mut self,
        location: &[String],
        table: &Table,
        key: &str,
        what: &str,
    ) -> Option<String> {
        match table.get(key) {
            None => {
                self.problem(location, format!("{what} is missing"));
                None
            }
            Some(Value::String(s)) => Some(s.clone()),
            Some(_) => {
                self.problem(location, format!("{what} must be text in quotes"));
                None
            }
        }
    }

    /// A whole number field checked against the range for `stat`. Missing
    /// gives `Ok(None)`; a bad value is reported and gives `Err(())`.
    fn number(
        &mut self,
        location: &[String],
        table: &Table,
        key: &str,
        stat: Stat,
    ) -> Result<Option<i32>, ()> {
        let Some(value) = table.get(key) else {
            return Ok(None);
        };
        let message = match value {
            Value::Integer(n) => match i32::try_from(*n) {
                Ok(n) => match stat.check(n) {
                    Ok(n) => return Ok(Some(n)),
                    Err(e) => e.to_string(),
                },
                Err(_) => format!("{stat} {n} is too large"),
            },
            Value::Float(x) => format!("{stat} {x} is not a whole number"),
            other => format!("{stat} {other} is not a whole number"),
        };
        self.problem(location, message);
        Err(())
    }

    /// A length in meters with at most one decimal place, at least `min`, or
    /// `None` after reporting the problem. `what` names it in problems.
    fn length(
        &mut self,
        location: &[String],
        what: &str,
        value: &Value,
        min: Tenths,
    ) -> Option<Tenths> {
        let tenths = match meters_to_tenths(value) {
            Ok(tenths) => tenths,
            Err(message) => {
                self.problem(location, format!("{what} {message}"));
                return None;
            }
        };
        if tenths < min {
            self.problem(location, format!("{what} {tenths} is below {min}"));
            return None;
        }
        Some(tenths)
    }

    /// A length field the format requires; see [`Walk::length`].
    fn length_field(
        &mut self,
        location: &[String],
        table: &Table,
        key: &str,
        what: &str,
        min: Tenths,
    ) -> Option<Tenths> {
        match table.get(key) {
            Some(value) => self.length(location, what, value, min),
            None => {
                self.problem(location, format!("{what} is missing"));
                None
            }
        }
    }

    /// A whole number field the format requires.
    fn required(
        &mut self,
        location: &[String],
        table: &Table,
        key: &str,
        stat: Stat,
    ) -> Option<i32> {
        match self.number(location, table, key, stat) {
            Ok(Some(n)) => Some(n),
            Ok(None) => {
                self.problem(location, format!("{stat} is missing"));
                None
            }
            Err(()) => None,
        }
    }

    fn faction(&mut self, top: &Table) -> Option<Army> {
        self.unknown_keys(&[], top, FACTION_KEYS);
        let name = self.text(&[], top, "name", "the faction's name");
        let weapons = self.weapons(top.get("weapons"));
        let army_location = ["army".to_owned()];
        let units = match top.get("units") {
            None => Some(Vec::new()),
            Some(value) => self.table_list(&army_location, "units", value),
        };
        let units = units?;
        if units.is_empty() {
            self.problem(&army_location, "the army has no units");
            return None;
        }
        let units: Vec<Option<UnitProfile>> = units
            .into_iter()
            .enumerate()
            .map(|(i, unit)| self.unit(i + 1, unit, &weapons))
            .collect();
        let units = units.into_iter().collect::<Option<Vec<_>>>()?;
        Army::new(name?, units).ok()
    }

    /// Every weapon the file defines, by name. A weapon with a problem maps
    /// to `None`, so models can still refer to it without a second problem.
    fn weapons(&mut self, value: Option<&Value>) -> BTreeMap<String, Option<WeaponProfile>> {
        let mut weapons = BTreeMap::new();
        let Some(value) = value else {
            return weapons;
        };
        let Some(table) = self.as_table(&["weapons".to_owned()], value) else {
            return weapons;
        };
        for (name, value) in table {
            let location = [format!("weapon {name:?}")];
            let weapon = self.as_table(&location, value).and_then(|fields| {
                self.unknown_keys(&location, fields, WEAPON_KEYS);
                let stats =
                    WEAPON_STATS.map(|(key, stat)| self.required(&location, fields, key, stat));
                let kind = self.weapon_kind(&location, fields);
                let range = kind.and_then(|kind| self.weapon_range(&location, fields, kind));
                let heavy = self.weapon_heavy(&location, fields);
                let [attacks, accuracy, power, penetration, damage] = stats;
                let weapon =
                    WeaponProfile::new(name, attacks?, accuracy?, power?, penetration?, damage?)
                        .map_err(|e| self.invalid(&location, e))
                        .ok()?
                        .with_kind(kind?)
                        .with_heavy(heavy?);
                match range? {
                    Some(range) => weapon
                        .with_range(range)
                        .map_err(|e| self.invalid(&location, e))
                        .ok(),
                    None => Some(weapon),
                }
            });
            weapons.insert(name.clone(), weapon);
        }
        weapons
    }

    /// A weapon's required kind, "close" or "ranged" (ADR 0018), or `None`
    /// after reporting the problem.
    fn weapon_kind(&mut self, location: &[String], fields: &Table) -> Option<WeaponKind> {
        match self.text(location, fields, "kind", "kind")?.as_str() {
            "close" => Some(WeaponKind::Close),
            "ranged" => Some(WeaponKind::Ranged),
            other => {
                self.problem(
                    location,
                    format!("kind {other:?} is not \"close\" or \"ranged\""),
                );
                None
            }
        }
    }

    /// A weapon's range: required for a ranged weapon, at least 0.1 m, and
    /// not allowed on a close-combat weapon (spec: `army-data`). `Some(None)`
    /// for a close-combat weapon, `None` after reporting a problem.
    fn weapon_range(
        &mut self,
        location: &[String],
        fields: &Table,
        kind: WeaponKind,
    ) -> Option<Option<Tenths>> {
        match (kind, fields.get("range")) {
            (WeaponKind::Ranged, _) => self
                .length_field(location, fields, "range", "range", MIN_RANGE)
                .map(Some),
            (WeaponKind::Close, None) => Some(None),
            (WeaponKind::Close, Some(value)) => {
                let shown = match meters_to_tenths(value) {
                    Ok(tenths) => tenths.to_string(),
                    Err(_) => value.to_string(),
                };
                self.problem(
                    location,
                    format!("range {shown} is not allowed: close-combat weapons have no range"),
                );
                None
            }
        }
    }

    /// Whether a weapon is heavy: `false` when the field is left out, or
    /// `None` after reporting a value that is not true or false.
    fn weapon_heavy(&mut self, location: &[String], fields: &Table) -> Option<bool> {
        match fields.get("heavy") {
            None => Some(false),
            Some(Value::Boolean(heavy)) => Some(*heavy),
            Some(other) => {
                self.problem(location, format!("heavy {other} is not true or false"));
                None
            }
        }
    }

    /// Reports an error from a profile constructor. The walk checks every
    /// value first, so this only happens if the two disagree.
    fn invalid(&mut self, location: &[String], e: InvalidStat) {
        self.problem(location, e.to_string());
    }

    fn unit(
        &mut self,
        position: usize,
        unit: &Table,
        weapons: &BTreeMap<String, Option<WeaponProfile>>,
    ) -> Option<UnitProfile> {
        let name = match unit.get("name") {
            Some(Value::String(name)) => Some(name.clone()),
            _ => None,
        };
        let location = vec![match &name {
            Some(name) => format!("unit {name:?}"),
            None => format!("unit {position}"),
        }];
        let name = self.text(&location, unit, "name", "the unit's name");
        self.unknown_keys(&location, unit, UNIT_KEYS);
        let entries = match unit.get("models") {
            None => Some(Vec::new()),
            Some(value) => self.table_list(&location, "models", value),
        }?;
        if entries.is_empty() {
            self.problem(&location, "the unit has no models");
            return None;
        }
        // The total is summed before any model is built, so a mistyped count
        // is reported without allocating its models.
        let mut total = Some(0u64);
        let mut built = Some(Vec::new());
        for (i, entry) in entries.into_iter().enumerate() {
            let mut entry_location = location.clone();
            entry_location.push(format!("model entry {}", i + 1));
            let (count, model) = self.model_entry(&entry_location, entry, weapons);
            total = total.zip(count).map(|(total, count)| total + count);
            built = built.zip(count.zip(model)).map(|(mut built, entry)| {
                built.push(entry);
                built
            });
        }
        if let Some(total) = total.filter(|&total| total > MAX_UNIT_MODELS as u64) {
            let message = match usize::try_from(total) {
                Ok(total) => InvalidStat::UnitTooLarge(total).to_string(),
                // Only reachable where usize is 32 bits, such as WebAssembly.
                Err(_) => format!("the unit has {total} models, more than {MAX_UNIT_MODELS}"),
            };
            self.problem(&location, message);
            return None;
        }
        let models = built?
            .into_iter()
            .flat_map(|(count, model)| std::iter::repeat_n(model, count as usize))
            .collect();
        UnitProfile::new(name?, models)
            .map_err(|e| self.invalid(&location, e))
            .ok()
    }

    /// One model entry: how many models it adds, and their profile. Each is
    /// `None` if it has a problem, so a bad stat does not hide the count.
    fn model_entry(
        &mut self,
        location: &[String],
        entry: &Table,
        weapons: &BTreeMap<String, Option<WeaponProfile>>,
    ) -> (Option<u64>, Option<ModelProfile>) {
        self.unknown_keys(location, entry, MODEL_KEYS);
        let count = self.number(location, entry, "count", Stat::Count);
        let resilience = self.required(location, entry, "resilience", Stat::Resilience);
        let armor = self.required(location, entry, "armor", Stat::Armor);
        let ward = self.number(location, entry, "ward", Stat::Ward);
        let health = self.required(location, entry, "health", Stat::Health);
        let base = self.length_field(location, entry, "base", "base", MIN_BASE);
        let move_distance = self.length_field(location, entry, "move", "Move", MIN_MOVE);
        let height = self.length_field(location, entry, "height", "Height", MIN_HEIGHT);
        let carried = self.carried(location, entry.get("weapons"), weapons);
        // Count is checked to be at least 1, so it always fits a u64.
        let count = count
            .ok()
            .and_then(|count| u64::try_from(count.unwrap_or(1)).ok());
        let model = (|| {
            ModelProfile::new(
                resilience?,
                armor?,
                ward.ok()?,
                health?,
                base?,
                move_distance?,
                height?,
                carried?,
            )
            .map_err(|e| self.invalid(location, e))
            .ok()
        })();
        (count, model)
    }

    /// The weapons a model entry carries, each looked up by name.
    fn carried(
        &mut self,
        location: &[String],
        value: Option<&Value>,
        weapons: &BTreeMap<String, Option<WeaponProfile>>,
    ) -> Option<Vec<WeaponProfile>> {
        let Some(value) = value else {
            return Some(Vec::new());
        };
        let names = value
            .as_array()
            .and_then(|items| items.iter().map(Value::as_str).collect::<Option<Vec<_>>>());
        let Some(names) = names else {
            self.problem(location, "weapons must be a list of weapon names in quotes");
            return None;
        };
        let mut carried = Some(Vec::new());
        for name in names {
            let weapon = match weapons.get(name) {
                Some(weapon) => weapon.clone(),
                None => {
                    self.problem(location, format!("no weapon named {name:?} is defined"));
                    None
                }
            };
            carried = carried.zip(weapon).map(|(mut list, weapon)| {
                list.push(weapon);
                list
            });
        }
        carried
    }
}
