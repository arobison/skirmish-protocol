## MODIFIED Requirements

### Requirement: Clicking a model selects it
While no order is being planned, clicking a model SHALL select the model nearest the camera under the pointer, whichever player owns it. Why: while an order is planned, clicks pick its target or its spots instead (spec: order-input).

#### Scenario: Pick an enemy model
- **GIVEN** player B's model in plain view
- **WHEN** the player clicks it
- **THEN** that model is selected

#### Scenario: Two models under the pointer
- **GIVEN** two models that overlap on screen, one 10 m and one 20 m from the camera
- **WHEN** the player clicks where they overlap
- **THEN** the model 10 m from the camera is selected

#### Scenario: Model behind terrain
- **GIVEN** a model wholly hidden behind a terrain piece from where the camera stands
- **WHEN** the player clicks the terrain piece where the model is behind it
- **THEN** no model is selected

#### Scenario: Click an enemy while planning a shot
- **GIVEN** player A's model selected and Shoot chosen for its unit
- **WHEN** the player clicks a model of player B's unit
- **THEN** player A's model is still selected and B's unit is picked as the target

### Requirement: Clicking elsewhere clears the selection
While no order is being planned, clicking the table, a terrain piece or empty space, or pressing Escape, SHALL clear the selection.

#### Scenario: Click the table
- **GIVEN** a model selected
- **WHEN** the player clicks an empty part of the table
- **THEN** no model is selected and the panel is hidden

#### Scenario: Escape
- **GIVEN** a model selected
- **WHEN** the player presses Escape
- **THEN** no model is selected

#### Scenario: Click the table while planning a move
- **GIVEN** a model selected and Move chosen for its unit
- **WHEN** the player clicks an empty part of the table
- **THEN** the same model is still selected and a move to that spot is planned
