# Spec Delta

## ADDED Requirements

### Requirement: Each model has a Height
Every model entry SHALL give its Height in meters, at least 0.1 m and to one decimal place, or the faction file is rejected. Why: Height decides what a model can see over and what hides it, so it can't be left to a default.

#### Scenario: Trooper and walker heights
- **WHEN** one model entry gives Height 2.0 and another Height 4.5
- **THEN** the models load with Height 2 m and 4.5 m

#### Scenario: Missing Height
- **WHEN** a model entry gives no Height
- **THEN** the file is rejected with a problem naming that model entry and its Height

#### Scenario: Height of 0 or too precise
- **WHEN** one model entry gives Height 0 and another Height 2.25
- **THEN** the file is rejected with two problems, each naming its model entry and its Height
