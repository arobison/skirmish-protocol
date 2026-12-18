# Design

## Context

`turn-sequence` ends a full-length match with no winner and reports each round end as the hook for scoring. `add-battlefield` (approved, code PR #43) gives every model a position, map files and ADR 0016's edge-to-edge measurement. This change adds objectives to map files and scores them at round end. See proposal.md for scope and the delta specs for behavior.

ADRs this design relies on: 0003 (pure rules crate), 0004 (integer-only math), 0005 (seeded dice: scoring rolls none), 0011 (orders in, events out), 0014 (TOML data parsed in `crates/content`), 0016 (positions and distances). No new ADR: objectives extend the map format additively and reuse ADR 0016's geometry; nothing here binds later changes beyond what the specs say.

## Goals / Non-Goals

**Goals:**
- Objectives in map files, checked like the rest of the map.
- Control and scoring computed inside the existing round-end step, with no new order.

**Non-Goals:**
- Sticky control, weighted objectives, control stats, tiebreaks.
- Any dependency on movement: tests place models directly through deployment or a test-only setup.

## Decisions

### Objectives are points with zero radius

- `Objective { name: String, at: Position }` in `crates/rules/src/battlefield.rs`; `Battlefield` gains `objectives: Vec<Objective>` (validated: at least one, unique names, on the board, edges included).
- "Within 3 m" of an objective is ADR 0016's edge-to-edge check with the objective as a base of radius 0: `dx² + dy² <= (30 + r)²` in tenths (doubled to half-tenths as in battlefield.rs). No new measuring code (ADR 0016).
- `CONTROL_RANGE: Tenths = 30` is a rules constant next to `SPREAD_DISTANCE`, as the spec names it.

Alternatives considered: objectives as circles with their own radius (adds a map value and a second distance rule with no gameplay need yet); control range per map (a balance knob nobody has asked for; easy to move into data later).

### Scoring in `end_round`

- `Match` gains `scores: [u32; 2]`. `end_round` pushes `RoundEnded`, then computes control for each objective, adds points, and pushes one `RoundScored { round, control: Vec<(ObjectiveId, Option<Player>)>, scores: [u32; 2] }`, then either starts the next round or ends the match.
- At the last round, `MatchResult { winner }` comes from comparing scores; `MatchResult` gains `scores: [u32; 2]` so the final event carries them.
- The elimination path (`elimination()`) is unchanged and skips scoring, matching "No scoring when a side is wiped out".
- `Match::new` without a battlefield (kept for turn-sequence unit tests) has no objectives: `RoundScored` reports an empty control list and 0 to 0, so those matches still end with no winner. The REMOVED requirement's test moves to the equal-scores case.

Alternatives considered: one event per objective (noisier log for no gain); scoring as a separate order (would let a player skip it; scoring is automatic).

### Map files

```toml
[[objectives]]
name = "Center"
at = [30, 22]
```

`parse_map` reports objective problems alongside the other map problems, in one pass, located by objective index and name. The `test-field.toml` fixture gains North, Center and South at (30, 8), (30, 22), (30, 36).

## Risks / Trade-offs

- [Built before #43 merges] -> this change needs the battlefield code. Merge the spec PR only after #43 merges, so auto-build builds on it.
- [Equal counts deny control] -> one model can stop a lone enemy model from scoring; intended, and playtests may revisit.
- [Model counting favors large units] -> a per-model control stat is a later MODIFIED rule if playtests show it.

## Open Questions

None. Decided in explore (Austin, 2026-12-18): control by most models within 3 m, decided only at round end (not sticky), and equal scores are a draw.
