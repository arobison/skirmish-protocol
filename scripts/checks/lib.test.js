'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const lib = require('./lib');

test('slug matches the repo test naming', () => {
  assert.equal(lib.slug('Natural 1 against the best save'), 'natural_1_against_the_best_save');
  assert.equal(lib.slug('Armor pushed past 6+'), 'armor_pushed_past_6_plus');
  assert.equal(lib.slug("Two passes in a row end the round"), 'two_passes_in_a_row_end_the_round');
});

const DELTA = `# Spec Delta

## Purpose

Why it exists.

## ADDED Requirements

### Requirement: Rounds
A match SHALL last a fixed number of rounds.

#### Scenario: Five rounds
- **GIVEN** a match with 5 rounds
- **WHEN** round 5 ends
- **THEN** the match ends

## MODIFIED Requirements

### Requirement: Order of rolls
Rolls SHALL go in order.

#### Scenario: Only hits roll to harm
- **GIVEN** x
- **WHEN** y
- **THEN** z

## REMOVED Requirements

### Requirement: Old thing
**Reason**: gone
`;

test('parseSpec reads delta sections, requirements and scenarios', () => {
  const r = lib.parseSpec(DELTA);
  assert.deepEqual(
    r.map((x) => [x.section, x.name, x.scenarios.map((s) => s.name)]),
    [
      ['ADDED', 'Rounds', ['Five rounds']],
      ['MODIFIED', 'Order of rolls', ['Only hits roll to harm']],
      ['REMOVED', 'Old thing', []],
    ],
  );
  assert.match(r[0].text, /SHALL last/);
});

const RUST = `
fn helper() -> u8 { 1 }

#[cfg(test)]
mod tests {
    #[test]
    fn five_rounds() {
        let s = "a } brace in a string";
        let c = '}';
        // a } in a comment
        assert_eq!(1, 1);
    }

    // Scenario: Only hits roll to harm
    #[test]
    #[should_panic]
    fn hits_then_harm() {
        if true { panic!() }
    }

    fn not_a_test() {}
}
`;

test('findTests finds #[test] fns, their bodies and Scenario comments', () => {
  const t = lib.findTests(RUST);
  assert.deepEqual(
    t.map((x) => [x.name, x.scenarios]),
    [
      ['five_rounds', []],
      ['hits_then_harm', ['Only hits roll to harm']],
    ],
  );
  assert.ok(t[0].body.trim().endsWith('assert_eq!(1, 1);\n    }'));
  assert.ok(t[1].body.includes('panic!()'));
});

test('coverage maps scenarios to tests by name or comment', () => {
  const idx = lib.indexTests({ 'crates/x/src/lib.rs': RUST });
  const req = lib.requiredScenarios({}, { 'openspec/changes/c/specs/a/spec.md': DELTA });
  const cov = lib.coverage(req, idx);
  assert.deepEqual(
    cov.map((r) => [r.scenario, r.tests]),
    [
      ['Five rounds', ['crates/x/src/lib.rs::five_rounds']],
      ['Only hits roll to harm', ['crates/x/src/lib.rs::hits_then_harm']],
    ],
  );
});

const LIVING = `# attack

### Requirement: Order of rolls
Rolls SHALL go in order.

#### Scenario: Only hits roll to harm
- x

### Requirement: Save
Saves SHALL work.

#### Scenario: Save fails
- x
`;

test('protectedScenarios drops scenarios an approved delta changes', () => {
  const prot = lib.protectedScenarios({ 'openspec/specs/attack/spec.md': LIVING }, { d: DELTA });
  assert.deepEqual([...prot], ['save_fails']);
  const none = lib.protectedScenarios({ 'openspec/specs/attack/spec.md': LIVING }, {});
  assert.deepEqual([...none].sort(), ['only_hits_roll_to_harm', 'save_fails']);
});

test('classify tells spec, code, small and other PRs apart', () => {
  const A = (path) => ({ status: 'A', path });
  const M = (path) => ({ status: 'M', path });
  assert.equal(lib.classify([A('openspec/changes/new-thing/proposal.md'), A('openspec/changes/new-thing/tasks.md')], ['old']).kind, 'spec');
  assert.equal(lib.classify([M('openspec/changes/old/tasks.md'), M('crates/rules/src/lib.rs')], ['old']).kind, 'code');
  const archived = lib.classify(
    [{ status: 'R100', oldPath: 'openspec/changes/old/tasks.md', path: 'openspec/changes/archive/2026-12-20-old/tasks.md' }],
    ['old'],
  );
  assert.deepEqual([archived.kind, archived.codeChanges], ['code', ['old']]);
  assert.equal(lib.classify([A('openspec/changes/archive/2026-12-20-tiny/proposal.md')], ['old']).kind, 'small');
  assert.equal(lib.classify([M('README.md')], ['old']).kind, 'other');
  assert.equal(lib.classify([A('openspec/changes/new-thing/proposal.md'), M('openspec/changes/old/tasks.md')], ['old']).kind, 'mixed');
});

test('judgeCommit allows code, ticked tasks, archive and spec: commits', () => {
  const ok = lib.judgeCommit(
    { sha: 'aaaaaaa1', message: 'Add rounds', files: [{ status: 'M', path: 'crates/rules/src/lib.rs' }, { status: 'M', path: 'openspec/changes/c/tasks.md' }] },
    [],
  );
  assert.deepEqual(ok, []);
  const archive = lib.judgeCommit(
    {
      sha: 'aaaaaaa2',
      message: 'Archive c',
      files: [
        { status: 'R100', oldPath: 'openspec/changes/c/specs/a/spec.md', path: 'openspec/changes/archive/2026-12-20-c/specs/a/spec.md' },
        { status: 'M', path: 'openspec/specs/a/spec.md' },
      ],
    },
    [],
  );
  assert.deepEqual(archive, []);
  const spec = lib.judgeCommit(
    { sha: 'aaaaaaa3', message: 'spec: clarify ties\n\nOwner answered.', files: [{ status: 'M', path: 'openspec/changes/c/specs/a/spec.md' }] },
    ['save_fails'],
  );
  assert.deepEqual(spec, []);
});

test('judgeCommit flags edits to judges', () => {
  const p = lib.judgeCommit(
    {
      sha: 'bbbbbbb1',
      message: 'Make it pass',
      files: [
        { status: 'M', path: '.github/workflows/ci.yml' },
        { status: 'M', path: 'scripts/fitness/rules-crate-purity.sh' },
        { status: 'M', path: 'openspec/specs/a/spec.md' },
        { status: 'M', path: 'openspec/changes/c/specs/a/spec.md' },
      ],
    },
    ['save_fails'],
  );
  assert.equal(p.length, 5);
  // Even a spec: commit may not edit CI.
  const ci = lib.judgeCommit({ sha: 'bbbbbbb2', message: 'spec: x', files: [{ status: 'M', path: '.github/workflows/ci.yml' }] }, []);
  assert.equal(ci.length, 1);
});

test('changedProtectedTests ignores whitespace, catches edits and removals', () => {
  const mk = (body) => lib.indexTests({ f: `#[test]\nfn save_fails() {${body}}\n` });
  const prot = new Set(['save_fails', 'never_tested']);
  assert.deepEqual(lib.changedProtectedTests(mk(' assert!(x); '), mk('\n    assert!(x);\n'), prot), []);
  assert.deepEqual(lib.changedProtectedTests(mk('assert!(x);'), mk('assert!(true);'), prot), ['save_fails']);
  assert.deepEqual(lib.changedProtectedTests(mk('assert!(x);'), new Map(), prot), ['save_fails']);
});

test('tierOf reads one tier label', () => {
  assert.equal(lib.tierOf(['spec', 'tier-2']), 2);
  assert.equal(lib.tierOf(['spec']), null);
  assert.equal(lib.tierOf(['tier-0', 'tier-1']), 'many');
});

test('tierProblems enforces each tier', () => {
  const spec = { kind: 'spec', specChanges: ['c'], codeChanges: [] };
  const code = { kind: 'code', specChanges: [], codeChanges: ['c'] };
  const other = { kind: 'other', specChanges: [], codeChanges: [] };
  assert.deepEqual(lib.tierProblems(1, spec, { body: 'Refs #7' }), []);
  assert.equal(lib.tierProblems(1, spec, { body: '' }).length, 1);
  assert.deepEqual(lib.tierProblems(1, code, { body: 'Closes #7' }), []);
  assert.equal(lib.tierProblems(1, code, { body: 'Refs #7' }).length, 1);
  assert.equal(lib.tierProblems(1, other, {}).length, 1);
  assert.equal(lib.tierProblems(0, spec, { body: 'Refs #7' }).length, 1);
  assert.deepEqual(lib.tierProblems(0, other, { files: [{ status: 'M', path: 'README.md' }] }), []);
  assert.equal(lib.tierProblems(0, other, { files: [{ status: 'M', path: 'openspec/specs/a/spec.md' }] }).length, 1);
  assert.equal(lib.tierProblems(0, other, { changedTests: ['save_fails'] }).length, 1);
  assert.equal(lib.tierProblems(2, spec, { body: 'Refs #7' }).length, 1);
  assert.deepEqual(lib.tierProblems(2, spec, { body: 'Refs #7\nDesign review: https://example.com/notes' }), []);
  assert.deepEqual(lib.tierProblems(2, spec, { body: 'Refs #7', files: [{ status: 'A', path: 'docs/decisions/0020-x.md' }] }), []);
});

test('reviewChange checks size, pillar, collisions and conventions', () => {
  const okProposal = '# Proposal\n\nPillars served: 1.\n';
  const delta = `## ADDED Requirements

### Requirement: Rounds
A match SHALL last N rounds and MUST end.

#### Scenario: Test 1
- **GIVEN** x
- **THEN** y

### Requirement: Save
Saves SHALL work.

#### Scenario: Save fails
- **WHEN** x
- **THEN** y

## MODIFIED Requirements

### Requirement: Order of rolls
Rolls SHALL go in order, unlike the Toughness rule.

#### Scenario: Only hits roll to harm
- **WHEN** x
- **THEN** y
`;
  const r = lib.reviewChange(
    { name: 'c', proposal: okProposal + 'x\n'.repeat(70), tasks: '- [ ] t\n'.repeat(16), deltas: { 'openspec/changes/c/specs/attack/spec.md': delta } },
    { 'openspec/specs/attack/spec.md': LIVING },
    { 'openspec/changes/other/specs/attack/spec.md': DELTA.replace('## ADDED', '## X') },
  );
  assert.deepEqual(r.problems.map((p) => p.match(/already exists|also changed/)[0]), ['already exists', 'also changed']);
  const w = r.warnings.join('\n');
  for (const re of [/proposal\.md is 73 lines/, /16 tasks/, /"Rounds" has 2 SHALL/, /needs WHEN and THEN/, /named for the case/, /Toughness/]) assert.match(w, re);
  const bare = lib.reviewChange({ name: 'c', proposal: '# Proposal\n', tasks: '', deltas: {} }, {}, {});
  assert.match(bare.problems[0], /pillar/);
  const heading = lib.reviewChange({ name: 'c', proposal: '## Pillar\n\n2 (position shifts the odds)\n', tasks: '', deltas: {} }, {}, {});
  assert.deepEqual(heading.problems, []);
});

test('isAddOnlyEdit accepts a new required field added to test setup (ADR 0019)', () => {
  // A new argument, as when Move joined ModelProfile::new.
  assert.ok(lib.isAddOnlyEdit(
    'fn t() { let m = ModelProfile::new(4, 4, None, 1, Tenths(10), vec![]).unwrap(); assert_eq!(m.armor(), 4); }',
    'fn t() {\n    let m = ModelProfile::new(4, 4, None, 1, Tenths(10), Tenths(60), vec![])\n        .unwrap();\n    assert_eq!(m.armor(), 4);\n}',
  ));
  // A new TOML field inside a string, raw or plain.
  assert.ok(lib.isAddOnlyEdit(
    'fn t() { let v = "\\n  health = 6\\n  base = 3.5\\n"; let r = r#"\nbase = 1.0\n"#; assert!(ok(v, r)); }',
    'fn t() { let v = "\\n  health = 6\\n  base = 3.5\\n  move = 6.0\\n"; let r = r#"\nbase = 1.0\nmove = 6.0\n"#; assert!(ok(v, r)); }',
  ));
});

test('isAddOnlyEdit rejects edits that can change what a test checks', () => {
  const before = 'fn t() { let shown = load("a = 1"); assert_eq!(shown, ["bad"]); }';
  const rejects = {
    'a removal': 'fn t() { let shown = load(""); assert_eq!(shown, ["bad"]); }',
    'a replaced value': 'fn t() { let shown = load("a = 2"); assert_eq!(shown, ["bad"]); }',
    'text inside an assertion': 'fn t() { let shown = load("a = 1"); assert_eq!(shown, ["bad", "worse"]); }',
    'an early return': 'fn t() { return; let shown = load("a = 1"); assert_eq!(shown, ["bad"]); }',
    'a commented-out line': 'fn t() { let shown = load("a = 1"); // assert_eq!(shown, ["bad"]);\n }',
    'a shadowing let': 'fn t() { let shown = load("a = 1"); let shown = ["bad"]; assert_eq!(shown, ["bad"]); }',
    'a negation': 'fn t() { let shown = !load("a = 1"); assert_eq!(shown, ["bad"]); }',
    'a new assertion': 'fn t() { let shown = load("a = 1"); assert_eq!(shown, ["bad"]); assert!(true); }',
    'no change': before,
  };
  for (const [what, after] of Object.entries(rejects)) assert.equal(lib.isAddOnlyEdit(before, after), false, what);
});

test('protectedTestEdits splits add-only setup edits from other changes', () => {
  const mk = (body) => lib.indexTests({ f: `#[test]\nfn save_fails() {${body}}\n` });
  const prot = new Set(['save_fails']);
  assert.deepEqual(lib.protectedTestEdits(mk('let m = make(4); assert!(m.ok());'), mk('let m = make(4, 6); assert!(m.ok());'), prot), { changed: [], addOnly: ['save_fails'] });
  assert.deepEqual(lib.protectedTestEdits(mk('let m = make(4); assert!(m.ok());'), mk('let m = make(5); assert!(m.ok());'), prot), { changed: ['save_fails'], addOnly: [] });
  assert.deepEqual(lib.protectedTestEdits(mk('assert!(x);'), mk(' assert!(x); '), prot), { changed: [], addOnly: [] });
  assert.deepEqual(lib.changedProtectedTests(mk('let m = make(4); assert!(m.ok());'), mk('let m = make(4, 6); assert!(m.ok());'), prot), []);
});

test('protectedTestEdits treats whitespace in strings as part of the test', () => {
  const mk = (body) => lib.indexTests({ f: `#[test]\nfn save_fails() {${body}}\n` });
  const prot = new Set(['save_fails']);
  assert.deepEqual(lib.protectedTestEdits(mk('assert_eq!(m, "0.0 m");'), mk('assert_eq!(m, "0.0m");'), prot).changed, ['save_fails']);
});

const TS = `import { test, expect } from 'vitest';

describe('camera', () => {
  // Scenario: Zoom in past the limit
  test('clamps to 3 m', () => {
    const s = "a ) string { with braces";
    expect(zoom(4, -2)).toBe(3);
  });

  test("Drag sideways", () => {
    expect(\`\${1})\`).toBe('1)');
  });

  const helper = 1;
  it('Escape', async () => {
    expect(helper).toBe(1);
  });
});
`;

test('findTsTests finds Vitest tests, their bodies and Scenario comments (ADR 0025)', () => {
  const t = lib.findTsTests(TS);
  assert.deepEqual(
    t.map((x) => [x.name, x.scenarios]),
    [
      ['clamps_to_3_m', ['Zoom in past the limit']],
      ['drag_sideways', []],
      ['escape', []],
    ],
  );
  assert.ok(t[0].body.trim().endsWith('})'));
  assert.ok(t[0].body.includes('toBe(3)'));
  assert.ok(t[1].body.includes("toBe('1)')"));
  assert.ok(!t[2].body.includes('helper = 1'));
});

test('indexTests reads .ts files as Vitest and covers scenarios by comment or title', () => {
  const idx = lib.indexTests({ 'web/src/camera.test.ts': TS });
  assert.ok(idx.has('zoom_in_past_the_limit'));
  assert.ok(idx.has('drag_sideways'));
  assert.equal(idx.get('zoom_in_past_the_limit')[0].file, 'web/src/camera.test.ts');
});

test('TEST_FILE picks Rust under crates and Vitest tests under web', () => {
  assert.ok(lib.TEST_FILE.test('crates/rules/src/turn.rs'));
  assert.ok(lib.TEST_FILE.test('web/src/camera.test.ts'));
  assert.ok(!lib.TEST_FILE.test('web/src/camera.ts'));
  assert.ok(!lib.TEST_FILE.test('web/node_modules/x/a.test.ts'));
  assert.ok(!lib.TEST_FILE.test('spikes/renderer/threejs/src/a.test.ts'));
});

test('an edited Vitest scenario test counts as a protected test edit', () => {
  const before = lib.indexTests({ 'web/src/camera.test.ts': TS });
  const after = lib.indexTests({ 'web/src/camera.test.ts': TS.replace('toBe(3)', 'toBe(2)') });
  const { changed } = lib.protectedTestEdits(before, after, new Set(['zoom_in_past_the_limit', 'escape']));
  assert.deepEqual(changed, ['zoom_in_past_the_limit']);
});
