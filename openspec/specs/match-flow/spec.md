# match-flow Specification

## Purpose

Describes how a match runs on the page around the battlefield: picking factions and starting, the first-player roll, deploying by hand, following the round, the turn and the scores, and seeing who won and why.

## Requirements

### Requirement: Setup before any roll
Opening the page SHALL show a match setup with a faction choice for each player and a Start control, with no unit on the table and no die rolled until Start is pressed.

#### Scenario: Page opens on setup
- **GIVEN** the starter map and the two starter factions, Ninth Bastion and Cinder Host
- **WHEN** the page opens
- **THEN** it shows a faction choice for player A and one for player B, each offering Ninth Bastion and Cinder Host, the table shows no models, and no first-player roll is shown

#### Scenario: Default picks
- **WHEN** the page opens
- **THEN** player A's choice shows Ninth Bastion and player B's shows Cinder Host

### Requirement: Either player may pick either faction
Each player SHALL be able to pick any starter faction, including the one the other player picked. Why: mirror matches show map and first-player effects apart from faction balance in playtests.

#### Scenario: Mirror match
- **GIVEN** both players pick Cinder Host
- **WHEN** Start is pressed
- **THEN** the match starts with 6 Cinder Host units for player A and 6 for player B

#### Scenario: Swapped factions
- **GIVEN** player A picks Cinder Host and player B picks Ninth Bastion
- **WHEN** Start is pressed
- **THEN** player A deploys Cinder Host units and player B deploys Ninth Bastion units

### Requirement: A match lasts 5 rounds
A match started from the page SHALL last 5 rounds. Why: the rules' default length, aimed at a 40 to 60 minute match (pillar 5); playtests may tune it.

#### Scenario: Round count shown
- **WHEN** deployment ends and round 1 starts
- **THEN** the match bar shows round 1 of 5

### Requirement: Every match gets a new seed
Each match started from the page SHALL use a dice seed different from the match before it on that page. Why: with one fixed seed every match would roll the same dice for the same orders.

#### Scenario: New match after a finished one
- **GIVEN** a finished match that used seed 42
- **WHEN** New match is chosen and Start is pressed
- **THEN** the new match does not use seed 42

### Requirement: The first-player roll is shown
After Start, the page SHALL show each player's die from every attempt at the first-player roll, in order, and name the player who places first.

#### Scenario: Higher roll
- **WHEN** player A rolls 5 and player B rolls 3
- **THEN** the page shows A 5 and B 3 and says player A places first

#### Scenario: Tie rolled again
- **WHEN** both players roll 4, then player A rolls 2 and player B rolls 6
- **THEN** the page shows both attempts, 4 to 4 then 2 to 6, and says player B places first

### Requirement: Deployment zones are drawn during deployment
The page SHALL draw both deployment zones on the table, in their owners' colors, only while deployment is in progress.

#### Scenario: Zones while deploying
- **GIVEN** a 60 m by 44 m map with zone A from y 0 to 10 and zone B from y 34 to 44
- **WHEN** deployment starts
- **THEN** both zones are drawn on the table, A's in player A's color and B's in player B's

#### Scenario: Zones gone after deployment
- **WHEN** the last unit is placed and round 1 starts
- **THEN** no deployment zone is drawn

### Requirement: The placing player's unplaced units are listed
During deployment, the page SHALL name the player whose placement it is and list each of that player's unplaced units with its model count.

#### Scenario: First placement
- **GIVEN** player B won the first-player roll with Cinder Host
- **WHEN** deployment starts
- **THEN** the page names player B and lists all 6 Cinder Host units with their model counts

#### Scenario: Placed unit leaves the list
- **GIVEN** player A has placed 2 of 5 units
- **WHEN** it is player A's placement again
- **THEN** the list shows the 3 units player A has not placed

### Requirement: The player picks which unit to place
The placing player SHALL be able to pick any of their unplaced units to place next; until they pick one, the first unit in the list is picked.

#### Scenario: Pick the third unit
- **GIVEN** it is player A's placement with 3 unplaced units listed
- **WHEN** player A picks the third unit and confirms a placement
- **THEN** the third unit is placed and the other two are still listed

### Requirement: Clicking the table previews the unit in formation
During deployment, clicking the table SHALL show the picked unit as a preview centered on the clicked point, in rows of up to 5 models with the first row nearest the enemy's edge, each model one base from its neighbors side to side and row to row, without placing it. One base means the widest base in the unit, at most the spread distance of 2 m. Why: one click per unit keeps deployment short (pillar 5), and one-base gaps keep every model within spread distance.

#### Scenario: Five-model row
- **GIVEN** player A, whose zone runs along y 0, picks a unit of 5 models with 1 m bases
- **WHEN** player A clicks the table at (30, 5)
- **THEN** the preview shows models at (26, 5), (28, 5), (30, 5), (32, 5) and (34, 5), and nothing is placed

#### Scenario: Seven models make two rows
- **GIVEN** player A, whose zone runs along y 0, picks a unit of 7 models with 1 m bases
- **WHEN** player A clicks the table at (30, 5)
- **THEN** the preview shows the first 5 models at y 6 from x 26 to 34, 2 m apart, and the other 2 at (29, 4) and (31, 4)

#### Scenario: Player B's front row faces south
- **GIVEN** player B, whose zone runs along y 44, picks a unit of 7 models with 1 m bases
- **WHEN** player B clicks the table at (30, 39)
- **THEN** the first 5 models are previewed at y 38 and the other 2 at y 40

#### Scenario: Clicking again moves the preview
- **GIVEN** a preview centered on (30, 5) and no previewed model picked
- **WHEN** the player clicks the table at (20, 5)
- **THEN** the preview is centered on (20, 5) and nothing is placed

### Requirement: One previewed model can be moved on its own
During deployment, clicking a previewed model and then a spot on the table SHALL move only that model of the preview to that spot, without placing the unit. Why: a formation that clips a terrain piece or the zone line can be fixed model by model, and where single models stand decides early sight lines (pillar 2). It works like placing one model on its own when planning a move (spec: order-input).

#### Scenario: Nudge one model off a crate
- **GIVEN** a preview of 5 models with 1 m bases at (26, 5), (28, 5), (30, 5), (32, 5) and (34, 5), the last one marked refused because it stands on a crate
- **WHEN** the player clicks the model previewed at (34, 5) and then clicks (35, 2)
- **THEN** that model is previewed at (35, 2), the other four stay where they were, and nothing is placed

#### Scenario: Nudged preview is checked again
- **GIVEN** a preview marked refused only because one model stands on a crate
- **WHEN** the player moves that model off the crate to a spot inside the zone
- **THEN** the preview is no longer marked refused

#### Scenario: New spot resets nudged models
- **GIVEN** a preview centered on (30, 5) in which one model was moved on its own
- **WHEN** the player clicks the table at (20, 5) with no previewed model picked
- **THEN** every model of the unit is previewed in formation centered on (20, 5)

### Requirement: A preview the rules would refuse is marked
A preview that the rules would refuse as a placement SHALL be marked as refused and show the reason the rules give.

#### Scenario: Front row over the zone line
- **GIVEN** player A's zone ends at y 10 and player A picks a unit of 7 models with 1 m bases
- **WHEN** player A clicks the table at (30, 9)
- **THEN** the preview is marked refused and shows the rules' reason naming a model whose base crosses the zone line

#### Scenario: Preview on a crate
- **GIVEN** a terrain piece "Crate" in player A's zone covering (12, 4) to (14, 8)
- **WHEN** player A clicks the table at (13, 6) with a 1-model unit picked
- **THEN** the preview is marked refused and shows the rules' reason naming that model

#### Scenario: Valid preview
- **WHEN** player A previews a unit wholly inside zone A and off every terrain piece
- **THEN** the preview is not marked refused

### Requirement: Confirming places the previewed unit
Pressing Place or Enter SHALL place the picked unit at the previewed positions only when there is a preview and it is not refused.

#### Scenario: Confirm a valid preview
- **GIVEN** player A previews a unit at (30, 5) that is not refused
- **WHEN** player A presses Place
- **THEN** the unit stands at the previewed positions, leaves player A's list, and it is player B's placement

#### Scenario: Confirm with no preview
- **GIVEN** it is player A's placement and nothing is previewed
- **WHEN** player A presses Enter
- **THEN** nothing is placed and it is still player A's placement

#### Scenario: Confirm a refused preview
- **GIVEN** player A's preview is marked refused
- **WHEN** player A presses Enter
- **THEN** nothing is placed and it is still player A's placement

### Requirement: Escape clears the preview
Pressing Escape during deployment SHALL remove the preview without placing anything.

#### Scenario: Cancel a preview
- **GIVEN** player A previews a unit at (30, 5)
- **WHEN** player A presses Escape
- **THEN** no preview is shown, nothing is placed, and it is still player A's placement

### Requirement: The match bar shows the round
From the start of round 1 until the match ends, the page SHALL show the current round and the match's round count.

#### Scenario: Third round
- **WHEN** round 3 of a 5-round match starts
- **THEN** the match bar shows round 3 of 5

### Requirement: The match bar shows whose turn it is
The page SHALL name the player whose turn or placement it is, with their faction.

#### Scenario: Player B's turn
- **GIVEN** player B plays Cinder Host
- **WHEN** player B's turn starts
- **THEN** the match bar names player B and Cinder Host

#### Scenario: Turn moves on after an automatic pass
- **GIVEN** player A has no eligible unit left and player B has one
- **WHEN** player B's activation ends and player A passes automatically
- **THEN** the match bar names player B

### Requirement: The match bar shows both scores
From the start of round 1, the page SHALL show both players' scores.

#### Scenario: Scores before any scoring
- **WHEN** round 1 starts
- **THEN** the match bar shows player A 0 and player B 0

#### Scenario: Scores after round 1
- **WHEN** round 1 is scored with player A on 2 and player B on 1
- **THEN** the match bar shows player A 2 and player B 1

### Requirement: Objectives show live control
While the match is in progress, each objective SHALL show who would control it if the round ended now, or nobody, with how many models of each player count toward it, updated after every accepted order. Why: counting models in a 3 m ring is bookkeeping the page should do (pillar 3); where to stand stays the player's choice.

#### Scenario: Three against two
- **GIVEN** 3 of player A's models and 2 of player B's count toward "Center"
- **WHEN** the page shows "Center"
- **THEN** it shows player A controlling it, 3 to 2

#### Scenario: Equal counts
- **GIVEN** 2 models of each player count toward "North"
- **WHEN** the page shows "North"
- **THEN** it shows nobody controlling it, 2 to 2

#### Scenario: Move onto an objective
- **GIVEN** no model counts toward "South" and the scores are 1 to 1
- **WHEN** player B moves a unit so that 4 of its models count toward "South"
- **THEN** "South" shows player B controlling it, 0 to 4, and the scores stay 1 to 1

### Requirement: A round summary follows each scored round
When a round is scored, the page SHALL show a summary naming that round, who controlled each objective for it or that nobody did, and the points each player scored in it, until the next order is given or the summary is closed.

#### Scenario: Split control in round 1
- **GIVEN** at the end of round 1 player A controls "North" and "Center", and player B controls "South"
- **WHEN** round 1 is scored
- **THEN** the summary shows round 1, North and Center for player A, South for player B, player A +2 and player B +1

#### Scenario: Nothing held
- **WHEN** round 2 is scored and nobody controls any objective
- **THEN** the summary shows round 2, nobody on every objective, and +0 for both players

#### Scenario: No summary after a wipeout
- **GIVEN** round 3 of 5
- **WHEN** player A destroys player B's last unit
- **THEN** no round summary is shown and the end screen is shown

### Requirement: The end screen names the result and why
When the match ends, the page SHALL show an end screen naming the winner, or that there is no winner, with the reason the match ended. Why: a new player should leave the first match knowing why they won or lost (pillar 3).

#### Scenario: Won on score
- **WHEN** round 5 is scored with player A on 7 and player B on 5
- **THEN** the end screen says player A wins on score after 5 rounds

#### Scenario: Draw on score
- **WHEN** round 5 is scored with both players on 4
- **THEN** the end screen says there is no winner, the scores are level after 5 rounds

#### Scenario: Wipeout
- **WHEN** player A destroys player B's last unit in round 3
- **THEN** the end screen says player A wins by destroying all of player B's units in round 3

#### Scenario: Wipeout beats a higher score
- **GIVEN** player B's score is 8 and player A's is 1
- **WHEN** player A destroys player B's last unit in round 4
- **THEN** the end screen says player A wins by destroying all of player B's units in round 4

#### Scenario: Both sides wiped out
- **WHEN** one action destroys the last unit of both players
- **THEN** the end screen says there is no winner, both armies were destroyed

### Requirement: The end screen shows the final scores
The end screen SHALL show both players' final scores.

#### Scenario: Final scores after a wipeout
- **GIVEN** player A's score is 1 and player B's is 8
- **WHEN** player A destroys player B's last unit
- **THEN** the end screen shows player A 1 and player B 8

### Requirement: New match returns to setup
The end screen SHALL offer New match, which clears the battlefield of models and shows the setup again with the previous faction picks.

#### Scenario: Play again
- **GIVEN** a finished match with player A on Cinder Host and player B on Ninth Bastion
- **WHEN** New match is chosen
- **THEN** the setup is shown with Cinder Host for player A and Ninth Bastion for player B, and the table shows no models
