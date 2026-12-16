# 0002. Write the rules in Rust, run them as WebAssembly in the browser, render with WebGPU

- Status: Accepted
- Date: 2026-12-15
- Decided by: Austin
- Source: `add-attack-resolution` design.md (PR #2)
- Enforced by: CI builds `crates/rules` for `wasm32-unknown-unknown`

## Context

The game runs in the browser with online multiplayer. The same rules must run on the server, which decides outcomes, and in the browser, which predicts and shows them. Two implementations of the rules would drift and cause desyncs.

## Decision

- The rules are one Rust crate, `crates/rules`, in a Cargo workspace. It runs natively on the server and as WebAssembly in the browser.
- The toolchain is pinned in `rust-toolchain.toml` (stable, edition 2024, `wasm32-unknown-unknown` target). The rules crate must build for that target on every commit.
- Rendering uses WebGPU. Whether the renderer and UI are Rust (for example `wgpu`) or TypeScript calling into WebAssembly is open; the first rendering change decides it with its own ADR.

## Alternatives considered

- **TypeScript everywhere:** rejected; the owner chose Rust, and Rust's compile-time checks scale better as the rules grow.
- **Rust client, different server language:** rejected; two rules implementations would drift.

## Consequences

UI iteration in Rust is slower than in TypeScript, which is why the UI stack is left open. Anything native-only (threads, file system, clocks) cannot enter the rules crate without breaking the wasm32 build.
