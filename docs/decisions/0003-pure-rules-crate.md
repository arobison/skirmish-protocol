# 0003. Keep the rules crate pure: no I/O and no dependencies

- Status: Accepted
- Date: 2026-12-15
- Decided by: Austin
- Source: `add-attack-resolution` design.md (PR #2)
- Enforced by: `scripts/fitness/rules-crate-purity.sh` in the Fitness CI workflow

## Context

`crates/rules` is the authority on what happens in a game. If it reads clocks, files, the network or global state, the server and the browser can compute different results from the same inputs, and tests stop being exact. Every third-party dependency is also a way for behavior to change on an upgrade.

## Decision

- `crates/rules` has no `[dependencies]` and no `[build-dependencies]`. Test-only `[dev-dependencies]` are allowed.
- Its source does not use `std::fs`, `std::net`, `std::time`, `std::thread`, `std::env`, `std::process` or `std::io`.
- Its output depends only on its arguments, including the dice source it is given (see 0005).
- Browser bindings (`wasm-bindgen`), the server and rendering live in other crates that depend on `crates/rules`, never the reverse.

## Alternatives considered

- **Allow small, well-known crates (for example `rand`, `serde`):** rejected for now. `rand` does not promise a stable sequence across versions (see 0005). `serde` can be added in a wrapper crate when saving games needs it; if it must enter `crates/rules`, write an ADR that supersedes this one.

## Consequences

Some code that a crate would give for free is written by hand (the dice generator, about 15 lines). The rules can be tested headless and exactly, and they run the same on server and browser.
