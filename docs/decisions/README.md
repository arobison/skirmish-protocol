# Architecture decision records

An ADR records one decision that spans changes: what was decided, why, and what it costs. Per-change choices stay in that change's `design.md`, which is archived with the change. A choice that later changes must keep obeying belongs here instead.

## When to write one

- A `design.md` makes a choice that later changes will have to follow (a crate boundary, a numeric rule, a protocol).
- A decision made in chat or review would otherwise live only in someone's memory.
- A later change wants to break an existing ADR. Write a new ADR that supersedes it; never edit the old one's decision.

## Format

Copy `template.md`. Keep each ADR under a page. Number them in order and never reuse a number.

Status is one of: Proposed, Accepted, Superseded by NNNN, Deprecated.

## Enforce what can be checked

If an ADR's rule can be checked by a machine, add a fitness check to CI and name the ADR in the check's failure message. The ADR's "Enforced by" line points back to the check. Rules nobody checks drift, and agents drift fastest.

## Index

| ADR | Decision | Status | Enforced by |
| --- | --- | --- | --- |
| [0001](0001-record-decisions-as-adrs.md) | Record cross-change decisions as ADRs | Accepted | Review |
| [0002](0002-rust-wasm-webgpu-stack.md) | Rust rules, WebAssembly in the browser, WebGPU rendering | Accepted | CI wasm32 build |
| [0003](0003-pure-rules-crate.md) | The rules crate is pure: no I/O, no dependencies | Accepted | `scripts/fitness/rules-crate-purity.sh` |
| [0004](0004-integer-only-rules-math.md) | Rules math is integer-only | Accepted | `scripts/fitness/rules-crate-purity.sh` |
| [0005](0005-injected-seeded-dice.md) | Dice are passed in, from an in-house SplitMix64 | Accepted | Rules crate tests |
| [0006](0006-server-authoritative-dice.md) | The server is authoritative and holds the dice seed | Accepted | Not yet (no server) |
| [0007](0007-d6-hit-harm-save-chain.md) | Keep the d6 hit, harm, save chain | Accepted | Specs |
| [0008](0008-two-prs-per-rules-change.md) | Two PRs per rules change | Accepted | Review |
| [0009](0009-auto-build-approved-specs.md) | Build approved specs automatically with a GitHub Action | Accepted | `.github/workflows/auto-build.yml` |
| [0010](0010-emulate-org-backlog-in-personal-account.md) | Issues are the backlog source of truth; a synced Project emulates org tooling | Accepted | Review, `ORG EMULATION` markers |
| [0011](0011-orders-in-events-out.md) | Change match state only through validated orders | Accepted | Review, random-order property test |
| [0012](0012-auto-build-stops-and-asks.md) | Auto-build stops and asks on judgment calls | Accepted | Auto-build prompts, review |
| [0013](0013-review-guardrails-in-ci.md) | Enforce review guardrails in CI: tiers, spec size, scenario tests, judges, pre-review, stale alarm, metrics | Accepted | `process-checks.yml`, `judge-check.yml`, `process-report.yml` |
| [0014](0014-faction-data-in-toml.md) | Write faction data in TOML and parse it outside the rules crate | Accepted | `scripts/fitness/rules-crate-purity.sh`, review |
| [0015](0015-auto-merge-clean-code-prs.md) | Auto-merge clean code PRs through an OpenSpec lifecycle action | Accepted | `openspec/config.yaml`, auto-build tool lists, required checks on `main` |
| [0016](0016-positions-and-distances.md) | Measure positions and distances in tenths of a meter, edge to edge, with exact integer checks | Accepted | `scripts/fitness/rules-crate-purity.sh`, review |
| [0017](0017-path-length-rounds-legs-up.md) | Round each straight leg of a path up to a tenth of a meter | Accepted | Path-length scenario tests |
| [0018](0018-weapon-kinds-and-reach.md) | Weapons are close-combat or ranged; reach is one 1 m distance | Accepted | Scenario tests in `add-close-combat` |
| [0019](0019-add-only-test-setup-edits.md) | Add-only setup edits to approved scenario tests pass the judge (amends 0013) | Accepted | `scripts/checks/lib.js`, `judge-check.yml` |
| [0020](0020-three-d-sight-with-five-lines.md) | Decide sight in 3D along five lines, with exact integer geometry | Accepted | `scripts/fitness/rules-crate-purity.sh`, review |
| [0021](0021-three-d-distance-and-per-leg-climbs.md) | Measure distances between bases in 3D; count one climb per path leg (amends 0016) | Accepted | `scripts/fitness/rules-crate-purity.sh`, review |
| [0021](0021-threejs-client-html-hud.md) | Browser client is TypeScript with three.js; HUD in HTML; rules only through one wasm-bindgen crate (amends 0002) | Proposed | Review |
| [0022](0022-auto-merge-when-checks-already-passed.md) | Auto-merge a clean code PR even when its checks already passed | Accepted | `openspec/config.yaml`, required checks on `main` |
| [0022](0022-attacks-one-at-a-time-against-a-picked-model.md) | Resolve attacks one at a time against a target model picked before the hit roll | Accepted | Scenario tests in `attack-resolution` |
| [0023](0023-shooting-builds-attacks-from-sight-and-range.md) | Shooting builds each attack from per-model sight and range | Accepted | Shooting scenario tests |
| [0024](0024-host-on-cloudflare-workers.md) | Host the page and match server on one Cloudflare Worker; a Durable Object per match; WebSockets; free plan only | Proposed | `.github/workflows/deploy.yml`, review |
| [0025](0025-browser-client-layout-and-tests.md) | Browser client in `web/`, a JSON snapshot bridge with generated types, client scenarios tested in Vitest | Proposed | Review; `scripts/checks` once the tooling PR lands |
| [0026](0026-orders-cross-the-bridge-and-previews-ask-the-rules.md) | Orders cross the bridge as JSON; plan previews come only from read-only rules queries | Proposed | Review, bridge tests |
