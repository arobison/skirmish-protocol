// Shared helpers for the process checks (ADR 0013). Pure functions only, so
// they can be unit tested without git or GitHub. The entry point is run.js.

'use strict';

// "Natural 1 against the best save" -> "natural_1_against_the_best_save",
// "Armor pushed past 6+" -> "armor_pushed_past_6_plus".
// A scenario's test is the #[test] fn with this name, or any #[test] fn with a
// `// Scenario: <name>` comment above it.
function slug(name) {
  return name
    .toLowerCase()
    .replace(/\+/g, ' plus ')
    .replace(/[^a-z0-9]+/g, '_')
    .replace(/^_+|_+$/g, '');
}

// Parse an OpenSpec spec or delta spec into requirements with their scenarios.
// section is ADDED, MODIFIED, REMOVED or RENAMED for deltas, null for living specs.
function parseSpec(md) {
  const reqs = [];
  let section = null;
  let req = null;
  let scenario = null;
  for (const line of md.split('\n')) {
    let m;
    if ((m = line.match(/^##\s+(ADDED|MODIFIED|REMOVED|RENAMED)\s+Requirements/i))) {
      section = m[1].toUpperCase();
      req = null;
      scenario = null;
    } else if (/^##\s/.test(line) && !/^###/.test(line)) {
      section = null;
      req = null;
      scenario = null;
    } else if ((m = line.match(/^###\s+Requirement:\s*(.+?)\s*$/))) {
      req = { section, name: m[1], text: '', scenarios: [] };
      reqs.push(req);
      scenario = null;
    } else if ((m = line.match(/^####\s+Scenario:\s*(.+?)\s*$/))) {
      if (!req) continue;
      scenario = { name: m[1], text: '' };
      req.scenarios.push(scenario);
    } else if (scenario) {
      scenario.text += line + '\n';
    } else if (req) {
      req.text += line + '\n';
    }
  }
  return reqs;
}

// Index of the closing brace that matches the first `{` at or after `start`.
// Skips braces inside strings, char literals and comments. Returns -1 if none.
function matchBrace(src, start) {
  let depth = 0;
  let i = src.indexOf('{', start);
  if (i < 0) return -1;
  for (; i < src.length; i++) {
    const c = src[i];
    const next = src[i + 1];
    if (c === '/' && next === '/') {
      i = src.indexOf('\n', i);
      if (i < 0) return -1;
    } else if (c === '/' && next === '*') {
      i = src.indexOf('*/', i + 2);
      if (i < 0) return -1;
      i++;
    } else if (c === '"') {
      for (i++; i < src.length && src[i] !== '"'; i++) if (src[i] === '\\') i++;
    } else if (c === "'") {
      const m = src.slice(i).match(/^'(\\.[^']*|[^\\'])'/);
      if (m) i += m[0].length - 1;
    } else if (c === '{') {
      depth++;
    } else if (c === '}') {
      depth--;
      if (depth === 0) return i;
    }
  }
  return -1;
}

// Find #[test] functions in Rust source. Returns [{ name, scenarios, body }]:
// scenarios are names from `// Scenario: <name>` comments above the test.
function findTests(src) {
  const tests = [];
  const lines = src.split('\n');
  const offsets = [];
  let off = 0;
  for (const l of lines) {
    offsets.push(off);
    off += l.length + 1;
  }
  let isTest = false;
  let scenarios = [];
  for (let n = 0; n < lines.length; n++) {
    const t = lines[n].trim();
    let m;
    if ((m = t.match(/^\/\/+\s*Scenario:\s*(.+?)\s*$/))) {
      scenarios.push(m[1]);
    } else if (/^#\[(tokio::)?test\b/.test(t)) {
      isTest = true;
    } else if ((m = t.match(/^(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)/))) {
      if (isTest) {
        const end = matchBrace(src, offsets[n]);
        const body = end < 0 ? src.slice(offsets[n]) : src.slice(offsets[n], end + 1);
        tests.push({ name: m[1], scenarios, body });
      }
      isTest = false;
      scenarios = [];
    } else if (t === '' || t.startsWith('#[') || t.startsWith('//')) {
      // attributes, doc comments and blank lines between #[test] and fn
    } else {
      isTest = false;
      scenarios = [];
    }
  }
  return tests;
}

// Index of the `)` that closes the `(` at `open`, skipping strings, template
// literals and comments (TypeScript). Returns -1 if none.
function matchParen(src, open) {
  let depth = 0;
  for (let i = open; i < src.length; i++) {
    const c = src[i];
    const next = src[i + 1];
    if (c === '/' && next === '/') {
      i = src.indexOf('\n', i);
      if (i < 0) return -1;
    } else if (c === '/' && next === '*') {
      i = src.indexOf('*/', i + 2);
      if (i < 0) return -1;
      i++;
    } else if (c === '"' || c === "'" || c === '`') {
      for (i++; i < src.length && src[i] !== c; i++) if (src[i] === '\\') i++;
    } else if (c === '(') {
      depth++;
    } else if (c === ')') {
      depth--;
      if (depth === 0) return i;
    }
  }
  return -1;
}

// Find Vitest tests in TypeScript source (ADR 0025): `test(` or `it(` calls,
// including `.only`/`.skip`-free forms, with `// Scenario: <name>` comments on
// the lines above. Returns [{ name, scenarios, body }] like findTests; name is
// the slug of the test's title so a title equal to the scenario name counts.
function findTsTests(src) {
  const tests = [];
  const lines = src.split('\n');
  let off = 0;
  let scenarios = [];
  for (const line of lines) {
    const t = line.trim();
    let m;
    if ((m = t.match(/^\/\/+\s*Scenario:\s*(.+?)\s*$/))) {
      scenarios.push(m[1]);
    } else if ((m = t.match(/^(?:test|it)\s*\(\s*(['"`])((?:\\.|(?!\1).)*)\1/))) {
      const open = off + line.indexOf('(');
      const end = matchParen(src, open);
      const body = end < 0 ? src.slice(off) : src.slice(off, end + 1);
      tests.push({ name: slug(m[2]), scenarios, body });
      scenarios = [];
    } else if (t === '' || t.startsWith('//')) {
      // blank lines and other comments between Scenario comments and the test
    } else {
      scenarios = [];
    }
    off += line.length + 1;
  }
  return tests;
}

// Test files the scenario check reads: Rust under crates/, Vitest under web/.
const TEST_FILE = /^(crates\/.*\.rs|web\/(?!.*node_modules\/).*\.test\.ts)$/;

// Map scenario slug -> [{ file, name, body }] over { path: source } files.
// .ts files are read as Vitest tests, everything else as Rust.
function indexTests(files) {
  const idx = new Map();
  for (const [file, src] of Object.entries(files)) {
    for (const t of /\.ts$/.test(file) ? findTsTests(src) : findTests(src)) {
      const keys = new Set([t.name, ...t.scenarios.map(slug)]);
      for (const k of keys) {
        if (!idx.has(k)) idx.set(k, []);
        idx.get(k).push({ file, name: t.name, body: t.body });
      }
    }
  }
  return idx;
}

// Scenarios that must have a test: every scenario in the living specs, plus
// the ADDED and MODIFIED scenarios of the given (unarchived) change deltas.
// specs: { path: md } for openspec/specs; deltas: { path: md }.
function requiredScenarios(specs, deltas = {}) {
  const out = [];
  for (const [file, md] of Object.entries(specs)) {
    for (const r of parseSpec(md)) for (const s of r.scenarios) out.push({ file, requirement: r.name, scenario: s.name });
  }
  for (const [file, md] of Object.entries(deltas)) {
    for (const r of parseSpec(md)) {
      if (r.section !== 'ADDED' && r.section !== 'MODIFIED') continue;
      for (const s of r.scenarios) out.push({ file, requirement: r.name, scenario: s.name });
    }
  }
  // A MODIFIED scenario also appears in the living spec under the same name.
  const seen = new Set();
  return out.filter((x) => {
    const k = slug(x.scenario);
    if (seen.has(k)) return false;
    seen.add(k);
    return true;
  });
}

function coverage(required, testIndex) {
  return required.map((r) => ({ ...r, tests: (testIndex.get(slug(r.scenario)) || []).map((t) => `${t.file}::${t.name}`) }));
}

// Scenario slugs whose tests are "judges" for a code PR: every living
// scenario on the base branch, minus scenarios named in any approved change
// delta on the base branch (those are expected to change with the code).
function protectedScenarios(baseSpecs, baseDeltas) {
  const living = new Set();
  for (const md of Object.values(baseSpecs)) for (const r of parseSpec(md)) for (const s of r.scenarios) living.add(slug(s.name));
  for (const md of Object.values(baseDeltas)) {
    for (const r of parseSpec(md)) {
      for (const s of r.scenarios) living.delete(slug(s.name));
      // A MODIFIED or REMOVED requirement frees all its living scenarios.
      if (r.section === 'MODIFIED' || r.section === 'REMOVED') {
        for (const smd of Object.values(baseSpecs)) {
          for (const lr of parseSpec(smd)) if (lr.name === r.name) for (const s of lr.scenarios) living.delete(slug(s.name));
        }
      }
    }
  }
  return living;
}

// Classify a PR (or commit range) from its changed files.
// files: [{ status: 'A'|'M'|'D'|'R'|..., path, oldPath? }]
// baseChanges: change folder names under openspec/changes/ on the base branch.
function classify(files, baseChanges) {
  const base = new Set(baseChanges);
  const specChanges = new Set();
  const codeChanges = new Set();
  const archived = new Set();
  const changeOf = (p) => {
    const m = p && p.match(/^openspec\/changes\/([a-z0-9][a-z0-9-]*)\//);
    return m && m[1] !== 'archive' ? m[1] : null;
  };
  for (const f of files) {
    let m;
    if ((m = f.path.match(/^openspec\/changes\/archive\/\d{4}-\d{2}-\d{2}-([a-z0-9][a-z0-9-]*)\//))) {
      archived.add(m[1]);
      if (base.has(m[1])) codeChanges.add(m[1]);
    }
    for (const p of [f.path, f.oldPath]) {
      const c = changeOf(p);
      if (!c) continue;
      if (base.has(c)) codeChanges.add(c);
      else if (f.status === 'A' && p === `openspec/changes/${c}/proposal.md`) specChanges.add(c);
    }
  }
  // A small change (no requirements) proposes and archives in one PR.
  const small = [...archived].filter((c) => !base.has(c));
  let kind = 'other';
  if (specChanges.size && codeChanges.size) kind = 'mixed';
  else if (specChanges.size) kind = 'spec';
  else if (codeChanges.size) kind = 'code';
  else if (small.length) kind = 'small';
  return { kind, specChanges: [...specChanges], codeChanges: [...codeChanges], smallChanges: small };
}

// Paths a code PR may never change: the checks that judge it (ADR 0013).
const JUDGE_PATHS = [/^\.github\//, /^scripts\/fitness\//, /^scripts\/checks\//, /^CODEOWNERS$/, /^docs\/decisions\//, /^AGENTS\.md$/];

function isSpecCommit(message) {
  return /^spec:/i.test(message.trim());
}

// Judge rules for one commit of a code PR. Returns a list of problems.
// commit: { sha, message, files: [{status, path, oldPath}] }
// changedTests: protected scenario slugs whose test bodies this commit changes.
function judgeCommit(commit, changedTests) {
  const problems = [];
  const spec = isSpecCommit(commit.message);
  const archives = commit.files.some((f) => /^openspec\/changes\/archive\//.test(f.path));
  const short = commit.sha.slice(0, 7);
  for (const f of commit.files) {
    if (JUDGE_PATHS.some((re) => re.test(f.path) || (f.oldPath && re.test(f.oldPath)))) {
      problems.push(`${short} changes ${f.path}: a code PR never edits the checks or rules that judge it. Stop and ask (needs-decision); the owner changes it in its own PR.`);
    }
    if (/^openspec\/specs\//.test(f.path) && !archives) {
      problems.push(`${short} changes ${f.path} outside the archive step. The living specs change only when a change is archived.`);
    }
    const m = f.path.match(/^openspec\/changes\/([a-z0-9][a-z0-9-]*)\/(proposal\.md|design\.md|specs\/.*)$/);
    const movedToArchive = f.status.startsWith('R') && /^openspec\/changes\/archive\//.test(f.path);
    if (m && m[1] !== 'archive' && !spec && !movedToArchive) {
      problems.push(`${short} changes ${f.path} in a commit whose message doesn't start with "spec:". Spec fixes go in their own spec: commit for the owner to approve.`);
    }
  }
  if (!spec) {
    for (const s of changedTests) {
      problems.push(`${short} changes or removes the test for approved scenario "${s}" in a commit whose message doesn't start with "spec:". A change can't edit the test that judges it.`);
    }
  }
  return problems;
}

// ---------- add-only test setup edits (ADR 0019) ----------

// Split a Rust test body into tokens. Code tokens are identifiers, numbers
// and single punctuation marks. A string literal's quotes are code tokens and
// its contents are split into `str` tokens, so adding `move = 6.0` inside a
// TOML string is an insertion. Each whitespace character in a string is its
// own token, so a changed message is never mistaken for the same one. A
// comment is one `comment` token.
function testTokens(src) {
  const out = [];
  const strTokens = (s) => {
    for (const m of s.matchAll(/\\.|\w+|[^\w]/gs)) out.push({ k: 'str', v: m[0] });
  };
  let i = 0;
  while (i < src.length) {
    const c = src[i];
    const rest = src.slice(i);
    let m;
    if (/\s/.test(c)) {
      i++;
    } else if (rest.startsWith('//')) {
      const end = src.indexOf('\n', i);
      const stop = end < 0 ? src.length : end;
      out.push({ k: 'comment', v: src.slice(i, stop) });
      i = stop;
    } else if (rest.startsWith('/*')) {
      const end = src.indexOf('*/', i + 2);
      const stop = end < 0 ? src.length : end + 2;
      out.push({ k: 'comment', v: src.slice(i, stop) });
      i = stop;
    } else if ((m = rest.match(/^b?r(#*)"/))) {
      const close = `"${m[1]}`;
      const end = src.indexOf(close, i + m[0].length);
      const stop = end < 0 ? src.length : end;
      out.push({ k: 'code', v: m[0] });
      strTokens(src.slice(i + m[0].length, stop));
      out.push({ k: 'code', v: close });
      i = stop + close.length;
    } else if ((m = rest.match(/^b?"/))) {
      let j = i + m[0].length;
      while (j < src.length && src[j] !== '"') j += src[j] === '\\' ? 2 : 1;
      out.push({ k: 'code', v: m[0] });
      strTokens(src.slice(i + m[0].length, j));
      out.push({ k: 'code', v: '"' });
      i = j + 1;
    } else if ((m = rest.match(/^'(\\.[^']*|[^\\'])'/))) {
      out.push({ k: 'code', v: m[0] });
      i += m[0].length;
    } else if ((m = rest.match(/^[A-Za-z_]\w*|^\d[\w.]*/))) {
      out.push({ k: 'code', v: m[0] });
      i += m[0].length;
    } else {
      out.push({ k: 'code', v: c });
      i++;
    }
  }
  return out;
}

// Code an add-only edit may not insert: anything that can skip, branch,
// rebind, negate or comment out what the test checks.
const ADD_ONLY_FORBIDDEN = new Set([
  'return', 'if', 'else', 'match', 'loop', 'while', 'for', 'break', 'continue', 'let', 'mut', 'fn',
  'unsafe', 'panic', 'unreachable', 'todo', 'unimplemented', 'process', 'exit', 'abort', 'macro_rules',
  'cfg', 'ignore', 'should_panic', '!', '=', ';', '#', '?', '|', '&', '<', '>',
]);

// Indexes of tokens inside an assertion macro's brackets (assert!, assert_eq!, ...).
function assertionSpans(tokens) {
  const inside = new Set();
  for (let i = 0; i + 2 < tokens.length; i++) {
    const t = tokens[i];
    if (t.k !== 'code' || !/^(debug_)?assert\w*$/.test(t.v) || tokens[i + 1].v !== '!') continue;
    const open = tokens[i + 2].v;
    const close = { '(': ')', '[': ']', '{': '}' }[open];
    if (!close) continue;
    let depth = 0;
    for (let j = i + 2; j < tokens.length; j++) {
      if (tokens[j].k === 'code' && tokens[j].v === open) depth++;
      if (tokens[j].k === 'code' && tokens[j].v === close) depth--;
      inside.add(j);
      if (depth === 0) break;
    }
  }
  return inside;
}

// Is `after` the test body `before` with only setup added? True when every
// token of `before` survives in order, nothing is inserted inside an
// assertion, and no inserted code token is in ADD_ONLY_FORBIDDEN. Text added
// inside string literals (such as a TOML field) is allowed outside assertions.
// Why: a new required data field (base size, Move) makes approved tests add a
// value to the models they build, without changing what they check.
function isAddOnlyEdit(before, after) {
  const a = testTokens(before);
  const b = testTokens(after);
  if (b.length <= a.length) return false;
  const same = (x, y) => x.k === y.k && x.v === y.v;
  // Longest common subsequence; bodies are small, so O(n*m) is fine.
  const n = a.length;
  const m = b.length;
  const dp = Array.from({ length: n + 1 }, () => new Uint32Array(m + 1));
  for (let i = n - 1; i >= 0; i--) {
    for (let j = m - 1; j >= 0; j--) {
      dp[i][j] = same(a[i], b[j]) ? dp[i + 1][j + 1] + 1 : Math.max(dp[i + 1][j], dp[i][j + 1]);
    }
  }
  if (dp[0][0] !== n) return false; // something was removed or replaced
  const kept = new Set();
  for (let i = 0, j = 0; i < n && j < m; ) {
    if (same(a[i], b[j]) && dp[i][j] === dp[i + 1][j + 1] + 1) {
      kept.add(j);
      i++;
      j++;
    } else if (dp[i][j + 1] >= dp[i + 1][j]) {
      j++;
    } else {
      i++;
    }
  }
  const asserts = assertionSpans(b);
  for (let j = 0; j < m; j++) {
    if (kept.has(j)) continue;
    const t = b[j];
    if (asserts.has(j)) return false;
    if (t.k === 'comment') return false;
    if (t.k === 'code' && (ADD_ONLY_FORBIDDEN.has(t.v) || /^(debug_)?assert/.test(t.v))) return false;
  }
  return true;
}

// Edits to protected scenario tests between two test indexes, split into
// `changed` (any other edit or removal) and `addOnly` (setup added, ADR 0019).
function protectedTestEdits(before, after, protectedSet) {
  const norm = (body) => JSON.stringify(testTokens(body));
  const changed = [];
  const addOnly = [];
  for (const s of protectedSet) {
    if (!before.has(s)) continue; // never had a test: nothing to protect
    const key = (t) => `${t.file}::${t.name}`;
    const was = new Map(before.get(s).map((t) => [key(t), t.body]));
    const now = new Map((after.get(s) || []).map((t) => [key(t), t.body]));
    let kind = 'same';
    if (was.size !== now.size || [...was.keys()].some((k) => !now.has(k))) kind = 'changed';
    for (const [k, body] of was) {
      if (kind === 'changed') break;
      const next = now.get(k);
      if (norm(body) === norm(next)) continue;
      if (isAddOnlyEdit(body, next)) kind = 'addOnly';
      else kind = 'changed';
    }
    if (kind === 'changed') changed.push(s);
    else if (kind === 'addOnly') addOnly.push(s);
  }
  return { changed, addOnly };
}

// Slugs in `protectedSet` whose tests changed in a way other than an
// add-only setup edit (ADR 0019).
function changedProtectedTests(before, after, protectedSet) {
  return protectedTestEdits(before, after, protectedSet).changed;
}

function parseNameStatus(text) {
  return text
    .split('\n')
    .filter(Boolean)
    .map((l) => {
      const parts = l.split('\t');
      const status = parts[0];
      return status.startsWith('R') || status.startsWith('C')
        ? { status, oldPath: parts[1], path: parts[2] }
        : { status, path: parts[1] };
    });
}


// ---------- tiers and spec PR pre-review ----------

const TIER_LABELS = ['tier-0', 'tier-1', 'tier-2'];

function tierOf(labels) {
  const t = labels.filter((l) => TIER_LABELS.includes(l));
  return t.length === 1 ? Number(t[0].slice(5)) : t.length ? 'many' : null;
}

const refsIssue = (body) => (body.match(/\bRefs:?\s+#(\d+)/i) || [])[1] || null;
const closesIssue = (body) => (body.match(/\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?):?\s+#(\d+)/i) || [])[1] || null;

// Tier rules (ADR 0013). cls from classify(); tier 0, 1 or 2.
// opts: { body, files, changedTests: protected scenario tests the PR changes }
function tierProblems(tier, cls, opts) {
  const p = [];
  const { body = '', files = [], changedTests = [] } = opts;
  if (cls.kind === 'mixed') {
    p.push(`This PR both proposes ${cls.specChanges.join(', ')} and builds ${cls.codeChanges.join(', ')}. Spec and code go in separate PRs (ADR 0008).`);
  }
  if (tier === 0) {
    if (cls.kind === 'spec' || cls.kind === 'code') {
      p.push(`A ${cls.kind} PR for an OpenSpec change is tier 1 or 2. Tier 0 is for work with no observable behavior change.`);
    }
    for (const f of files) {
      if (/^openspec\/specs\//.test(f.path) || /^openspec\/changes\/.+\/specs\//.test(f.path)) {
        p.push(`Tier 0 can't add or change requirements, but this PR changes ${f.path}. Relabel it tier-1 and use a spec PR.`);
      }
    }
    for (const s of changedTests) {
      p.push(`Tier 0 can't change the test for approved scenario "${s}". If behavior changes, it's tier 1.`);
    }
  } else if (tier === 1 || tier === 2) {
    if (cls.kind === 'other' || cls.kind === 'small') {
      p.push(`A tier ${tier} PR is either a spec PR (adds openspec/changes/<change>/proposal.md) or a code PR for an approved change on main. This PR is neither. If no behavior changes, label it tier-0.`);
    }
    if (cls.kind === 'spec' && !refsIssue(body)) p.push('A spec PR says "Refs #N" for its intent issue.');
    if (cls.kind === 'code' && !closesIssue(body)) p.push('A code PR says "Closes #N" for its intent issue, so the issue closes when it merges.');
    if (tier === 2 && cls.kind === 'spec') {
      const adr = files.some((f) => /^docs\/decisions\/\d{4}-.+\.md$/.test(f.path) && f.status !== 'D');
      if (!adr && !/design review:?\s*\S+/i.test(body)) {
        p.push('A tier 2 spec PR adds an ADR in docs/decisions/ or links its design review with a "Design review: <link>" line.');
      }
    }
  }
  return p;
}

// Terms from other games that must not appear in our specs (AGENTS.md).
const FOREIGN_TERMS = [
  'Warhammer', 'Space Marine', 'Stratagem', 'Ballistic Skill', 'Weapon Skill', 'Toughness',
  'Feel No Pain', 'Invulnerable save', 'wound roll', 'Battle-shock', 'Command Point',
];

// Pre-review of one change in a spec PR. Returns { problems, warnings }.
// change: { name, proposal, tasks, deltas: {path: md} }
// living: { 'openspec/specs/<cap>/spec.md': md } on the base branch
// others: { 'openspec/changes/<other>/specs/<cap>/spec.md': md } on the base branch
function reviewChange(change, living, others) {
  const problems = [];
  const warnings = [];
  const proposalLines = change.proposal.replace(/\n+$/, '').split('\n').length;
  if (proposalLines > 60) {
    warnings.push(`${change.name}: proposal.md is ${proposalLines} lines (aim for about 60). Split the change, or say in the PR why it can't be.`);
  }
  const tasks = (change.tasks.match(/^\s*- \[[ xX]\]/gm) || []).length;
  if (tasks > 15) {
    warnings.push(`${change.name}: tasks.md has ${tasks} tasks (aim for 15 or fewer). Split it if half the tasks could ship on their own.`);
  }
  if (!/pillars?\b[^\n]*\d/i.test(change.proposal) && !/^##\s*Pillar[^\n]*\n+[^\n]*\d/im.test(change.proposal)) {
    problems.push(`${change.name}: proposal.md doesn't name a docs/vision.md pillar (for example "Pillars served: 1").`);
  }
  const capOf = (p) => (p.match(/\/specs\/([^/]+)\/spec\.md$/) || [])[1];
  const livingReqs = {};
  for (const [p, md] of Object.entries(living)) livingReqs[capOf(p)] = new Set(parseSpec(md).map((r) => r.name));
  const otherMods = {};
  for (const [p, md] of Object.entries(others)) {
    const other = p.split('/')[2];
    for (const r of parseSpec(md)) {
      if (r.section === 'MODIFIED' || r.section === 'REMOVED' || r.section === 'RENAMED') {
        otherMods[`${capOf(p)}/${r.name}`] = other;
      }
    }
  }
  for (const [p, md] of Object.entries(change.deltas)) {
    const cap = capOf(p);
    for (const term of FOREIGN_TERMS) {
      if (new RegExp(`\\b${term}\\b`, 'i').test(md)) warnings.push(`${p}: "${term}" is another game's term. Use the glossary in openspec/config.yaml.`);
    }
    for (const r of parseSpec(md)) {
      if (r.section === 'ADDED' && livingReqs[cap] && livingReqs[cap].has(r.name)) {
        problems.push(`${p}: "${r.name}" already exists in openspec/specs/${cap}. Use MODIFIED and copy the whole requirement.`);
      }
      const key = `${cap}/${r.name}`;
      if (r.section !== 'ADDED' && otherMods[key]) {
        problems.push(`${p}: "${r.name}" is also changed by approved change ${otherMods[key]}. Two open changes may not modify the same requirement.`);
      }
      if (r.section === 'ADDED' || r.section === 'MODIFIED') {
        const n = (r.text.match(/\b(SHALL|MUST)\b/g) || []).length;
        if (n !== 1) warnings.push(`${p}: requirement "${r.name}" has ${n} SHALL/MUST. One behavior per requirement: split it.`);
        if (!r.scenarios.length) warnings.push(`${p}: requirement "${r.name}" has no scenario.`);
        for (const s of r.scenarios) {
          if (!/\bWHEN\b/.test(s.text) || !/\bTHEN\b/.test(s.text)) warnings.push(`${p}: scenario "${s.name}" needs WHEN and THEN steps.`);
          if (/^(test|scenario|case|example)\s*\d+$/i.test(s.name)) warnings.push(`${p}: scenario "${s.name}" should be named for the case it covers.`);
        }
      }
    }
  }
  return { problems, warnings };
}

module.exports = {
  TIER_LABELS,
  tierOf,
  refsIssue,
  closesIssue,
  tierProblems,
  reviewChange,
  FOREIGN_TERMS,
  slug,
  parseSpec,
  matchBrace,
  findTests,
  findTsTests,
  matchParen,
  TEST_FILE,
  indexTests,
  requiredScenarios,
  coverage,
  protectedScenarios,
  classify,
  judgeCommit,
  changedProtectedTests,
  protectedTestEdits,
  isAddOnlyEdit,
  testTokens,
  parseNameStatus,
  isSpecCommit,
  JUDGE_PATHS,
};
