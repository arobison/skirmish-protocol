# Proposal

## Why

The page shows a battlefield, and #69 lets players give orders on it, but nobody can start a real match or tell who won. The armies are placed by a stand-in layout, every match uses the same dice seed, and the round, the turn, the scores and the result exist only inside the rules. This change wraps the board in a match: pick factions, see the first-player roll, deploy by hand, follow the round, turn and scores, and see who won and why.

Pillars served: 3 (learn it in one match: the page shows who holds each objective and why the match ended) and 5 (a match fits in one sitting: click-to-place deployment and a fixed 5 rounds).

## What Changes

- A setup screen: each player picks a starter faction, mirrors allowed, then Start. Every new match gets a new dice seed.
- The first-player roll on screen: both dice, every re-roll after a tie, and who places first.
- Deployment by hand, replacing the stand-in auto-placement: deployment zones drawn while players deploy; the player whose placement it is picks one of their unplaced units, clicks a spot, sees the unit in formation as a preview (marked refused, with the reason, if the rules would refuse it), can move single models of the preview by clicking one and then a spot, and confirms.
- A match bar: round out of round count, whose turn or placement it is, and both scores.
- Live objective control: each objective shows who would control it if the round ended now, with both model counts. Scoring still happens only at round end.
- A round summary after each scored round: who controlled each objective and what each player scored.
- An end screen: the winner or no winner, the reason (score, wipeout, both wiped out), both final scores, and New match.
- Play is hot-seat: both players share one page and act on their turns (#15 brings online play).

Out of scope:

- Orders in a round: activating, moving, shooting, charging, fighting, End activation, Pass (#69).
- Online play by link (#15), playing against the AI (#18), a server-held seed (#14).
- Undoing a confirmed placement (the rules make placement final), turning a formation, dragging models.
- Choosing the map or the round count; there is one map, and 5 rounds is the rules' default.
- Odds and the roll log (#17); conceding or restarting mid-match (reloading the page starts over).

## Capabilities

### New Capabilities

- `match-flow`: starting a match from the page, deployment by hand, the round, turn and score display, live objective control, the round summary and the end screen.

### Modified Capabilities

- `battlefield-view`: REMOVES "The page starts a match from the starter files" (the stand-in auto-placement); deployment by hand in `match-flow` replaces it.

## Impact

- `crates/web-bridge`: a session started from two faction picks and a seed, with no auto-placement; snapshot fields for phase, round, round count, placing player, unplaced units, scores, live control, last scoring and the result with its reason. Builds on #69's `MatchSession`, `applyOrder`, `checkOrder` and `MatchStore`, so this code builds after #69's.
- `crates/rules`: a read-only query for how many models of each player count toward each objective now (the count scoring already uses). No rules behavior changes.
- `web/`: setup screen, roll banner, deployment panel and preview, match bar, objective labels, round summary, end screen.
- Tier 1: new behavior; no new public interface beyond fields on the ADR 0025 snapshot, no new ADR.
- Refs #70.
