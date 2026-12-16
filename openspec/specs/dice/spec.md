# dice Specification

## Purpose

Provides every random roll in the game as six-sided dice drawn from a seed, so any game, test or bug report can be replayed exactly.

## Requirements

### Requirement: Six-sided dice
Every die roll SHALL produce a whole number from 1 to 6, with each value equally likely.

#### Scenario: Rolls stay in range
- **WHEN** a large number of dice are rolled
- **THEN** every result is a whole number from 1 to 6

#### Scenario: Faces are fair
- **WHEN** a large number of dice are rolled
- **THEN** each face from 1 to 6 comes up in equal proportion, within normal statistical variation

### Requirement: Seeded, reproducible rolls
A dice source SHALL be created from a seed, and the same seed SHALL always produce the same sequence of rolls. Why: replays, bug reports and tests all depend on getting exactly the same game back.

#### Scenario: Same seed, same rolls
- **GIVEN** two dice sources created with the same seed
- **WHEN** each rolls 100 dice
- **THEN** both sequences are identical

#### Scenario: Different seeds diverge
- **GIVEN** one dice source created with seed 1 and another with seed 2
- **WHEN** each rolls 100 dice
- **THEN** the sequences are not identical

### Requirement: Natural value is kept
Each roll SHALL keep its natural value, the number the die showed before any modifier, alongside any modified value. Why: several rules (natural 1s and 6s) depend on the natural value after modifiers are applied.

#### Scenario: Modified roll keeps its natural value
- **GIVEN** a die that shows 5
- **WHEN** a -1 modifier is applied
- **THEN** the roll reports a natural value of 5 and a modified value of 4
