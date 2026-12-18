# turn-sequence Specification

## Purpose

Runs a two-player match as a fixed number of rounds in which players take turns activating one unit at a time, so every later rule (movement, attacks, objectives) has a shared loop to act inside.

## Requirements

### Requirement: Match setup is validated
A match SHALL be refused, before any die is rolled, if its round count is below 1 or either player has no units.

#### Scenario: Zero rounds
- **WHEN** a match is set up with a round count of 0
- **THEN** it is refused with an error naming the round count, and no dice are rolled

#### Scenario: Player without units
- **WHEN** a match is set up where player B has no units
- **THEN** it is refused with an error naming player B, and no dice are rolled

### Requirement: Fixed number of rounds
A match SHALL last the number of rounds given in its match settings, unless it ends early because a side has no units left. Why: a fixed length keeps a match inside one sitting (pillar 5); the count is data so playtests can tune it.

#### Scenario: Last round ends the match
- **GIVEN** a match set to 5 rounds in which both sides still have units
- **WHEN** round 5 ends
- **THEN** the match ends and no round 6 starts

#### Scenario: One-round match
- **GIVEN** a match set to 1 round
- **WHEN** round 1 ends
- **THEN** the match ends

### Requirement: First-player roll decides round 1
Before deployment, each player SHALL roll one die; the player with the higher roll places the first unit in deployment and takes the first turn of round 1. On a tie both players roll again, until one is higher. Why: neither player picks the starting advantage, and the roll replays from the seed. Placing first shows a player's plan, which offsets acting first.

#### Scenario: Higher roll goes first
- **WHEN** player A rolls 5 and player B rolls 3
- **THEN** player A places the first unit in deployment and takes the first turn of round 1

#### Scenario: Tie is rolled again
- **WHEN** both players roll 4, then player A rolls 2 and player B rolls 6
- **THEN** player B takes the first turn of round 1, and exactly four dice were rolled

#### Scenario: Natural 6 against natural 1
- **WHEN** player A rolls 1 and player B rolls 6
- **THEN** player B takes the first turn of round 1

#### Scenario: Roll comes before any placement
- **WHEN** a match is set up
- **THEN** the first-player roll is the first thing that happens, before any unit is placed

### Requirement: First player alternates each round
From round 2 on, the first turn of each round SHALL go to the player who did not take the first turn of the round before. Why: alternating spreads the advantage of moving first evenly over the match.

#### Scenario: Five-round alternation
- **GIVEN** player A took the first turn of round 1 in a 5-round match
- **WHEN** each later round starts
- **THEN** player B goes first in rounds 2 and 4, and player A in rounds 3 and 5

#### Scenario: Alternation ignores how the round ended
- **GIVEN** player B went first in round 2, and round 2 ended after both players passed on the first two turns
- **WHEN** round 3 starts
- **THEN** player A takes the first turn

### Requirement: Turns alternate
After a turn ends, the next turn in the same round SHALL go to the other player.

#### Scenario: Equal sides
- **GIVEN** players A and B each have 2 units, A goes first and neither passes
- **WHEN** the round is played
- **THEN** the turns go A, B, A, B, and every unit activates once

### Requirement: A turn is one activation or one pass
On their turn, a player SHALL either activate one of their eligible units or pass, and nothing else.

#### Scenario: Activating takes the turn
- **GIVEN** it is player A's turn
- **WHEN** player A activates a unit and its activation ends
- **THEN** player A's turn is over

#### Scenario: Passing takes the turn
- **GIVEN** it is player A's turn
- **WHEN** player A passes
- **THEN** player A's turn is over and no unit of player A has activated

### Requirement: Eligible units
A unit SHALL be eligible to activate only if it belongs to the player whose turn it is, is not destroyed, and has not activated this round.

#### Scenario: Unit already activated this round
- **GIVEN** player A's unit X activated earlier this round
- **WHEN** player A orders unit X to act
- **THEN** the order is rejected and the match does not change

#### Scenario: Opponent's unit
- **WHEN** player A orders player B's unit to act
- **THEN** the order is rejected and the match does not change

#### Scenario: Destroyed before activating
- **GIVEN** player B's unit Y was destroyed before it activated this round
- **WHEN** player B orders unit Y to act
- **THEN** the order is rejected and the match does not change

#### Scenario: Eligible again next round
- **GIVEN** player A's unit X activated in round 1 and was not destroyed
- **WHEN** it is player A's turn in round 2
- **THEN** unit X is eligible

### Requirement: The first action activates a unit
A unit SHALL become activated when its first action is carried out, and not before. Why: a player can look over several units before committing to one.

#### Scenario: Looking commits nothing
- **GIVEN** it is player A's turn
- **WHEN** the actions open to player A's units X and Y are asked for, and then unit Y carries out an action
- **THEN** unit Y is activated, and unit X is still eligible later this round

### Requirement: Asking for options changes nothing
Asking which units are eligible, or which actions a unit can take, SHALL leave the match unchanged and roll no dice.

#### Scenario: Repeated questions
- **WHEN** the eligible units and every unit's actions are asked for ten times
- **THEN** the match is the same as before, and no dice were rolled

### Requirement: One unit acts per activation
While a unit's activation is in progress, the player SHALL be able to order only that unit's actions or end its activation; any other order is rejected with no change to the match.

#### Scenario: Switching units mid-activation
- **GIVEN** player A's unit X has carried out one action this turn
- **WHEN** player A orders unit Y to act
- **THEN** the order is rejected, and unit X's activation is still in progress

#### Scenario: Passing mid-activation
- **GIVEN** player A's unit X has carried out one action this turn
- **WHEN** player A passes
- **THEN** the order is rejected, and unit X's activation is still in progress

### Requirement: Activation end
An activation SHALL end when the player ends it, or at once when the unit has no action left that it can take.

#### Scenario: Player ends the activation
- **GIVEN** player A's unit X has carried out one action and still has actions it can take
- **WHEN** player A ends unit X's activation
- **THEN** the activation ends and the turn goes to player B

#### Scenario: No action left
- **GIVEN** player A's unit X can take exactly one more action
- **WHEN** unit X carries out that action
- **THEN** the activation ends without an order to end it, and the turn goes to player B

#### Scenario: Unit destroyed during its activation
- **GIVEN** player A's unit X is activated
- **WHEN** unit X is destroyed by its own action
- **THEN** the activation ends and the turn goes to player B

### Requirement: Passing keeps units eligible
A pass SHALL end only the current turn: the passing player's units that have not activated stay eligible for the rest of the round.

#### Scenario: Pass, then activate later
- **GIVEN** player A has units X and Y, none activated, and it is player A's turn
- **WHEN** player A passes, player B activates a unit, and it is player A's turn again
- **THEN** both X and Y are eligible

### Requirement: Automatic pass
A player with no eligible unit at the start of their turn SHALL pass automatically, and the automatic pass SHALL count as a pass.

#### Scenario: Uneven sides
- **GIVEN** player A has 3 units, player B has 5, player A goes first and neither player chooses to pass
- **WHEN** the round is played
- **THEN** the turns go A, B, A, B, A, B, then A passes automatically, B, A passes automatically, B, and then A and B both pass automatically and the round ends

### Requirement: Two passes in a row end the round
A round SHALL end as soon as two turns in a row are passes, whether chosen or automatic. Units that have not activated lose their activation for that round. Why: this ends every round in a bounded number of turns, so nobody can stall a match.

#### Scenario: Both players pass at once
- **GIVEN** it is the first turn of a round and no unit has activated
- **WHEN** player A passes and then player B passes
- **THEN** the round ends, and no unit activated in it

#### Scenario: Pass after an activation does not end the round
- **GIVEN** player A passed on the previous turn
- **WHEN** player B activates a unit and then player A passes again
- **THEN** the round continues with player B's turn

#### Scenario: Last unit activates
- **GIVEN** player B's last eligible unit ends its activation and player A has no eligible unit
- **WHEN** the next turns are taken
- **THEN** player A passes automatically, player B passes automatically, and the round ends

### Requirement: Round end is reported
When a round ends, the match SHALL report the end of that round, with its number, before the next round starts or the match ends. Why: objective scoring and other end-of-round rules will act at this point.

#### Scenario: Report between rounds
- **GIVEN** a 5-round match
- **WHEN** round 2 ends
- **THEN** the match reports "round 2 ended" before round 3 starts

#### Scenario: Report before the match ends
- **GIVEN** a 5-round match
- **WHEN** round 5 ends
- **THEN** the match reports "round 5 ended" before it reports that the match ended

### Requirement: A side with no units left loses
When one player has no units left that are not destroyed, the match SHALL end at once, and that player loses.

#### Scenario: Last unit destroyed mid-round
- **GIVEN** round 3 of 5, and player B has one unit left
- **WHEN** player A's action destroys it
- **THEN** the match ends at once, player A wins, and no round end is reported for round 3

#### Scenario: Both sides wiped out together
- **WHEN** one action destroys the last unit of both players
- **THEN** the match ends at once with no winner

### Requirement: Orders out of turn are rejected
An order from the player whose turn it is not SHALL be rejected with no change to the match.

#### Scenario: Player B orders on player A's turn
- **GIVEN** it is player A's turn
- **WHEN** player B passes
- **THEN** the order is rejected, and it is still player A's turn

### Requirement: No orders after the match ends
Once a match has ended, every order SHALL be rejected with no change to the match.

#### Scenario: Pass after the end
- **GIVEN** a match that has ended
- **WHEN** either player passes
- **THEN** the order is rejected and the match result does not change

### Requirement: Matches replay from seed and orders
Replaying a match with the same settings, the same units, the same dice seed and the same orders in the same order SHALL produce the same match, event for event. Why: fair online play and bug reports depend on replaying a match exactly (pillar 4).

#### Scenario: Replay a whole match
- **GIVEN** a recorded 5-round match with seed 42 and its list of orders
- **WHEN** the match is played again from the same setup, seed 42 and the same orders
- **THEN** every reported event, including the first-player roll, matches the recording

### Requirement: Two actions per activation
An activation SHALL allow at most 2 actions, in any order, and the same action may be taken twice. Why: a small budget makes the order of actions a real choice (pillar 1) and keeps turns quick (pillar 5).

#### Scenario: Move twice
- **GIVEN** player A's unit X is activated
- **WHEN** unit X takes two move actions
- **THEN** both are carried out, the activation ends, and the turn goes to player B

#### Scenario: One action then end
- **GIVEN** player A's unit X has taken one move action
- **WHEN** player A ends unit X's activation
- **THEN** the activation ends after 1 action and the turn goes to player B

### Requirement: Higher score wins at match end
When the last round ends and both sides still have units, the match SHALL end with the player with the higher score as the winner, or with no winner if the scores are equal. Why: a fixed-length match needs a winner without hunting down every unit (pillar 5).

#### Scenario: Higher score wins
- **GIVEN** a 5-round match in which both players still have units
- **WHEN** round 5 is scored and player A's score is 7 and player B's is 5
- **THEN** the match ends and player A wins

#### Scenario: Equal scores
- **GIVEN** a 5-round match in which both players still have units
- **WHEN** round 5 is scored and both scores are 4
- **THEN** the match ends with no winner

#### Scenario: Last round decides it
- **GIVEN** a 5-round match where player A's score is 6 and player B's is 5 after round 4
- **WHEN** round 5 ends with player B controlling two objectives and player A none
- **THEN** the match ends and player B wins, 7 to 6

#### Scenario: Wipeout beats score
- **GIVEN** round 4 of 5, player A's score is 1 and player B's is 8, and player B has one unit left
- **WHEN** player A's action destroys it
- **THEN** the match ends at once and player A wins
