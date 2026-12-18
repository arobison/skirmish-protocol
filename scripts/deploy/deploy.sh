#!/usr/bin/env bash
# Deploy the page and the match server as one Cloudflare Worker (ADR 0024,
# add-hosted-build). Run scripts/deploy/build.sh first.
#
# Needs CLOUDFLARE_API_TOKEN and CLOUDFLARE_ACCOUNT_ID, which only the owner
# creates. Extra arguments go to `wrangler deploy`; `--dry-run` checks the
# bundle and config without credentials or deploying.
# Usage: scripts/deploy/deploy.sh [--dry-run]
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"

for built in web/dist/index.html crates/server/build/index.js; do
  if [[ ! -f "$built" ]]; then
    echo "::error::$built is missing. Run scripts/deploy/build.sh first." >&2
    exit 1
  fi
done

dry_run=false
for arg in "$@"; do
  [[ "$arg" == "--dry-run" ]] && dry_run=true
done
if [[ "$dry_run" == false ]]; then
  for secret in CLOUDFLARE_API_TOKEN CLOUDFLARE_ACCOUNT_ID; do
    if [[ -z "${!secret:-}" ]]; then
      echo "::error::$secret is not set. The owner adds it as a repository secret (deploy/README.md)." >&2
      exit 1
    fi
  done
fi

# Pinned major (design.md); npx fetches it on first use.
cd deploy
npx --yes wrangler@4 deploy "$@"
