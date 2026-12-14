# Spec Delta

## Purpose

Provides every random roll in the game as six-sided dice drawn from a seed, so any game, test or bug report can be replayed exactly.

## ADDED Requirements

### Requirement: Six-sided dice
Every die roll SHALL produce a whole number from 1 to 6, with each value equally likely.

#### Scenario: Rolls are in range and uniform
- **GIVEN** a dice source with a fixed seed
- **WHEN** it rolls 60,000 dice
- **THEN** every result is a whole number from 1 to 6, and a chi-squared goodness-of-fit test does not reject a uniform distribution at the 1% significance level

### Requirement: Seeded, reproducible rolls
A dice source SHALL be created from a seed, and the same seed SHALL always produce the same sequence of rolls.

#### Scenario: Same seed, same rolls
- **GIVEN** two dice sources created with the same seed
- **WHEN** each rolls 100 dice
- **THEN** both sequences are identical

#### Scenario: Different seeds diverge
- **GIVEN** one dice source created with seed 1 and another with seed 2
- **WHEN** each rolls 100 dice
- **THEN** the sequences are not identical

### Requirement: Scripted dice for tests
Any rule that rolls dice SHALL accept a scripted dice source that returns a given list of results in order, so a test can set exactly what each die shows. A scripted source SHALL report an error if asked for more rolls than it was given.

#### Scenario: Scripted results are returned in order
- **GIVEN** a scripted dice source with the results 6, 1, 4
- **WHEN** it rolls 3 dice
- **THEN** the rolls are 6, 1 and 4, in that order

#### Scenario: Script runs out
- **GIVEN** a scripted dice source with the results 6, 1
- **WHEN** it is asked for a third roll
- **THEN** it reports an error instead of returning a value

### Requirement: Natural value is kept
Each roll SHALL keep its natural value, the number the die showed before any modifier, alongside any modified value.

#### Scenario: Modified roll keeps its natural value
- **GIVEN** a die that shows 5
- **WHEN** a -1 modifier is applied
- **THEN** the roll reports a natural value of 5 and a modified value of 4
