# Spec Delta

## Purpose

Resolves a set of attacks from one attacking unit against one target unit into hits, harm, saves and damage, so every shooting and close combat rule can build on one shared, testable sequence.

## ADDED Requirements

### Requirement: Attack inputs
An attack SHALL take: the number of attacking models, the weapon's Attacks, Accuracy, Power, Penetration and Damage, and the target's model count, Resilience, Armor, optional Ward and Health per model, whether the target is in cover and the attacker on high ground, and any extra hit or harm modifiers. All models in the target unit share one stat line.

#### Scenario: Attack count
- **GIVEN** 5 attacking models with a weapon of 2 Attacks
- **WHEN** the attack is resolved
- **THEN** 10 hit rolls are made

### Requirement: Invalid inputs are rejected
An attack SHALL be rejected, with no dice rolled, if any input is out of range: Accuracy, Armor or Ward outside 2+ to 6+, Attacks, Power, Resilience, Damage, Health or a model count below 1, or Penetration below 0.

#### Scenario: Accuracy out of range
- **WHEN** an attack is given an Accuracy of 1+
- **THEN** the attack is rejected with an error naming Accuracy, and no dice are rolled

#### Scenario: Negative Penetration
- **WHEN** an attack is given a Penetration of -1
- **THEN** the attack is rejected with an error naming Penetration, and no dice are rolled

### Requirement: Hit roll
Each attack SHALL roll one die to hit. The attack hits when the modified roll is equal to or greater than the attacker's Accuracy.

#### Scenario: Roll meets Accuracy
- **GIVEN** an Accuracy of 3+ and no modifiers
- **WHEN** the hit die shows 3
- **THEN** the attack hits

#### Scenario: Roll below Accuracy
- **GIVEN** an Accuracy of 3+ and no modifiers
- **WHEN** the hit die shows 2
- **THEN** the attack misses

### Requirement: Cover and high ground modify the hit roll
A target in cover SHALL give -1 to the hit roll. An attacker on high ground SHALL give +1 to the hit roll. Both apply together when both are true.

#### Scenario: Target in cover
- **GIVEN** an Accuracy of 3+ and the target is in cover
- **WHEN** the hit die shows 3
- **THEN** the modified roll is 2 and the attack misses

#### Scenario: High ground
- **GIVEN** an Accuracy of 4+ and the attacker is on high ground
- **WHEN** the hit die shows 3
- **THEN** the modified roll is 4 and the attack hits

#### Scenario: Cover and high ground cancel out
- **GIVEN** an Accuracy of 4+, the target in cover and the attacker on high ground
- **WHEN** the hit die shows 3
- **THEN** the modified roll is 3 and the attack misses

### Requirement: Hit and harm modifiers are capped
After adding every modifier to a hit roll or a harm roll, the net modifier SHALL be limited to +1 at most and -1 at least.

#### Scenario: Two penalties count as one
- **GIVEN** an Accuracy of 3+ and two -1 hit modifiers
- **WHEN** the hit die shows 4
- **THEN** the net modifier is -1, the modified roll is 3 and the attack hits

#### Scenario: Two bonuses count as one
- **GIVEN** a harm roll needing 5+ and two +1 harm modifiers
- **WHEN** the harm die shows 3
- **THEN** the net modifier is +1, the modified roll is 4 and the attack does not harm

### Requirement: Natural 1 and natural 6 on hit and harm rolls
On a hit roll or a harm roll, a natural 1 SHALL always fail and a natural 6 SHALL always succeed, whatever the modifiers.

#### Scenario: Natural 6 with a penalty
- **GIVEN** an Accuracy of 6+ and the target in cover
- **WHEN** the hit die shows 6
- **THEN** the attack hits

#### Scenario: Natural 1 with a bonus
- **GIVEN** an Accuracy of 2+ and the attacker on high ground
- **WHEN** the hit die shows 1
- **THEN** the attack misses

### Requirement: Harm roll
Each hit SHALL roll one die to harm. The number needed SHALL come from comparing the weapon's Power with the target's Resilience: 2+ if Power is at least double Resilience, 3+ if Power is greater, 4+ if equal, 5+ if less, and 6+ if Power is half of Resilience or less.

#### Scenario: Power at least double Resilience
- **GIVEN** Power 8 against Resilience 4
- **WHEN** the harm roll is made
- **THEN** it needs 2+

#### Scenario: Power greater than Resilience
- **GIVEN** Power 5 against Resilience 4
- **WHEN** the harm roll is made
- **THEN** it needs 3+

#### Scenario: Power equal to Resilience
- **GIVEN** Power 4 against Resilience 4
- **WHEN** the harm roll is made
- **THEN** it needs 4+

#### Scenario: Power less than Resilience
- **GIVEN** Power 3 against Resilience 4
- **WHEN** the harm roll is made
- **THEN** it needs 5+

#### Scenario: Power half of Resilience or less
- **GIVEN** Power 2 against Resilience 4
- **WHEN** the harm roll is made
- **THEN** it needs 6+

#### Scenario: Only hits roll to harm
- **GIVEN** 10 attacks of which 6 hit
- **WHEN** the attack is resolved
- **THEN** exactly 6 harm rolls are made

### Requirement: Save target
Each harming hit SHALL let the target roll one save. The save target SHALL be Armor worsened by Penetration (Armor 3+ with Penetration 2 becomes 5+). If the target has a Ward, the save SHALL use whichever of the two targets is easier to roll. Penetration SHALL never worsen a Ward.

#### Scenario: Penetration worsens Armor
- **GIVEN** Armor 3+ and Penetration 1, with no Ward
- **WHEN** the save is rolled
- **THEN** it needs 4+

#### Scenario: Ward is used when it is better
- **GIVEN** Armor 2+, Penetration 3 and a Ward of 4+
- **WHEN** the save is rolled
- **THEN** it needs 4+ (Armor would need 5+)

#### Scenario: Armor is used when it is better
- **GIVEN** Armor 2+, Penetration 1 and a Ward of 4+
- **WHEN** the save is rolled
- **THEN** it needs 3+

### Requirement: Save roll
A save SHALL succeed when the roll is equal to or greater than the save target. A natural 1 SHALL always fail. A save whose target is worse than 6+ SHALL always fail, including on a natural 6.

#### Scenario: Save succeeds
- **GIVEN** a save target of 4+
- **WHEN** the save die shows 4
- **THEN** the save succeeds and no damage is dealt

#### Scenario: Natural 1 fails
- **GIVEN** a save target of 2+
- **WHEN** the save die shows 1
- **THEN** the save fails

#### Scenario: Armor pushed past 6+
- **GIVEN** Armor 5+, Penetration 2 and no Ward
- **WHEN** the save die shows 6
- **THEN** the save fails, because the target is 7+

### Requirement: Damage
Each failed save SHALL remove the weapon's Damage from the Health of one model in the target unit. A model already damaged SHALL take the damage before any undamaged model. A model is destroyed at 0 Health.

#### Scenario: Damage goes to the damaged model first
- **GIVEN** a target unit of 3 models with 3 Health each, one of which has 1 Health left
- **WHEN** one failed save deals Damage 1
- **THEN** the damaged model is destroyed and the other two are untouched

#### Scenario: Damage builds up on one model
- **GIVEN** a target unit of 2 models with 3 Health each
- **WHEN** two failed saves each deal Damage 1
- **THEN** one model has 1 Health left and the other is untouched

### Requirement: Excess damage is lost
Damage from a single failed save SHALL NOT carry over to another model. Once the target unit has no models left, further attacks SHALL have no effect.

#### Scenario: Overkill on one model
- **GIVEN** a target unit of 2 models with 2 Health each
- **WHEN** one failed save deals Damage 5
- **THEN** one model is destroyed and the other is untouched

#### Scenario: Unit wiped out mid-attack
- **GIVEN** a target unit of 1 model and an attack that would cause 3 failed saves
- **WHEN** the first failed save destroys the model
- **THEN** the attack reports the unit destroyed and the remaining failed saves deal no damage

### Requirement: Attack report
Resolving an attack SHALL return a report listing every roll in order, each with its step (hit, harm or save), natural value, net modifier, modified value, number needed and outcome, plus totals for hits, harms, failed saves, damage dealt and models destroyed.

#### Scenario: Report matches the dice
- **GIVEN** a seeded attack of 4 attacks
- **WHEN** it is resolved
- **THEN** the report lists 4 hit rolls, one harm roll per hit, one save roll per harm, and totals that agree with those rolls

### Requirement: Attacks are reproducible
Resolving the same attack with the same inputs and the same dice seed SHALL produce the same report.

#### Scenario: Replay an attack
- **GIVEN** an attack resolved once with seed 42
- **WHEN** the same attack is resolved again with seed 42
- **THEN** both reports are identical
