# Design

## Context

ADR 0014: faction files are TOML, parsed in `crates/content` with no I/O, and every problem in a file is reported. `crates/rules` owns the model types and their limits; the parser only maps file values onto them.

## Decisions

- **The limit lives in the rules crate.** `pub const MAX_UNIT_MODELS: usize = 20` in `crates/rules/src/army.rs`, and `UnitProfile::new` returns a new `InvalidStat::UnitTooLarge(usize)` past it. Why: a unit built in code (tests, the future server) obeys the same rule as one loaded from a file.
- **The parser checks the total before building.** It sums each entry's count (as `u64`, with counts already checked to be at least 1) and reports `unit "<name>": the unit has <n> models, more than 20` without calling `repeat_n`. Why: building first would allocate two billion models for a typo.
- **One problem per oversized unit,** located at the unit, not at an entry, because no single entry is wrong.
- **Wording:** `the unit has 21 models, more than 20`, matching the existing "Health 0 is below 1" style of naming the value and the limit.

## Testing

Scenario tests in `crates/content/tests/faction_files.rs`, named after each scenario (ADR 0013), built on the existing `SMALL` unit text. A unit test in `crates/rules/src/army.rs` checks `UnitProfile::new` at 20 and 21.

## Risks

- 20 is a guess until playtests; changing it is a MODIFIED requirement plus the constant.
