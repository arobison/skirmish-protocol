# Proposal

## Why

Attack resolution still treats a target unit as one stat line and sends damage to the weakest model. Factions now have mixed units (a leader with better Armor among troopers), models stand at real positions, and sight decides what a model can see. Shooting (#12) and close combat (#13) need one attack sequence that hits real models.

Pillars served: 2 (position shifts the odds: the most exposed model takes the hits, so cover pays) and 3 (learn it in one match: the player can see who will be hit).

## What Changes

- Attacks resolve one at a time. Each attack picks its target model, then rolls to hit, harm and save, and applies damage before the next attack picks.
- Each attack goes to the target model its attacking model has the most clear sight lines to (of the 5 from line of sight), then the nearest, then the one with the least Health left, then the first in unit order. A model peeking around cover is hit last.
- The rule that calls the sequence says which models each attacker may hit and how many lines it has to each: shooting (#12) will pass the models the attacker can see; close combat (#13) passes the models in reach, all counted as equally visible.
- The hit roll uses cover and high ground for that attacking model and that target model. Harm uses the picked model's Resilience; the save uses its Armor and Ward.
- An attack whose attacking model has no surviving model it may hit is lost and rolls nothing.
- Attacking models attack in unit order, each with its own weapon.
- The roll log names the attacking model and the target model of every roll.

Removed: "Damaged models take damage first". The most visible, then nearest, model now takes each attack; least Health survives only as a tie-break.

Out of scope:

- Who may shoot, range, heavy weapons and choosing weapons (#12).
- Charges and fights (#13, approved): its own nearest-model rule stays as written.
- Rerolls and special weapon abilities (#20).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `attack-resolution`: per-model targets, one attack at a time, most-visible-then-nearest allocation, per-pair cover and high ground; removes damaged-first.

## Impact

- `crates/rules/src/attack.rs`: the attack input becomes a list of attacking models with weapons and their reachable target models; resolution loops per attack. Existing attack tests move to the new input; tests for modified scenarios change with the code.
- New ADR 0022: attacks resolve one at a time against a model picked before the hit roll. It binds #12 and #13.
- Tier 2: changes the public attack interface other changes build on.
- Refs #37.
