# 0005. Pass dice in as an argument, from an in-house SplitMix64 generator

- Status: Accepted
- Date: 2026-12-15
- Decided by: Austin
- Source: `add-attack-resolution` design.md (PR #2)
- Enforced by: rules crate tests (scripted dice, "Same seed, same rolls", "Replay an attack")

## Context

Every spec scenario pins exact die results ("the hit die shows 3"). Replays and bug reports need the same seed to give the same game forever, including after dependency upgrades.

## Decision

- Every rule that rolls dice takes a dice source as an argument. There is no global random generator.
- Tests use a scripted source that returns given results in order and fails loudly if asked for more.
- Games use a seeded source: SplitMix64, written in the repo, seeded with a `u64`, turned into a d6 by rejection sampling.
- Changing the generator or how it maps to a d6 breaks every saved replay, so it needs a new ADR.

## Alternatives considered

- **Global generator re-seeded per test:** rejected; hidden state, and one extra roll shifts every later result.
- **`rand` crate:** rejected; its standard generator does not promise the same sequence across versions.
- **Searching for seeds that produce wanted rolls:** rejected; brittle and unreadable.

## Consequences

Rule functions carry an extra argument. In return every scenario becomes an exact test, and saved games replay forever.
