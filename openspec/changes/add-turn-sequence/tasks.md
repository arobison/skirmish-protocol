# Tasks

## 1. Match setup and first player

- [ ] 1.1 Add the `turn` module with players A and B, `UnitId`, units (owner, destroyed, activated this round), `MatchSettings` with `DEFAULT_ROUNDS = 5`, and `SetupError`; verify with tests for "Zero rounds" and "Player without units", each asserting no dice were rolled
- [ ] 1.2 Implement `Match::new`: validate, make the first-player roll with rerolls on ties, start round 1 and return its events; verify with tests for "Higher roll goes first", "Tie is rolled again" (scripted dice, exactly four rolls) and "Natural 6 against natural 1"

## 2. Orders, turns and activations

- [ ] 2.1 Add `Order`, `Event`, `OrderError` and the `Action` enum with the `cfg(any(test, feature = "test-support"))` test action (`Step`, `Destroy`) and per-unit test action budget; add the `test-support` feature to `crates/rules/Cargo.toml`; verify `cargo build -p rules --target wasm32-unknown-unknown` still builds without the feature
- [ ] 2.2 Implement the read-only queries `eligible_units` and `actions_for`; verify with tests for "Unit already activated this round", "Opponent's unit", "Destroyed before activating", "Eligible again next round" and "Repeated questions"
- [ ] 2.3 Implement `Match::apply` for `Act` and `EndActivation`, validating before any change; verify with tests for "Activating takes the turn", "Looking commits nothing", "Switching units mid-activation", "Player ends the activation", "No action left", "Unit destroyed during its activation", "Equal sides" and "Player B orders on player A's turn"
- [ ] 2.4 Implement `Pass`, automatic passes and the two-passes round end; verify with tests for "Passing takes the turn", "Passing mid-activation", "Pass, then activate later", "Uneven sides", "Both players pass at once", "Pass after an activation does not end the round" and "Last unit activates"

## 3. Rounds and match end

- [ ] 3.1 Implement round change with the alternating first player and the round-ended event; verify with tests for "Five-round alternation", "Alternation ignores how the round ended", "Report between rounds" and "Report before the match ends"
- [ ] 3.2 Implement match end after the last round and on elimination, and reject every order after the end; verify with tests for "Last round ends the match", "One-round match", "Both sides survive", "Last unit destroyed mid-round", "Both sides wiped out together" and "Pass after the end"

## 4. Random play, replay and docs

- [ ] 4.1 Add `crates/rules/tests/random_play.rs` (`required-features = ["test-support"]`) with the random-order player and the 2,000-match property test from design.md; add a `cargo test -p rules --features test-support` step and `--features test-support` clippy run to `.github/workflows/ci.yml`; verify both pass in CI
- [ ] 4.2 Add the "Replay a whole match" test (seed 42, recorded orders, identical events) and document the `turn` module's public API in `crates/rules/README.md` with an example that `cargo test --doc` runs; verify `cargo test -p rules` and `scripts/fitness/rules-crate-purity.sh` pass

## Workflow follow-up

- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR, then merge it (ADR 0008).
