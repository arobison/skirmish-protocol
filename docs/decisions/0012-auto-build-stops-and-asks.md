# 0012. Auto-build stops and asks on judgment calls

- Status: Accepted
- Date: 2026-12-16
- Decided by: Austin
- Enforced by: the prompts in `.github/workflows/auto-build.yml` and `auto-build-resume.yml`; review

## Context

ADR 0009 runs the build with nobody watching. A spec never settles everything, so an unattended agent has to fill gaps, and each gap it fills silently turns the owner's judgment into the agent's guess. In a game, many gaps are design decisions: a number, an order of play, an edge case.

## Decision

- The test: a one-way door, or someone else's decision even if reversible, stops the run and asks. A two-way door that is the agent's to make is assumed and recorded.
- An agent building a change without a person watching follows the "When to stop and ask" rules in AGENTS.md. Those rules are the single list: change them there.
- To stop, it commits and pushes its work, posts one "Decision needed" comment on the code PR (context, 2 to 4 options, recommendation, decision kind), labels the PR `needs-decision`, leaves it a draft and ends the run.
- Only the repository owner's `@claude` reply on an open `auto-build/*` PR resumes it. The resume run clears the label, writes an answer that changes behavior into the spec as a `spec:` commit, and continues.
- Minor calls don't stop the run. They go in a required "Assumptions and open questions" section of the PR body.

## Alternatives considered

- **Guess and note it in the PR:** fastest, but the reviewer has to find and undo guesses after the code is built on them.
- **Build in an interactive agent session instead:** the agent can ask in real time, but it only works inside that tool, not for a team on GitHub. Still fine for changes the owner wants to pair on, with no `spec` label.

## Consequences

- Each answer restarts the agent cold from the branch, the PR and the answer, so it is slower than a live chat and costs a new run.
- The rules must be tuned from real runs: too strict and it stops constantly, too loose and it guesses. Revisit after the first few builds.
- Example mapping during explore is the main way to keep stops rare: settle the calls before code starts.
