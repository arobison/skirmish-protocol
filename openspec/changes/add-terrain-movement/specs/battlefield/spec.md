# Spec Delta

## MODIFIED Requirements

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
