# 0009. Build approved specs automatically with a GitHub Action

- Status: Accepted; the "never merges" rule is superseded for clean runs by [ADR 0015](0015-auto-merge-clean-code-prs.md)
- Date: 2026-12-16
- Decided by: Austin
- Enforced by: `.github/workflows/auto-build.yml`

## Context

ADR 0008 makes the spec PR merge the approval to build. Until now an agent session had to notice the merge and start apply by hand. We want the build to start on its own, for anyone on the team, whatever tool they use, and visibly in the repo. This repo also tests the setup before a work team adopts it.

## Decision

- A spec PR that should be built automatically carries the label `spec`. When the repository owner merges it to `main`, `.github/workflows/auto-build.yml` runs Claude Code (`anthropics/claude-code-action`) once for each change folder the PR added.
- The run applies the change, runs the CI and fitness checks, verifies, and opens the code PR on branch `auto-build/<change>` with `Closes #N` taken from the spec PR's `Refs #N`.
- It archives only when verify is clean, every task is ticked and it made no `spec:` commits. Otherwise the code PR stays a draft for the change owner.
- The run never merges. A person reviews and merges the code PR as before. (Superseded for clean runs by ADR 0015.)
- Guardrails: only merges by the owner trigger it, only the workflow file on `main` runs, the tool list is fixed (no `gh api`, no merge, no force push), and turns, spend and time are capped in the workflow.
- Auth for this repo: the `CLAUDE_CODE_OAUTH_TOKEN` repo secret from `claude setup-token`, billed to the owner's Claude subscription.

## Alternatives considered

- **The agent session that wrote the spec watches its PR and builds on merge:** still allowed for PRs without the `spec` label, but it only works for work started in that tool, and nothing in the repo shows it happened.
- **Workload identity federation (keyless, Claude Console org):** no stored secret, scoped to repo, branch and workflow. This is the right choice for a team; not used here because this is a personal sandbox on a personal subscription.
- **A Console API key in repo secrets:** a long-lived secret with no advantage over the two above.
- **Trigger on `pull_request` closed:** that event runs the PR's own copy of the workflow, so a PR could change what runs with the credential. A push to `main` that dispatches the build keeps it on `main`'s copy.

## Consequences

- A spec PR with the `spec` label must not also be built by an agent session, or there will be two code PRs. Label it or build it by hand, not both.
- The code PR's branch belongs to the workflow. Review fixes are pushed there by a person or a later run, not by the session that wrote the spec.
- Builds use the owner's subscription limits. A busy day of builds competes with interactive use.
- Revisit when the work team adopts it: switch to workload identity federation on the team's Console org.
