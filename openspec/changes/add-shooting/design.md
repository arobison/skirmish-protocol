# Design

## Context

Built: movement with the 2-action budget and `has_moved_this_activation`, `Match::sight` (ADR 0020), 3D base distance (ADR 0021) and attack resolution taking per-attacker reach lists (ADR 0022). Approved but not yet built: `add-close-combat`, which adds weapon kinds and "in combat" (ADR 0018). See proposal.md and the delta specs.

ADRs this design relies on: 0003, 0004, 0005, 0011 (orders in, events out), 0014 (TOML data), 0018, 0020, 0021, 0022. It adds ADR 0023.

## Goals / Non-Goals

**Goals:**
- A shoot order that turns sight and range into attack-resolution input, with no new geometry or dice paths.

**Non-Goals:**
- Weapon abilities beyond heavy (#20), reactions, area weapons, UI (#17).

## Decisions

### Data

- `WeaponProfile` gains `range: Option<Tenths>` (Some for ranged, None for close-combat) and `heavy: bool`. Faction files: `range = 24.0` on ranged weapons, optional `heavy = true`. A `range` on a close-combat weapon is a problem naming the weapon. Fixtures gain ranges on ranged weapons.

### The order

- `Action::Shoot { target: UnitId }`. Checks, all before any dice: unit activated; target is an enemy unit, not destroyed; shooter not in combat; target not in combat; unit hasn't shot this activation (`Activation { shot: bool }`); at least one weapon would fire. Rejections use no action.
- Attack input: one `Attacker` entry per (model, ranged weapon) in model order, then the weapon order in the faction file; skip heavy weapons if `has_moved_this_activation`. Its reach list: each surviving target model with `sight.visible` and base distance within the weapon's range; `clear_lines` = clear lines in the `SightReport`, `nearness` = the squared distance key, `in_cover` and `high_ground` from the report. Entries with an empty reach list are dropped before calling.
- One attack-resolution call per shoot action, so the log keeps model and weapon order. Event `UnitShot { unit, target, result }` with the log extended to name each entry's weapon.
- Sight is computed once per (shooting model, target model) pair and reused across that model's weapons.

### Alternatives considered

- **One attack-resolution call per weapon profile:** simpler logs per weapon, but later weapons wouldn't see earlier casualties in one ordered sequence. Rejected.
- **Range measured from base centers:** inconsistent with every other distance (ADR 0016/0021). Rejected.

## Risks / Trade-offs

- [Depends on add-close-combat] -> weapon kind and "in combat" come from that change. Build this only after its code PR merges; the spec PR is merged without the `spec` label and the build dispatched afterwards if needed.
- [Sight cost] -> up to 10 x 10 model pairs per shoot, each a few hundred segment tests; within ADR 0020's budget.

## Open Questions

None. Defaults chosen in explore and open to review: required range on ranged weapons; a weapon only hits visible models in its range; heavy is an opt-in flag; a shoot that fires nothing is rejected.
