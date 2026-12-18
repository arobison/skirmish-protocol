# Spec Delta

## MODIFIED Requirements

### Requirement: Models stand at an elevation
Every model SHALL stand with the bottom of its base at an elevation above the ground, in tenths of a meter: the height of the terrain its whole base stands on, or 0 on the ground. Why: high ground and distance compare elevations, and climbing changes them.

#### Scenario: Deployed on the ground
- **WHEN** a model is placed at (12, 4) during deployment
- **THEN** it stands at elevation 0

#### Scenario: Moved onto a crate
- **GIVEN** a terrain piece "Crate" with corners (12, 8), (14, 8), (14, 12) and (12, 12) and height 1 m
- **WHEN** a model with a 1 m base ends a move at (13, 10)
- **THEN** it stands at elevation 1 m
