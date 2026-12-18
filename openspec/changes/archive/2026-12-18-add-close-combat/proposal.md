# Proposal

## Why

Units can move but can't fight. The first playable needs close combat, so units built for fighting up close have a reason to exist and a player can contest an objective by charging into it. It is the second way, after shooting (#12), to use attack resolution on the battlefield.

Pillars served: 1 (every activation is a real choice: charge, fight, or pull out) and 2 (position shifts the odds: a charge only lands from close enough, and striking first is the charger's edge).

## What Changes

- **Reach** is 1 m, the same gap movement already keeps from enemies. A unit is **in combat** while any of its models is within reach of an enemy model.
- Every weapon says whether it is a **close-combat weapon** or a **ranged weapon** (new required `kind` in faction files).
- **Charge** action: the order names one enemy unit and gives each charging model a path that ends with at least one of them within reach of the target, and none within reach of any other enemy. Then 2 dice are rolled. If the total in meters is at least the longest path, the models move and the unit fights the target in the same action. If it is short, nothing moves and the action is spent.
- **Fight** action: a unit in combat fights one enemy unit within its reach.
- In a fight, every model within reach of the target strikes with its first listed close-combat weapon, through attack resolution, with no cover and no high ground. Each hit goes to the target model nearest the striker.
- After the attacker strikes, the target's surviving models within reach **strike back** at once. This does not use the target's activation.
- A unit in combat can't take a normal move or charge. It can **withdraw**: a move that must end more than 1 m from every enemy, taken as its first action, which ends its activation.
- Charges and withdrawals count as moving for heavy weapons (#12). Charges, fights and withdrawals are reported.

Out of scope, each for a later change:

- Shooting into or out of combat, and the heavy weapon rule (#12).
- Terrain effects on charges (#11). Rerolls and weapon special rules (#20).
- Choosing a weapon per fight; several close-combat weapons at once.
- Piling in or consolidating after a fight; multi-unit charges.

## Capabilities

### New Capabilities

- `close-combat`: reach and being in combat, the charge, fight and withdraw actions, who strikes, strike back, and how fights are reported.

### Modified Capabilities

- `army-data`: adds a required weapon kind (close-combat or ranged).
- `battlefield`: "Unit spread" lets casualties split a unit; its next move, charge or withdraw must end in one group.
- `movement`: two scenarios of "Paths cross friends but not enemies" move the enemy from 12 m to 13 m, so the mover no longer starts in combat (which now forbids moving). The rule is unchanged.

## Impact

- `crates/rules`: `Charge`, `Fight` and `Withdraw` actions through `Match::apply` (ADR 0011), reusing movement's path checks (ADR 0017) and attack resolution.
- `crates/content`: required `kind` per weapon; fixtures updated.
- New ADR 0018: weapons are close-combat or ranged, and reach is one 1 m distance shared by every rule.
- Depends on `add-movement` (#10, code PR #46) and on per-model attacks against mixed units (#37). **Merge this spec only after #37's code PR merges**, so the auto-build has per-model attacks to build on.
- Tier 2: new orders, a new data field and ADR 0018.
- Refs #13.
