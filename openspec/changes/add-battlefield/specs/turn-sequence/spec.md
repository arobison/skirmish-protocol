# Spec Delta

## MODIFIED Requirements

### Requirement: First-player roll decides round 1
Before deployment, each player SHALL roll one die; the player with the higher roll places the first unit in deployment and takes the first turn of round 1. On a tie both players roll again, until one is higher. Why: neither player picks the starting advantage, and the roll replays from the seed. Placing first shows a player's plan, which offsets acting first.

#### Scenario: Higher roll goes first
- **WHEN** player A rolls 5 and player B rolls 3
- **THEN** player A places the first unit in deployment and takes the first turn of round 1

#### Scenario: Tie is rolled again
- **WHEN** both players roll 4, then player A rolls 2 and player B rolls 6
- **THEN** player B takes the first turn of round 1, and exactly four dice were rolled

#### Scenario: Natural 6 against natural 1
- **WHEN** player A rolls 1 and player B rolls 6
- **THEN** player B takes the first turn of round 1

#### Scenario: Roll comes before any placement
- **WHEN** a match is set up
- **THEN** the first-player roll is the first thing that happens, before any unit is placed
