# shooting Specification

## Purpose

Describes the shoot action: which enemy unit a unit shoots at, which models and weapons fire, the limits on shooting, and how shooting is reported.

## Requirements

### Requirement: A shoot action targets one enemy unit
A shoot action SHALL name one enemy unit as its target, and every model in the shooting unit fires at that unit. Why: one pick per action keeps activations quick and easy to learn.

#### Scenario: Whole unit fires at one target
- **GIVEN** a shooting unit of 3 models, each with a "Rifle" of 1 Attack and range 24 m, each able to see a model of enemy unit Y within range
- **WHEN** the unit shoots at unit Y
- **THEN** 3 hit rolls are made, all against unit Y

#### Scenario: Shooting a friendly unit
- **WHEN** a unit orders a shoot action at a unit of its own player
- **THEN** the order is rejected and no action is used

### Requirement: Each model fires all its ranged weapons
Each model in the shooting unit SHALL fire every ranged weapon it carries, and never a close-combat weapon. Why: no per-model weapon choice keeps shooting fast; faction data balances by what a model carries.

#### Scenario: Two ranged weapons and a blade
- **GIVEN** a model carrying a "Rifle" of 2 Attacks, a "Launcher" of 1 Attack, both ranged with range 24 m, and a close-combat "Blade", with a target model in range it can see
- **WHEN** its unit shoots
- **THEN** 3 hit rolls are made for that model: 2 with the "Rifle" and 1 with the "Launcher"

### Requirement: Weapons fire only at visible models in range
A weapon SHALL be able to hit only target models its model can see and that are within the weapon's range, measured between bases; a weapon with no such model does not fire. Why: range and sight are what make position matter.

#### Scenario: Exactly at range
- **GIVEN** a shooting model with a 1 m base at (10, 10) and an enemy model with a 1 m base at (30, 10), 19 m apart edge to edge, in the open, and a weapon with range 19 m
- **WHEN** the unit shoots
- **THEN** the weapon fires

#### Scenario: Just out of range
- **GIVEN** a shooting model with a 1 m base at (10, 10) and an enemy model with a 1 m base at (30, 10), 19 m apart edge to edge, in the open, a weapon with range 18.9 m, and a squadmate whose weapon has range 24 m
- **WHEN** the unit shoots
- **THEN** the 18.9 m weapon does not fire and the squadmate's weapon does

#### Scenario: Only the nearer model is in range
- **GIVEN** a weapon with range 20 m, and a target unit whose model 1 is 19 m away with 1 clear sight line and model 2 is 25 m away with 5 clear sight lines
- **WHEN** the weapon fires
- **THEN** every attack goes to model 1, because model 2 is out of range

#### Scenario: One model can't see
- **GIVEN** a shooting unit whose first model can see the target unit and whose second model can see none of its models
- **WHEN** the unit shoots
- **THEN** only the first model's weapons fire

### Requirement: A unit shoots at most once per activation
A unit's second shoot action in the same activation SHALL be rejected, with no action used. Why: shooting twice would make standing back and firing the best play most turns.

#### Scenario: Shoot twice
- **GIVEN** unit X has shot as its first action this activation
- **WHEN** player A orders unit X to shoot again
- **THEN** the order is rejected and unit X still has 1 action

#### Scenario: Shoot again next round
- **GIVEN** unit X shot in its activation in round 1
- **WHEN** unit X is activated in round 2 and shoots
- **THEN** the order is accepted

### Requirement: Units in combat cannot shoot
A shoot order from a unit in combat SHALL be rejected, with no action used. Why: fights and shooting stay separate; a unit leaves combat by withdrawing.

#### Scenario: Shooting from combat
- **GIVEN** unit X is in combat
- **WHEN** player A orders unit X to shoot at enemy unit Z, which is not in combat
- **THEN** the order is rejected and no dice are rolled

### Requirement: Units in combat cannot be shot
A shoot order naming a target unit that is in combat SHALL be rejected, with no action used. Why: no one fires into a melee, so a charge is a way to escape fire.

#### Scenario: Shooting into a fight
- **GIVEN** enemy unit Y is in combat with player A's unit W
- **WHEN** player A orders unit X, not in combat, to shoot at unit Y
- **THEN** the order is rejected and no dice are rolled

### Requirement: Heavy weapons need a unit that has not moved
A heavy weapon SHALL NOT fire if its unit has moved earlier in the same activation, while the unit's other weapons still fire. Why: heavy weapons reward holding a position; shooting first and moving after is allowed.

#### Scenario: Moved, then shot
- **GIVEN** a unit with a heavy "Launcher" and a "Rifle", both in range of a visible target, that moved as its first action
- **WHEN** it shoots as its second action
- **THEN** the "Rifle" fires and the "Launcher" does not

#### Scenario: Shot, then moved
- **GIVEN** the same unit at the start of its activation
- **WHEN** it shoots as its first action
- **THEN** both weapons fire, and it may still move as its second action

### Requirement: A shoot action that fires nothing is rejected
A shoot order in which no weapon would fire SHALL be rejected, with no action used and no dice rolled. Why: the player learns at once that the target is hidden or out of range, without losing the action.

#### Scenario: Target hidden
- **GIVEN** no model of the shooting unit can see any model of enemy unit Y
- **WHEN** player A orders the unit to shoot at unit Y
- **THEN** the order is rejected with an error naming unit Y, and the unit's actions are unchanged

#### Scenario: Only heavy weapons, after moving
- **GIVEN** a unit whose only ranged weapon is heavy, which moved as its first action
- **WHEN** it orders a shoot action
- **THEN** the order is rejected and the unit still has 1 action

### Requirement: Shooting is reported
Each accepted shoot action SHALL be reported with the shooting unit, the target unit, and the full roll log and totals of its attacks.

#### Scenario: Report of a shoot action
- **GIVEN** a unit of 2 models shoots at unit Y with known dice
- **WHEN** the shoot action is resolved
- **THEN** the report names both units and lists every roll with its attacking model, weapon and target model, in the order rolled
