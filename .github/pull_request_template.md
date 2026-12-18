<!--
Pick ONE tier and add its label (tier-0, tier-1 or tier-2). CI checks it (ADR 0013).
A code PR with no label takes its spec PR's tier.

- tier-0: no observable behavior change (refactor, tooling, docs, a fix that
  restores specified behavior). One PR. May not add or change requirements
  or the test of an approved scenario (add-only setup edits excepted, ADR 0019).
- tier-1: new or changed behavior. Spec PR ("Refs #N"), then code PR ("Closes #N").
- tier-2: tier 1 plus a design review: a new public interface or data format,
  impact on other teams, or high uncertainty. The spec PR adds an ADR or a
  "Design review: <link>" line.
-->

Refs #  <!-- spec PR; a code PR says "Closes #N" instead -->

## What and why

<!-- One or two sentences. Which docs/vision.md pillar it serves, for a spec PR. -->

## How to review

<!--
Spec PR: read proposal.md and the scenarios; CI pre-review covers structure,
size and conventions.
Code PR: read the verify report and the scenario-to-test table in the
"Process checks" run, then the diff only where it is risky.
-->

## Assumptions and open questions

None
