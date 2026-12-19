# order-input Specification

## Purpose

Describes how a player gives orders on the browser page: which units they can order, how a move, charge, shoot, fight or withdrawal is planned and previewed, how it is confirmed or cancelled, and what the page shows afterward. The rules decide whether an order is accepted and what it does; the page only plans, previews and reports.

## Requirements

### Requirement: Order controls are shown only for a unit that can act now
While a model is selected, the page SHALL show the order controls only if its unit belongs to the player whose turn it is and the rules let that unit act now. Why: the page is played hot-seat, so the controls follow the turn, never one fixed player.

#### Scenario: Own eligible unit
- **GIVEN** it is player A's turn and no activation is in progress
- **WHEN** player A selects a model of A's unit "Line Squad", which has not activated this round
- **THEN** the order controls are shown for Line Squad

#### Scenario: Enemy unit selected
- **GIVEN** it is player A's turn
- **WHEN** a model of player B's unit is selected
- **THEN** no order controls are shown

#### Scenario: Unit that already activated
- **GIVEN** it is player A's turn and A's unit "Line Squad" activated earlier this round
- **WHEN** a model of Line Squad is selected
- **THEN** no order controls are shown and the panel says Line Squad has activated this round

#### Scenario: Another unit during an activation
- **GIVEN** A's unit "Line Squad" has taken 1 action and its activation is in progress
- **WHEN** a model of A's unit "Scouts" is selected
- **THEN** no order controls are shown and the panel says Line Squad's activation is in progress

### Requirement: Only actions the rules allow are offered
The order controls SHALL offer Move, Charge, Shoot, Fight and Withdraw, each usable only when the rules allow the unit that action now.

#### Scenario: Unit in combat
- **GIVEN** A's unit has a model within reach of an enemy model and has taken no action this activation
- **WHEN** its order controls are shown
- **THEN** Fight and Withdraw can be used, and Move, Charge and Shoot cannot

#### Scenario: Unit that already shot
- **GIVEN** A's unit has shot as its first action this activation and is not in combat
- **WHEN** its order controls are shown
- **THEN** Move and Charge can be used, and Shoot cannot

#### Scenario: Nothing to shoot at
- **GIVEN** no model of A's unit can see an enemy model within any of its weapons' range
- **WHEN** its order controls are shown
- **THEN** Shoot cannot be used

### Requirement: A move is planned by clicking where the unit goes
While a move is being planned, clicking a spot on the table or a terrain piece SHALL plan the selected model's path straight to that spot and every other model of its unit's path by the same offset, keeping the unit's formation.

#### Scenario: Squad moves in formation
- **GIVEN** A's unit with models at (10, 5), (11.5, 5) and (13, 5), and the model at (10, 5) selected
- **WHEN** Move is chosen and the player clicks (10, 9)
- **THEN** the planned ends are (10, 9), (11.5, 9) and (13, 9), each path a straight 4 m

#### Scenario: Click again replaces the plan
- **GIVEN** a planned move ending the selected model at (10, 9)
- **WHEN** the player clicks (12, 8)
- **THEN** the plan ends the selected model at (12, 8) and keeps no part of the earlier plan

### Requirement: Shift-click extends a planned path
While a move is being planned, a click with Shift held SHALL make the spot planned so far a bend and the clicked spot the new end, for every model at its offset; with nothing planned yet, it plans the clicked spot as the end. Why: paths with bends go around terrain and enemies (spec: movement), and every spot the player Shift-clicks can be confirmed as it stands.

#### Scenario: Move around a block
- **GIVEN** the selected model at (10, 5) and Move chosen
- **WHEN** the player Shift-clicks (14, 5) and then Shift-clicks (14, 9)
- **THEN** the selected model's planned path runs (10, 5) to (14, 5) to (14, 9), 8 m long

#### Scenario: Every Shift-click is a possible end
- **GIVEN** the selected model at (10, 5) with Move 6, and Move chosen
- **WHEN** the player Shift-clicks (14, 5)
- **THEN** the plan ends the selected model at (14, 5), 4 m away, and Confirm can be used

#### Scenario: Plain click after Shift-clicks starts over
- **GIVEN** a planned path (10, 5) to (14, 5) to (14, 9)
- **WHEN** the player clicks (12, 8) without Shift
- **THEN** the plan ends the selected model at (12, 8) with a straight path and no bends

### Requirement: Backspace takes back the last segment of a planned path
While a move, charge or withdrawal is being planned, pressing Backspace or the Undo segment control SHALL remove the last segment of the unit's path, making its last bend the end again, or leaving nothing planned when there was no bend. Why: a last leg that runs too far is fixed without replanning the whole path.

#### Scenario: Take back a leg that ran too far
- **GIVEN** a planned path (10, 5) to (14, 5) to (14, 9.5) for a model with Move 8, refused as longer than Move
- **WHEN** the player presses Backspace
- **THEN** the plan ends the selected model at (14, 5), 4 m away, and Confirm can be used

#### Scenario: Take back the only segment
- **GIVEN** a planned path (10, 5) to (14, 5) with no bends
- **WHEN** the player presses the Undo segment control
- **THEN** nothing is planned, no path is drawn and Move is still chosen

### Requirement: One model can be placed on its own before confirming
While a move is being planned, clicking a model of the moving unit and then a spot SHALL re-plan only that model, with a straight path from where it stands to that spot. Why: where single models end decides who is seen and who reaches combat (pillar 1), and it fixes a formation that one base blocks.

#### Scenario: Pull one model behind cover
- **GIVEN** a planned move ending A's models at (10, 9), (11.5, 9) and (13, 9), the last starting at (13, 5)
- **WHEN** the player clicks the model planned for (13, 9) and then clicks (12.5, 7)
- **THEN** that model's planned path runs straight from (13, 5) to (12.5, 7), and the other two plans are unchanged

#### Scenario: New unit spot resets single placements
- **GIVEN** one model of the planned move was placed on its own
- **WHEN** the player clicks a new spot for the selected model
- **THEN** every model of the unit is planned in formation again

### Requirement: The preview shows each path and the Move it uses
While a move, charge or withdrawal is planned, the page SHALL draw each planned path and each model's base where it would end, and show the length of the path that uses the largest share of its model's Move, counting climbs, out of that model's Move.

#### Scenario: Flat move
- **GIVEN** a unit with Move 6 whose longest planned path is 4.2 m on flat ground
- **WHEN** the plan is shown
- **THEN** the page shows 4.2 of 6 m

#### Scenario: Move over a block
- **GIVEN** a model with Move 6 planned straight across a 1 m tall terrain piece, 4 m along the ground
- **WHEN** the plan is shown
- **THEN** the page shows 6 of 6 m, counting 1 m up and 1 m down

#### Scenario: Mixed Move in one unit
- **GIVEN** a unit with a Move 5 model planned 4 m and a Move 8 model planned 6 m
- **WHEN** the plan is shown
- **THEN** the page shows 4 of 5 m, the larger share

### Requirement: A plan the rules would refuse shows why and cannot be confirmed
While an order is planned, if the rules would refuse it, the page SHALL mark the plan as refused, show the rules' reason in words, and not let it be confirmed. Why: a player learns the rule at the moment it matters (pillar 3), without a dice roll wasted.

#### Scenario: Path longer than Move
- **GIVEN** a model with Move 6
- **WHEN** a move is planned with its path 6.1 m long
- **THEN** the plan is marked refused, the page says the path is longer than the model's Move, and Confirm cannot be used

#### Scenario: Ending too close to an enemy
- **GIVEN** an enemy model with a 1 m base at (20, 10)
- **WHEN** a move is planned ending a 1 m base at (18.5, 10)
- **THEN** the plan is marked refused and the page says the model would end within 1 m of an enemy model

#### Scenario: Plan fixed by a new click
- **GIVEN** a refused plan whose path is 6.1 m for a model with Move 6
- **WHEN** the player clicks a spot 5 m away instead
- **THEN** the plan is no longer marked refused and Confirm can be used

### Requirement: Nothing happens until the player confirms
A planned order SHALL change nothing in the match until the player confirms it with the Confirm control or Enter. Why: dice can't be taken back once rolled, so the chance to change one's mind comes before commit.

#### Scenario: Plan left unconfirmed
- **GIVEN** a planned move for A's unit, which has taken no action this activation
- **WHEN** the plan is shown and nothing is confirmed
- **THEN** every model stands where it stood and the unit has not activated

#### Scenario: Confirm a move
- **GIVEN** a planned move that the rules would accept
- **WHEN** the player presses Enter
- **THEN** the models stand at their planned ends and the unit has 1 action left

### Requirement: Escape cancels a plan
Pressing Escape or the Cancel control while an order is planned SHALL discard the plan, keep the selection, and change nothing in the match.

#### Scenario: Cancel a planned shot
- **GIVEN** Shoot chosen and an enemy unit picked as the target
- **WHEN** the player presses Escape
- **THEN** no shot is made, the same model is still selected and its order controls are shown

### Requirement: Shoot and Fight targets are picked by clicking an enemy
After Shoot or Fight is chosen, the page SHALL mark every enemy unit the rules let the unit target with that action, and clicking a model of a marked unit SHALL make its unit the target.

#### Scenario: One target in combat
- **GIVEN** enemy units "Raiders" and "Brutes" both visible and in range, and Brutes in combat with another of A's units
- **WHEN** Shoot is chosen
- **THEN** Raiders is marked as a target and Brutes is not

#### Scenario: Click an unmarked enemy
- **GIVEN** Shoot chosen and enemy unit "Brutes" not marked
- **WHEN** the player clicks a Brutes model
- **THEN** no target is picked and the page says why the rules refuse shooting Brutes

#### Scenario: Fight the only unit within reach
- **GIVEN** A's unit within reach of enemy unit "Raiders" only
- **WHEN** Fight is chosen and the player clicks a Raiders model
- **THEN** Raiders is the target and Confirm can be used

### Requirement: A charge picks its target, then its paths
After Charge is chosen, the player SHALL pick the target by clicking a model of an enemy unit, and then plan the charging models' paths as a move is planned.

#### Scenario: Charge planned
- **GIVEN** Charge chosen for A's unit
- **WHEN** the player clicks a model of enemy unit "Raiders" and then a spot within reach of it
- **THEN** Raiders is the target and the paths to that spot are planned

### Requirement: The charge preview shows the roll it needs
While a charge is planned, the page SHALL show the 2-dice total the charge needs to land: its longest path in meters, rounded up to a whole number.

#### Scenario: Longest path a whole number
- **GIVEN** a planned charge whose longest path is 7 m
- **WHEN** the plan is shown
- **THEN** the page says the charge needs 7 or more

#### Scenario: Longest path one tenth over
- **GIVEN** a planned charge whose longest path is 6.1 m
- **WHEN** the plan is shown
- **THEN** the page says the charge needs 7 or more

#### Scenario: Charge out of dice range
- **GIVEN** a planned charge with a path of 12.1 m
- **WHEN** the plan is shown
- **THEN** the plan is marked refused with the rules' reason, and no needed total is shown

### Requirement: A withdrawal is planned as a move
After Withdraw is chosen, the player SHALL plan the paths as a move is planned, and the plan is refused unless the rules accept it as a withdrawal.

#### Scenario: Withdrawal ends too close
- **GIVEN** A's unit in combat and Withdraw chosen
- **WHEN** a path is planned ending 0.8 m from an enemy model
- **THEN** the plan is marked refused with the rules' reason

### Requirement: The page reports what each order did
After a confirmed order, the page SHALL redraw the battlefield as the match now stands and show one line saying what happened. Why: the player sees the result of each choice without reading a log (pillar 3); the full roll log is #17.

#### Scenario: Shot that destroys a model
- **GIVEN** A's "Line Squad" shoots B's "Raiders" and scores 4 hits, 3 harms and 2 failed saves, destroying 1 model
- **WHEN** the order is confirmed
- **THEN** the line reads that Line Squad shot Raiders: 4 hits, 3 harmed, 2 failed saves, 1 model destroyed, and that model is no longer drawn

#### Scenario: Failed charge
- **GIVEN** a charge needing 7 or more
- **WHEN** the dice show 2 and 4
- **THEN** the line reads that the charge rolled 6 and failed, and the charging models are drawn where they stood

#### Scenario: Landed charge and fight
- **GIVEN** a charge needing 5 or more
- **WHEN** the dice show 3 and 4
- **THEN** the line reads that the charge rolled 7 and landed, followed by the fight's results for both units

### Requirement: The player can end an activation
While an activation is in progress, the page SHALL offer End activation, which ends it.

#### Scenario: End after one action
- **GIVEN** A's unit has taken 1 action and has 1 left
- **WHEN** player A chooses End activation
- **THEN** the activation ends, it is player B's turn and no order controls are shown for A's units

### Requirement: The player can pass
While it is a player's turn and no activation is in progress, the page SHALL offer Pass, which passes the turn.

#### Scenario: Pass with units left
- **GIVEN** it is player A's turn and no activation is in progress
- **WHEN** player A chooses Pass
- **THEN** it is player B's turn

#### Scenario: No pass mid-activation
- **GIVEN** A's unit has taken 1 action this activation
- **WHEN** the order controls are shown
- **THEN** Pass is not offered

### Requirement: An activation that ends by itself hands the turn over
When an order uses a unit's last action, the page SHALL show that the turn went to the other player and SHALL offer no order controls for the unit.

#### Scenario: Second action ends the activation
- **GIVEN** A's unit has taken 1 action and has 1 left
- **WHEN** a move for it is confirmed
- **THEN** the line says it is now player B's turn and no order controls are shown for the unit
