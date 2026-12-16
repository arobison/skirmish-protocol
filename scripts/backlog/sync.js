// Backlog sync: mirrors the GitHub issues into the GitHub Project.
//
// ORG EMULATION (ADR 0010). This script exists because the backlog Project
// is owned by a personal account, not an organization. Personal-account
// Projects can only be written by a classic personal access token, and agent
// sessions can't read them at all. So the issues stay the source of truth
// (agents can read them) and this script copies them one way into the
// Project, which people use to view and filter. On an org, keep the script
// but swap the token for a GitHub App token; see ADR 0010 "Moving to an org".
//
// Sources of truth (all readable by agents through the REST API):
//   Rank       order of sub-issues under an open issue labeled `milestone`
//   Milestone  which `milestone` issue an issue is a sub-issue of
//   Stage      issue state + linked PRs (`Refs #N` spec PR, `Closes #N` code PR)
//              + the `exploring` label
//   Work type  the `change`, `spike` or `bug` label
//   Pillar     the first pillar number under "## Pillar" in the issue body
//   Approver   the `approver:pm` or `approver:eng` label (set at triage)
//
// The script never changes an issue's rank, parent, state, title or body.
// It writes only: the Project's fields and items, the issue's native GitHub
// milestone (so the Project can group by it), the `unplaced` label, and a
// default `approver:` label on placed issues that have none.

'use strict';

const STAGES = [
  { name: 'Intent', color: 'GRAY', description: 'Wanted; not explored yet' },
  { name: 'Exploring', color: 'BLUE', description: 'Labeled exploring; no spec PR yet' },
  { name: 'Spec review', color: 'YELLOW', description: 'Spec PR open (Refs #N)' },
  { name: 'Building', color: 'ORANGE', description: 'Spec merged, or code PR is a draft' },
  { name: 'Verify', color: 'PURPLE', description: 'Code PR ready for review (Closes #N)' },
  { name: 'Done', color: 'GREEN', description: 'Issue closed' },
];

const TYPES = [
  { label: 'change', name: 'Change', color: 'BLUE', description: 'One OpenSpec change' },
  { label: 'spike', name: 'Spike', color: 'PURPLE', description: 'Time-boxed question; ends in an ADR' },
  { label: 'bug', name: 'Bug', color: 'RED', description: 'Something is not working' },
];

// Numbers match docs/vision.md "Design pillars".
const PILLARS = [
  { name: '1 Real choices', color: 'BLUE', description: 'Every activation is a real choice' },
  { name: '2 Position over luck', color: 'GREEN', description: 'Position shifts the odds; dice never decide alone' },
  { name: '3 Learn in one match', color: 'YELLOW', description: 'Learn it in one match' },
  { name: '4 Fair online play', color: 'PURPLE', description: 'Fair online play' },
  { name: '5 One sitting', color: 'ORANGE', description: 'A match fits in one sitting' },
];

// Who approves the spec PR. Set at triage, when the issue is placed.
// Default: technical work (spikes) -> eng lead, everything else -> PM.
const APPROVERS = [
  { label: 'approver:pm', name: 'PM', color: 'BLUE', description: 'Product intent: the PM approves the spec PR' },
  { label: 'approver:eng', name: 'Eng', color: 'GREEN', description: 'Technical intent: the eng lead (or who they name) approves' },
];

const FIELD_SPECS = [
  { name: 'Stage', dataType: 'SINGLE_SELECT', options: STAGES },
  // ORG EMULATION: "Type" is reserved in Projects for GitHub's issue types,
  // which only organizations have. On an org, drop this field and the type
  // labels and set native issue types (Change, Spike, Bug) instead.
  { name: 'Work type', dataType: 'SINGLE_SELECT', options: TYPES },
  { name: 'Pillar', dataType: 'SINGLE_SELECT', options: PILLARS },
  { name: 'Rank', dataType: 'NUMBER' },
  { name: 'Approver', dataType: 'SINGLE_SELECT', options: APPROVERS },
];

const MILESTONE_LABEL = 'milestone';
const UNPLACED_LABEL = 'unplaced';
const EXPLORING_LABEL = 'exploring';

// ---------------------------------------------------------------------------
// Pure functions (unit-tested in sync.test.js)

const labelNames = (item) => (item.labels || []).map((l) => (typeof l === 'string' ? l : l.name));

// Issue numbers a PR body links with a closing keyword, and with "Refs".
// Requires digits, so `Closes #N` in prose doesn't count.
function parsePrLinks(body) {
  const text = body || '';
  const closes = new Set();
  const refs = new Set();
  for (const m of text.matchAll(/\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)\s+#(\d+)\b/gi)) closes.add(Number(m[1]));
  for (const m of text.matchAll(/\brefs?\s+#(\d+)\b/gi)) refs.add(Number(m[1]));
  return { closes, refs };
}

// First pillar number (1-5) listed under the "## Pillar" heading, or null.
function parsePillar(body) {
  const section = /^##\s+Pillars?\s*$([\s\S]*?)(?=^##\s|(?![\s\S]))/im.exec(body || '');
  if (!section) return null;
  const m = /^\s*(?:[-*]\s*)?(?:pillar\s*)?([1-5])\b/im.exec(section[1].replace(/<!--[\s\S]*?-->/g, ''));
  return m ? PILLARS[Number(m[1]) - 1].name : null;
}

// Approver from labels. If none: the default for a placed issue, else null.
// If both labels are set, PM wins (the tie default).
function approverOf(issue, placed) {
  const labels = labelNames(issue);
  const set = APPROVERS.filter((a) => labels.includes(a.label));
  if (set.length) return { name: set[0].name, label: set[0].label, fromLabel: true };
  if (!placed) return null;
  const d = labels.includes('spike') ? APPROVERS[1] : APPROVERS[0];
  return { name: d.name, label: d.label, fromLabel: false };
}

function typeOf(issue) {
  const labels = labelNames(issue);
  const t = TYPES.find((x) => labels.includes(x.label));
  return t ? t.name : null;
}

// prs: [{ number, state: 'open'|'closed', merged: bool, draft: bool, isSpec: bool, closes:Set, refs:Set }]
function deriveStage(issue, prs) {
  if (issue.state === 'closed') return 'Done';
  const n = issue.number;
  const codePrs = prs.filter((p) => p.closes.has(n));
  if (codePrs.some((p) => p.state === 'open' && !p.draft)) return 'Verify';
  if (codePrs.some((p) => p.state === 'open' && p.draft)) return 'Building';
  const specPrs = prs.filter((p) => p.isSpec && p.refs.has(n));
  if (specPrs.some((p) => p.merged)) return 'Building';
  if (specPrs.some((p) => p.state === 'open')) return 'Spec review';
  if (labelNames(issue).includes(EXPLORING_LABEL)) return 'Exploring';
  return 'Intent';
}

// "Milestone: first playable" -> "First playable"
function milestoneTitle(parentTitle) {
  const t = parentTitle.replace(/^\s*milestone\s*:\s*/i, '').trim();
  return t.charAt(0).toUpperCase() + t.slice(1);
}

// Works out what every issue should look like. Returns one entry per backlog issue:
// { number, nodeId, milestone, rank, stage, type, pillar, unplaced }
// parents: [{ number, title, subIssues: [number, ...] in rank order }] (open `milestone` issues)
function plan({ issues, parents, prs }) {
  const placement = new Map();
  for (const p of parents) {
    p.subIssues.forEach((num, i) => {
      if (!placement.has(num)) placement.set(num, { milestone: milestoneTitle(p.title), rank: i + 1 });
    });
  }
  return issues
    // `report` issues hold the weekly process report (ADR 0013), not backlog items.
    .filter((i) => !labelNames(i).includes(MILESTONE_LABEL) && !labelNames(i).includes('report'))
    .map((i) => {
      const place = placement.get(i.number) || null;
      const approver = approverOf(i, Boolean(place));
      return {
        number: i.number,
        nodeId: i.node_id,
        milestone: place ? place.milestone : null,
        rank: place && i.state === 'open' ? place.rank : null,
        stage: deriveStage(i, prs),
        type: typeOf(i),
        pillar: parsePillar(i.body),
        unplaced: i.state === 'open' && !place,
        approver: approver ? approver.name : null,
        addApproverLabel: approver && !approver.fromLabel && i.state === 'open' ? approver.label : null,
        currentMilestone: i.milestone ? i.milestone.title : null,
        labels: labelNames(i),
      };
    });
}

// ---------------------------------------------------------------------------
// GitHub I/O

const GQL_FIELDS = `
  fields(first: 50) {
    nodes {
      ... on ProjectV2FieldCommon { id name dataType }
      ... on ProjectV2SingleSelectField { options { id name } }
    }
  }`;

async function loadProject(gql, ownerType, owner, number) {
  const root = ownerType === 'organization' ? 'organization' : 'user';
  const q = `query($owner: String!, $number: Int!) { ${root}(login: $owner) { projectV2(number: $number) { id title ${GQL_FIELDS} } } }`;
  const res = await gql(q, { owner, number });
  const project = res[root] && res[root].projectV2;
  if (!project) throw new Error(`Project ${owner}/${number} not found or not readable with this token`);
  return project;
}

async function ensureFields(gql, project, core, dryRun) {
  const byName = new Map(project.fields.nodes.filter((f) => f && f.name).map((f) => [f.name, f]));
  for (const spec of FIELD_SPECS) {
    const existing = byName.get(spec.name);
    if (existing) {
      if (spec.options) {
        const have = new Set((existing.options || []).map((o) => o.name));
        const missing = spec.options.filter((o) => !have.has(o.name)).map((o) => o.name);
        if (missing.length) core.warning(`Project field ${spec.name} is missing options: ${missing.join(', ')}. Add them in the Project settings.`);
      }
      continue;
    }
    core.info(`Creating Project field ${spec.name}`);
    if (dryRun) continue;
    const input = { projectId: project.id, dataType: spec.dataType, name: spec.name };
    if (spec.options) input.singleSelectOptions = spec.options.map(({ name, color, description }) => ({ name, color, description }));
    try {
      await gql(
        `mutation($input: CreateProjectV2FieldInput!) { createProjectV2Field(input: $input) { clientMutationId } }`,
        { input },
      );
    } catch (e) {
      // Keep syncing the other fields; this one is skipped until fixed.
      core.warning(`Could not create Project field ${spec.name}: ${(e.errors || []).map((x) => x.message).join('; ') || e.message}`);
    }
  }
  return dryRun ? project : loadProjectAgain(gql, project);
}

async function loadProjectAgain(gql, project) {
  const res = await gql(`query($id: ID!) { node(id: $id) { ... on ProjectV2 { id title ${GQL_FIELDS} } } }`, { id: project.id });
  return res.node;
}

async function loadItems(gql, projectId) {
  const items = [];
  let after = null;
  for (;;) {
    const res = await gql(
      `query($id: ID!, $after: String) { node(id: $id) { ... on ProjectV2 { items(first: 100, after: $after) {
        pageInfo { hasNextPage endCursor }
        nodes { id content { ... on Issue { id } }
          fieldValues(first: 30) { nodes {
            ... on ProjectV2ItemFieldSingleSelectValue { name field { ... on ProjectV2FieldCommon { name } } }
            ... on ProjectV2ItemFieldNumberValue { number field { ... on ProjectV2FieldCommon { name } } }
          } } } } } } }`,
      { id: projectId, after },
    );
    const page = res.node.items;
    items.push(...page.nodes);
    if (!page.pageInfo.hasNextPage) return items;
    after = page.pageInfo.endCursor;
  }
}

function currentValues(item) {
  const v = {};
  for (const fv of item.fieldValues.nodes) {
    if (!fv || !fv.field) continue;
    v[fv.field.name] = fv.name !== undefined ? fv.name : fv.number;
  }
  return v;
}

async function loadRepoData(github, owner, repo) {
  const all = await github.paginate(github.rest.issues.listForRepo, { owner, repo, state: 'all', per_page: 100 });
  const issues = all.filter((i) => !i.pull_request);
  const parents = [];
  for (const p of issues.filter((i) => i.state === 'open' && labelNames(i).includes(MILESTONE_LABEL))) {
    const subs = await github.paginate('GET /repos/{owner}/{repo}/issues/{issue_number}/sub_issues', {
      owner, repo, issue_number: p.number, per_page: 100,
    });
    parents.push({ number: p.number, title: p.title, subIssues: subs.map((s) => s.number) });
  }
  const rawPrs = await github.paginate(github.rest.pulls.list, { owner, repo, state: 'all', per_page: 100 });
  const prs = [];
  for (const p of rawPrs) {
    const { closes, refs } = parsePrLinks(p.body);
    if (!closes.size && !refs.size) continue;
    let isSpec = labelNames(p).includes('spec');
    if (!isSpec && refs.size) {
      const files = await github.paginate(github.rest.pulls.listFiles, { owner, repo, pull_number: p.number, per_page: 100 });
      isSpec = files.some((f) => /^openspec\/changes\/(?!archive\/)[^/]+\/proposal\.md$/.test(f.filename));
    }
    prs.push({ number: p.number, state: p.state, merged: Boolean(p.merged_at), draft: Boolean(p.draft), isSpec, closes, refs });
  }
  return { issues, parents, prs };
}

// Native milestones and the `unplaced` label, with the workflow's GITHUB_TOKEN.
async function syncIssues(github, owner, repo, planned, parents, core, dryRun) {
  const managed = new Set(parents.map((p) => milestoneTitle(p.title)));
  const existing = await github.paginate(github.rest.issues.listMilestones, { owner, repo, state: 'all', per_page: 100 });
  const numberByTitle = new Map(existing.map((m) => [m.title, m.number]));
  for (const title of managed) {
    if (numberByTitle.has(title)) continue;
    core.info(`Creating milestone "${title}"`);
    if (!dryRun) numberByTitle.set(title, (await github.rest.issues.createMilestone({ owner, repo, title })).data.number);
  }
  for (const p of planned) {
    if (p.milestone && p.currentMilestone !== p.milestone) {
      core.info(`#${p.number}: milestone -> ${p.milestone}`);
      if (!dryRun) await github.rest.issues.update({ owner, repo, issue_number: p.number, milestone: numberByTitle.get(p.milestone) });
    } else if (!p.milestone && p.currentMilestone && managed.has(p.currentMilestone)) {
      core.info(`#${p.number}: milestone cleared (no longer a sub-issue)`);
      if (!dryRun) await github.rest.issues.update({ owner, repo, issue_number: p.number, milestone: null });
    }
    if (p.addApproverLabel) {
      core.info(`#${p.number}: + ${p.addApproverLabel} (default)`);
      if (!dryRun) await github.rest.issues.addLabels({ owner, repo, issue_number: p.number, labels: [p.addApproverLabel] });
    }
    const hasUnplaced = p.labels.includes(UNPLACED_LABEL);
    if (p.unplaced && !hasUnplaced) {
      core.info(`#${p.number}: + ${UNPLACED_LABEL}`);
      if (!dryRun) await github.rest.issues.addLabels({ owner, repo, issue_number: p.number, labels: [UNPLACED_LABEL] });
    } else if (!p.unplaced && hasUnplaced) {
      core.info(`#${p.number}: - ${UNPLACED_LABEL}`);
      if (!dryRun) await github.rest.issues.removeLabel({ owner, repo, issue_number: p.number, name: UNPLACED_LABEL });
    }
  }
}

async function syncProject(gql, project, planned, core, dryRun) {
  const fields = new Map(project.fields.nodes.filter((f) => f && f.name).map((f) => [f.name, f]));
  const items = await loadItems(gql, project.id);
  const itemByIssue = new Map(items.filter((i) => i.content && i.content.id).map((i) => [i.content.id, i]));

  for (const p of planned) {
    let item = itemByIssue.get(p.nodeId);
    if (!item) {
      core.info(`#${p.number}: add to Project`);
      if (dryRun) continue;
      const res = await gql(
        `mutation($p: ID!, $c: ID!) { addProjectV2ItemById(input: { projectId: $p, contentId: $c }) { item { id } } }`,
        { p: project.id, c: p.nodeId },
      );
      item = { id: res.addProjectV2ItemById.item.id, fieldValues: { nodes: [] } };
    }
    const have = currentValues(item);
    const want = { Stage: p.stage, 'Work type': p.type, Pillar: p.pillar, Rank: p.rank, Approver: p.approver };
    for (const [name, value] of Object.entries(want)) {
      const field = fields.get(name);
      if (!field) continue;
      const current = have[name] === undefined ? null : have[name];
      if (current === value) continue;
      core.info(`#${p.number}: ${name} ${current === null ? '(empty)' : current} -> ${value === null ? '(empty)' : value}`);
      if (dryRun) continue;
      if (value === null) {
        await gql(
          `mutation($p: ID!, $i: ID!, $f: ID!) { clearProjectV2ItemFieldValue(input: { projectId: $p, itemId: $i, fieldId: $f }) { clientMutationId } }`,
          { p: project.id, i: item.id, f: field.id },
        );
        continue;
      }
      let v;
      if (field.dataType === 'NUMBER') v = { number: value };
      else {
        const opt = (field.options || []).find((o) => o.name === value);
        if (!opt) { core.warning(`Field ${name} has no option "${value}"`); continue; }
        v = { singleSelectOptionId: opt.id };
      }
      await gql(
        `mutation($p: ID!, $i: ID!, $f: ID!, $v: ProjectV2FieldValue!) { updateProjectV2ItemFieldValue(input: { projectId: $p, itemId: $i, fieldId: $f, value: $v }) { clientMutationId } }`,
        { p: project.id, i: item.id, f: field.id, v },
      );
    }
  }
}

// Entry point for actions/github-script.
async function main({ github, context, core, getOctokit }) {
  const { owner, repo } = context.repo;
  const dryRun = process.env.DRY_RUN === 'true';
  const data = await loadRepoData(github, owner, repo);
  const planned = plan(data);
  core.info(`${planned.length} backlog issues; ${data.parents.length} milestone parent(s); ${data.prs.length} linked PRs${dryRun ? ' (dry run)' : ''}`);

  await syncIssues(github, owner, repo, planned, data.parents, core, dryRun);

  const token = process.env.PROJECT_TOKEN;
  if (!token) {
    core.warning('PROJECT_TOKEN is empty, so the Project was not updated. Add the ORG_EMULATION_PROJECT_TOKEN repo secret (ADR 0010).');
    return;
  }
  // A GraphQL client that sends the Project token instead of GITHUB_TOKEN.
  // (getOctokit is only injected by github-script v9+.)
  const gql = typeof getOctokit === 'function'
    ? getOctokit(token).graphql
    : new github.constructor({ auth: token }).graphql;
  let project = await loadProject(gql, process.env.PROJECT_OWNER_TYPE, process.env.PROJECT_OWNER, Number(process.env.PROJECT_NUMBER));
  project = await ensureFields(gql, project, core, dryRun);
  await syncProject(gql, project, planned, core, dryRun);
}

module.exports = { main, plan, deriveStage, parsePillar, parsePrLinks, milestoneTitle, typeOf, approverOf, APPROVERS, STAGES, PILLARS, TYPES };
