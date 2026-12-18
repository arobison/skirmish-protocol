# close-combat Specification

## Purpose

Describes how units get into close combat, fight and get out of it: reach, the charge, fight and withdraw actions, which models strike, strike back, and how fights are reported.

## Requirements

### Requirement: Units within reach are in combat
A unit SHALL be in combat while any of its models is within reach, 1 m, of an enemy model. Why: reach is the same 1 m gap a move must keep from enemies, so units only get this close on purpose.

#### Scenario: Exactly 1 m apart
- **GIVEN** an enemy model with a 1 m base at (20, 10)
- **WHEN** a model with a 1 m base stands at (18, 10)
- **THEN** the bases are 1 m apart and both units are in combat

#### Scenario: 1.1 m apart
- **GIVEN** an enemy model with a 1 m base at (20, 10)
- **WHEN** a model with a 1 m base stands at (17.9, 10)
- **THEN** neither unit is in combat

### Requirement: Units in combat cannot move or charge
A unit in combat SHALL have its move and charge orders rejected, with no action used. Why: leaving combat is a decision with a cost (withdraw), not a free step.

#### Scenario: Move while in combat
- **GIVEN** player A's unit X is in combat and activated
- **WHEN** player A orders unit X to move
- **THEN** the order is rejected, and unit X still has 2 actions

#### Scenario: Charge while in combat
- **GIVEN** player A's unit X is in combat with enemy unit Y
- **WHEN** player A orders unit X to charge enemy unit Z
- **THEN** the order is rejected and no dice are rolled

### Requirement: A charge order gives a target and paths
A charge order SHALL be rejected, with no dice rolled, unless it names one enemy unit as its target and at least one of its model paths ends within reach of a model of that unit.

#### Scenario: Paths end within reach
- **GIVEN** an enemy model of the target with a 1 m base at (17, 10)
- **WHEN** a charge gives a model with a 1 m base at (10, 10) a path to (16, 10)
- **THEN** the order is accepted and the charge roll is made

#### Scenario: No path ends within reach
- **GIVEN** an enemy model of the target with a 1 m base at (17, 10)
- **WHEN** a charge gives a model with a 1 m base at (10, 10) a path to (14.9, 10)
- **THEN** the bases would be 1.1 m apart, the order is rejected and no dice are rolled

### Requirement: Charges end within reach of the target only
A charge order SHALL be rejected, with no dice rolled, if any charging model would end within reach of an enemy model that is not in the target unit. Why: one charge leads to one fight against one unit.

#### Scenario: Charge ends near a second enemy unit
- **GIVEN** the target's model at (17, 10) and a model of another enemy unit at (16, 12), both with 1 m bases
- **WHEN** a charge gives a model with a 1 m base a path ending at (16, 10)
- **THEN** it would be 1 m from the other unit's model, and the order is rejected with no dice rolled

### Requirement: Charge paths follow the move rules
A charge order SHALL be rejected, with no dice rolled, if any path would cross an enemy base or leave the battlefield rules broken (off the battlefield, overlapping bases, or the unit not one connected group within the spread distance), checked the same way as a move.

#### Scenario: Charge through a screening enemy
- **GIVEN** a model of a screening enemy unit at (13, 10) and the target's model at (17, 10), all with 1 m bases
- **WHEN** a charge gives a model at (10, 10) one straight path to (16, 10)
- **THEN** the path crosses the screening model's base, and the order is rejected with no dice rolled

### Requirement: Charge paths are impossible past 12 m
A charge order SHALL be rejected, with no dice rolled, if any path is longer than 12 m, measured as a move path is. Why: 2 dice can't roll more than 12, so the charge could never land.

#### Scenario: Path of 12.1 m
- **WHEN** a charge gives a model a straight path of 12.1 m
- **THEN** the order is rejected with an error naming that model, and no dice are rolled

### Requirement: The charge roll decides whether the charge lands
A valid charge SHALL roll 2 dice, and it lands when the total, in meters, is at least the length of its longest path. Why: a charge is a risk the player sees the odds of before committing (pillar 3).

#### Scenario: Roll exactly the longest path
- **GIVEN** a charge whose longest path is 7 m
- **WHEN** the dice show 3 and 4
- **THEN** the charge lands and every charging model ends at the end of its path

#### Scenario: Roll one tenth short
- **GIVEN** a charge whose longest path is 6.1 m
- **WHEN** the dice show 2 and 4
- **THEN** the charge fails

#### Scenario: Double 1
- **GIVEN** a charge whose longest path is 2 m
- **WHEN** the dice show 1 and 1
- **THEN** the charge lands

### Requirement: A failed charge moves nothing
A charge that fails SHALL leave every model where it was and still use one action.

#### Scenario: Failed charge as the first action
- **GIVEN** player A's unit X has taken no action this activation
- **WHEN** unit X's charge fails
- **THEN** no model of unit X has moved, unit X has 1 action left, and the match answers that unit X has not moved this activation

### Requirement: A landed charge fights at once
A charge that lands SHALL be followed, in the same action, by a fight between the charging unit and the target. Why: moving and then charging reaches further than one move, which keeps close-combat units a threat to shooters.

#### Scenario: Move, then charge and fight
- **GIVEN** player A's unit X has taken a move action
- **WHEN** unit X's charge lands
- **THEN** unit X fights the target, the activation ends after those 2 actions, and the turn goes to player B

### Requirement: Charges count as moving
A landed charge SHALL count as moving for whether the unit has moved this activation. Why: heavy weapons (#12) must not fire after a charge.

#### Scenario: Charge, then asked
- **GIVEN** unit X's charge landed as its first action
- **WHEN** the match is asked whether unit X has moved this activation
- **THEN** the answer is yes

### Requirement: A unit fights an enemy unit within its reach
A fight order SHALL be rejected, with no action used, unless the named enemy unit has a model within reach of a model of the activated unit.

#### Scenario: Fight a unit within reach
- **GIVEN** player A's unit X is in combat with enemy unit Y
- **WHEN** player A orders unit X to fight unit Y
- **THEN** the fight is resolved and unit X has 1 action left

#### Scenario: Fight a unit out of reach
- **GIVEN** player A's unit X is in combat with enemy unit Y, and enemy unit Z is 5 m away
- **WHEN** player A orders unit X to fight unit Z
- **THEN** the order is rejected, no dice are rolled, and unit X still has 2 actions

#### Scenario: Fight twice
- **GIVEN** player A's unit X fought unit Y as its first action and both units still have models within reach
- **WHEN** player A orders unit X to fight unit Y again
- **THEN** the second fight is resolved and the activation ends

### Requirement: Models within reach strike
In a fight, each model of the striking unit that is within reach of a model of the opposing unit SHALL strike, and no other model.

#### Scenario: Front two of five strike
- **GIVEN** a unit of 5 models, each with a "Blade" of 3 Attacks, of which 2 are within reach of the target
- **WHEN** the unit fights
- **THEN** 6 hit rolls are made

### Requirement: Models strike with their first close-combat weapon
A striking model SHALL attack with the first close-combat weapon listed for it, so a model with no close-combat weapon does not strike. Why: no extra choice for the defender off its own turn; the faction file lists the preferred weapon first.

#### Scenario: First of two close-combat weapons
- **GIVEN** a model listing "Pistol" (ranged), "Blade" (close-combat, 3 Attacks) and "Maul" (close-combat, 2 Attacks), within reach of the target
- **WHEN** its unit fights
- **THEN** the model makes 3 hit rolls with "Blade"

#### Scenario: Model with only a ranged weapon
- **GIVEN** a model carrying only "Rifle" (ranged), within reach of the target
- **WHEN** its unit fights
- **THEN** the model makes no hit rolls

### Requirement: Close combat ignores cover and high ground
Attacks in a fight SHALL be resolved with attack resolution with no cover and no high ground. Why: fighters within reach of each other get no benefit from where they stand.

#### Scenario: Fighting into cover
- **GIVEN** a close-combat weapon with Accuracy 3+, against a unit standing where it would count as in cover against shooting
- **WHEN** a hit die shows 3
- **THEN** the modified roll is 3 and the attack hits

### Requirement: Close-combat hits go to the nearest model
Each hit in a fight SHALL go to the model of the opposing unit, not destroyed, that is nearest the model that struck it; when several are equally near, to the one with the least Health left, then the first of those in the opposing unit's order. Why: whoever is in front takes the blows, with no sight lines needed in contact, and ties break the same way as in shooting.

#### Scenario: Nearest of two
- **GIVEN** a striking model whose base touches enemy model 2 and is 0.5 m from enemy model 1
- **WHEN** the striker scores a hit
- **THEN** the hit goes to enemy model 2

#### Scenario: Two equally near, one damaged
- **GIVEN** a striking model whose base touches enemy model 1 with 2 Health left and enemy model 3 with 1 Health left
- **WHEN** the striker scores a hit
- **THEN** the hit goes to enemy model 3

#### Scenario: Two equally near and equally damaged
- **GIVEN** a striking model whose base touches enemy models 1 and 3, each with 2 Health left
- **WHEN** the striker scores a hit
- **THEN** the hit goes to enemy model 1

### Requirement: The opposing unit strikes back
After the active unit's strikes in a fight, the opposing unit's models that are not destroyed and are within reach of the active unit SHALL strike back at it. Why: charging a strong close-combat unit has a cost, so it is a decision and not free damage.

#### Scenario: Survivor strikes back
- **GIVEN** unit X (1 model) fights unit Y (1 model with a "Blade" of 3 Attacks), and X's attacks leave Y's model alive
- **WHEN** the fight goes on
- **THEN** Y's model makes 3 hit rolls against unit X, after all of unit X's rolls

#### Scenario: Destroyed models do not strike back
- **GIVEN** unit X fights unit Y of 2 models, and X's attacks destroy one of them
- **WHEN** the fight goes on
- **THEN** only the surviving model of unit Y strikes back

#### Scenario: Target wiped out
- **GIVEN** unit X's attacks destroy every model of unit Y
- **WHEN** the fight goes on
- **THEN** no strike back is rolled

### Requirement: Striking back does not use an activation
Striking back SHALL leave the opposing unit's activation for the round unchanged. Why: a unit is not punished on its own turn for being attacked.

#### Scenario: Strike back before activating
- **GIVEN** player B's unit Y has not activated this round
- **WHEN** unit Y strikes back in a fight on player A's turn
- **THEN** unit Y is still eligible to activate this round

#### Scenario: Strike back after activating
- **GIVEN** player B's unit Y already activated this round
- **WHEN** player A's unit X fights unit Y
- **THEN** unit Y still strikes back

### Requirement: Withdraw leaves combat
A withdraw order SHALL be rejected, with no action used, unless the unit is in combat, the withdraw is its first action this activation, its paths follow the move rules, and every model of the unit ends more than 1 m from every enemy model.

#### Scenario: Withdraw clear of the enemy
- **GIVEN** player A's unit X (1 model, Move 6 m, 1 m base) at (10, 10) is in combat with an enemy model at (11, 10)
- **WHEN** unit X withdraws to (5, 10)
- **THEN** the withdraw is accepted, and unit X is no longer in combat

#### Scenario: Withdraw ends within 1 m
- **GIVEN** player A's unit X at (10, 10) is in combat with an enemy model at (11, 10), all with 1 m bases
- **WHEN** unit X withdraws to (9, 10)
- **THEN** the withdraw is rejected, and unit X still has 2 actions

#### Scenario: Withdraw after fighting
- **GIVEN** player A's unit X fought as its first action and is still in combat
- **WHEN** player A orders unit X to withdraw
- **THEN** the order is rejected

#### Scenario: Withdraw when not in combat
- **GIVEN** player A's unit X is activated and not in combat
- **WHEN** player A orders unit X to withdraw
- **THEN** the order is rejected and unit X still has 2 actions

### Requirement: Withdraw ends the activation
A withdraw SHALL end the unit's activation. Why: pulling out costs the whole activation, so pinning a unit in combat is a real tactic.

#### Scenario: Nothing after a withdraw
- **GIVEN** player A's unit X withdraws as its first action
- **WHEN** the withdraw is carried out
- **THEN** the activation ends and the turn goes to player B

### Requirement: Charges, fights and withdrawals are reported
Each charge SHALL be reported with its target, both dice and whether it landed; each fight with both units, the roll log and totals of the strikes and of the strike back; and each landed charge or withdraw with every moved model's path.

#### Scenario: Report of a failed charge
- **WHEN** unit X charges unit Y and the dice show 2 and 3 against a 6 m path
- **THEN** the report names unit X and unit Y, shows the dice 2 and 3, says the charge failed, and gives no paths

#### Scenario: Report of a fight with strike back
- **WHEN** unit X fights unit Y and unit Y strikes back
- **THEN** the report gives unit X's roll log and totals and then unit Y's, in the order rolled
