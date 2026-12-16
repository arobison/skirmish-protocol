# 0004. Keep rules math integer-only

- Status: Accepted
- Date: 2026-12-15
- Decided by: Austin
- Source: `add-attack-resolution` design.md (PR #2)
- Enforced by: `scripts/fitness/rules-crate-purity.sh` in the Fitness CI workflow

## Context

The server and the browser must compute bit-identical results from the same inputs and seed (see 0006). Floating-point results can differ across platforms and compiler settings. Rounding is also where rules bugs hide: the harm table's "at least double" and "half or less" thresholds go wrong with division.

## Decision

No `f32` or `f64` anywhere in `crates/rules`, tests included. Thresholds are written as integer comparisons, for example `Power >= 2 * Resilience` rather than `Power / Resilience >= 2.0`. Distances and geometry, when they arrive, use integer units (for example tenths of an inch, or fixed-point).

## Alternatives considered

- **Floats with deterministic settings:** rejected; it is hard to guarantee across native and wasm32 builds, and one slip causes a desync that only shows up online.
- **Floats in tests only:** rejected so the check stays one simple rule. The chi-squared fairness test already stays in integers by scaling the statistic.

## Consequences

Line of sight and movement will need fixed-point or integer geometry. That change should name its unit in its design.md and keep this ADR, or supersede it with a reason.
