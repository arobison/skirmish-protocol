# 0013. Enforce review guardrails in CI

- Status: Accepted
- Date: 2026-12-16
- Decided by: Austin
- Enforced by: `.github/workflows/process-checks.yml`, `judge-check.yml` and `process-report.yml`, with the logic in `scripts/checks/`

## Context

SDD fails most often through review fatigue: long specs approved unread, then the whole diff read again. Agents make it worse because they write fast, pad specs, and can quietly change the tests that judge their own code. The team playbook (Tilers proposal, "Playbook" tab) lists countermeasures. Until now they lived in AGENTS.md as advice, and advice drifts, fastest for agents. The auto-build workflow (ADR 0009, 0012) builds with nobody watching, so its output most needs checks it can't talk its way past.

## Decision

Anything a machine can check goes in CI. Anything that takes judgment stays in AGENTS.md or the PR template. A check names this ADR and says how to fix a failure.

1. **Risk tiers.** Every PR carries one label: `tier-0` (no observable behavior change; one PR), `tier-1` (new or changed behavior; spec PR then code PR) or `tier-2` (tier 1 plus a design review: a new public interface or data format, cross-team impact, or high uncertainty). Tier 0 may not add or change requirements or approved scenario tests. A tier 1 or 2 PR must be a spec PR (`Refs #N`) or a code PR for an approved change (`Closes #N`). A tier 2 spec PR adds an ADR or links a design review. A code PR without a label takes its spec PR's tier.
2. **Spec size.** A proposal over about 60 lines or a change over 15 tasks gets a warning, not a failure. Why: a hard limit would block legitimate work; the warning makes the author split it or say why not.
3. **Every scenario has a test.** Each scenario in `openspec/specs/`, and in the change a code PR builds, needs a `#[test]` named for it (`Armor pushed past 6+` → `armor_pushed_past_6_plus`) or marked `// Scenario: <name>`. CI fails otherwise and posts the scenario-to-test table, which reviewers read instead of the whole diff.
4. **A change can't edit what judges it.** A code PR fails if it changes `.github/`, `scripts/fitness/`, `scripts/checks/`, `docs/decisions/` or `AGENTS.md`, edits the living specs outside archive, edits its own proposal, design or specs outside a `spec:` commit, or changes the test of an approved scenario outside a `spec:` commit. Tests for scenarios an approved change MODIFIED or REMOVED may change. The judge runs the check script from `main`, so a PR can't loosen it; it flags any edit to the workflow that runs it. The route for a needed change is the ADR 0012 stop: ask, and the owner changes it in its own PR.
5. **Pre-review of spec PRs.** Before a person reads a spec PR, CI runs `openspec validate --strict` and checks: `Refs #N`, a named pillar, no ADDED requirement that already exists, no requirement another open change also modifies, and (as warnings) one SHALL or MUST per requirement, GIVEN/WHEN/THEN in each scenario, the `spec` label and at most two open spec PRs. People then review intent only.
6. **Stale-change alarm.** A weekly job lists approved changes on `main` with no open code PR after 7 days (about two review meetings).
7. **Pilot metrics.** The same weekly job reports, per change: spec approval time, lead time from spec merge to code merge, `spec:` commits, decision stops, and auto-build cost and turns. Auto-build records its cost on its PR so the report can read it.

## Alternatives considered

- **Keep it all in AGENTS.md:** no setup, but nothing stops an agent, or a tired reviewer, from skipping it.
- **Hard-fail spec size:** simpler, but some changes are legitimately bigger, and a failing check that people learn to override teaches them to ignore checks.
- **Cross-provider review of every diff:** the playbook recommends it, but it needs another vendor's API key. Worth doing at work, not in this sandbox.
- **A model-run reviewer for conventions:** catches more, costs per PR and is non-deterministic. Deterministic checks go first; a reviewer agent can follow.

## Consequences

- Every PR needs a tier label, a small cost for an explicit risk call.
- Test names are now tied to scenario names. Renaming a scenario renames its test, in a `spec:` commit.
- The judge catches test edits by name and body. Changing a shared test helper can still weaken a test; review the diff of test helpers in code PRs.
- Changes to the judge only take effect after merge, so they can't be tested on their own PR.
- GitHub blocks `pull_request_target` on public repos by default, so the judge workflow runs on `pull_request` and a PR could still rewrite that workflow file. The check flags the edit, but only a required status check (on an org) makes that binding.
- On an organization, make these checks required in branch protection and turn on CODEOWNERS review; a personal repo can only report them.
- Revisit the thresholds (60 lines, 15 tasks, 7 days) from the pilot metrics.
