# Design

## Context

The browser client is specified but not built (`add-battlefield-view`, #68, ADR 0025: Vite app in `web/`, output `web/dist`), and there is no match server (#15). The renderer is decided (ADR 0021: TypeScript, three.js, HTML HUD). This change gives both a home and a pipeline, with the least code that proves the page and server deploy together. See proposal.md and the `hosted-build` delta spec.

ADRs this design relies on: 0002, 0003, 0006, 0013 (judges, scenario tests), 0021, 0025. It adds ADR 0024.

## Goals / Non-Goals

**Goals:**
- `main` reaches a public URL with no manual step once the owner turns deploys on.
- The page and server always come from one commit, and both can say which.

**Non-Goals:**
- Battlefield rendering, matches, Durable Objects, the message protocol (#68, #14, #15).
- Preview deploys, custom domains, monitoring beyond the post-deploy check.

## Decisions

### Layout

- `crates/server`: a `cdylib` + `rlib` crate. Pure functions in `src/build.rs` and `src/routes.rs`, testable natively: `build_id(Option<&str>) -> String` (first 7 characters, or `dev`), `stamp_page(html, build) -> String` (replaces the `{{BUILD}}` marker), and `route(path) -> Route` (`Version`, `Page`, `NotFound`). The `worker` crate is a dependency only under `cfg(target_arch = "wasm32")`, and the `#[event(fetch)]` glue lives in `src/worker.rs` behind the same cfg, so `cargo test --workspace` on CI stays native.
- The build id comes from `option_env!("SKIRMISH_BUILD")` at compile time, set by the deploy script from `GITHUB_SHA`.
- `web/index.html` (owned by `add-battlefield-view`) gains one element: `<span class="build">build {{BUILD}}</span>` in the HUD corner. Vite copies the text through unchanged. The page's name comes from that change's page title and HUD.
- `deploy/wrangler.toml`: Worker name `skirmish-protocol`, `main` from `worker-build`, `[assets] directory = "../web/dist"`, binding `ASSETS`, `run_worker_first = ["/", "/index.html", "/api/*"]`. `workers_dev = true`; no routes, no paid features.
- `scripts/deploy/build.sh`: runs `npm ci` and `npm run build` in `web/` (which builds the bridge wasm per ADR 0025), then the Worker with `worker-build --release`. `scripts/deploy/deploy.sh`: runs `npx wrangler@4 deploy` with a pinned major.

### Serving

- `/api/version` answers `200` JSON `{"build":"1a2b3c4"}`. Other `/api/*` answers `404` JSON `{"error":"not found"}`.
- `/` and `/index.html`: the Worker fetches the asset through `ASSETS` and returns `stamp_page` of it, `Cache-Control: no-cache`. Everything else is served by Workers static assets directly.

### Deploy workflow (its own tier-0 PR, #76)

- `.github/workflows/deploy.yml` runs on push to `main` and `workflow_dispatch` (with an optional ref, for redeploying an earlier commit). Its one job runs only if `vars.DEPLOY_ENABLED == 'true'`; the live URL is the repo variable `DEPLOY_URL`. Steps: checkout, toolchain, `cargo test --workspace`, `scripts/deploy/build.sh`, `scripts/deploy/deploy.sh` with secrets `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`, then a smoke check that `curl`s `<url>/api/version` until it answers the new build (2 minutes max) and fails the run otherwise. `concurrency: deploy` with no cancel, so deploys run in commit order.
- Neither a spec PR nor a code PR may change `.github/` (ADR 0013), so the workflow and CI's wasm32 `server` step merge in their own PR. Before the code PR merges, `scripts/deploy/*.sh` don't exist, so the job must stay off; the owner sets the variable after the code PR merges and the secrets exist.

### Alternatives considered

- **Version from a `/version.json` asset read by page script:** no Rust to test, but scenario tests must be Rust (ADR 0013) and the page could show a stale cached file. Rejected.
- **Separate Worker for the server and Pages for the client:** two deploys that can drift. Rejected (ADR 0024).
- **`worker` compiled natively too:** pulls wasm-bindgen into native clippy and tests for no gain. Rejected.
- **Deploying via `workflow_run` after CI:** reuses CI's result but deploys the wrong commit when runs overlap. The deploy job runs its own tests instead.

## Risks / Trade-offs

- [The build agent can't set secrets or variables] -> the code PR ships with deploys off; it lists the owner's steps in its body. That's an ask, not a guess (AGENTS.md "irreversible or outside the repo").
- [`worker` 0.9 API churn] -> pin the minor version; glue is about 30 lines.
- [Free-plan limits] -> see ADR 0024; the page itself is static and cheap.
- [Depends on `add-battlefield-view`] -> `web/` must exist. Build this after that change's code PR merges; the spec PR is merged without the `spec` label and the build dispatched afterwards if needed.

## Open Questions

None. Defaults chosen and open to review: the default `workers.dev` URL, a 7-character build id, `dev` for local builds, no PR previews.
