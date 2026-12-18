# movement Specification

## Purpose

Describes the move action: which models a move may move, how far along what path, what a path may cross and where it may end, so units can change position during their activation.

## Requirements

### Requirement: A move action moves some or all of a unit's models
A move action SHALL move one or more of the activated unit's models, each along its own path, while models left out stay where they are.

#### Scenario: Move part of a unit
- **GIVEN** a deployed unit of 5 models
- **WHEN** a move action moves only the first 2 models
- **THEN** those 2 models end at the ends of their paths and the other 3 have not moved

#### Scenario: Move that moves nothing
- **WHEN** a move action gives no model a path, or only paths that end where they start
- **THEN** the order is rejected with an error naming the unit, and no action is used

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

### Requirement: Paths cross friends but not enemies
A model's path SHALL NOT take its base through any part of an enemy model's base, and it may pass through friendly bases. Why: enemies screen and block; friendly units shouldn't jam each other.

#### Scenario: Through a friendly model
- **GIVEN** a friendly model with a 1 m base at (12, 10)
- **WHEN** a model with a 1 m base and Move 6 m moves from (10, 10) to (14, 10)
- **THEN** the move is accepted

#### Scenario: Through an enemy model
- **GIVEN** an enemy model with a 1 m base at (13, 10)
- **WHEN** a model with a 1 m base and Move 6 m moves from (10, 10) to (16, 10) in one leg
- **THEN** the move is rejected with an error naming both models, and nothing changes

#### Scenario: Around an enemy model
- **GIVEN** an enemy model with a 1 m base at (13, 10)
- **WHEN** a model with a 1 m base and Move 8 m moves from (10, 10) to (10, 11) and then to (16, 11)
- **THEN** its base only touches the enemy base as it passes (13, 11), and the move is accepted

### Requirement: Moves keep 1 m from enemies
No model SHALL end a move within 1 m of an enemy model. Why: contact is a deliberate decision made by charging, not a side effect of moving.

#### Scenario: Ending exactly 1 m away
- **GIVEN** an enemy model with a 1 m base at (20, 10)
- **WHEN** a model with a 1 m base ends a move at (18, 10)
- **THEN** the bases are 1 m apart, which is within 1 m, and the move is rejected

#### Scenario: Ending 1.1 m away
- **GIVEN** an enemy model with a 1 m base at (20, 10)
- **WHEN** a model with a 1 m base ends a move at (17.9, 10)
- **THEN** the move is accepted

### Requirement: Battlefield rules hold after a move
A move SHALL be rejected, with nothing changed, if any model would end off the battlefield, overlapping another base, or with its unit not one connected group within the spread distance.

#### Scenario: Move breaks unit spread
- **GIVEN** a unit of 2 models with 1 m bases touching at (10, 10) and (11, 10), each with Move 6 m
- **WHEN** a move action moves only the second model to (16, 10)
- **THEN** the models are 5 m apart, and the move is rejected with an error naming the unit

#### Scenario: Ending on a friendly model
- **GIVEN** a friendly model with a 1 m base at (14, 10)
- **WHEN** another model with a 1 m base ends a move at (14.5, 10)
- **THEN** the move is rejected with an error naming both models

### Requirement: Moves are reported
Each accepted move action SHALL be reported with the unit and, for every model it moved, the full path the model took.

#### Scenario: Report of a two-leg move
- **WHEN** a model moves from (10, 10) to (13, 14) and then to (14, 14)
- **THEN** the report names the unit and that model with the path (10, 10), (13, 14), (14, 14)

### Requirement: The match remembers moving in this activation
The match SHALL record whether a unit has taken a move action in its current activation, and clear it when the activation ends. Why: heavy weapons (#12) fire only if their unit hasn't moved earlier in the same activation.

#### Scenario: Moved, then asked
- **GIVEN** unit X took a move action as its first action
- **WHEN** the match is asked whether unit X has moved this activation
- **THEN** the answer is yes

#### Scenario: New activation next round
- **GIVEN** unit X moved during its activation in round 1
- **WHEN** unit X is activated in round 2 and has taken no action yet
- **THEN** the match answers that unit X has not moved this activation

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
