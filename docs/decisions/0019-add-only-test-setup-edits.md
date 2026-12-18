# 0019. Let add-only setup edits to approved scenario tests pass

- Status: Proposed
- Date: 2026-12-18
- Decided by: Austin
- Enforced by: `scripts/checks/lib.js` (`isAddOnlyEdit`, `protectedTestEdits`), run by `judge-check.yml` and the risk tier check
- Amends: [0013](0013-review-guardrails-in-ci.md), decision 1 (tier 0) and decision 4 (the judge)

## Context

ADR 0013 fails a code PR that changes the test of an approved scenario outside a `spec:` commit. When a change adds a required data field, every approved test that builds a model has to supply it, even though none of them checks the field. That happened twice: base size in #43 and Move in #46. Each time the build needed a `spec:` commit, a stop for the owner's approval, and a manual merge, because auto-merge skips PRs with `spec:` commits (ADR 0015). More required fields are coming (model height for line of sight, weapon kind), so this would recur on most rules changes.

## Decision

A change to an approved scenario's test is an **add-only setup edit** when all of these hold:

1. Every token of the old test body is still there, in order. Nothing is removed or replaced.
2. Nothing is added inside an assertion macro (`assert!`, `assert_eq!`, `assert_ne!` and the like), and no new assertion is added.
3. No added code token can skip, branch, rebind, negate or comment out what the test checks: no comments, `return`, `if`, `match`, loops, `let`, `mut`, `!`, `=`, `;`, `#` and the others listed in `ADD_ONLY_FORBIDDEN`. Text added inside a string literal (such as a TOML field) is allowed.

An add-only setup edit passes the judge in any commit and passes the tier 0 check. CI lists each one as a warning naming the test, so a reviewer can check the added values. Any other edit to an approved scenario's test still needs a `spec:` commit (code PR) or tier 1 (other PRs), as before.

## Alternatives considered

- **Keep `spec:` commits for these edits:** exact, but each new field pauses the build and turns off auto-merge for an edit that never changes what a test checks.
- **Shared test builders only:** a new field would touch one helper and no test bodies. But the helpers sit outside the judge (ADR 0013 already notes the gap), so this widens it more, and moving the approved tests onto builders is itself an approved-test edit that the tier check fails.
- **Compare assertion lines only:** simpler, but lets a commit replace setup values freely, which can change what a test proves.

## Consequences

- Adding a required field no longer stops a build, and its code PR can still auto-merge.
- An add-only edit can still weaken a test, for example by adding a Ward to a model the test expects to die. CI only warns, and a clean code PR auto-merges without anyone reading the warning. Revisit if a weakened test slips through; making the warning skip auto-merge is the next step.
- The check is a token heuristic, not a Rust parser. When it is unsure it treats the edit as a change, so the worst case is the old behavior: a `spec:` commit.
- Shared test helpers remain outside the judge, as ADR 0013 says.
