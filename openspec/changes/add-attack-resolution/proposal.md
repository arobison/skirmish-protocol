# Proposal

## Why

Every other rule in the game (shooting, close combat, terrain, objectives) ends in "roll to see what happens", so the attack sequence is the foundation the rest of the game is built on. Writing it first, with no board, geometry or UI, gives us a small, fully testable rules core and a first run through the spec-driven loop.

## What Changes

- Add a six-sided dice service that can be seeded, so the same seed and the same inputs always produce the same rolls (for replays and bug reports).
- Add the attack sequence: a hit roll, a harm roll (attacker Power against defender Resilience), a save roll (Armor worsened by Penetration, with Ward as a floor), then damage to the target unit.
- Add the modifier rules: hit and harm modifiers net to at most +1 or -1, a natural 1 always fails and a natural 6 always succeeds on hit and harm rolls, and a natural 1 always fails a save. Saves take no modifiers, and a natural 6 does not rescue a save pushed past 6+.
- Add two situational modifiers given as plain yes/no inputs: target in cover (-1 to hit) and attacker on high ground (+1 to hit). Later changes decide when each one applies, for example only for ranged attacks.
- Report every roll and its outcome, so a player can see why an attack did what it did.

Out of scope for this change, each planned for a later one:

- Weapon special rules that trigger on a natural 6 (extra hits, automatic harm and similar)
- Units that mix models with different stat lines, and the hit allocation that requires
- Rolls that ignore damage after a failed save
- Rerolls of any kind
- Variable attack counts or damage (for example "roll a die for the number of attacks")
- Measuring range, line of sight, and working out cover or high ground from the board
- The turn and phase loop

### Terms

Stat names (Accuracy, Power, Resilience, Armor, Penetration, Ward, Damage, Health) are defined in the glossary in `openspec/config.yaml`. They are placeholders and can be renamed before this change is archived.

## Capabilities

### New Capabilities
- `dice`: Rolling six-sided dice from a seed, so every result in the game is reproducible.
- `attack-resolution`: Turning a set of attacks into hits, harm, saves and lost models, including modifiers and the cover and high ground inputs.

### Modified Capabilities

None. This is the first capability in the project.

## Impact

- First code in the repository: a rules core with no board, UI or network.
- The tech stack is not chosen yet. It will be decided in this change's `design.md` (currently marked as not decided), and `tasks.md` follows from it.
- Later changes (shooting, close combat, special weapon rules, mixed units) will modify `attack-resolution` rather than redefine it.
