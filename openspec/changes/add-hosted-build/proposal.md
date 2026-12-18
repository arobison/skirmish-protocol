# Proposal

## Why

Playtesters should open one link and play, without installing anything. Online play (#15) also needs somewhere to run the match server, and the netcode spike (#14) needs to know that host's limits before it picks a transport.

Pillar served: 4 (fair online play). The server that decides outcomes and holds the seed (ADR 0006) needs a home, and the page and server must always run the same rules.

## What Changes

- Every commit on `main` that builds and passes its checks goes live at one public URL on Cloudflare (`*.workers.dev`), with the browser page and the match server deployed together.
- The page shows the game's name and the build it was made from (a short commit id), so a playtester can say which build they saw.
- The match server answers a version request with the same build.
- A commit whose build or checks fail never replaces the live build.
- The browser client from `add-battlefield-view` (#68, `web/`, ADR 0025) is what gets deployed; this change adds the build id to its page.
- New ADR 0024: hosting on Cloudflare Workers, one Durable Object per match from #15 on, WebSockets only, Workers Free plan only.

Out of scope:

- The battlefield view and WebGPU check (#68); matches, the protocol and Durable Objects (#14, #15).
- A custom domain, preview URLs per PR, sign-in or access control.
- Any paid plan. Moving to one needs the owner and an ADR change.

## Capabilities

### New Capabilities

- `hosted-build`: what the hosted page and match server show about the build they run.

### Modified Capabilities

None.

## Impact

- New `crates/server`: a Rust Worker (`worker` crate, wasm32 only) that serves the page and `/api/version`.
- New `deploy/wrangler.toml` and `scripts/deploy/`; a build-id marker in `web/index.html`.
- Depends on `add-battlefield-view` (#68): its code must merge first, since `web/` doesn't exist until then.
- New workflow `.github/workflows/deploy.yml` and a wasm32 build step for `server` in `ci.yml`, in their own tier-0 PR (#76), because neither a spec PR nor a code PR may touch `.github/` (ADR 0013). Both do nothing until the code exists; deploys also wait for the owner to set the repo variable `DEPLOY_ENABLED`.
- Outside the repo, done by the owner only: a Cloudflare API token and account id as GitHub secrets, and turning deploys on.
- Tier 2: new ADR, new external dependencies (`worker`, `wrangler`), a new public URL.
- Refs #71.
