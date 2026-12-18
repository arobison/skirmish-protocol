# Spec Delta

## ADDED Requirements

### Requirement: Higher score wins at match end
When the last round ends and both sides still have units, the match SHALL end with the player with the higher score as the winner, or with no winner if the scores are equal. Why: a fixed-length match needs a winner without hunting down every unit (pillar 5).

#### Scenario: Higher score wins
- **GIVEN** a 5-round match in which both players still have units
- **WHEN** round 5 is scored and player A's score is 7 and player B's is 5
- **THEN** the match ends and player A wins

#### Scenario: Equal scores
- **GIVEN** a 5-round match in which both players still have units
- **WHEN** round 5 is scored and both scores are 4
- **THEN** the match ends with no winner

#### Scenario: Last round decides it
- **GIVEN** a 5-round match where player A's score is 6 and player B's is 5 after round 4
- **WHEN** round 5 ends with player B controlling two objectives and player A none
- **THEN** the match ends and player B wins, 7 to 6

#### Scenario: Wipeout beats score
- **GIVEN** round 4 of 5, player A's score is 1 and player B's is 8, and player B has one unit left
- **WHEN** player A's action destroys it
- **THEN** the match ends at once and player A wins

## REMOVED Requirements

### Requirement: Match end without a winner
**Reason**: Replaced by "Higher score wins at match end"; matches that last all their rounds are now decided by score.
**Migration**: A match that ends after its last round with equal scores still ends with no winner. Tests for "Both sides survive" move to the equal-scores case.
