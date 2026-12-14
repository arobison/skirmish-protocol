# Spec Delta

## Purpose

Provides every random roll in the game as six-sided dice drawn from a seed, so any game, test or bug report can be replayed exactly.

## ADDED Requirements

### Requirement: Six-sided dice
Every die roll SHALL produce a whole number from 1 to 6, with each value equally likely.

#### Scenario: Roll stays in range
- **WHEN** 10,000 dice are rolled
- **THEN** every result is a whole number from 1 to 6

#### Scenario: Faces are evenly distributed
- **WHEN** 60,000 dice are rolled from a fixed seed
- **THEN** each face from 1 to 6 appears between 9,500 and 10,500 times

### Requirement: Seeded, reproducible rolls
The dice SHALL take a seed, and the same seed SHALL always produce the same sequence of rolls.

#### Scenario: Same seed, same rolls
- **GIVEN** two dice sources created with the same seed
- **WHEN** each rolls 100 dice
- **THEN** both sequences are identical

#### Scenario: Different seeds diverge
- **GIVEN** two dice sources created with different seeds
- **WHEN** each rolls 100 dice
- **THEN** the sequences are not identical

### Requirement: Natural value is kept
Each roll SHALL keep its natural value, the number the die showed before any modifier, alongside any modified value.

#### Scenario: Modified roll keeps its natural value
- **GIVEN** a die that shows 5
- **WHEN** a -1 modifier is applied
- **THEN** the roll reports a natural value of 5 and a modified value of 4
