// Unit tests for the backlog sync's pure functions. Run: node --test scripts/backlog/
'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { plan, deriveStage, parsePillar, parsePrLinks, milestoneTitle, approverOf } = require('./sync.js');

const issue = (number, extra = {}) => ({ number, node_id: `I_${number}`, state: 'open', labels: [], body: '', milestone: null, ...extra });
const pr = (number, body, extra = {}) => ({ number, state: 'open', merged: false, draft: false, isSpec: false, ...parsePrLinks(body), ...extra });

test('PR links need digits and a keyword', () => {
  const { closes, refs } = parsePrLinks('Closes #7. Fixes #8, resolved #9. Refs #10. Says `Closes #N` and `Refs #N`. #11 alone.');
  assert.deepEqual([...closes], [7, 8, 9]);
  assert.deepEqual([...refs], [10]);
  assert.equal(parsePrLinks(null).closes.size, 0);
});

test('stage: open issue with nothing linked is Intent', () => {
  assert.equal(deriveStage(issue(7), []), 'Intent');
});

test('stage: exploring label', () => {
  assert.equal(deriveStage(issue(7, { labels: [{ name: 'exploring' }] }), []), 'Exploring');
});

test('stage: open spec PR beats exploring label', () => {
  const i = issue(7, { labels: [{ name: 'exploring' }] });
  assert.equal(deriveStage(i, [pr(30, 'Refs #7', { isSpec: true })]), 'Spec review');
});

test('stage: a docs PR that says Refs #7 is not a spec PR', () => {
  assert.equal(deriveStage(issue(7), [pr(30, 'Refs #7')]), 'Intent');
});

test('stage: closed unmerged spec PR does not count', () => {
  assert.equal(deriveStage(issue(7), [pr(30, 'Refs #7', { isSpec: true, state: 'closed' })]), 'Intent');
});

test('stage: merged spec PR is Building', () => {
  assert.equal(deriveStage(issue(7), [pr(30, 'Refs #7', { isSpec: true, state: 'closed', merged: true })]), 'Building');
});

test('stage: draft code PR is Building, ready code PR is Verify', () => {
  const spec = pr(30, 'Refs #7', { isSpec: true, state: 'closed', merged: true });
  assert.equal(deriveStage(issue(7), [spec, pr(31, 'Closes #7', { draft: true })]), 'Building');
  assert.equal(deriveStage(issue(7), [spec, pr(31, 'Closes #7')]), 'Verify');
});

test('stage: closed issue is Done whatever its PRs say', () => {
  assert.equal(deriveStage(issue(7, { state: 'closed' }), [pr(31, 'Closes #7')]), 'Done');
});

test('pillar: first number under the Pillar heading', () => {
  const body = '## Intent\n\nPlay 3 rounds.\n\n## Pillar\n\n- 1. Every activation\n- 5. One sitting\n\n## Notes\n\n4 things';
  assert.equal(parsePillar(body), '1 Real choices');
});

test('pillar: heading without a number, template comment, or no heading', () => {
  assert.equal(parsePillar('## Pillar\n\n<!-- Which pillar, e.g. 2 -->\n\n## Notes\n- 3. x'), null);
  assert.equal(parsePillar('## Intent\n\n- 3. x'), null);
  assert.equal(parsePillar(undefined), null);
});

test('pillar: "Pillar 4" style and last section in body', () => {
  assert.equal(parsePillar('## Pillar\nPillar 4: fair play'), '4 Fair online play');
});

test('milestone title from parent issue title', () => {
  assert.equal(milestoneTitle('Milestone: first playable'), 'First playable');
  assert.equal(milestoneTitle('Beta'), 'Beta');
});

test('plan: rank follows sub-issue order; unplaced and parent handled', () => {
  const issues = [
    issue(21, { labels: [{ name: 'milestone' }], title: 'Milestone: first playable' }),
    issue(7, { labels: [{ name: 'change' }] }),
    issue(9, { labels: [{ name: 'spike' }] }),
    issue(8, { state: 'closed', labels: [{ name: 'change' }] }),
    issue(19, { labels: [{ name: 'unplaced' }] }),
    issue(40, { labels: [{ name: 'report' }], title: 'Weekly process report' }),
  ];
  const parents = [{ number: 21, title: 'Milestone: first playable', subIssues: [9, 8, 7] }];
  const out = Object.fromEntries(plan({ issues, parents, prs: [] }).map((p) => [p.number, p]));
  assert.equal(out[21], undefined, 'milestone parent is not a backlog item');
  assert.equal(out[40], undefined, 'the process report issue is not a backlog item');
  assert.equal(out[9].rank, 1);
  assert.equal(out[8].rank, null, 'closed issues have no rank');
  assert.equal(out[8].milestone, 'First playable');
  assert.equal(out[8].stage, 'Done');
  assert.equal(out[7].rank, 3);
  assert.equal(out[7].type, 'Change');
  assert.equal(out[9].type, 'Spike');
  assert.equal(out[7].unplaced, false);
  assert.equal(out[19].unplaced, true);
  assert.equal(out[19].milestone, null);
  assert.equal(out[19].type, null);
});

test('plan: an issue under two milestones keeps the first', () => {
  const parents = [
    { number: 21, title: 'Milestone: first playable', subIssues: [7] },
    { number: 40, title: 'Milestone: beta', subIssues: [10, 7] },
  ];
  const out = plan({ issues: [issue(7), issue(10)], parents, prs: [] });
  assert.equal(out[0].milestone, 'First playable');
  assert.equal(out[1].rank, 1);
});

test('approver: label wins; placed issues get a default from type; unplaced get none', () => {
  assert.deepEqual(approverOf(issue(7, { labels: [{ name: 'spike' }, { name: 'approver:pm' }] }), true), { name: 'PM', label: 'approver:pm', fromLabel: true });
  assert.equal(approverOf(issue(7, { labels: [{ name: 'spike' }] }), true).name, 'Eng');
  assert.equal(approverOf(issue(7, { labels: [{ name: 'change' }] }), true).name, 'PM');
  assert.equal(approverOf(issue(7, { labels: [{ name: 'change' }] }), false), null);
  assert.equal(approverOf(issue(7, { labels: [{ name: 'approver:eng' }] }), false).name, 'Eng');
});

test('approver: both labels set means PM (the tie default)', () => {
  assert.equal(approverOf(issue(7, { labels: [{ name: 'approver:eng' }, { name: 'approver:pm' }] }), true).name, 'PM');
});

test('plan: default approver label is added only to open placed issues without one', () => {
  const parents = [{ number: 21, title: 'Milestone: first playable', subIssues: [7, 9, 8, 10] }];
  const issues = [
    issue(7, { labels: [{ name: 'change' }] }),
    issue(9, { labels: [{ name: 'spike' }] }),
    issue(8, { state: 'closed', labels: [{ name: 'change' }] }),
    issue(10, { labels: [{ name: 'spike' }, { name: 'approver:pm' }] }),
    issue(19),
  ];
  const out = Object.fromEntries(plan({ issues, parents, prs: [] }).map((p) => [p.number, p]));
  assert.equal(out[7].addApproverLabel, 'approver:pm');
  assert.equal(out[9].addApproverLabel, 'approver:eng');
  assert.equal(out[8].addApproverLabel, null);
  assert.equal(out[8].approver, 'PM');
  assert.equal(out[10].addApproverLabel, null);
  assert.equal(out[10].approver, 'PM');
  assert.equal(out[19].approver, null);
  assert.equal(out[19].addApproverLabel, null);
});
