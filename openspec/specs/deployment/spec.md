# deployment Specification

## Purpose

Describes how players place their armies on the battlefield after the first-player roll and before round 1, so every match starts from positions the players chose.

## Requirements

### Requirement: Deployment comes before round 1
Round 1 SHALL start only once every unit has been placed in a deployment phase that follows the first-player roll.

#### Scenario: Round 1 waits for the last placement
- **GIVEN** a match where player A has 2 units and player B has 3 units
- **WHEN** the fifth unit is placed
- **THEN** deployment ends and round 1 starts, and not before

### Requirement: Players alternate placing units
Players SHALL take turns placing one unit at a time, starting with the winner of the first-player roll. Placements are not turns of a round.

#### Scenario: Winner places first
- **GIVEN** player B won the first-player roll
- **WHEN** deployment starts
- **THEN** player B places the first unit, then player A, then player B

### Requirement: The player with units left places the rest
Once one player has placed all their units, the other player SHALL place each of their remaining units, one placement after another.

#### Scenario: Larger army finishes
- **GIVEN** player A has 2 units, player B has 4, and player A won the roll
- **WHEN** player A places their second unit
- **THEN** player B places their second, third and then their fourth unit, and then round 1 starts

### Requirement: A placement places the whole unit inside its zone
A placement SHALL give a position for every model in one of the player's unplaced units, with every model's base entirely inside that player's deployment zone, or be rejected. Why: the zone keeps the armies apart at the start, so round 1 opens with a real choice of where to move.

#### Scenario: Whole unit in zone
- **WHEN** player A places a 3-model unit with every base inside zone A
- **THEN** the placement is accepted and all 3 models have those positions

#### Scenario: One base over the zone line
- **GIVEN** player A's zone ends at y 12
- **WHEN** player A places a unit with one model's 1 m base centered at y 11.6
- **THEN** the placement is rejected with an error naming that model, and nothing changes

#### Scenario: Missing a model
- **WHEN** player A places a 3-model unit but gives positions for only 2 models
- **THEN** the placement is rejected with an error naming the unit, and nothing changes

#### Scenario: Unit already placed
- **WHEN** player A tries to place a unit they placed earlier
- **THEN** the placement is rejected with an error naming the unit, and nothing changes

### Requirement: Only placements during deployment
During deployment, any order other than a placement by the player whose placement it is SHALL be rejected with no change to the match.

#### Scenario: Pass during deployment
- **WHEN** the player whose placement it is passes
- **THEN** the order is rejected and it is still that player's placement

#### Scenario: Placing out of turn
- **WHEN** player A sends a placement while it is player B's placement
- **THEN** the order is rejected with no change to the match

### Requirement: Units deploy on the ground
No placement SHALL leave any part of a model's base over a terrain piece; a base may touch a piece's side. Why: starting on a roof would give a free +1 to hit; high ground is earned by climbing during the match.

#### Scenario: Base on a crate
- **GIVEN** player A's deployment zone holds a terrain piece "Crate" with corners (12, 8), (14, 8), (14, 12) and (12, 12) and height 1 m
- **WHEN** player A places a model with a 1 m base at (13, 10)
- **THEN** the placement is rejected with an error naming that model, and nothing changes

#### Scenario: Base touching a crate
- **GIVEN** player A's deployment zone holds a terrain piece "Crate" with corners (12, 8), (14, 8), (14, 12) and (12, 12) and height 1 m
- **WHEN** player A places a model with a 1 m base at (11.5, 10)
- **THEN** the placement is accepted
