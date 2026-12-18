# 0015. Auto-merge clean code PRs through an OpenSpec lifecycle action

- Status: Accepted; the BLOCKED-only rule is superseded by [ADR 0022](0022-auto-merge-when-checks-already-passed.md)
- Date: 2026-12-17
- Decided by: Austin
- Enforced by: `openspec/config.yaml` (`lifecycle:`), the tool lists in `auto-build.yml` and `auto-build-resume.yml`, required status checks on `main`

## Context

ADR 0009 has the build agent stop at a ready code PR that a person merges. ADR 0008 already makes the spec PR merge the approval to build, so a code PR that verified clean, archived and made no `spec:` commits is waiting only on CI and a click. OpenSpec 2.4 added lifecycle actions: agent instructions attached to hooks such as `change.archive.completed`, kept in `openspec/config.yaml`. We want to try doing this step the OpenSpec way, in the project's own config, not in workflow code.

## Decision

- `openspec/config.yaml` has one lifecycle action, `auto-merge-code-pr`, on `change.archive.completed`, mode `auto`. It supersedes ADR 0009's "the run never merges" for clean runs only.
- The action runs last, after the archive commit is pushed and the PR is marked ready. It runs exactly `gh pr merge --auto --squash`, so GitHub merges once the required checks pass.
- It is skipped when the branch has a `spec:` commit, the PR has `needs-decision` or an open question, or a check or verify failed. Those PRs still need the change owner.
- It never merges at once. `gh pr merge --auto` merges immediately when no required check is pending, so the action first reads `mergeStateStatus` and runs only when it is `BLOCKED`. The hard guard is the repo setting: `main` requires the CI checks, and the repo allows auto-merge.
- The build and resume workflows allow only that exact merge command and deny `--admin`.

## Alternatives considered

- **Keep merging by hand:** safest, but the person only clicks merge on a PR that CI and verify already passed. It doesn't test the OpenSpec way.
- **A workflow step that turns on auto-merge after the agent finishes:** deterministic, but the rule lives in workflow YAML instead of the project's OpenSpec config, and OpenSpec sessions outside CI wouldn't see it.
- **Merge directly in the hook:** archive happens before CI runs on the final commit, so it would merge untested code.

## Consequences

- The owner no longer reads a clean code PR before it lands. Executor assumptions (like the test-only action in PR 34) reach `main` unreviewed; they are listed in the PR body and can be reverted or fixed by a later change.
- Required checks on `main` also gate the owner's own PRs. Don't require branches to be up to date, or auto-merge waits forever when `main` moves.
- Any agent that archives a change on a code PR follows this action. Sessions that can't run `gh pr merge` skip it and say so.
- Revisit if an auto-merged change has to be reverted, or when the team adopts this: they may want one human approval as a required review.
