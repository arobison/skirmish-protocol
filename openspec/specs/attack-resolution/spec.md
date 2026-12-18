# attack-resolution Specification

## Purpose

Resolves a set of attacks from one attacking unit against one target unit into hits, harm, saves and damage, so every shooting and close combat rule can build on one shared, testable sequence.

## Requirements

### Requirement: Attack inputs
An attack SHALL take: the attacking models, each with its weapon; the target unit's models, each with its own stat line and current Health; for each attacking model, the target models it may hit, how many sight lines it has to each, how near each is, and its cover and high ground against each; and any extra hit or harm modifiers. Why: mixed units have a stat line per model, and position and sight differ for every pair of models.

#### Scenario: Attack count
- **GIVEN** 5 attacking models, each with a weapon of 2 Attacks, and a target model each of them may hit
- **WHEN** the attack is resolved against a target that survives
- **THEN** 10 hit rolls are made

#### Scenario: Mixed weapons
- **GIVEN** 2 attacking models, one with a weapon of 3 Attacks and one with a weapon of 1 Attack, and a target that survives
- **WHEN** the attack is resolved
- **THEN** 4 hit rolls are made, the first 3 with the first model's weapon

### Requirement: Invalid inputs are rejected
An attack SHALL be rejected, with no dice rolled, if any input is out of range: an Accuracy, Armor or Ward outside 2+ to 6+; an Attacks, Power, Resilience or Damage below 1; no attacking models; a target with no models or a model at 0 Health or less; or a Penetration below 0.

#### Scenario: Accuracy out of range
- **WHEN** an attack is given an Accuracy of 1+
- **THEN** the attack is rejected with an error naming Accuracy, and no dice are rolled

#### Scenario: Negative Penetration
- **WHEN** an attack is given a Penetration of -1
- **THEN** the attack is rejected with an error naming Penetration, and no dice are rolled

#### Scenario: Target already destroyed
- **WHEN** an attack is given a target unit with no models
- **THEN** the attack is rejected with an error naming the target, and no dice are rolled

#### Scenario: One target model out of range
- **WHEN** an attack is given a target unit whose second model has Armor 7+
- **THEN** the attack is rejected with an error naming that model and Armor, and no dice are rolled

### Requirement: Order of rolls
An attack SHALL resolve its attacks one at a time, in the order of the attacking models and then of each model's Attacks: pick the target model, roll to hit, roll to harm if it hit, roll to save if it harmed, and apply damage if the save failed, before the next attack picks. Why: the model is known before the hit roll, so its own cover and stats apply, and later attacks see earlier casualties.

#### Scenario: Only hits roll to harm
- **GIVEN** 10 attacks of which 6 hit
- **WHEN** the attack is resolved
- **THEN** exactly 6 harm rolls are made

#### Scenario: Only harms roll to save
- **GIVEN** 6 harm rolls of which 4 succeed, against a target that survives all of them
- **WHEN** the attack is resolved
- **THEN** exactly 4 save rolls are made

#### Scenario: Rolls follow each attack
- **GIVEN** 2 attacks against a target that survives, where the first hits, harms and is saved and the second misses
- **WHEN** the attack is resolved
- **THEN** the log shows hit, harm and save for the first attack, then hit for the second

### Requirement: Hit roll
Each attack SHALL roll one die to hit. The attack hits when the modified roll is equal to or greater than the weapon's Accuracy.

#### Scenario: Roll meets Accuracy
- **GIVEN** an Accuracy of 3+ and no modifiers
- **WHEN** the hit die shows 3
- **THEN** the attack hits

#### Scenario: Roll below Accuracy
- **GIVEN** an Accuracy of 3+ and no modifiers
- **WHEN** the hit die shows 2
- **THEN** the attack misses

### Requirement: Cover penalizes the hit roll
When the target is in cover, the hit roll SHALL get -1. Why: a penalty to hit protects every unit equally, where a bonus to the save would mostly help units that are already well armored. Which attacks can claim cover is decided by the rules that call this sequence.

#### Scenario: Target in cover
- **GIVEN** an Accuracy of 3+ and the target is in cover
- **WHEN** the hit die shows 3
- **THEN** the modified roll is 2 and the attack misses

### Requirement: High ground improves the hit roll
When the attacker is on high ground, the hit roll SHALL get +1. Why: it rewards taking elevated positions and gives a direct counter to cover. Which attacks can use high ground is decided by the rules that call this sequence.

#### Scenario: High ground
- **GIVEN** an Accuracy of 4+ and the attacker is on high ground
- **WHEN** the hit die shows 3
- **THEN** the modified roll is 4 and the attack hits

#### Scenario: Cover and high ground cancel out
- **GIVEN** an Accuracy of 4+, the target in cover and the attacker on high ground
- **WHEN** the hit die shows 3
- **THEN** the modified roll is 3 and the attack misses

### Requirement: Hit and harm modifiers are capped
The net modifier on a hit roll or a harm roll SHALL be the sum of every modifier that applies, including cover and high ground, limited to +1 at most and -1 at least. Why: stacked bonuses or penalties would otherwise make rolls automatic and flatten the difference between units.

#### Scenario: Two penalties count as one
- **GIVEN** an Accuracy of 3+, the target in cover, and an extra -1 hit modifier
- **WHEN** the hit die shows 4
- **THEN** the net modifier is -1, the modified roll is 3 and the attack hits

#### Scenario: Two bonuses count as one
- **GIVEN** a harm roll needing 5+ and two extra +1 harm modifiers
- **WHEN** the harm die shows 3
- **THEN** the net modifier is +1, the modified roll is 4 and the attack does not harm

### Requirement: Natural 6 always succeeds on hit and harm rolls
A hit roll or harm roll with a natural 6 SHALL succeed, whatever the modifiers. Why: every attack keeps some chance to land.

#### Scenario: Natural 6 with a penalty
- **GIVEN** an Accuracy of 6+ and the target in cover
- **WHEN** the hit die shows 6
- **THEN** the modified roll is 5 and the attack still hits

### Requirement: Natural 1 always fails on hit and harm rolls
A hit roll or harm roll with a natural 1 SHALL fail, whatever the modifiers. Why: no attack is ever certain.

#### Scenario: Natural 1 with a bonus
- **GIVEN** an Accuracy of 2+ and the attacker on high ground
- **WHEN** the hit die shows 1
- **THEN** the modified roll is 2 and the attack still misses

### Requirement: Harm roll
Each hit SHALL roll one die to harm. The number needed SHALL come from comparing the weapon's Power with the target's Resilience: 2+ if Power is at least double Resilience, 3+ if Power is greater, 4+ if equal, 5+ if less, and 6+ if Power is half of Resilience or less. Halves are not rounded.

#### Scenario: Power exactly double Resilience
- **GIVEN** Power 8 against Resilience 4
- **WHEN** the harm roll is made
- **THEN** it needs 2+

#### Scenario: Power greater than Resilience but less than double
- **GIVEN** Power 7 against Resilience 4
- **WHEN** the harm roll is made
- **THEN** it needs 3+

#### Scenario: Power equal to Resilience
- **GIVEN** Power 4 against Resilience 4
- **WHEN** the harm roll is made
- **THEN** it needs 4+

#### Scenario: Power less than Resilience but more than half
- **GIVEN** Power 3 against Resilience 5
- **WHEN** the harm roll is made
- **THEN** it needs 5+, because 3 is more than half of 5

#### Scenario: Power exactly half of Resilience
- **GIVEN** Power 2 against Resilience 4
- **WHEN** the harm roll is made
- **THEN** it needs 6+

### Requirement: Penetration worsens Armor
The Armor part of the save target SHALL be the target's Armor worsened by the weapon's Penetration, so Armor 3+ with Penetration 2 becomes 5+.

#### Scenario: Penetration worsens Armor
- **GIVEN** Armor 3+ and Penetration 1, with no Ward
- **WHEN** the save is rolled
- **THEN** it needs 4+

### Requirement: Ward is a floor that Penetration cannot worsen
If the target has a Ward, the save SHALL use whichever of the worsened Armor and the Ward is easier to roll. Penetration SHALL never worsen a Ward. Why: Ward gives fragile or special units protection that heavy weapons cannot strip away.

#### Scenario: Ward is used when it is better
- **GIVEN** Armor 2+, Penetration 3 and a Ward of 4+
- **WHEN** the save is rolled
- **THEN** it needs 4+, because Armor would need 5+

#### Scenario: Armor is used when it is better
- **GIVEN** Armor 2+, Penetration 1 and a Ward of 4+
- **WHEN** the save is rolled
- **THEN** it needs 3+

### Requirement: Save roll
Each harm SHALL let the target roll one save, which succeeds when the natural roll is equal to or greater than the save target. Save rolls take no modifiers.

#### Scenario: Save succeeds
- **GIVEN** a save target of 4+
- **WHEN** the save die shows 4
- **THEN** the save succeeds and no damage is dealt

#### Scenario: Save fails
- **GIVEN** a save target of 4+
- **WHEN** the save die shows 3
- **THEN** the save fails

### Requirement: Natural 1 always fails a save
A save roll with a natural 1 SHALL fail, even against a save target of 2+. Why: no unit is ever immune.

#### Scenario: Natural 1 against the best save
- **GIVEN** a save target of 2+
- **WHEN** the save die shows 1
- **THEN** the save fails

### Requirement: Saves worse than 6+ always fail
A save whose target is worse than 6+ SHALL fail, including on a natural 6. This is the one place a natural 6 does not succeed. Why: a weapon that fully outclasses a unit's armor should be able to remove it, unless the unit has a Ward.

#### Scenario: Armor pushed past 6+
- **GIVEN** Armor 5+, Penetration 2 and no Ward
- **WHEN** the save die shows 6
- **THEN** the save fails, because the target is 7+

### Requirement: Damage
Each failed save SHALL remove the weapon's Damage from the Health of the model the attack picked. A model is destroyed at 0 Health.

#### Scenario: Damage builds up on one model
- **GIVEN** a target unit of 2 models with 3 Health each, both with 5 clear sight lines and equally near the attacking model
- **WHEN** two failed saves each deal Damage 1
- **THEN** one model has 1 Health left and the other is untouched

### Requirement: Which model takes the damage
Each attack SHALL go to the surviving target model its attacking model may hit that it has the most clear sight lines to, picked just before its hit roll; ties go to the nearest, then the one with the least Health left, then the first in the target unit's order. Why: the most exposed model takes the fire, so hiding behind cover pays off and players can see who will be hit; the least-Health tie-break stops damage being spread thinly across a front rank.

#### Scenario: Nearest model takes it
- **GIVEN** a target unit whose model 1 is 6 m and model 2 is 4 m from the attacking model, both with 5 clear sight lines
- **WHEN** an attack is resolved
- **THEN** it goes to model 2

#### Scenario: Undamaged unit loses its first model first
- **GIVEN** a target unit of 3 models with 2, 2 and 2 Health, all with 5 clear sight lines and equally near the attacking model
- **WHEN** one failed save deals Damage 1
- **THEN** the first model has 1 Health left and the other two are untouched

#### Scenario: Several damaged models
- **GIVEN** a target unit of 3 models with 3 Health each on their stat line, now at 2, 1 and 1 Health, all with 5 clear sight lines and equally near the attacking model
- **WHEN** one failed save deals Damage 1
- **THEN** the second model is destroyed and the other two are untouched

#### Scenario: Most visible beats nearest
- **GIVEN** a target unit whose model 1 is 4 m away with 1 clear sight line and model 2 is 6 m away with 5 clear sight lines
- **WHEN** an attack is resolved
- **THEN** it goes to model 2

#### Scenario: Damaged model further away
- **GIVEN** a target unit whose model 1 has 1 Health left at 6 m and model 2 is undamaged at 4 m, both with 5 clear sight lines
- **WHEN** an attack is resolved
- **THEN** it goes to model 2

#### Scenario: Next attack picks again after a kill
- **GIVEN** a target unit whose model 1 has 1 Health at 4 m and model 2 has 1 Health at 6 m, both with 5 clear sight lines, and 2 attacks that both fail their saves with Damage 1
- **WHEN** the attack is resolved
- **THEN** the first attack destroys model 1 and the second destroys model 2

### Requirement: Excess damage is lost
Damage from a single failed save SHALL NOT carry over to another model. Why: high-Damage weapons are wasted on crowds of weak models, so choosing the right weapon for the target matters.

#### Scenario: Overkill on one model
- **GIVEN** a target unit of 2 models with 2 Health each
- **WHEN** one failed save deals Damage 5
- **THEN** one model is destroyed and the other is untouched

### Requirement: Attack ends when the target is destroyed
Once the target unit has no models left, the attack SHALL make no further rolls.

#### Scenario: Unit destroyed before all saves are rolled
- **GIVEN** a target unit of 1 model with 1 Health, and 3 attacks
- **WHEN** the first attack hits, harms and fails its save
- **THEN** the unit is destroyed, no more rolls are made, and the log shows 3 rolls

### Requirement: Roll log
Resolving an attack SHALL return a log of every roll in the order it was made, each entry giving its attacking model, its target model, its step (hit, harm or save), natural value, net modifier, modified value, number needed and outcome. Why: players need to see why an attack did what it did, and which model it hit.

#### Scenario: Log matches the dice
- **GIVEN** an attack where the dice are known in advance
- **WHEN** it is resolved
- **THEN** every die appears in the log in the order rolled, with the attacking model, the target model, and the step and outcome the rules give it

### Requirement: Attack totals
Resolving an attack SHALL return totals for hits, harms, failed saves, Health removed (not counting excess damage) and models destroyed.

#### Scenario: Totals agree with the log
- **GIVEN** a resolved attack
- **WHEN** its totals are read
- **THEN** each total equals the count of matching entries in the roll log, and Health removed excludes any excess damage

### Requirement: Attacks are reproducible
Resolving the same attack with the same inputs and the same dice seed SHALL produce the same result.

#### Scenario: Replay an attack
- **GIVEN** an attack resolved once with seed 42
- **WHEN** the same attack is resolved again with seed 42
- **THEN** both results are identical

### Requirement: Cover and high ground are per pair of models
Each hit roll SHALL use whether the picked target model is in cover from the attacking model and whether the attacking model is on high ground against it. Why: with real sight, one model of a unit can be behind a wall while another stands in the open.

#### Scenario: Picked model is in cover
- **GIVEN** an Accuracy of 3+, and a target unit whose only model the attacking model may hit is in cover from it
- **WHEN** the hit die shows 3
- **THEN** the hit roll gets -1 and misses

#### Scenario: Picked model in the open
- **GIVEN** an Accuracy of 3+, and a target unit with one model in the open with 5 clear sight lines and another in cover with 2
- **WHEN** the hit die shows 3
- **THEN** the attack hits

### Requirement: Harm and save use the picked model's stat line
The harm roll and save roll of an attack SHALL use the Resilience, Armor and Ward of the model the attack picked. Why: a leader with better Armor protects only itself, not the troopers around it.

#### Scenario: Leader saves with its own Armor
- **GIVEN** a target unit whose most visible model has Armor 3+ and another has Armor 5+, and Penetration 0
- **WHEN** an attack harms and its save die shows 3
- **THEN** the save succeeds

#### Scenario: Tougher model is harder to harm
- **GIVEN** Power 4, and a target unit whose most visible model has Resilience 8 and another has Resilience 4
- **WHEN** an attack hits and its harm die shows 5
- **THEN** the harm roll fails, because Power is half of Resilience and needs 6+

### Requirement: An attack with no model to hit is lost
An attack whose attacking model may hit no surviving model of the target unit SHALL make no rolls. Why: a model can't shoot what it can't see, even if its squadmates can.

#### Scenario: One attacker sees nothing
- **GIVEN** 2 attacking models with 1 Attack each, where only the second may hit any target model
- **WHEN** the attack is resolved against a target that survives
- **THEN** 1 hit roll is made, for the second model

#### Scenario: Last visible model destroyed
- **GIVEN** an attacking model with 2 Attacks that may hit only target model 1, which has 1 Health, and target model 2 it can't hit
- **WHEN** the first attack destroys model 1
- **THEN** the second attack makes no rolls, and model 2 is untouched
