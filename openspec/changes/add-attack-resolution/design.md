# Design

## Context

This is the first code in the repository (see proposal.md, Why). There is no board, UI or network yet, so the rules core runs headless and is exercised only by tests. The specs fix behavior; this document covers how that behavior is built and tested.

## Goals / Non-Goals

**Goals:**
- A rules core that is a pure function of its inputs and a dice source, so every spec scenario can become an automated test.
- Tests that pin each die result exactly, instead of relying on luck or on a particular seed.

**Non-Goals:**
- Choosing a random number algorithm for its quality beyond passing the fairness check below.
- Performance work. Attack sizes in this game are tens of dice, not millions.
- Browser bindings, the server, networking and rendering. Each comes in a later change.

## Decisions

### Tech stack: Rust, compiled to WebAssembly for the browser

The game runs in the browser (rendered with WebGPU) with online multiplayer. The rules are written in Rust so that one rules crate runs natively on the game server, where it is the authority, and as WebAssembly in the browser, where it predicts and displays results.

- A Cargo workspace at the repository root. This change adds one crate, `crates/rules`, a plain library with no I/O, no networking, no rendering and no `wasm-bindgen`.
- Later changes add the browser bindings (`wasm-bindgen`) and the server as separate crates that depend on `crates/rules`. The rules crate never depends on them.
- The toolchain is pinned with `rust-toolchain.toml` (stable, edition 2024, with the `wasm32-unknown-unknown` target). The rules crate must build for that target from day one, so nothing native-only creeps in.
- No third-party dependencies in `crates/rules`.

*Alternatives considered:* TypeScript for everything (rejected: the project owner chose Rust, and Rust gives stronger compile-time guarantees as the rules grow); Rust for the client only with a separate server language (rejected: two implementations of the rules would drift and desync).

### Integer-only rules math

All rules arithmetic uses integers. There are no floating-point numbers anywhere in `crates/rules`. That guarantees the native server and the WebAssembly client compute bit-identical results from the same inputs and seed.

### Dice are passed in, never global

Every rule that rolls dice receives a dice source as an argument (a `Dice` trait with one method that returns a d6 result). There are two implementations:
- **Seeded:** produces the reproducible sequence the `dice` spec requires.
- **Scripted (test only):** returns a fixed list of results in order, and panics with a clear message if asked for more rolls than it was given. An error is better than silently wrapping around, because running out means the test's assumptions about the roll count are wrong.

Scenarios such as "the hit die shows 3" are written as tests with a scripted source.

*Alternatives considered:* a global random generator re-seeded per test (rejected: hidden state, and a single extra roll anywhere shifts every later result); searching for a seed that happens to produce the wanted rolls (rejected: brittle and unreadable).

### Seeded generator

The seeded source is a small in-house generator (SplitMix64), about 15 lines, seeded with a `u64`. It turns raw output into a d6 by rejection sampling, which avoids the slight bias of a plain remainder. Owning the algorithm means a dependency upgrade can never change the sequence and break saved replays.

*Alternative considered:* the `rand` crate (rejected: its standard generator does not promise the same sequence across versions, and the crate is far more than we need).

### Fairness check for the seeded source

The `dice` spec's "faces are fair" scenario is tested with a chi-squared goodness-of-fit test over 60,000 rolls from a fixed seed. It fails if the statistic exceeds 15.086, the 1% critical value for 5 degrees of freedom, which is hard-coded so the test needs no statistics library. The seed is fixed so the test result never changes from run to run. The test only catches a broken generator, such as an off-by-one that never rolls a 6. It does not certify the quality of the randomness.

*Alternative considered:* fixed bounds such as "each face between 9,500 and 10,500" (rejected: the bounds are arbitrary and say nothing about the actual statistical risk).

### Harm table uses integer comparisons

"At least double" is `Power >= 2 * Resilience` and "half or less" is `2 * Power <= Resilience`. Comparing doubled integers avoids rounding, which is the bug the "Power 3 against Resilience 5" scenario exists to catch.

### Errors are values, and tests trace to scenarios

Invalid inputs return an error value that names the offending input. They do not panic. Each spec scenario gets one test, named after the scenario, so verify can map tests to scenarios one-to-one.

## Risks / Trade-offs

- [The roll log grows with every attack] → It is small for realistic attack sizes. Revisit if a later change resolves many attacks at once.
- [Online play: a client that knows the seed can predict every future roll] → The server holds the seed and only sends results. The seed can be revealed after the game for replays. This belongs to the networking change, but the dice design must not assume the client knows the seed.
- [Rust and WebAssembly iterate more slowly than TypeScript for UI work] → Only the rules crate is committed to Rust in this change. Whether the renderer and UI are also Rust (for example on `wgpu`) or TypeScript calling into WebAssembly is decided by the first rendering change.
- [Placeholder stat names may be renamed] → Names come from the glossary in `openspec/config.yaml`. Renaming before archive means a find and replace across the specs and this file.
