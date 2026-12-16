# Backlog: issues, the Project, and triage

The backlog is GitHub issues. The [Project](https://github.com/users/arobison/projects/1) is a read-mostly view of them, kept up to date by `.github/workflows/backlog-sync.yml` (ADR 0010). Edit the issues, not the Project fields: the sync overwrites Stage, Work type, Pillar, Rank and Approver.

> **ORG EMULATION.** The Project lives in a personal account, so the sync needs a classic personal access token in repo secret `ORG_EMULATION_PROJECT_TOKEN`. ADR 0010 says how to replace it after a move to an organization.

## Where each value comes from

| Project field | Set by | Source on the issue |
| --- | --- | --- |
| Milestone (built in) | sync | Which open `milestone` issue it is a sub-issue of (now #21) |
| Rank | sync | Its position in that issue's sub-issue list; empty when closed or unplaced |
| Stage | sync | See below |
| Work type | sync | Label `change`, `spike` or `bug`. **ORG EMULATION:** `Type` is reserved for GitHub issue types, which only orgs have; on an org, use issue types instead |
| Pillar | sync | First pillar number under `## Pillar` in the body (`docs/vision.md`) |
| `unplaced` label | sync | Added to any open issue that is not a sub-issue of a milestone; removed when placed |
| Approver | sync | Label `approver:pm` or `approver:eng`. When a placed issue has neither, the sync adds the default (below) |

**Stage**, first rule that matches wins:

1. **Done:** the issue is closed.
2. **Verify:** an open, ready-for-review PR says `Closes #N` (the code PR).
3. **Building:** a draft PR says `Closes #N`, or a spec PR that says `Refs #N` has merged.
4. **Spec review:** an open spec PR says `Refs #N`. A spec PR is labeled `spec` or adds `openspec/changes/<change>/proposal.md`.
5. **Exploring:** the issue has the `exploring` label. Add it when explore starts.
6. **Intent:** anything else.

## Views

| View | Layout | Filter | Group / sort | Use it for |
| --- | --- | --- | --- | --- |
| Backlog | Table | `is:open` | Group by Milestone, sort by Rank ascending | Seeing the ranked plan |
| Triage | Table | `is:open label:unplaced` | Sort by created, newest first | The weekly triage pass |
| Flow | Board, columns by Stage | `-stage:Intent` | Hide the Intent column | What is moving, what is stuck |

Columns for the table views: Title, Stage, Work type, Pillar, Approver, Rank, Assignees, Labels.

For people outside the team, link the [milestone page](https://github.com/arobison/skirmish-protocol/milestones): it shows each milestone's progress. A Roadmap (timeline) view needs start and target dates on every item, which this team doesn't estimate, so there isn't one.

## Approver

Each intent has one named approver for its spec PR, decided at triage when it is placed, not at review time. Why: deciding at review is a hidden extra step, and an argument nobody needs.

- **`approver:pm`**, the PM: product intents, anything a player sees or does. This is also the default, and the tie-breaker.
- **`approver:eng`**, the eng lead or whoever they name: technical intents, such as a spike, a performance target, ADR-driven or infrastructure work. Spikes default to this.
- **The spec PR inherits it.** The agent that opens the spec PR copies the issue's `approver:` label onto it and requests that person's review. The other side is consulted: they comment, but the merge is the approver's call. Design.md stays the engineer's say either way.
- **Relabeling is cheap.** If explore shows a technical intent has real player impact, or the reverse, whoever placed it swaps the label. The sync never overwrites a label that is already set.

## Triage

1. **Intake.** Anyone opens an issue from the intent template. The sync labels it `unplaced`, so it can't slip into the ranked list unnoticed.
2. **Pre-triage.** For issues opened by the owner or collaborators, `.github/workflows/pre-triage.yml` posts one comment with suggestions: possible duplicates, pillars served or conflicted, dependencies, type, milestone and approver. It labels the issue `pre-triaged`, plus `possible-duplicate` or `pillar-conflict` when they apply. It never ranks, places or closes. Issues from anyone else wait for step 3.
3. **Weekly pass, about 15 minutes.** A summary of the open `unplaced` issues arrives once a week. For each one, the owner places, parks or closes it (below). Placing includes checking the approver label.

## Ranking and placing work

- **Rank:** reorder the sub-issues on the milestone issue (#21). The Project catches up within 30 minutes. Dragging rows in the Project does nothing lasting.
- **Place:** add the issue as a sub-issue of a milestone issue, at the position you want.
- **Park:** leave it unplaced. That is a fine state for an idea.
- **Close:** close it with a one-line reason.

Only the owner ranks, places and closes. Agents never reorder a milestone's sub-issues.

## Setup (once)

1. The owner creates a classic PAT at <https://github.com/settings/tokens/new> with only the `project` scope and an expiry of 90 days or less, and saves it as repo secret `ORG_EMULATION_PROJECT_TOKEN` (Settings → Secrets and variables → Actions). Never paste it anywhere else.
2. Run **Backlog sync** from the Actions tab, first with *dry run* to read the log, then for real. The first real run creates the Stage, Work type, Pillar and Rank fields.
3. Create the three views above in the Project (GitHub has no API for views).
