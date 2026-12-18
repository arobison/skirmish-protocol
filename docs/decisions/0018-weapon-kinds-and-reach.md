# 0018. Weapons are close-combat or ranged, and reach is one 1 m distance

- Status: Proposed
- Date: 2026-12-18
- Decided by: Austin (charge, fight and withdraw rules chosen in explore on 2026-12-17 PT; merging the `add-close-combat` spec PR accepts it, per ADR 0008)
- Source: `add-close-combat` design.md
- Enforced by: review; the weapon-kind and reach scenario tests in `add-close-combat`

## Context

Faction files define weapons with no way to tell a sword from a rifle, and movement already keeps models 1 m from enemies. Close combat (#13) and shooting (#12) both need to know which weapons they use, and both need to know when a unit is in contact. If each change decides this its own way, the data format and the distances drift apart.

## Decision

- Every weapon has a required kind: close-combat or ranged. Fights use only close-combat weapons; shooting uses only ranged weapons. A weapon is never both. Range belongs to ranged weapons and is added by shooting.
- Reach is one distance, 1 m edge to edge, used by every rule about contact: the movement keep-away, ending a charge, who fights, being in combat, and withdrawing. Changing it changes all of them together.

## Alternatives considered

- **A weapon with no range is a close-combat weapon:** ties close combat to a field that shooting hasn't specified yet, and a missing range would silently make a gun a sword.
- **Any weapon can be used in either:** blurs unit roles and makes every fight a choice of weapon.
- **Separate distances for keep-away and fight reach:** leaves a gap where units are neither free to move nor able to fight.

## Consequences

- Every faction file needs a `kind` per weapon. Old files fail to load until updated, which is intended (no silent defaults, as in army-data).
- Shooting (#12) decides whether units in combat can shoot or be shot, using the same reach.
- A weapon usable both ways (such as a pistol in a melee) would need a later ADR.
