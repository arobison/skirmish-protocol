# battlefield-view Specification

## Purpose

Describes the browser page that shows a match: what it draws, how the camera moves, how a player picks a model and what the page then tells them about it. It shows match state; it never decides a rules result.

## Requirements

### Requirement: The page needs WebGPU
A browser that offers no WebGPU, or offers it but gives no usable graphics adapter, SHALL get a message naming the browsers that work instead of a battlefield. Why: one rendering path to build and test (ADR 0021); a blank page would look like a bug.

#### Scenario: Browser without WebGPU
- **GIVEN** a browser with no WebGPU
- **WHEN** the page opens
- **THEN** it shows a message naming Chrome, Edge, Safari and Firefox as browsers that work, and draws no battlefield

#### Scenario: WebGPU with no usable adapter
- **GIVEN** a browser that offers WebGPU but returns no graphics adapter, as happens on a blocked graphics driver
- **WHEN** the page opens
- **THEN** it shows the same message and draws no battlefield

### Requirement: The page starts a match from the starter files
Opening the page SHALL load the starter map and the two starter armies, one per player, and place every unit wholly inside its owner's deployment zone through the deployment rules. Why: a stand-in until match flow lets players deploy by hand; going through the rules means no placement the rules would refuse.

#### Scenario: Both armies on the table
- **GIVEN** the starter map and two starter armies
- **WHEN** the page opens
- **THEN** every unit of player A stands wholly inside player A's zone and every unit of player B wholly inside player B's, and no two bases overlap

#### Scenario: Same layout every time
- **GIVEN** the same starter files
- **WHEN** the page is opened twice
- **THEN** every model stands at the same position both times

### Requirement: A rejected file shows its problems
If the map or an army file is rejected, the page SHALL list every problem the rules reported, with its location, instead of a battlefield. Why: the person editing content sees what to fix without reading logs.

#### Scenario: Map with a zone past the edge
- **GIVEN** a 44 m deep starter map whose player B zone runs from y 32 to y 46
- **WHEN** the page opens
- **THEN** it shows a problem naming player B's zone and draws no battlefield

#### Scenario: Two problems in one army file
- **GIVEN** an army file with a misspelled field "resilence" and a unit with no models
- **WHEN** the page opens
- **THEN** it lists both problems and draws no battlefield

### Requirement: The table matches the map
The page SHALL draw the battlefield as a flat table exactly the map's width by its depth.

#### Scenario: Table for a 60 by 44 map
- **GIVEN** a map 60 m wide and 44 m deep
- **WHEN** the page draws it
- **THEN** the table runs from (0, 0) to (60, 44) at ground level

### Requirement: Terrain pieces are drawn as raised outlines
The page SHALL draw each terrain piece as its outline raised from the ground to its height.

#### Scenario: Ruin drawn as a block
- **GIVEN** a terrain piece "Ruin" with corners (19, 5), (21, 5), (21, 15) and (19, 15) and height 3
- **WHEN** the page draws it
- **THEN** a solid block covers exactly that outline from 0 m to 3 m

#### Scenario: Triangle drawn as a block
- **GIVEN** a terrain piece with corners (30, 20), (34, 20) and (32, 24) and height 0.5
- **WHEN** the page draws it
- **THEN** a three-sided solid 0.5 m tall covers that triangle

#### Scenario: Map with no terrain drawn
- **GIVEN** a map with no terrain pieces
- **WHEN** the page draws it
- **THEN** only the table, objectives and models are drawn

### Requirement: Objectives are drawn with their control range
The page SHALL draw each objective as a marker at its position, with a ring on the ground at control range around it. Why: players learn where they must stand to count without measuring (pillar 3).

#### Scenario: Center objective ring
- **GIVEN** an objective "Center" at (30, 22)
- **WHEN** the page draws it
- **THEN** a marker stands at (30, 22) with a ring 3 m from that point

### Requirement: Models are drawn as cylinders at their place
The page SHALL draw each model still on the battlefield as an upright cylinder as wide as its base and as tall as its Height, its bottom at the model's elevation and centered on its position. Why: these are the shapes sight is checked against (ADR 0020), so what the player sees blocks what the rules say it blocks.

#### Scenario: Model on the ground
- **GIVEN** a model with a 1 m base and Height 2 at (12.3, 4.7) on the ground
- **WHEN** the page draws it
- **THEN** a cylinder 1 m across, centered on (12.3, 4.7), runs from 0 m to 2 m

#### Scenario: Model on a terrain piece
- **GIVEN** a model with a 1 m base and Height 2 at (20, 10) standing on a terrain piece 3 m tall
- **WHEN** the page draws it
- **THEN** its cylinder runs from 3 m to 5 m

### Requirement: Models show their owner
The page SHALL draw every model of player A in one color and every model of player B in a different color.

#### Scenario: Two armies
- **GIVEN** one unit of player A and one of player B on the table
- **WHEN** the page draws them
- **THEN** all of A's models share one color, all of B's share another, and the two colors differ

### Requirement: Destroyed models are not drawn
The page SHALL draw no destroyed model.

#### Scenario: Unit with losses
- **GIVEN** a unit of 5 models, 2 of them destroyed
- **WHEN** the page draws it
- **THEN** 3 cylinders are drawn for that unit

#### Scenario: Whole unit destroyed
- **GIVEN** a unit whose every model is destroyed
- **WHEN** the page draws the battlefield
- **THEN** nothing is drawn for that unit and none of its models can be picked

### Requirement: The camera starts over player A's side
On opening, the page SHALL show the whole battlefield from above player A's side of the table, looking across it at an angle.

#### Scenario: First view of a 60 by 44 map
- **GIVEN** a 60 m by 44 m map with player A's zone along y 0
- **WHEN** the page opens
- **THEN** all four table corners are in view and the camera stands beyond the y 0 edge, above the table, looking toward the y 44 edge

### Requirement: Dragging orbits the camera
Dragging with the primary button SHALL turn the camera around the point it looks at, keeping its distance from that point.

#### Scenario: Drag sideways
- **GIVEN** the camera 30 m from the point (30, 22) it looks at
- **WHEN** the player drags sideways
- **THEN** the camera moves around (30, 22), still 30 m from it and still looking at it

### Requirement: The camera stays above the table
The camera's angle above the table SHALL stay between 10 degrees and straight down. Why: below 10 degrees the table edge hides the battlefield, and below 0 the camera would look up through the table.

#### Scenario: Drag down past the limit
- **GIVEN** the camera 12 degrees above the table
- **WHEN** the player drags to lower it by 20 degrees
- **THEN** the camera stops at 10 degrees above the table

#### Scenario: Drag up past straight down
- **GIVEN** the camera 85 degrees above the table
- **WHEN** the player drags to raise it by 20 degrees
- **THEN** the camera stops looking straight down

### Requirement: Zoom has limits
Zooming SHALL change the camera's distance from the point it looks at only between 3 m and 1.5 times the battlefield's longer side. Why: 3 m is close enough to read one model; farther than that the table shrinks to a speck.

#### Scenario: Zoom in past the limit
- **GIVEN** the camera 4 m from the point it looks at
- **WHEN** the player zooms in by 2 m
- **THEN** the camera stops 3 m from that point

#### Scenario: Zoom out past the limit
- **GIVEN** a 60 m by 44 m map and the camera 85 m from the point it looks at
- **WHEN** the player zooms out by 10 m
- **THEN** the camera stops 90 m from that point

### Requirement: Panning stays over the battlefield
Dragging with the secondary button SHALL move the point the camera looks at across the table, never past the battlefield's edges.

#### Scenario: Pan past the east edge
- **GIVEN** a 60 m wide map and the camera looking at (58, 22)
- **WHEN** the player pans 5 m east
- **THEN** the camera looks at (60, 22)

### Requirement: Top-down view
The top-down control, the T key or the top-down button, SHALL switch between the current view and a view looking straight down at the whole battlefield, with player B's edge at the top of the screen. Why: distances and spacing are easiest to judge from straight above, like leaning over a tabletop.

#### Scenario: Snap to top-down
- **GIVEN** the camera at 40 degrees looking at (20, 10)
- **WHEN** the player presses T
- **THEN** the camera looks straight down with all four table corners in view and the y 44 edge at the top of the screen

#### Scenario: Snap back
- **GIVEN** the player pressed T from a view at 40 degrees looking at (20, 10)
- **WHEN** the player presses T again
- **THEN** the camera returns to 40 degrees looking at (20, 10) at its earlier distance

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

### Requirement: A drag never selects
A press and release with the pointer moved more than 5 screen pixels between them SHALL leave the selection as it was. Why: a player orbiting the camera must not lose or change their selection.

#### Scenario: Orbit from a model
- **GIVEN** model 1 selected
- **WHEN** the player presses on model 2, drags 40 pixels and releases
- **THEN** model 1 is still selected and the camera has turned

#### Scenario: Small slip
- **GIVEN** no model selected
- **WHEN** the player presses on a model, moves 3 pixels and releases
- **THEN** that model is selected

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

### Requirement: The selected model's unit is highlighted
While a model is selected, the page SHALL mark it as selected and mark every other surviving model of its unit as its unit's, leaving all other models unmarked.

#### Scenario: Squad member selected
- **GIVEN** a unit "Line Squad" of 5 models and another unit nearby
- **WHEN** the player selects Line Squad's second model
- **THEN** that model is marked as selected, Line Squad's other 4 models are marked as its unit, and the other unit's models are unmarked

### Requirement: The panel names the selected model's unit
While a model is selected, the panel SHALL show its unit's name, its owning player, and how many of the unit's models are still on the battlefield out of how many it started with.

#### Scenario: Squad that lost two models
- **GIVEN** player B's unit "Line Squad" that started with 5 models and has lost 2
- **WHEN** the player selects one of its models
- **THEN** the panel shows "Line Squad", player B and 3 of 5 models

### Requirement: The panel shows the selected model's stat line
While a model is selected, the panel SHALL show its Health left out of its starting Health, and its Move, Resilience, Armor, Ward, Height and base size, with target numbers written as 3+. Why: mixed units hold models with different stats, and Health left decides who is hit next (ADR 0022).

#### Scenario: Wounded leader
- **GIVEN** a model with Health 3, 1 damage taken, Move 6, Resilience 4, Armor 3, Ward 5, Height 2.2 and a 1.3 m base
- **WHEN** the player selects it
- **THEN** the panel shows Health 2 of 3, Move 6 m, Resilience 4, Armor 3+, Ward 5+, Height 2.2 m and base 1.3 m

#### Scenario: No Ward
- **GIVEN** a model with no Ward
- **WHEN** the player selects it
- **THEN** the panel shows that the model has no Ward, not a number

### Requirement: The panel lists the selected model's weapons
While a model is selected, the panel SHALL list each of its weapons by name with every value its faction file gives that weapon.

#### Scenario: Rifle in the panel
- **GIVEN** a model carrying a "Rifle" with Attacks 2, Accuracy 4, Power 4, Penetration 0 and Damage 1
- **WHEN** the player selects it
- **THEN** the panel lists Rifle with Attacks 2, Accuracy 4+, Power 4, Penetration 0 and Damage 1

#### Scenario: Unarmed model
- **GIVEN** a model with no weapons
- **WHEN** the player selects it
- **THEN** the panel says it has no weapons
