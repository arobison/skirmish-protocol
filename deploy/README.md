# deploy

The hosted game (ADR 0024, OpenSpec change `add-hosted-build`): the browser client (`web/`) and the match server (`crates/server`) deploy together as one Cloudflare Worker on the Workers Free plan. Every commit on `main` whose build and tests pass goes live; a commit that fails leaves the previous build live.

## The URL

The game is at the Worker's default `workers.dev` URL:

```
https://skirmish-protocol.<account subdomain>.workers.dev
```

The account subdomain is set in the owner's Cloudflare account, so the exact URL is the repository variable `DEPLOY_URL` (Settings > Secrets and variables > Actions > Variables), also shown on the `production` environment of each Deploy run. There is no custom domain and no preview URL per PR.

- `/` is the game. Its bottom-left corner shows "Skirmish Protocol build 1a2b3c4": the first 7 characters of the commit it was built from. Quote it in playtest reports.
- `/api/version` answers `{"build":"1a2b3c4"}`, the same build as the page.

## Owner's one-time setup

Agents never do these steps (ADR 0024). Do them after `add-hosted-build`'s code PR merges.

1. In the Cloudflare dashboard, create an API token from the "Edit Cloudflare Workers" template, limited to your account. Note your account id (Workers & Pages overview, right-hand side).
2. In the GitHub repository, add two Actions secrets: `CLOUDFLARE_API_TOKEN` (the token) and `CLOUDFLARE_ACCOUNT_ID` (the account id).
3. Add the Actions variable `DEPLOY_URL`: `https://skirmish-protocol.<account subdomain>.workers.dev`, with no trailing slash. The Deploy workflow checks `<DEPLOY_URL>/api/version` after each deploy.
4. Add the Actions variable `DEPLOY_ENABLED` with the value `true`. Until it is set, `.github/workflows/deploy.yml` skips every run.
5. Deploy the current `main`: Actions > Deploy > Run workflow. The run passes when the live `/api/version` answers the new build.

To turn deploys off, set `DEPLOY_ENABLED` to anything else, or delete it. The live build stays up.

## Redeploying an earlier commit

To put an earlier build back, for example after a bad deploy: Actions > Deploy > Run workflow, and set "Commit or branch to deploy" to the commit id. The run tests, builds and deploys that commit, then checks that the live build is that commit's. The next push to `main` deploys `main` again.

## Building and deploying by hand

You need Node 22 and the Rust toolchain from `rust-toolchain.toml`. `build.sh` installs the `wasm-bindgen` CLI (at the version in `Cargo.lock`) and `worker-build` if they are missing.

```sh
SKIRMISH_BUILD="$(git rev-parse HEAD)" scripts/deploy/build.sh   # web/dist and crates/server/build
scripts/deploy/deploy.sh --dry-run                               # checks the bundle, needs no credentials
```

Without `SKIRMISH_BUILD` the build reports `dev`. `scripts/deploy/deploy.sh` without `--dry-run` deploys and needs `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` in the environment; normally only the Deploy workflow does that. To run the Worker locally, `cd deploy && npx wrangler@4 dev` after `build.sh`.

## Files

- `wrangler.toml`: the Worker: its name, `crates/server/build/index.js` as its code, `web/dist` as its static assets, and the paths the Worker answers itself (`/`, `/index.html`, `/api/*`).
- `../scripts/deploy/build.sh`, `../scripts/deploy/deploy.sh`: build and deploy, used by `.github/workflows/deploy.yml`.
- `../crates/server`: the Worker's Rust code.

Free-plan limits (100,000 requests a day) cap playtests; check usage in the Cloudflare dashboard before a large one. Moving to a paid plan needs the owner and an ADR 0024 amendment.
