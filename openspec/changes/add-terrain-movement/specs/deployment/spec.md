# Spec Delta

## ADDED Requirements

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
