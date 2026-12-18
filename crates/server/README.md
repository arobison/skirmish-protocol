# server

The match server (ADR 0024): one Cloudflare Worker that serves the browser client from `web/dist` as static assets and answers `/api/*` in Rust. One deploy ships both, so the page and the server always come from the same commit. It implements the OpenSpec change `add-hosted-build` (capability `hosted-build`).

- `src/build.rs`: the build id (the first 7 characters of the commit id in `SKIRMISH_BUILD` at compile time, or `dev`) and stamping it into the page's `{{BUILD}}` marker.
- `src/routes.rs`: which paths the Worker answers itself: `/api/version`, the page (`/`, `/index.html`), and "not found" for every other `/api/` path.
- `src/worker.rs`: the Workers fetch handler. It is compiled only for `wasm32-unknown-unknown`, so `cargo test` and clippy run natively on the pure modules.

Build and deploy with `scripts/deploy/build.sh` and `scripts/deploy/deploy.sh`; see `deploy/README.md`.
