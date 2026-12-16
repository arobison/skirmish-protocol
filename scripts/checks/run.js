#!/usr/bin/env node
// Process checks (ADR 0013). Usage:
//   node scripts/checks/run.js scenarios [--change <name>]...
//   node scripts/checks/run.js judge
//   node scripts/checks/run.js tier
//   node scripts/checks/run.js spec-review
//
// In GitHub Actions, the PR comes from GITHUB_EVENT_PATH and the checkout
// must be the PR head with full history (fetch-depth: 0). Locally, the PR is
// HEAD against origin/main.

'use strict';

const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');
const lib = require('./lib');

const ROOT = execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim();
const git = (...args) => execFileSync('git', args, { cwd: ROOT, encoding: 'utf8', maxBuffer: 64 << 20 });

// ---------- context ----------

function event() {
  const p = process.env.GITHUB_EVENT_PATH;
  return p && fs.existsSync(p) ? JSON.parse(fs.readFileSync(p, 'utf8')) : {};
}

function prContext() {
  const ev = event();
  const pr = ev.pull_request || null;
  const baseRef = pr ? pr.base.ref : process.env.BASE_REF || 'main';
  if (!pr && process.env.GITHUB_EVENT_NAME && process.env.GITHUB_EVENT_NAME !== 'pull_request') return { pr: null };
  if (!process.env.NO_FETCH) try {
    execFileSync('git', ['fetch', '--quiet', 'origin', baseRef], { cwd: ROOT, stdio: 'ignore' });
  } catch {
    // offline or no remote: use whatever origin/<base> we have
  }
  const base = git('merge-base', `origin/${baseRef}`, 'HEAD').trim();
  return {
    pr,
    base,
    body: (pr && pr.body) || '',
    labels: pr ? pr.labels.map((l) => l.name) : [],
  };
}

// ---------- reading a revision ----------

function listFiles(rev, prefix) {
  if (rev === null) {
    const out = [];
    const walk = (d) => {
      if (!fs.existsSync(path.join(ROOT, d))) return;
      for (const e of fs.readdirSync(path.join(ROOT, d), { withFileTypes: true })) {
        const p = `${d}/${e.name}`;
        if (e.isDirectory()) {
          if (e.name !== 'target' && e.name !== 'node_modules') walk(p);
        } else out.push(p);
      }
    };
    walk(prefix.replace(/\/$/, ''));
    return out;
  }
  return git('ls-tree', '-r', '--name-only', rev, '--', prefix).split('\n').filter(Boolean);
}

// rev === null reads the working tree.
function read(rev, p) {
  return rev === null ? fs.readFileSync(path.join(ROOT, p), 'utf8') : git('show', `${rev}:${p}`);
}

function readAll(rev, prefix, re) {
  const out = {};
  for (const p of listFiles(rev, prefix)) if (re.test(p)) out[p] = read(rev, p);
  return out;
}

const livingSpecs = (rev) => readAll(rev, 'openspec/specs', /\/spec\.md$/);
const changeNames = (rev) => [
  ...new Set(
    listFiles(rev, 'openspec/changes')
      .map((p) => p.split('/')[2])
      .filter((c) => c && c !== 'archive' && !c.startsWith('.')),
  ),
];
const changeDeltas = (rev, changes) => {
  const out = {};
  for (const c of changes) Object.assign(out, readAll(rev, `openspec/changes/${c}/specs`, /\/spec\.md$/));
  return out;
};
const testIndexCache = new Map();
function testIndex(rev) {
  const key = rev === null ? '<worktree>' : rev;
  if (!testIndexCache.has(key)) testIndexCache.set(key, lib.indexTests(readAll(rev, 'crates', /\.rs$/)));
  return testIndexCache.get(key);
}

function prFiles(ctx) {
  return lib.parseNameStatus(git('diff', '--name-status', '-M', ctx.base, 'HEAD'));
}

// ---------- GitHub REST (read only) ----------

const REPO = process.env.GITHUB_REPOSITORY || 'arobison/skirmish-protocol';

async function api(pathname) {
  const headers = { Accept: 'application/vnd.github+json', 'User-Agent': 'process-checks' };
  if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  const res = await fetch(`https://api.github.com/${pathname}`, { headers });
  if (!res.ok) throw new Error(`GET ${pathname}: ${res.status} ${await res.text()}`);
  return res.json();
}

// The tier label of the spec PR that added a change's proposal, or null.
async function specPrTier(change, base) {
  const commits = await api(`repos/${REPO}/commits?path=openspec/changes/${change}/proposal.md&sha=${base}&per_page=100`);
  if (!commits.length) return null;
  const pulls = await api(`repos/${REPO}/commits/${commits[commits.length - 1].sha}/pulls`);
  const pr = pulls.find((x) => x.merged_at);
  if (!pr) return null;
  const t = lib.tierOf(pr.labels.map((l) => l.name));
  return typeof t === 'number' ? { tier: t, pr: pr.number } : { tier: null, pr: pr.number };
}

// ---------- output ----------

function summary(md) {
  const p = process.env.GITHUB_STEP_SUMMARY;
  if (p) fs.appendFileSync(p, md + '\n');
}

function finish(name, problems, warnings = []) {
  for (const w of warnings) console.log(`::warning title=${name}::${w}`);
  for (const e of problems) console.log(`::error title=${name}::${e}`);
  const lines = [`### ${name}`, ''];
  if (!problems.length && !warnings.length) lines.push('Passed.');
  for (const e of problems) lines.push(`- ❌ ${e}`);
  for (const w of warnings) lines.push(`- ⚠️ ${w}`);
  summary(lines.join('\n'));
  console.log(problems.length ? `${name}: ${problems.length} problem(s)` : `${name}: passed`);
  process.exitCode = problems.length ? 1 : 0;
}

// ---------- checks ----------

// Every scenario has a test (ADR 0013). Living specs always; for a code PR,
// also the ADDED and MODIFIED scenarios of the change it builds.
function scenarios(args) {
  const changes = [];
  for (let i = 0; i < args.length; i++) if (args[i] === '--change') changes.push(args[++i]);
  if (!changes.length && !args.includes('--no-pr')) {
    const ctx = prContext();
    if (ctx.pr || !process.env.GITHUB_EVENT_NAME) {
      const c = lib.classify(prFiles(ctx), changeNames(ctx.base));
      if (c.kind === 'code' || c.kind === 'mixed') changes.push(...c.codeChanges);
    }
  }
  const live = changes.filter((c) => fs.existsSync(path.join(ROOT, 'openspec/changes', c)));
  const required = lib.requiredScenarios(livingSpecs(null), changeDeltas(null, live));
  const rows = lib.coverage(required, testIndex(null));
  const missing = rows.filter((r) => r.tests.length === 0);

  const table = ['| Spec | Scenario | Test |', '| --- | --- | --- |'];
  for (const r of rows) {
    const spec = r.file.replace(/^openspec\//, '').replace(/\/spec\.md$/, '');
    table.push(`| ${spec} | ${r.scenario} | ${r.tests.length ? r.tests.map((t) => '`' + t + '`').join('<br>') : '**missing**'} |`);
  }
  summary(`### Scenario to test map\n\n${rows.length} scenarios${live.length ? `, including change ${live.join(', ')}` : ''}; ${missing.length} without a test.\n\n<details><summary>Table</summary>\n\n${table.join('\n')}\n\n</details>\n`);
  finish(
    'Every scenario has a test',
    missing.map(
      (r) =>
        `Scenario "${r.scenario}" (${r.file}) has no test. Name a #[test] fn \`${lib.slug(r.scenario)}\`, or put \`// Scenario: ${r.scenario}\` above its test.`,
    ),
  );
}

// A change can't edit what judges it (ADR 0013). Applies to code PRs.
function judge() {
  const ctx = prContext();
  if (!ctx.pr && process.env.GITHUB_EVENT_NAME) return finish('A change does not edit its judges', []);
  const cls = lib.classify(prFiles(ctx), changeNames(ctx.base));
  if (cls.kind === 'spec') {
    // A spec PR may add ADRs, but not change the checks or agent rules.
    const bad = prFiles(ctx).filter((f) => f.path !== undefined && !/^docs\/decisions\//.test(f.path) && lib.JUDGE_PATHS.some((re) => re.test(f.path)));
    return finish(
      'A change does not edit its judges',
      bad.map((f) => `This spec PR changes ${f.path}. Spec PRs carry only the change's files and ADRs; change checks and agent rules in their own PR.`),
    );
  }
  if (cls.kind !== 'code' && cls.kind !== 'mixed') {
    console.log(`Not a code PR (kind: ${cls.kind}); nothing to check.`);
    return finish('A change does not edit its judges', []);
  }
  const prot = lib.protectedScenarios(livingSpecs(ctx.base), changeDeltas(ctx.base, changeNames(ctx.base)));
  const commits = git('rev-list', '--no-merges', '--reverse', `${ctx.base}..HEAD`).split('\n').filter(Boolean);
  const problems = [];
  for (const sha of commits) {
    const message = git('log', '-1', '--format=%B', sha);
    const files = lib.parseNameStatus(git('diff-tree', '--no-commit-id', '-r', '-M', '--name-status', sha));
    const touchesRust = files.some((f) => /\.rs$/.test(f.path) || (f.oldPath && /\.rs$/.test(f.oldPath)));
    const changed = touchesRust ? lib.changedProtectedTests(testIndex(`${sha}^`), testIndex(sha), prot) : [];
    problems.push(...lib.judgeCommit({ sha, message, files }, changed));
  }
  console.log(`Code PR for ${cls.codeChanges.join(', ')}; ${commits.length} commits; ${prot.size} protected scenario tests.`);
  finish('A change does not edit its judges', problems);
}

// Risk tiers (ADR 0013).
async function tier() {
  const name = 'Risk tier';
  const ctx = prContext();
  if (!ctx.pr) return finish(name, []);
  const files = prFiles(ctx);
  const cls = lib.classify(files, changeNames(ctx.base));
  const warnings = [];
  let t = lib.tierOf(ctx.labels);
  if (t === 'many') return finish(name, ['This PR has more than one tier label. Keep one of tier-0, tier-1, tier-2.']);
  if (t === null) {
    if (cls.kind === 'code') {
      for (const c of cls.codeChanges) {
        const sp = await specPrTier(c, ctx.base).catch((e) => (console.log(e.message), null));
        if (sp && sp.tier !== null) {
          t = Math.max(t ?? 0, sp.tier);
          console.log(`Tier ${sp.tier} from spec PR #${sp.pr} for ${c}.`);
        }
      }
      if (t === null) {
        t = 1;
        warnings.push('No tier label here or on the spec PR; checking as tier 1. Add a tier label.');
      }
    } else if (cls.kind === 'spec') {
      t = 1;
      warnings.push('No tier label; checking as tier 1. Add tier-1, or tier-2 for a new public interface or data format, cross-team impact or high uncertainty.');
    } else {
      return finish(name, ['Add one label: tier-0 (no observable behavior change), tier-1 (new or changed behavior: spec PR, then code PR) or tier-2 (tier 1 plus a design review). See ADR 0013.']);
    }
  }
  let changedTests = [];
  if (t === 0) {
    const prot = lib.protectedScenarios(livingSpecs(ctx.base), changeDeltas(ctx.base, changeNames(ctx.base)));
    changedTests = lib.changedProtectedTests(testIndex(ctx.base), testIndex('HEAD'), prot);
  }
  console.log(`Tier ${t}; PR kind: ${cls.kind}.`);
  summary(`Tier ${t}, ${cls.kind} PR${cls.specChanges.length ? ` proposing ${cls.specChanges.join(', ')}` : ''}${cls.codeChanges.length ? ` building ${cls.codeChanges.join(', ')}` : ''}.`);
  finish(name, lib.tierProblems(t, cls, { body: ctx.body, files, changedTests }), warnings);
}

// Pre-review of spec PRs (ADR 0013): structure and conventions, so people
// review intent only. Size limits warn rather than fail.
async function specReview() {
  const name = 'Spec PR pre-review';
  const ctx = prContext();
  if (!ctx.pr) return finish(name, []);
  const cls = lib.classify(prFiles(ctx), changeNames(ctx.base));
  if (!cls.specChanges.length) {
    console.log(`Not a spec PR (kind: ${cls.kind}); nothing to check.`);
    return finish(name, []);
  }
  const problems = [];
  const warnings = [];
  if (!lib.refsIssue(ctx.body)) problems.push('The PR body needs "Refs #N" for the intent issue.');
  if (!ctx.labels.includes('spec')) warnings.push('No `spec` label, so merging this PR will not start the auto-build (ADR 0009).');
  try {
    const open = await api(`repos/${REPO}/pulls?state=open&per_page=100`);
    const specs = open.filter((x) => x.labels.some((l) => l.name === 'spec'));
    if (specs.length > 2) warnings.push(`${specs.length} spec PRs are open (${specs.map((x) => '#' + x.number).join(', ')}). Keep at most two per approver, so reviews keep up.`);
  } catch (e) {
    console.log(`Could not count open spec PRs: ${e.message}`);
  }
  const living = livingSpecs(ctx.base);
  const base = changeNames(ctx.base);
  const others = changeDeltas(ctx.base, base);
  for (const c of cls.specChanges) {
    try {
      execFileSync('openspec', ['validate', c, '--strict', '--no-interactive'], {
        cwd: ROOT,
        env: { ...process.env, OPENSPEC_TELEMETRY: '0' },
        stdio: 'inherit',
      });
    } catch {
      problems.push(`\`openspec validate ${c} --strict\` failed; see the job log.`);
    }
    const dir = `openspec/changes/${c}`;
    const opt = (p) => (fs.existsSync(path.join(ROOT, p)) ? read(null, p) : '');
    const r = lib.reviewChange(
      { name: c, proposal: opt(`${dir}/proposal.md`), tasks: opt(`${dir}/tasks.md`), deltas: readAll(null, `${dir}/specs`, /\/spec\.md$/) },
      living,
      others,
    );
    problems.push(...r.problems);
    warnings.push(...r.warnings);
  }
  finish(name, problems, warnings);
}

const commands = { scenarios, judge, tier, 'spec-review': specReview };
const [cmd, ...rest] = process.argv.slice(2);
if (!commands[cmd]) {
  console.error(`usage: run.js <${Object.keys(commands).join('|')}> [args]`);
  process.exit(2);
}
Promise.resolve(commands[cmd](rest)).catch((e) => {
  console.error(e);
  process.exit(1);
});
