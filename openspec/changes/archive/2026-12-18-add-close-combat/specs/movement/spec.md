# Spec Delta

## MODIFIED Requirements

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
