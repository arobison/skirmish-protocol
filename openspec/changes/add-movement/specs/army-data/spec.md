# Spec Delta

## ADDED Requirements

### Requirement: Each model has a Move
Every model entry SHALL give its Move in meters, at least 0.1 m and to one decimal place, or the faction file is rejected. Why: speed is part of a model's stat line and differs within mixed units.

#### Scenario: Trooper and leader speeds
- **WHEN** one model entry gives Move 6.0 and another Move 7.5
- **THEN** the models load with Move 6 m and 7.5 m

#### Scenario: Missing Move
- **WHEN** a model entry gives no Move
- **THEN** the file is rejected with a problem naming that model entry and Move

#### Scenario: Move of 0 or too precise
- **WHEN** one model entry gives Move 0 and another Move 6.25
- **THEN** the file is rejected with two problems, each naming its model entry and Move
