# 0001. Record cross-change decisions as ADRs

- Status: Accepted
- Date: 2026-12-16
- Decided by: Austin
- Enforced by: review

## Context

OpenSpec has no place for decisions that outlive one change. A change's `design.md` is archived with it, so a rule like "the rules crate has no floats" would sit in an archived folder that the next agent is unlikely to read. Chat decisions are worse: they live only in memory.

## Decision

Decisions that later changes must obey are recorded as ADRs in `docs/decisions/`, numbered, in the format in `template.md`. Agents read the index before writing a `design.md`. A `design.md` that contradicts an Accepted ADR is blocked until a new ADR supersedes the old one.

## Alternatives considered

- **Keep them in `design.md` only:** rejected, because they get archived with the change and are hard to find.
- **Put them in `openspec/config.yaml` context:** rejected as the home for the reasoning, because that context is injected into every artifact prompt and must stay short. The context names the rules in one line each and points here.

## Consequences

One more place to update when a cross-change decision is made. In return, a rule's reason survives rebalancing and refactors, and CI checks can point at a document that explains them.
