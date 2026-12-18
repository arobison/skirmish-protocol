# 0022. Auto-merge a clean code PR even when its checks already passed

- Status: Accepted
- Date: 2026-12-18
- Decided by: Austin (auto-merge for clean builds, ADR 0015); this rule is an implementation call he delegated
- Enforced by: `openspec/config.yaml` (`auto-merge-code-pr`), required status checks on `main`
- Supersedes: the "runs only when `BLOCKED`" rule in [ADR 0015](0015-auto-merge-clean-code-prs.md)

## Context

ADR 0015 had the archive lifecycle action enable auto-merge only while required checks were still running (`BLOCKED`), because `gh pr merge --auto` merges at once when nothing is pending. On PR 54 the checks finished before the action ran, so the state was `CLEAN`, and a clean build that should have merged waited for a person instead. The worry in ADR 0015 was merging before CI. Since then, main's ruleset requires the 7 CI checks, and GitHub refuses any merge until they pass on the PR's head.

## Decision

- The action runs `gh pr merge --auto --squash` when the merge state is `BLOCKED`, `CLEAN`, `HAS_HOOKS` or `UNSTABLE`. GitHub queues the merge while required checks are pending, and merges now once they have passed. `UNSTABLE` only means a check main doesn't require is failing or running.
- It still skips `DIRTY`, `BEHIND`, `DRAFT` and `UNKNOWN` (read twice), and every ADR 0015 skip still applies: `spec:` commits, `needs-decision`, open questions, failed checks or verify.

## Alternatives considered

- **Keep BLOCKED-only:** fast builds fall through to a manual merge, which defeats ADR 0015.
- **Wait in the build run until checks start:** slower runs and no gain, since the ruleset already guards the merge.

## Consequences

- Clean builds merge whether CI finishes before or after the action runs.
- The guard against untested merges is now only the ruleset. If required checks are ever removed from main, revisit this.
