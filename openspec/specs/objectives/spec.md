# objectives Specification

## Purpose

Describes objectives on the battlefield, who controls each one at the end of a round, and how players score for them, so a match that lasts all its rounds can end with a winner.

## Requirements

### Requirement: A map file lists objectives
Loading a map file SHALL produce each objective it lists, with its name and its position on the battlefield, given in meters to one decimal place.

#### Scenario: Three objectives
- **GIVEN** a 60 m by 44 m map file listing "North" at (30, 8), "Center" at (30, 22) and "South" at (30, 36)
- **WHEN** the file is loaded
- **THEN** the battlefield has those three objectives at those positions

### Requirement: Objectives in a map file are checked
A map file SHALL be rejected, reporting every problem with its location as for any other map problem, if it lists no objectives, an objective lies outside the battlefield, a position has more than one decimal place, or two objectives share a name. Why: a map with no objectives can only end in a draw or a wipeout, and the report names objectives, so names must be unique.

#### Scenario: No objectives
- **WHEN** a map file lists no objectives
- **THEN** the file is rejected with a problem naming the objectives list

#### Scenario: Objective past the edge
- **WHEN** a 60 m wide map lists an objective at (60.1, 22)
- **THEN** the file is rejected with a problem naming that objective

#### Scenario: Objective on the edge
- **WHEN** a 60 m wide map lists an objective at (60, 22)
- **THEN** the file loads

#### Scenario: Duplicate name and two decimal places
- **WHEN** a map file lists two objectives named "Center", and one of them at (30.25, 22)
- **THEN** the file is rejected with two problems, one naming the duplicate "Center" and one naming the position, and no battlefield loads

### Requirement: Models within control range count
A model SHALL count toward an objective when it is not destroyed and the shortest distance from its base, at its elevation, to the objective on the ground is within the control range of 3 m. Why: 3 m is a little more than the spread distance, so a whole unit can crowd an objective without stacking on it; counting height stops a model on a roof from holding the ground below; playtests may tune it.

#### Scenario: Exactly 3 m
- **GIVEN** a model with a 1 m base on the ground whose center is 3.5 m from an objective
- **WHEN** the models counting toward that objective are found
- **THEN** the model counts

#### Scenario: Just outside
- **GIVEN** a model with a 1 m base on the ground whose center is 3.6 m from an objective
- **WHEN** the models counting toward that objective are found
- **THEN** the model does not count

#### Scenario: Base over the objective
- **GIVEN** a model with a 1 m base on the ground whose center is 0.2 m from an objective
- **WHEN** the models counting toward that objective are found
- **THEN** the model counts

#### Scenario: Destroyed model
- **GIVEN** a destroyed model whose base was 1 m from an objective
- **WHEN** the models counting toward that objective are found
- **THEN** the model does not count

#### Scenario: Roof 3 m above the objective
- **GIVEN** a model with a 1 m base at elevation 3 m whose center is 0.2 m across from an objective
- **WHEN** the models counting toward that objective are found
- **THEN** the model counts

#### Scenario: Roof 3.1 m above the objective
- **GIVEN** a model with a 1 m base at elevation 3.1 m whose center is 0.2 m across from an objective
- **WHEN** the models counting toward that objective are found
- **THEN** the model does not count

### Requirement: More models controls an objective
A player SHALL control an objective when more of their models count toward it than the other player's; with equal counts, including none, nobody controls it. Why: counting models is easy to read at a glance (pillar 3), and needs no new stat.

#### Scenario: Three against two
- **GIVEN** 3 of player A's models and 2 of player B's models count toward an objective
- **WHEN** control of the objective is decided
- **THEN** player A controls it

#### Scenario: Equal counts
- **GIVEN** 2 of player A's models and 2 of player B's models count toward an objective
- **WHEN** control of the objective is decided
- **THEN** nobody controls it

#### Scenario: Nobody near
- **GIVEN** no model counts toward an objective
- **WHEN** control of the objective is decided
- **THEN** nobody controls it

#### Scenario: One model alone
- **GIVEN** 1 of player B's models and none of player A's count toward an objective
- **WHEN** control of the objective is decided
- **THEN** player B controls it

#### Scenario: Two units of one player
- **GIVEN** 2 models from one of player A's units and 2 from another count toward an objective, and 3 of player B's models do
- **WHEN** control of the objective is decided
- **THEN** player A controls it

### Requirement: Control is decided at round end
Control of each objective SHALL be decided when a round ends, from where models stand at that moment, and from nothing that happened earlier. Why: holding ground at the end of the round is what counts, which keeps the last activations of a round tense.

#### Scenario: Left before the round ended
- **GIVEN** player A's models counted toward "Center" after player A's first activation of round 2, and none of them count toward it when round 2 ends
- **WHEN** round 2 ends and no model of player B counts toward "Center"
- **THEN** nobody controls "Center" for round 2

#### Scenario: Held last round, lost this round
- **GIVEN** player A controlled "North" at the end of round 1
- **WHEN** round 2 ends with 1 of player A's models and 2 of player B's counting toward "North"
- **THEN** player B controls "North" for round 2

### Requirement: Each controlled objective scores 1 point per round
When a round ends, each player SHALL score 1 point for each objective they control, added to their score from earlier rounds; both players start the match with a score of 0.

#### Scenario: Split control
- **GIVEN** three objectives, and at the end of round 1 player A controls two, player B controls one
- **WHEN** round 1 is scored
- **THEN** player A's score is 2 and player B's score is 1

#### Scenario: Scores add up
- **GIVEN** player A's score is 2 and player B's is 1 after round 1
- **WHEN** round 2 ends with player A controlling one objective and player B none
- **THEN** player A's score is 3 and player B's score is 1

#### Scenario: Nothing controlled
- **GIVEN** nobody controls any objective at the end of round 1
- **WHEN** round 1 is scored
- **THEN** both scores stay 0

### Requirement: Scoring is reported
When a round ends, the match SHALL report, after the round end and before the next round starts or the match ends, which player controls each objective, or that nobody does, and both players' scores. Why: players should see why the score changed (pillar 3).

#### Scenario: Report order
- **GIVEN** a 5-round match
- **WHEN** round 2 ends
- **THEN** the match reports "round 2 ended", then each objective's controller and both scores, then the start of round 3

#### Scenario: No scoring when a side is wiped out
- **GIVEN** round 3 of 5, and player B has one unit left
- **WHEN** player A's action destroys it
- **THEN** the match ends at once, player A wins, and no scoring is reported for round 3
