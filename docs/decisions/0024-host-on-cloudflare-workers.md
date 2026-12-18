# 0024. Host the game and match server on Cloudflare Workers

- Status: Proposed
- Date: 2026-12-18
- Decided by: Austin (host chosen in explore of #71 on 2026-12-18; merging the `add-hosted-build` spec PR accepts it, per ADR 0008)
- Source: `add-hosted-build` design.md
- Enforced by: `.github/workflows/deploy.yml` (deploys only after build and tests pass, then checks the live build); review

## Context

Playtesters need one public link (#71). Online play needs a server that runs the rules and holds each match's seed (ADR 0006). The rules crate is pure and already builds for `wasm32-unknown-unknown` (ADR 0002, 0003). The game is turn-based 1v1: players spend most of a match thinking, so a match connection is idle most of the time, and latency of tens of milliseconds doesn't matter. The owner already has a Cloudflare account. The netcode spike (#14) hasn't run yet and needs to know the host's limits.

## Decision

- The page and the match server are one Cloudflare Worker: the client build is its static assets, and Rust code (the `worker` crate, compiled to wasm32) answers `/api/*`. One deploy ships both, so they never run different commits.
- From online play (#15) on, each match is one Durable Object that holds the match state and its seed. Clients connect with WebSockets using the hibernation API, so idle matches cost nothing.
- Transport is WebSockets. No UDP or WebTransport: Workers don't accept them, and a turn-based game doesn't need them.
- Server code runs in the Workers runtime: no threads, no tokio, no native file system. The rules crate already meets that.
- Only commits on `main` whose build and tests pass are deployed, by `.github/workflows/deploy.yml`, to the default `workers.dev` URL. A failed build leaves the previous deploy live. After each deploy the workflow checks that the live version request answers the new build.
- Workers Free plan only. When a free limit is hit, requests fail until the daily reset; nothing is billed. Why: no surprise spend during playtests. Moving to the paid plan ($5 a month minimum) needs the owner and an amendment to this ADR.
- Only the owner creates accounts, API tokens and secrets, and turns deploys on (repo variable `DEPLOY_ENABLED`). Agents never do.

## Alternatives considered

- **Fly.io container:** a native Rust server with any runtime and transport, so #14 stays fully open. But no free plan (about $2 to $5 a month), a new account, and matches must be routed to the machine holding them, which Durable Objects do for free.
- **Client on GitHub Pages, server later:** free and no account, but the server question just moves to #15, and the page and server could drift apart.
- **A VPS or Kubernetes:** full control, but patching and uptime become our job for a two-player game.

## Consequences

- The netcode spike (#14) starts from Rust in a Durable Object over WebSockets. Its remaining questions are the message protocol, reconnects and ordering.
- A free-plan limit (100,000 requests a day, Durable Object duration and storage limits) caps playtests. Hibernation keeps idle matches cheap; check usage before a large playtest.
- Server crates must build for wasm32 and stay free of native-only dependencies.
- Revisit if playtests need a paid plan, real-time features, or a region the free plan serves badly.
