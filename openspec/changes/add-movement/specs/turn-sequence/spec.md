# Spec Delta

## ADDED Requirements

### Requirement: Two actions per activation
An activation SHALL allow at most 2 actions, in any order, and the same action may be taken twice. Why: a small budget makes the order of actions a real choice (pillar 1) and keeps turns quick (pillar 5).

#### Scenario: Move twice
- **GIVEN** player A's unit X is activated
- **WHEN** unit X takes two move actions
- **THEN** both are carried out, the activation ends, and the turn goes to player B

#### Scenario: One action then end
- **GIVEN** player A's unit X has taken one move action
- **WHEN** player A ends unit X's activation
- **THEN** the activation ends after 1 action and the turn goes to player B
