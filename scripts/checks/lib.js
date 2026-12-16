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

// Map scenario slug -> [{ file, name, body }] over { path: source } files.
function indexTests(files) {
  const idx = new Map();
  for (const [file, src] of Object.entries(files)) {
    for (const t of findTests(src)) {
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

// Slugs in `protectedSet` whose test bodies differ between two test indexes.
function changedProtectedTests(before, after, protectedSet) {
  const norm = (list) => (list || []).map((t) => t.body.replace(/\s+/g, ' ').trim()).sort().join('\n');
  const out = [];
  for (const s of protectedSet) {
    if (!before.has(s)) continue; // never had a test: nothing to protect
    if (norm(before.get(s)) !== norm(after.get(s))) out.push(s);
  }
  return out;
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
  indexTests,
  requiredScenarios,
  coverage,
  protectedScenarios,
  classify,
  judgeCommit,
  changedProtectedTests,
  parseNameStatus,
  isSpecCommit,
  JUDGE_PATHS,
};
