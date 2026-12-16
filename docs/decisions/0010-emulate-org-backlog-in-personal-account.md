# 0010. Emulate an organization's backlog tooling in a personal account

- Status: Accepted
- Date: 2026-12-16
- Decided by: Austin
- Enforced by: review; every workaround is tagged `ORG EMULATION` (`grep -rn "ORG EMULATION" .github scripts docs AGENTS.md`)

## Context

The repo and its backlog Project live in Austin's personal account. A small team will use them, and the repo may move to a GitHub organization later. Without an org:

- A Project owned by a user can only be written from Actions with a **classic** personal access token (PAT). GitHub Apps and fine-grained PATs can't write user Projects; the workflow's `GITHUB_TOKEN` can't touch Projects at all.
- Agent sessions here can't read Projects (no GraphQL), only issues through REST.
- There are no org teams, so "the team" is the owner plus repo collaborators.

## Decision

1. **Issues are the source of truth; the Project mirrors them, one way.** Rank is the sub-issue order under the open `milestone` issue. Stage comes from issue state, linked PRs and the `exploring` label. Type and pillar come from labels and the issue body. Nobody edits those fields in the Project; edits there are overwritten.
2. **`.github/workflows/backlog-sync.yml` does the mirroring** with `scripts/backlog/sync.js`, on issue and PR events and every 30 minutes. It also sets the native GitHub milestone and the `unplaced` label from the sub-issue tree.
3. **ORG EMULATION:** the sync writes the Project with repo secret `ORG_EMULATION_PROJECT_TOKEN`, a classic PAT with only the `project` scope, made by the owner, expiring in at most 90 days.
4. **Mark every workaround.** Anything that exists only because this is not an org carries an `ORG EMULATION` comment that says how to replace it.

## Alternatives considered

- **Move to an org now:** the clean answer, but not wanted yet. This ADR keeps the move cheap.
- **Rank in the Project, issues follow:** agents can't read the Project, so they would plan from a stale order.
- **Two rank lists kept by hand:** they drift within a week.
- **Built-in Project workflows only:** they set Done on close and auto-add items, but can't derive Spec review, Building or Verify, or copy rank.

## Consequences

- One classic PAT can write every Project Austin owns, not only this one. The workflow uses it only for this Project, and it lives only in the repo secret. Renew it before it expires; the sync warns and skips the Project when it is missing.
- People reorder work on issue #21's sub-issue list, not by dragging in the Project.

## Moving to an org

1. Transfer the repo; move or recreate Project 1 under the org with the same field names.
2. Create a GitHub App with "Organization projects: Read and write", install it, and mint its token in the workflow with `actions/create-github-app-token`.
3. Set `PROJECT_OWNER_TYPE: organization`, delete `ORG_EMULATION_PROJECT_TOKEN`, revoke the PAT.
4. Switch to native issue types (Change, Spike, Bug): drop the `Work type` field and the type labels. Projects reserve the name `Type` for them.
5. Replace collaborator lists with org teams (`CODEOWNERS`, triage rights).
6. Remove the `ORG EMULATION` markers, and supersede this ADR with one that records the org setup.
