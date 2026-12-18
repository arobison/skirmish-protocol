# Tasks

## 1. Server crate

- [x] 1.1 Add `crates/server` to the workspace with `build_id`, `stamp_page` and `route`, and `worker` only for wasm32; verify with "Version of a deployed build", "Local build with no commit", "Unknown server path"
- [x] 1.2 Add the wasm32 fetch glue (`/api/version`, stamped page through `ASSETS`); verify `cargo build -p server --target wasm32-unknown-unknown` and clippy for that target

## 2. Page build id

- [x] 2.1 Add the `{{BUILD}}` marker to `web/index.html`; verify with "Page of a deployed build", "Page of a local build" and "Page and server agree" (Rust tests read the real `web/index.html`), and that the `web` tests still pass

## 3. Deploy

- [x] 3.1 Add `deploy/wrangler.toml`, `scripts/deploy/build.sh` and `scripts/deploy/deploy.sh`; verify `build.sh` produces `web/dist/index.html` and the Worker bundle locally, and `npx wrangler@4 deploy --dry-run` succeeds (verified by the owner at `4eec62b`, PR #82)
- [x] 3.2 Verify `cargo test --workspace`, clippy, the wasm32 builds of `rules` and `server` (CI's step for `server`, from PR #76, turns on when the crate exists) and `scripts/fitness/rules-crate-purity.sh` pass
- [x] 3.3 Document the URL, the owner's one-time setup (token, account id, `DEPLOY_ENABLED`) and redeploying an earlier commit in `deploy/README.md`

## Workflow follow-up

- Verify the change with `/openspec-verify-change` and fix any gaps.
- Archive the change on the code PR (ADR 0008). Ask the owner to add the secrets and set `DEPLOY_ENABLED` after it merges; agents never do that step.
