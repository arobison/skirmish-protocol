# Spec Delta

## MODIFIED Requirements

### Requirement: Path length
A model's path SHALL be a series of straight legs from its position whose lengths, each rounded up to the next tenth of a meter, plus each leg's climb, add up to no more than the model's Move. Why: rounding each leg up never lets a model go further than its Move, and keeps every check exact; climbing costs Move so high ground is a trade.

#### Scenario: Exactly the full Move
- **GIVEN** a model with Move 6 m at (10, 10)
- **WHEN** it moves along legs to (13, 14) and then to (14, 14)
- **THEN** the legs count 5 m and 1 m, and the move is accepted

#### Scenario: One tenth too far
- **GIVEN** a model with Move 6 m at (10, 10)
- **WHEN** it moves in one leg to (16.1, 10)
- **THEN** the move is rejected with an error naming that model, and nothing changes

#### Scenario: Diagonal leg rounds up
- **GIVEN** a model with Move 1.4 m at (10, 10)
- **WHEN** it moves in one leg to (11, 11)
- **THEN** the leg counts as 1.5 m and the move is rejected

#### Scenario: Climb pushes past Move
- **GIVEN** a terrain piece "Crate" with corners (12, 8), (14, 8), (14, 12) and (12, 12) and height 1 m, and a model with a 1 m base and Move 7.9 m on the ground at (10, 10)
- **WHEN** it moves in one leg to (16, 10)
- **THEN** the leg counts 6 m plus 1 m up and 1 m down, 8 m in all, and the move is rejected

## ADDED Requirements

### Requirement: Moving models ride over terrain
During each leg of a path, a model SHALL stand on the top of the tallest terrain piece its base passes over, or on the ground if its base passes over none; a base that only touches a piece's side passes over nothing. Why: a base is never inside solid terrain, and the player sees the model go up and over.

#### Scenario: Brushing past a crate
- **GIVEN** a terrain piece "Crate" with corners (12, 8), (14, 8), (14, 12) and (12, 12) and height 1 m, and a model with a 1 m base and Move 8 m on the ground at (11.5, 6)
- **WHEN** it moves in one leg to (11.5, 14)
- **THEN** its base only touches the crate's side, the leg counts 8 m with no climb, and the move is accepted

### Requirement: Each leg climbs to its tallest piece and back
Each leg's climb SHALL be the height from the level it starts on up to its highest level, plus the height from its highest level down to the level it ends on, where its highest level is the tallest terrain piece it passes over or, if higher, its start or end level. Why: one count per leg that a player can see at a glance; splitting a path into more legs is never cheaper over a single piece.

#### Scenario: Onto a crate
- **GIVEN** a terrain piece "Crate" with corners (12, 8), (14, 8), (14, 12) and (12, 12) and height 1 m, and a model with a 1 m base and Move 6 m on the ground at (10, 10)
- **WHEN** it moves in one leg to (13, 10)
- **THEN** the leg counts 3 m plus 1 m up, 4 m in all, the move is accepted, and the model stands at elevation 1 m

#### Scenario: Over the crate and down
- **GIVEN** a terrain piece "Crate" with corners (12, 8), (14, 8), (14, 12) and (12, 12) and height 1 m, and a model with a 1 m base and Move 8 m on the ground at (10, 10)
- **WHEN** it moves in one leg to (16, 10)
- **THEN** the leg counts 6 m plus 1 m up and 1 m down, 8 m in all, and the move is accepted with the model on the ground

#### Scenario: Tallest piece sets the climb
- **GIVEN** a terrain piece "Crate" with corners (12, 8), (14, 8), (14, 12) and (12, 12) and height 1 m, a terrain piece "Box" with corners (14, 8), (16, 8), (16, 12) and (14, 12) and height 2 m, and a model with a 1 m base and Move 12 m on the ground at (10, 10)
- **WHEN** it moves in one leg to (18, 10)
- **THEN** the leg counts 8 m plus 2 m up and 2 m down, 12 m in all, and the move is accepted

### Requirement: A move ends with the whole base on one level
No model SHALL end a move with its base partly over a terrain piece and partly not, or over pieces of different heights. Why: a model always has one clear elevation for sight, high ground and distance.

#### Scenario: Hanging off the edge
- **GIVEN** a terrain piece "Crate" with corners (12, 8), (14, 8), (14, 12) and (12, 12) and height 1 m, and a model with a 1 m base and Move 6 m on the ground at (10, 10)
- **WHEN** it moves in one leg to (12.3, 10)
- **THEN** its base is partly on the crate, and the move is rejected with an error naming that model, and nothing changes

#### Scenario: Straddling two heights
- **GIVEN** a terrain piece "Crate" with corners (12, 8), (14, 8), (14, 12) and (12, 12) and height 1 m, a terrain piece "Box" with corners (14, 8), (16, 8), (16, 12) and (14, 12) and height 2 m, and a model with a 1 m base and Move 8 m on the ground at (10, 10)
- **WHEN** it moves in one leg to (14, 10)
- **THEN** the move is rejected with an error naming that model, and nothing changes

#### Scenario: Two pieces of the same height
- **GIVEN** a terrain piece "Crate" with corners (12, 8), (14, 8), (14, 12) and (12, 12) and height 1 m, a terrain piece "Pallet" with corners (14, 8), (16, 8), (16, 12) and (14, 12) and height 1 m, and a model with a 1 m base and Move 8 m on the ground at (10, 10)
- **WHEN** it moves in one leg to (14, 10)
- **THEN** the move is accepted and the model stands at elevation 1 m
