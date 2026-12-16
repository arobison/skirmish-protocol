# Tasks

## 1. Workspace setup

- [x] 1.1 Add a root Cargo workspace, `rust-toolchain.toml` (stable, edition 2024, `wasm32-unknown-unknown` target) and an empty `crates/rules` library with no dependencies; verify `cargo build` and `cargo build -p rules --target wasm32-unknown-unknown` both succeed
- [x] 1.2 Add a GitHub Actions workflow that runs `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` and the wasm32 build; verify it passes on the PR

## 2. Dice

- [x] 2.1 Add the `Dice` trait and a roll value that keeps both natural and modified values; verify with the test for scenario "Modified roll keeps its natural value"
- [x] 2.2 Add the scripted test dice source, which panics when its script runs out; verify with a test that scripted results come back in order and one that expects the panic
- [x] 2.3 Add the SplitMix64 seeded source with rejection sampling to d6; verify with tests for "Rolls stay in range", "Same seed, same rolls" and "Different seeds diverge"
- [x] 2.4 Add the chi-squared fairness test (60,000 rolls, fixed seed, critical value 15.086); verify it passes for "Faces are fair"

## 3. Attack inputs and validation

- [x] 3.1 Define the attack input types using glossary names (Accuracy, Power, Resilience, Armor, Penetration, Ward, Damage, Health) and the error type naming the bad input; verify with tests for "Accuracy out of range", "Negative Penetration" and "Target already destroyed", each asserting no dice were rolled

## 4. Hit and harm rolls

- [x] 4.1 Implement the hit roll with cover, high ground, extra modifiers, the +/-1 cap and natural 1 and 6 overrides; verify with one test per scenario under "Hit roll", "Cover penalizes the hit roll", "High ground improves the hit roll", "Hit and harm modifiers are capped" and both natural-roll requirements
- [x] 4.2 Implement the harm table with doubled-integer comparisons and the harm roll; verify with one test per "Harm roll" scenario, including Power 3 against Resilience 5

## 5. Saves and damage

- [x] 5.1 Implement the save target (Penetration worsens Armor, Ward as a floor) and the save roll (no modifiers, natural 1 fails, worse than 6+ fails); verify with one test per scenario under the four save requirements
- [x] 5.2 Implement damage allocation (damaged models first, least Health then unit order, excess lost, stop when the unit is destroyed); verify with tests for "Damage builds up on one model", "Damage goes to the damaged model first", "Undamaged unit loses its first model first", "Several damaged models", "Overkill on one model" and "Unit destroyed before all saves are rolled"

## 6. Full attack sequence

- [x] 6.1 Implement attack resolution in spec order (all hits, then harms, then saves one at a time), returning the roll log and totals; verify with tests for "Attack count", "Only hits roll to harm", "Only harms roll to save", "Log matches the dice" and "Totals agree with the log"
- [x] 6.2 Verify reproducibility end to end with the "Replay an attack" test (seed 42 twice gives identical results), and document the crate's public API in `crates/rules/README.md` with an example that `cargo test --doc` runs

## Workflow follow-up

- Run `/openspec-verify-change` and fix any gaps it reports.
- Run `/openspec-archive-change` on this branch, then merge the PR (one PR per change, merged only after archive).
