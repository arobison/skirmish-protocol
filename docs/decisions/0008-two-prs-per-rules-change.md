# 0008. Use two PRs per rules change

- Status: Accepted
- Date: 2026-12-15
- Decided by: Austin
- Source: AGENTS.md (PR #2, commit 14b79d8)
- Enforced by: review

## Context

Changes depend on each other (turn sequence, then movement, then line of sight, then online play). The next change needs the approved spec on `main` to plan against. But `openspec/specs/` on `main` must match the code, so archive cannot happen before the code exists.

## Decision

- **Spec PR:** proposal, specs, design and tasks. It merges when the team approves it. The merge is the approval and the signal to start building.
- **Code PR:** the implementation, any spec fixes found while building, and the archive. It merges only after verify and archive.
- Small changes with no requirement change stay one PR. Docs and process changes (like this ADR) are one PR.

## Alternatives considered

- **One PR per change, merged after archive:** rejected; the approved spec sits in a draft PR, and dependent changes cannot build on it.
- **Merge spec and code together without a separate spec review:** rejected; it reviews specs after the code is written, when changing them is most expensive.

## Consequences

Between the two merges, `main` holds an approved but unarchived change. Raise any change that stays in that state for more than two review meetings.
