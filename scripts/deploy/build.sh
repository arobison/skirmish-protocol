#!/usr/bin/env bash
# Build the page and the match server for one Cloudflare Worker (ADR 0024,
# add-hosted-build): the browser client into web/dist, then the Worker into
# crates/server/build.
#
# The build id comes from SKIRMISH_BUILD (a commit id; the deploy workflow
# sets it). Without it the build reports `dev`.
#
# Needs Node 22 and the Rust toolchain from rust-toolchain.toml. Installs the
# wasm-bindgen CLI (at the version in Cargo.lock) and worker-build if missing.
# Usage: scripts/deploy/build.sh
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"

# The worker-build minor matches the `worker` crate in crates/server.
worker_build_version="0.9.0"
# The CLI must match the wasm-bindgen crate in Cargo.lock (ADR 0025).
wasm_bindgen_version="$(awk '/^name = "wasm-bindgen"$/{getline; gsub(/version = |"/, ""); print}' Cargo.lock)"

if [[ "$(wasm-bindgen --version 2>/dev/null)" != "wasm-bindgen $wasm_bindgen_version" ]]; then
  cargo install wasm-bindgen-cli --version "$wasm_bindgen_version" --locked
fi
# `worker-build --version` prints the bare version, such as 0.9.0.
if [[ "$(worker-build --version 2>/dev/null)" != "$worker_build_version" ]]; then
  cargo install worker-build --version "$worker_build_version" --locked
fi

echo "Building build ${SKIRMISH_BUILD:-<none, reports dev>}"

# The page: web/dist (ADR 0025).
(
  cd web
  npm ci
  npm run build:wasm
  npm run build
)
if ! grep -q '{{BUILD}}' web/dist/index.html; then
  echo "::error::web/dist/index.html has no {{BUILD}} marker for the Worker to stamp" >&2
  exit 1
fi

# The Worker: crates/server/build. SKIRMISH_BUILD reaches the crate through
# option_env! at compile time.
(
  cd crates/server
  worker-build --release
)

echo "Built web/dist and crates/server/build"
