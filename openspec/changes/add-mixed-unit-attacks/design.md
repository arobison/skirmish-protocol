# Design

## Context

`attack.rs` resolves one weapon from N identical attackers against a unit with one stat line, rolling all hits, then all harms, then saves, and sends damage to the least-Health model. Army data has per-model stat lines; the battlefield, movement and the sight query (`Match::sight`, ADR 0020) are built. See proposal.md and the delta spec.

ADRs this design relies on: 0003, 0004, 0005 (injected seeded dice), 0007 (d6 chain), 0016/0021 (distances), 0020 (sight). It adds ADR 0022.

## Goals / Non-Goals

**Goals:**
- One attack sequence that both shooting and close combat call, with targeting supplied by the caller.
- Keep the attack function pure: no battlefield or sight lookups inside it.

**Non-Goals:**
- Deciding which models may shoot, range, or which weapon (#12); charges and fights (#13).

## Decisions

### Input

- `Attack { attackers: Vec<Attacker>, target: Vec<TargetModel>, extra_hit_modifiers, extra_harm_modifiers }`.
- `Attacker { weapon: Weapon, reach: Vec<Reach> }`, `Reach { target: usize, clear_lines: u8, nearness: u64, in_cover: bool, high_ground: bool }`. `clear_lines` is 0 to 5 from `SightReport` for shooting; close combat passes 5 for every model in reach. `nearness` is any value that orders by distance (the caller passes the exact squared comparison key from the shared distance function, ADR 0021), so the attack code never measures.
- `TargetModel { resilience, armor, ward, health }`.
- Alternative considered: pass positions and a sight callback into `resolve_attack`. Rejected: it couples the pure dice sequence to the battlefield and makes unit tests heavier.

### Loop

- For each attacker in order, for each of its weapon's Attacks: filter `reach` to surviving models; if empty, skip with no roll; pick by `(Reverse(clear_lines), nearness, health, index)` minimum; roll hit with that pair's cover and high ground plus extra modifiers (capped as today); then harm with the model's Resilience; then save with its Armor, Ward and Penetration; apply damage; stop everything when no target model survives.
- Log entries gain `attacker: usize` and `target: usize`.
- Totals are unchanged.

### Existing tests

- Tests for scenarios this change MODIFIED are rewritten with the code (AGENTS.md allows it). Tests for unchanged scenarios (hit roll, modifiers, natural 1 and 6, harm table, Penetration, Ward, saves) move to the new input with one attacker and target models that share a stat line; their assertions stay the same, and the judge's ADR 0019 rule covers add-only setup edits. If a non-add-only edit to an unchanged scenario's test turns out to be needed, the build stops and asks.

## Risks / Trade-offs

- [More dice calls interleaved] -> replays stay exact because order is fixed (ADR 0005); the log now records attacker and target per roll.
- [Close combat tie-break differs] -> #13's approved spec breaks distance ties by unit order, this change by least Health then unit order. Left as is; flagged in the PR for the owner.
- [Unchanged-scenario tests need input changes] -> see above; worst case is a `spec:` stop.

## Open Questions

None. Austin chose most-visible-first on 2026-12-18 after asking that true line of sight decide who is hit. Defaults open to review: an attack with no model to hit is lost; attacking models attack in unit order; cover and high ground are per pair.
