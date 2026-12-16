# 0007. Keep the d6 hit, harm, save chain

- Status: Accepted
- Date: 2026-12-14
- Decided by: Austin
- Source: `add-attack-resolution` proposal (PR #1)
- Enforced by: the `attack-resolution` spec

## Context

Tabletop wargame players already know the shape of an attack: roll to hit, roll to harm, the defender rolls to save, then damage. A familiar core lowers the cost of learning the game for that audience.

## Decision

Attacks resolve with six-sided dice in three rolls: hit (against Accuracy), harm (Power against Resilience), save (Armor worsened by Penetration, with Ward as a floor), then Damage to Health. The game sets itself apart somewhere other than this chain. Terms and rules wording are our own (see the glossary in `openspec/config.yaml`).

## Alternatives considered

- **A single opposed roll or a dice pool:** rejected; faster, but loses the familiar structure and the separate levers (Accuracy, Power, Armor) that make units feel different.
- **Larger dice (d10, d12):** rejected; d6 is what the audience expects, and finer odds come from modifiers instead.

## Consequences

Each attack is up to three rolls per die, so large attacks need a quick-roll presentation in the UI. Mechanics may resemble existing games; wording, names and setting must not.
