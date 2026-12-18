# Proposal

## Why

Today a match that lasts all its rounds ends with no winner; only wiping out a side decides it. The first playable needs a way to win that rewards position over a whole match, and that keeps a match from dragging into a slow grind of attrition.

Pillars served: 5 (a match fits in one sitting: a fixed round count with a clear winner at the end, so neither player needs to hunt down every last unit) and 2 (position shifts the odds: standing near objectives at round end is what wins).

## What Changes

- A map file lists one or more objectives: named points on the battlefield.
- A player controls an objective when they have more models within the control range (3 m) of it than the other player. Equal counts, including none, mean nobody controls it.
- Control is worked out only at the end of each round, from where models stand then.
- At the end of every round, each player scores 1 point for each objective they control. The match reports each objective's controller and both scores.
- **BREAKING (turn-sequence):** when the last round ends and both sides still have units, the player with the higher score wins. Equal scores end the match with no winner. This replaces "Match end without a winner".
- Wiping out a side still ends the match at once, and that side loses, whatever the score.

Out of scope, each for a later change:

- Control that stays after a player's models leave (sticky control).
- Objectives worth different points, scenario or secret objectives, or scoring for destroying units.
- A per-model control stat in faction data.
- Tiebreaks for equal scores.
- How objectives and scores look on screen (#17).

## Capabilities

### New Capabilities

- `objectives`: objectives in map files, control at round end, and scoring.

### Modified Capabilities

- `turn-sequence`: the match ends with the higher score winning, instead of no winner.

## Impact

- `crates/content`: map files gain an `objectives` list.
- `crates/rules`: objectives on the battlefield, a control check using ADR 0016's shared edge-to-edge measurement, scoring at round end, and scores in the match result and events (ADR 0011).
- Glossary gains Objective, Control range and Score.
- Depends on `add-battlefield` (positions, map files). It does not depend on movement: scoring reads where models stand, however they got there.
- Refs #16.
