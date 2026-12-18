# Spec Delta

## MODIFIED Requirements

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
