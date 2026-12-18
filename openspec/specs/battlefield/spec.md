# battlefield Specification

## Purpose

Describes the battlefield a match is played on: its size and deployment zones from a map file, where models stand, how distance between them is measured, and the limits every model and unit must keep, so movement, line of sight and range rules have one shared geometry.

## Requirements

### Requirement: A map file describes the battlefield
Loading a map file SHALL produce the battlefield's name, its width and depth, and one deployment zone for each player, each zone a rectangle on the battlefield. All lengths are in meters to one decimal place.

#### Scenario: Standard test map
- **GIVEN** a map file named "Test Field" with width 60 m, depth 44 m, player A's zone from (0, 0) to (60, 12) and player B's zone from (0, 32) to (60, 44)
- **WHEN** the file is loaded
- **THEN** the battlefield is 60 m by 44 m, and the two zones are those rectangles

### Requirement: Map files are checked like faction files
A map file SHALL be rejected, reporting every problem with its location in the same way as a faction file, if any length has more than one decimal place, the width or depth is below 1 m, a zone has no area or reaches past the battlefield edge, the two zones overlap, a required value is missing, or it has a field the format does not define. Why: a bad map should be fixed in one pass, like a bad faction file.

#### Scenario: Zone past the edge
- **WHEN** player B's zone in a 44 m deep map runs from y 32 to y 46
- **THEN** the file is rejected with a problem naming player B's zone

#### Scenario: Overlapping zones
- **WHEN** player A's zone runs from y 0 to y 20 and player B's from y 15 to y 44
- **THEN** the file is rejected with a problem naming both zones

#### Scenario: Two decimal places
- **WHEN** the width is 60.25
- **THEN** the file is rejected with a problem naming the width

#### Scenario: Missing zone and misspelled field
- **WHEN** a map file gives no zone for player B and spells width as "widht"
- **THEN** the file is rejected with two problems, one naming player B's zone and one naming "widht", and no battlefield loads

### Requirement: Positions are free and measured in tenths of a meter
A model's position SHALL be any point on the battlefield given to a tenth of a meter, with no grid. Why: the game should feel like a tabletop battle, with the game doing the measuring.

#### Scenario: Position between whole meters
- **WHEN** a model is placed with its base center at (12.3, 4.7)
- **THEN** the model's position is (12.3, 4.7)

### Requirement: Distance is measured between base edges
The distance between two models SHALL be the shortest distance between their bases, each a flat disc at its model's elevation, with "within" a distance including exactly that distance. Why: big bases reach further, as on a tabletop; counting height keeps models on a roof from fighting, screening or grouping with models below as if they stood beside them; measuring to the exact edge avoids rounding arguments.

#### Scenario: Exactly 2 m apart
- **GIVEN** two models with 1 m bases whose centers are 3 m apart
- **WHEN** the distance between them is measured
- **THEN** it is 2 m, and they are within 2 m of each other

#### Scenario: Just over
- **GIVEN** two models with 1 m bases whose centers are 3.1 m apart
- **WHEN** the distance between them is measured
- **THEN** they are not within 2 m of each other

#### Scenario: Diagonal measured exactly
- **GIVEN** two models with 1 m bases whose centers are 3 m apart across and 4 m apart up the battlefield
- **WHEN** the distance between them is measured
- **THEN** it is 4 m

#### Scenario: Down from a roof
- **GIVEN** two models with 1 m bases whose centers are 4 m apart across the battlefield, one on the ground and one at elevation 4 m
- **WHEN** the distance between them is measured
- **THEN** it is 5 m

#### Scenario: Beside a 3 m roof edge
- **GIVEN** two models with 1 m bases whose centers are 1 m apart across the battlefield, one on the ground and one at elevation 3 m
- **WHEN** the distance between them is measured
- **THEN** it is 3 m, so they are not within the 2 m spread distance

### Requirement: Bases cannot overlap
No order SHALL leave a model's base overlapping another model's base, friend or enemy; bases may touch. Why: models take up space, so they can block and screen.

#### Scenario: Touching bases
- **GIVEN** a model with a 1 m base at (10, 5)
- **WHEN** a placement puts another model with a 1 m base at (11, 5)
- **THEN** the placement is accepted

#### Scenario: Overlapping bases
- **GIVEN** a model with a 1 m base at (10, 5)
- **WHEN** a placement puts another model with a 1 m base at (10.9, 5)
- **THEN** the placement is rejected with an error naming both models, and nothing changes

### Requirement: Bases stay on the battlefield
No order SHALL leave any part of a model's base outside the battlefield.

#### Scenario: Base on the edge
- **WHEN** a model with a 1 m base is placed at (0.5, 3)
- **THEN** the placement is accepted

#### Scenario: Base over the edge
- **WHEN** a model with a 1 m base is placed at (0.4, 3)
- **THEN** the placement is rejected with an error naming that model, and nothing changes

### Requirement: Unit spread
No placement, move, charge or withdraw SHALL leave a unit whose models are not one connected group, where two models are connected when they are within the spread distance of 2 m of each other. Casualties may split a unit until its next move, charge or withdraw. Why: units fight together, but a casualty never costs extra models.

#### Scenario: Line of five
- **WHEN** a unit of 5 models with 1 m bases is placed in a straight line with 2 m between neighboring bases
- **THEN** the placement is accepted

#### Scenario: Two separate groups
- **WHEN** a unit of 4 models is placed as two pairs, each pair touching, with 5 m between the pairs
- **THEN** the placement is rejected with an error naming the unit, and nothing changes

#### Scenario: Single model unit
- **WHEN** a unit of 1 model is placed anywhere legal in its zone
- **THEN** the placement is accepted

#### Scenario: Casualty splits a line
- **GIVEN** a unit of 3 models with 1 m bases at (10, 10), (13, 10) and (16, 10), 2 m apart edge to edge
- **WHEN** a fight destroys the middle model
- **THEN** the fight is resolved, and the other two models stay where they are, 5 m apart

#### Scenario: Split unit rejoins
- **GIVEN** that split unit, with models at (10, 10) and (16, 10) and Move 6 m
- **WHEN** a move action moves the second model to (12, 10)
- **THEN** the move is accepted, because the unit ends in one group

#### Scenario: Split unit stays split
- **GIVEN** that split unit, with models at (10, 10) and (16, 10) and Move 6 m
- **WHEN** a move action moves only the second model to (17, 10)
- **THEN** the move is rejected with an error naming the unit
