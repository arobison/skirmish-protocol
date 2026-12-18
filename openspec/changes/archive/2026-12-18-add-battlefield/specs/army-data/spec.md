# Spec Delta

## ADDED Requirements

### Requirement: Each model has a base size
Every model entry SHALL give its base diameter in meters, at least 0.1 m and to one decimal place, or the faction file is rejected. Why: base size decides how much room a model takes, so it can't be left to a default.

#### Scenario: Trooper and vehicle bases
- **WHEN** one model entry gives a base of 1.0 m and another a base of 3.5 m
- **THEN** the models load with 1 m and 3.5 m bases

#### Scenario: Missing base
- **WHEN** a model entry gives no base
- **THEN** the file is rejected with a problem naming that model entry and its base

#### Scenario: Base too small or too precise
- **WHEN** one model entry gives a base of 0 and another a base of 1.25
- **THEN** the file is rejected with two problems, each naming its model entry and its base

## MODIFIED Requirements

### Requirement: A match is set up from two faction files
A match SHALL be set up from one map file, with player A's army from one faction file and player B's army from another, and the same faction file may supply both. Why: mirror matches are fair and are the simplest way to test balance.

#### Scenario: Two different factions
- **GIVEN** map file "Test Field", faction file "Test Faction A" with 2 units and faction file "Test Faction B" with 3 units
- **WHEN** a match is set up with A from the first faction file and B from the second
- **THEN** the match is on "Test Field", player A owns 2 units and player B owns 3, in each file's order

#### Scenario: Mirror match
- **WHEN** a match is set up on "Test Field" with both players using "Test Faction A"
- **THEN** player A owns 2 units and player B owns 2 units with the same stat lines, and all 4 units have different unit ids
