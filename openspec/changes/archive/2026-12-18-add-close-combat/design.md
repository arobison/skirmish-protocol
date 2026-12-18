# Design

## Context

`add-movement` (approved, code PR #46) adds the 2-action budget, move paths (ADR 0017), the 1 m keep-away and the "moved this activation" flag. Attack resolution resolves one weapon against one unit. #37 (`add-mixed-unit-attacks`, not yet specced) will assign each hit to a model before its harm roll, so harm and save use that model's stats. This change adds close combat on top of both. See proposal.md and the delta specs.

ADRs this design relies on: 0003, 0004, 0005, 0007, 0011, 0014, 0016, 0017, 0022 (attacks one at a time). It adds ADR 0018 (weapon kinds, one reach distance).

## Goals / Non-Goals

**Goals:**
- Charge, fight and withdraw as orders through `Match::apply`, each fully checked before any die is rolled or state changes.
- Reuse movement's path checks and attack resolution; add no second geometry or dice path.

**Non-Goals:**
- Shooting in or out of combat (#12), terrain (#11), weapon special rules (#20).

## Decisions

### Orders and events

- `Action::Charge { target: UnitId, paths }`, `Action::Fight { target: UnitId }`, `Action::Withdraw { paths }`. `paths` has the same shape as `Action::Move`.
- Events: `ChargeRolled { unit, target, dice: [u8; 2], landed }`, then `UnitMoved` (reused) if it landed, then `Fight { attacker, defender, strikes: Vec<StrikeLog>, strike_back: Vec<StrikeLog> }`. `Withdrew { unit, paths }`.
- Alternative: a two-step charge (roll, then paths). Rejected by Austin in explore (2026-12-18): it leaves a half-finished action in the match and hides the odds before commit.

### Validation order

- Charge: unit activated and not in combat; target is an enemy unit, not destroyed; every path passes movement's checks (length is checked against 12 m here instead of Move); at least one path ends within reach of the target; none ends within reach of another enemy unit; battlefield checks on final positions. Only then roll 2 dice.
- Withdraw: unit in combat; `actions_taken == 0`; movement's checks with the model's Move; every final position more than 1 m from every enemy base. Sets `actions_taken = MAX_ACTIONS` so the activation ends in the same `apply`.
- Move: adds one check, "unit not in combat", ahead of movement's checks.

### Reach (ADR 0018)

- One constant `REACH = Tenths(10)` in `crates/rules`, used by movement's keep-away, charge, fight and withdraw. "Within" uses ADR 0016's squared comparison, so exactly 1 m is within.

### Fight resolution

- Strikers are the models within reach of any opposing model, in unit order, each with its first close-combat weapon. Each striker's attacks are one attack-resolution call, so the roll log keeps the per-striker order.
- Hit allocation uses ADR 0022's one-attack-at-a-time sequence: the fight passes every opposing model within reach as equally visible, so the pick falls to nearest, then least Health left, then unit order. Later attacks see earlier casualties. Tie-break chosen by Austin on 2026-12-18 to match shooting.
- Strike back: after all strikes, recompute the defender's strikers among surviving models and resolve them against the attacker the same way. The defender's `Activation` state is not touched.
- No cover or high ground: the fight passes `false` for both.
- Alternative considered: one attack call per unit with a single weapon profile. Rejected: mixed units carry different close-combat weapons.

### Casualties and unit spread

- A model at 0 Health has no footprint: it blocks nothing, counts for nothing and is skipped by spread checks. Casualties may split a unit (Austin, 2026-12-18); every move, charge or withdraw still checks spread on the unit's surviving models at the end, so the unit's next one must rejoin it.
- Alternatives: remove models cut off from the largest group (hidden extra losses); let splits stand for good (units scatter).

### Data

- Weapons gain a required `kind = "close" | "ranged"`. Fixtures: Rifle and Pistol ranged, Blade close; add a "Maul" for the scenario.

## Risks / Trade-offs

- [Depends on #37] -> merge the spec only after #37's code PR, or the auto-build has no per-model attacks and must stop and ask.
- [Charge lands after the roll, so a destroyed target mid-fight] -> the fight ends when the target has no models; no strike back; turn-sequence's wipeout rule applies.
- [First close-combat weapon only] -> simple and order-free for the defender; revisit with weapon special rules (#20).

## Open Questions

None. ADR 0022 settled that each attack picks its model after the previous one is resolved.
