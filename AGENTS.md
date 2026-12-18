# AGENTS.md

Guidance for AI agents and people working in this repository. Read it before writing or reviewing any OpenSpec artifact.

## What this repo is

Skirmish Protocol is an original turn-based tactical battle game, built with spec-driven development (SDD) using [OpenSpec](https://github.com/Fission-AI/OpenSpec). No feature is built until its spec exists and has been reviewed. See `README.md` for the workflow commands. Project-wide constraints, the glossary of game terms, and per-artifact rules are in `openspec/config.yaml`.

## Read before proposing

1. `docs/vision.md`: what the game is for, its design pillars and non-goals. Every proposal says which pillar it serves; a change that works against a pillar needs the owner's sign-off first.
2. The ranked backlog in GitHub issues: the sub-issues of the open milestone issue (labeled `milestone`, now [#21](https://github.com/arobison/skirmish-protocol/issues/21)), in order. Start explore from the highest sub-issue whose *blocked by* issues are all closed, not from a blank page. Read it with `gh api repos/arobison/skirmish-protocol/issues/21/sub_issues` and `gh api repos/arobison/skirmish-protocol/issues/<n>/dependencies/blocked_by`.
3. `docs/decisions/`: architecture decision records (ADRs). A `design.md` must not contradict an Accepted ADR. To change one, write a new ADR that supersedes it.

## Where things go

| Content | Location |
| --- | --- |
| Why a change is needed, its scope, and what is out of scope | `openspec/changes/<change>/proposal.md` |
| Observable game behavior: rules, with scenarios | `openspec/changes/<change>/specs/<capability>/spec.md` |
| How it is built: tech stack, architecture, test approach | `openspec/changes/<change>/design.md` |
| The implementation checklist | `openspec/changes/<change>/tasks.md` |
| Agreed behavior of the shipped game | `openspec/specs/` (written only by archive) |
| Game terms | Glossary in `openspec/config.yaml` |
| What the game is for: pitch, audience, pillars, non-goals | `docs/vision.md` |
| Intents, bugs and ideas before a proposal exists | GitHub issues (one intent per issue) |
| The ranked order of upcoming work | Sub-issue order of the milestone issue; dependencies as *blocked by* links |
| Decisions that later changes must obey, and why | `docs/decisions/` (ADRs) |
| CI checks that enforce an ADR | `scripts/fitness/`, run by `.github/workflows/fitness.yml` |
| CI checks that enforce the review process (ADR 0013) | `scripts/checks/`, run by `.github/workflows/process-checks.yml` and `judge-check.yml` |
| Unit stat lines, factions, scenarios | Data files, not specs |
| Visual design system (colors, type) | A root `DESIGN.md` if one is added, outside `openspec/` |

## Writing specs

**Describe behavior, not implementation.** A spec says what the game does in terms anyone could check without reading the code. Test: if something would change when you swap the implementation but the behavior stays the same, it belongs in `design.md`. That includes test methods, dice injection, data structures and libraries.

**One behavior per requirement.** Each requirement has one SHALL or MUST. A requirement with "and also" clauses is several requirements, so split it.

**Make it observable.** "The hit roll SHALL get -1 when the target is in cover" is checkable. "Cover SHALL be meaningful" is not. Litmus test: could a tester who has never seen the code tell whether it passed?

**Scenarios are concrete test cases.** Each uses GIVEN/WHEN/THEN with specific numbers and a specific outcome, and is named for the case it covers ("Natural 1 against the best save", not "Test 2"). Don't restate the requirement.

**Cover the edges, not only the happy path.** For game rules that means natural 1s and 6s, exact table thresholds (doubles, halves, odd numbers), modifier caps, saves pushed past 6+, and empty or destroyed units. Before approving, ask which broken case would upset you most, and check that a scenario covers it.

**Name each scenario's test after it.** Every scenario needs a test, and CI fails without one (ADR 0013). Name the `#[test]` fn after the scenario in snake case, with `+` as `plus` (`Armor pushed past 6+` → `armor_pushed_past_6_plus`), or put `// Scenario: <exact name>` on the line above `#[test]`. Browser client tests are Vitest tests in `web/**/*.test.ts`: put `// Scenario: <exact name>` on the line above `test(` or `it(`, or give the test the scenario's name (ADR 0025). CI posts the scenario-to-test table on every PR.

**Record why.** Add a one-line "Why:" to any rule whose reason isn't obvious. Rules will be rebalanced, and the next change needs to know what a rule was protecting.

**Spec the rules, not the content.** Unit stats and faction data are data. A balance tweak must not need a spec change. A rules change is a MODIFIED requirement with its reason.

**Use our own terms.** Use the glossary terms exactly. Never use names, terms or rules wording from Warhammer 40,000 or any other existing game. Mechanics can be similar, but the wording must be our own.

**Use deltas correctly.** ADDED is for new behavior. MODIFIED is for changing an existing requirement: copy the whole block and edit it. REMOVED needs a reason and a migration. Marking a change as ADDED creates two competing requirements. A new capability's delta starts with `## Purpose`.

## Sizing a change

- One intent you can state in one sentence ("Resolve an attack", "Add charge moves").
- Reviewable in one sitting. Split it if it passes about 15 tasks, reads like a list of unrelated features, or half the tasks could ship on their own.
- Match the ceremony to the stakes. Typo fixes, dependency bumps and visual tweaks don't need a change.
- Keep artifacts short. The proposal should stay under about 60 lines and tasks.md under about 15 tasks. CI warns past either (ADR 0013); split the change or say in the PR why not.

## Risk tiers

Every PR carries one tier label (ADR 0013). CI checks it and the PR template explains it.

| Tier | When | What it needs |
| --- | --- | --- |
| `tier-0` | No observable behavior change: refactors, tooling, docs, bug fixes that restore specified behavior | One PR. No requirement changes, no changes to approved scenario tests except add-only setup edits (ADR 0019) |
| `tier-1` | New or changed behavior | Spec PR (`Refs #N`), then code PR (`Closes #N`) |
| `tier-2` | Tier 1 plus a new public interface or data format, impact on other teams, or high uncertainty | Tier 1, and the spec PR adds an ADR or a `Design review: <link>` line |

The test is whether observable behavior changes, not what the work is called. A bug fix that changes output or error messages is tier 1. A code PR with no label takes its spec PR's tier.

## Reviewing and working the loop

- **Explore before proposing.** A vague request makes the agent fill the gaps with its own assumptions.
- **Review the proposal and specs before any task runs.** Changes are cheapest there. Polished, confident specs are easy to approve unread, so read the scenarios.
- **The agent that wrote a spec must not be its only reviewer.** A person, or a fresh agent given only the files, reviews it.
- **Check the design against the specs.** If a design decision changes observable behavior the spec doesn't mention, fix the spec.
- **When implementation finds a gap, update the spec first,** get it re-approved, then continue coding. Never work around a spec.
- **`openspec validate --strict` checks structure only,** not correctness. `/openspec-verify-change` warns but doesn't block.
- **CI pre-reviews spec PRs** (ADR 0013): `openspec validate --strict`, `Refs #N`, a named pillar, ADDED requirements that already exist, requirements another approved change also modifies, and warnings for size, SHALL/MUST count, WHEN/THEN steps, other games' terms and more than two open spec PRs. Fix those before asking a person to review, so review covers intent only.
- **Two PRs per rules change.** The spec PR holds the proposal, specs, design and tasks, and merges when the team approves it at review. That merge is the approval and the signal to start building. The code PR holds the implementation, any spec fixes found while building, and the archive. It merges only after verify and archive, so `openspec/specs/` on `main` always matches the code. Why: dependent changes need the approved spec on `main` to plan against, and a merge is a clearer approval than a comment on a draft. (`add-attack-resolution` already follows this: its spec merged in #1 and its code PR is #2.)
- **One PR for small changes.** A change that adds or modifies no requirement skips the spec PR and ships code, verify and archive in one PR.
- **A change folder on `main` without a merged code PR is approved, unbuilt work.** Agents may read it to plan dependent changes. Only its own code PR implements it.
- **A change can't edit what judges it** (ADR 0013). A code PR may not touch `.github/`, `scripts/fitness/`, `scripts/checks/`, `docs/decisions/` or `AGENTS.md`, may not change the living specs except by archiving, and may change its own proposal, design, specs or the test of an approved scenario only in a `spec:` commit. Tests for scenarios the approved change MODIFIED or REMOVED may change with the code. An add-only setup edit to an approved test, such as giving its models a newly required field without touching its assertions, may also go in an ordinary commit; CI lists it as a warning for review (ADR 0019). `judge-check.yml` enforces this with the check script from `main`. If one of these needs to change, stop and ask; the owner changes it in its own PR.
- **Spec fixes found while building** go on the code PR as separate commits whose message starts with `spec:`, and need the change owner's approval before the code PR merges.
- **One thread per change, start to finish.** One agent session (one thread, one code branch) owns a change from explore through the spec PR, apply, verify and archive. Run each later step for that change in the same thread rather than starting a new one. Why: a new session can't reliably push to another session's branch, so it opens an extra PR; that is how `add-attack-resolution` ended up with PRs #2, #3 and #5.
- **Auto-build: label a spec PR `spec` to have it built on merge.** When the owner merges it, `.github/workflows/auto-build.yml` runs Claude Code to apply, check, verify and archive the change, and opens the code PR on `auto-build/<change>`. It archives only when verify is clean, it made no `spec:` commits and no question is open; otherwise the code PR stays a draft. After a clean archive, the `auto-merge-code-pr` lifecycle action in `openspec/config.yaml` turns on GitHub auto-merge, so the code PR merges once `main`'s required checks pass; it is skipped when there are `spec:` commits or an open question (ADR 0015). Don't also build a labeled change in an agent session, or there will be two code PRs. See ADR 0009.
- **A build agent stops and asks instead of guessing** (ADR 0012). It commits and pushes its work, posts one "Decision needed" comment on the code PR (context, 2 to 4 options, its recommendation, decision kind), labels the PR `needs-decision` and ends. The owner answers with an `@claude` reply, which resumes the build (`.github/workflows/auto-build-resume.yml`). An answer that changes behavior goes into the spec as a `spec:` commit. See "When to stop and ask" below.
- **Use stacked PRs to split a large code PR into layers,** never to start code before its spec PR merges.
- **Link every change to its issue.** The spec PR says `Refs #N` and the code PR says `Closes #N`, so the issue closes when the change is built and archived. A spike closes its issue with a link to the resulting ADR. Don't track a change's tasks in the issue: `tasks.md` and `openspec list` already do. Why: the issue holds the intent and its rank; the change holds everything after that, so nothing is tracked twice.
- **Raise stale approvals.** A change on `main` for more than two review meetings without an open code PR is discussed at the next meeting: build it, revise it, or remove it. The weekly process report (`process-report.yml`, ADR 0013) lists them every Monday on the issue labeled `report`, with the pilot metrics.
- **Don't let two open changes modify the same requirement.**
- **Don't hand-edit generated skill files** in `.agents/skills/`. `openspec update` overwrites them. Put conventions in `openspec/config.yaml` or this file.

## When to stop and ask

These rules apply to any agent building a change without a person watching, such as the auto-build workflow. Why: an unattended agent's guess on a judgment call quietly becomes a decision nobody made.

**The test:** stop and ask when the call is a one-way door (costly to undo once code is built on it), or when it is someone else's decision even if it is easy to undo, such as a rule, a number a player sees, or an architecture choice an ADR owns. Otherwise it is a two-way door: state the assumption and continue. The lists below are examples of the test, not the whole of it.

**Stop and ask, for example when:**

- **The spec's behavior would change.** Changing what a requirement or scenario says will happen. Fixing a typo or clarifying wording without changing behavior is not a stop; make it a `spec:` commit.
- **A spec or ADR conflicts.** The change contradicts another spec, an Accepted ADR, or stretches one past what it says.
- **A new ADR is needed.** The work needs a cross-change decision that no ADR covers.
- **The spec is silent on something a player or tester would notice.** A balance number, a default value, an order of play, an edge case with no scenario. In a game, a guess there is a design decision.
- **A check would be weakened.** Deleting, skipping or loosening a test, a scenario, a fitness check or anything in CI. A change never edits the checks that judge it.
- **A new dependency or contract appears.** An external crate, a new public interface, data format, save format or network message.
- **The work is out of scope.** It needs files or behavior owned by another change, or a task can't be done as written.
- **The size is a surprise.** The change is clearly bigger than `tasks.md` implied, or the run is close to its turn or spend cap.
- **It is stuck.** Verify or CI still fails after three honest attempts.
- **It is irreversible or outside the repo.** Secrets, releases, external services.

**Assume and continue, for example** (record it under "Assumptions and open questions" in the PR body) for internal names, file layout, refactors within scope, test structure, and performance tweaks within the stated budgets: anything a reviewer could change without changing behavior.

## Backlog and the Project (ORG EMULATION)

- **Issues are the backlog's source of truth; the GitHub Project only mirrors them.** Read rank and status from issues with `gh api`, never from the Project. See `docs/backlog.md` and ADR 0010.
- **Agents never rank, place or close backlog issues.** Don't reorder or add sub-issues of a `milestone` issue, and don't close an intent except through a code PR's `Closes #N`. Those are the owner's calls.
- **A spec PR inherits its issue's approver.** Copy the issue's `approver:pm` or `approver:eng` label onto the spec PR and request that person's review; the other side is consulted. Don't change an issue's approver label yourself. See `docs/backlog.md` "Approver".
- **Mark the start of explore** by adding the `exploring` label to the issue, so its Stage shows Exploring.
- **Mark anything that exists only because this repo is not in a GitHub organization** with an `ORG EMULATION` comment that says how to replace it on an org.

## Sources

This guidance was collected in December 2026 from:

- [OpenSpec: Writing Good Specs](https://github.com/Fission-AI/OpenSpec/blob/main/docs/writing-specs.md): official guidance on abstraction, requirements, scenarios, deltas and sizing
- [Spec-Driven Development with OpenSpec: A Team Playbook](https://www.bighatgroup.com/blog/openspec-spec-driven-development-team-playbook/), Big Hat Group: change sizing, review roles, what fails
- [Spec-Driven Development With AI: A Hands-on OpenSpec Guide](https://realpython.com/sdd-openspec/), Real Python: recording rule reasons, boundary scenarios, review fatigue, bloat
- [Using OpenSpec in Rails applications](https://sinaptia.dev/posts/using-openspec-in-rails-applications/), Sinaptia: explore first, short artifacts, keep visual design out of specs
- [OpenSpec on a Team](https://openspec.dev/docs/team-workflow), OpenSpec docs: branch per change, reviewing a change, when to archive
- [Understanding Spec-Driven Development: Kiro, spec-kit, and Tessl](https://www.martinfowler.com/articles/exploring-gen-ai/sdd-3-tools.html), Birgitta Böckeler on martinfowler.com: spec-first vs spec-anchored, verbosity and review burden
