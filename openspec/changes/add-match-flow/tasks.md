# Tasks

Builds after `add-order-input` (#69): uses its `MatchSession`, `applyOrder`, `checkOrder` and `MatchStore`. Stop and ask if they are missing.

## 1. Rules and bridge

- [x] 1.1 Add read-only `Match::objective_counts()` in `crates/rules`; verify its counts equal the ones round-end scoring uses on a fixture
- [x] 1.2 `MatchSession.start` with faction files and a seed, stopping at deployment; `loadFiles` for problems at page open; delete `layout.rs` and the removed scenarios' tests; verify "A rejected file shows its problems" still passes
- [x] 1.3 Snapshot fields `phase`, `round`, `roundCount`, `placing`, `unplaced`, `zones`, `scores`, `control`, `lastScoring`, `firstPlayerRolls`, `result`; regenerate `bridge-types.ts`; verify with Rust tests for each reason ("Won on score", "Draw on score", "Wipeout", "Wipeout beats a higher score", "Both sides wiped out")

## 2. Setup and roll

- [ ] 2.1 Setup screen with faction picks, Start, seed source and New match; verify with "Page opens on setup", "Default picks", "Mirror match", "Swapped factions", "Round count shown", "New match after a finished one" and "Play again"
- [ ] 2.2 First-player roll banner; verify with "Higher roll" and "Tie rolled again"

## 3. Deployment

- [ ] 3.1 Draw zones while deploying; verify with "Zones while deploying" and "Zones gone after deployment"
- [ ] 3.2 Deploy panel and unit pick; verify with "First placement", "Placed unit leaves the list" and "Pick the third unit"
- [ ] 3.3 `formation.ts` and the click preview; verify with "Five-model row", "Seven models make two rows", "Player B's front row faces south" and "Clicking again moves the preview"
- [ ] 3.4 Move single previewed models; verify with "Nudge one model off a crate", "Nudged preview is checked again" and "New spot resets nudged models"
- [ ] 3.5 Refused preview, Place/Enter and Escape; verify with "Front row over the zone line", "Preview on a crate", "Valid preview", "Confirm a valid preview", "Confirm with no preview", "Confirm a refused preview" and "Cancel a preview"

## 4. During and after the match

- [ ] 4.1 Match bar; verify with "Third round", "Player B's turn", "Turn moves on after an automatic pass", "Scores before any scoring" and "Scores after round 1"
- [ ] 4.2 Live objective labels; verify with "Three against two", "Equal counts" and "Move onto an objective"
- [ ] 4.3 Round summary; verify with "Split control in round 1", "Nothing held" and "No summary after a wipeout"
- [ ] 4.4 End screen; verify every end-screen scenario in the page and "Final scores after a wipeout"
- [ ] 4.5 Update `web/README.md`; verify cargo test, clippy, `npm test`, `npm run build` and the fitness check pass

## Workflow follow-up

- Manual WebGPU check before archive (Austin, via a private artifact).
- Verify with `/openspec-verify-change`, then archive on the code PR (ADR 0008).
