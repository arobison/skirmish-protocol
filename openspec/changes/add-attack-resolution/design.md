# Design

## Context

This is the first code in the repository (see proposal.md, Why). There is no board, UI or network yet, so the rules core runs headless and is exercised only by tests. The specs fix behavior; this document covers how that behavior is built and tested.

## Goals / Non-Goals

**Goals:**
- A rules core that is a pure function of its inputs and a dice source, so every spec scenario can become an automated test.
- Tests that pin each die result exactly, instead of relying on luck or on a particular seed.

**Non-Goals:**
- Choosing a random number algorithm for its quality beyond passing the fairness check below.
- Performance work. Attack sizes in this game are tens of dice, not millions.

## Decisions

### Tech stack: NOT YET DECIDED

This must be decided before `tasks.md` is written, because it changes the task breakdown. It is the next conversation on this change, not a deferrable open question.

### Dice are passed in, never global

Every rule that rolls dice receives a dice source as an argument. There are two kinds of dice source:
- **Seeded:** produces the reproducible sequence the `dice` spec requires.
- **Scripted (test only):** returns a fixed list of results in order, and raises an error if asked for more rolls than it was given. An error is better than silently wrapping around, because running out means the test's assumptions about the roll count are wrong.

Scenarios such as "the hit die shows 3" are written as tests with a scripted source.

*Alternatives considered:* a global random generator re-seeded per test (rejected: hidden state, and a single extra roll anywhere shifts every later result); searching for a seed that happens to produce the wanted rolls (rejected: brittle and unreadable).

### Fairness check for the seeded source

The `dice` spec's "faces are fair" scenario is tested with a chi-squared goodness-of-fit test over 60,000 rolls from a fixed seed, failing below the 1% significance level. The seed is fixed so the test result never changes from run to run. The test only catches a broken generator, such as an off-by-one that never rolls a 6. It does not certify the quality of the randomness.

*Alternative considered:* fixed bounds such as "each face between 9,500 and 10,500" (rejected: the bounds are arbitrary and say nothing about the actual statistical risk).

### Harm table uses integer comparisons

"At least double" is `Power >= 2 * Resilience` and "half or less" is `2 * Power <= Resilience`. Comparing doubled integers avoids rounding, which is the bug the "Power 3 against Resilience 5" scenario exists to catch.

## Risks / Trade-offs

- [The roll log grows with every attack] → It is small for realistic attack sizes. Revisit if a later change resolves many attacks at once.
- [Placeholder stat names may be renamed] → Names come from the glossary in `openspec/config.yaml`. Renaming before archive means a find and replace across the specs and this file.
