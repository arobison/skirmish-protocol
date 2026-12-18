# line-of-sight Specification

## Purpose

Describes terrain on the battlefield and what one model can see of another in 3D: which shapes block sight, when a target model is visible, when it is in cover, and when the shooter is on high ground. Shooting and hit allocation use these answers.

## Requirements

### Requirement: A map file lists terrain pieces
Loading a map file SHALL produce each terrain piece it lists, with its name, its outline as corners in meters to one decimal place, and its height in meters; a map may list none.

#### Scenario: One ruin
- **GIVEN** a 60 m by 44 m map file listing a terrain piece "Ruin" with corners (19, 5), (21, 5), (21, 15) and (19, 15) and height 3
- **WHEN** the file is loaded
- **THEN** the battlefield has one terrain piece "Ruin", a 2 m by 10 m block 3 m tall at those corners

#### Scenario: Open field
- **WHEN** a map file lists no terrain pieces
- **THEN** the file loads with no terrain

#### Scenario: Overlapping pieces
- **WHEN** a map file lists two terrain pieces whose outlines overlap
- **THEN** the file loads with both pieces

### Requirement: Terrain pieces in a map file are checked
A map file SHALL be rejected, reporting every problem with its location as for any other map problem, if a terrain piece has fewer than 3 corners, an outline that is not convex with every corner a real turn, a corner outside the battlefield, a value with more than one decimal place, a height below 0.1 m, or no name. Why: convex outlines keep sight checks exact and simple; bigger or L-shaped terrain is built from several pieces.

#### Scenario: L-shaped outline
- **WHEN** a terrain piece has corners (0, 0), (4, 0), (4, 1), (1, 1), (1, 4) and (0, 4)
- **THEN** the file is rejected with a problem naming that piece's outline

#### Scenario: Corner past the edge
- **WHEN** a 60 m wide map lists a terrain piece with a corner at (60.1, 5)
- **THEN** the file is rejected with a problem naming that piece

#### Scenario: Corner on the edge
- **WHEN** a 60 m wide map lists a terrain piece with corners (58, 5), (60, 5), (60, 7) and (58, 7)
- **THEN** the file loads

#### Scenario: Two corners and no height
- **WHEN** one terrain piece lists only 2 corners and another gives height 0
- **THEN** the file is rejected with two problems, each naming its piece, and no battlefield loads

### Requirement: Models stand at an elevation
Every model SHALL stand with the bottom of its base at an elevation above the ground, in tenths of a meter: the height of the terrain its whole base stands on, or 0 on the ground. Why: high ground and distance compare elevations, and climbing changes them.

#### Scenario: Deployed on the ground
- **WHEN** a model is placed at (12, 4) during deployment
- **THEN** it stands at elevation 0

#### Scenario: Moved onto a crate
- **GIVEN** a terrain piece "Crate" with corners (12, 8), (14, 8), (14, 12) and (12, 12) and height 1 m
- **WHEN** a model with a 1 m base ends a move at (13, 10)
- **THEN** it stands at elevation 1 m

### Requirement: Models block sight as upright cylinders
A model SHALL take up, for sight, the upright cylinder of its base from its elevation to its elevation plus its Height. Why: a simple solid that matches the base players see and the Height in the faction file.

#### Scenario: Line passes over a short model
- **GIVEN** a shooter and a target, each with a 1 m base and Height 2 m, on the ground at (10, 10) and (30, 10), and an enemy model with a 1 m base and Height 1.5 m at (20, 10)
- **WHEN** the shooter checks sight to the target
- **THEN** the line to the head is clear, and the lines to the chest and the three base points are blocked by the model at (20, 10)

### Requirement: Sight is checked along five lines
A sight check SHALL draw a line from the shooter's eye, the top center of its cylinder, to each of five sight points on the target: its head (top center), its chest (center, at half its Height rounded down to a tenth of a meter), and three points at the bottom of its base: the one nearest the shooter and the two at right angles to the line between their centers.

#### Scenario: Points of a 2 m model straight ahead
- **GIVEN** a shooter and a target, each with a 1 m base and Height 2 m, on the ground at (10, 10) and (30, 10)
- **WHEN** the shooter checks sight to the target
- **THEN** the eye is at (10, 10, 2) and the sight points are (30, 10, 2), (30, 10, 1), (29.5, 10, 0), (30, 9.5, 0) and (30, 10.5, 0)

#### Scenario: Chest of a 2.5 m model
- **GIVEN** a target with Height 2.5 m on the ground
- **WHEN** a sight check finds its chest
- **THEN** the chest is 1.2 m above the ground

### Requirement: Base points round to the nearest tenth
Each base point SHALL be rounded to the nearest tenth of a meter in each direction across the battlefield, halves rounding away from the base center. Why: points sit on the tenth-of-a-meter grid every other position uses, and every machine gets the same answer.

#### Scenario: Diagonal target
- **GIVEN** a shooter at (10, 10) and a target with a 1 m base at (20, 20)
- **WHEN** the shooter checks sight to the target
- **THEN** the base points are (19.6, 19.6), (19.6, 20.4) and (20.4, 19.6)

### Requirement: Terrain blocks sight
A line SHALL be blocked when it passes through the inside of a terrain piece.

#### Scenario: Behind a tall wall
- **GIVEN** a shooter and a target, each with a 1 m base and Height 2 m, on the ground at (10, 10) and (30, 10), and a terrain piece with corners (19, 5), (21, 5), (21, 15) and (19, 15) and height 3 m
- **WHEN** the shooter checks sight to the target
- **THEN** all five lines are blocked by terrain, and the target is not visible

### Requirement: Models block sight
A line SHALL be blocked when it passes through the inside of any model's cylinder other than the shooter's and the target's, whichever player it belongs to. Why: bodies on the battlefield screen each other, so placing units is a real choice.

#### Scenario: Hidden behind an enemy model
- **GIVEN** a shooter and a target, each with a 1 m base and Height 2 m, on the ground at (10, 10) and (30, 10), and an enemy model with a 1 m base and Height 2.5 m at (12, 10)
- **WHEN** the shooter checks sight to the target
- **THEN** all five lines are blocked, and the target is not visible

#### Scenario: Hidden behind the target's squadmate
- **GIVEN** a shooter and a target, each with a 1 m base and Height 2 m, on the ground at (10, 10) and (30, 10), and a model of the target's unit with a 1 m base and Height 2.5 m at (28, 10)
- **WHEN** the shooter checks sight to the target
- **THEN** all five lines are blocked, and the target is not visible

### Requirement: The shooter's own unit never blocks its sight
A line SHALL never be blocked by a model in the shooter's own unit. Why: a squad shoots past its own members; making players spread out to shoot would fight the unit spread rule.

#### Scenario: Squadmate in front
- **GIVEN** a shooter and a target, each with a 1 m base and Height 2 m, on the ground at (10, 10) and (30, 10), and a model of the shooter's unit with a 1 m base and Height 2.5 m at (12, 10)
- **WHEN** the shooter checks sight to the target
- **THEN** all five lines are clear, and the target is visible

### Requirement: A line that only touches a surface is not blocked
A line SHALL not be blocked by a terrain piece or a model it only touches, along an edge, a face or a single point, without passing inside. Why: exact edges need one fixed answer, and it favors the player trying to act.

#### Scenario: Wall exactly at eye height
- **GIVEN** a shooter and a target, each with a 1 m base and Height 2 m, on the ground at (10, 10) and (30, 10), and a terrain piece with corners (19, 5), (21, 5), (21, 15) and (19, 15) and height 2 m
- **WHEN** the shooter checks sight to the target
- **THEN** the line to the head runs along the top of the wall and is clear, and the other four lines are blocked

### Requirement: A target model is visible when any line is clear
A target model SHALL be visible to a shooter when at least one of its five lines is clear, and not visible when all five are blocked.

#### Scenario: Open ground
- **GIVEN** a shooter and a target, each with a 1 m base and Height 2 m, on the ground at (10, 10) and (30, 10), with nothing else on the battlefield
- **WHEN** the shooter checks sight to the target
- **THEN** all five lines are clear, and the target is visible and not in cover

#### Scenario: Only the head shows
- **GIVEN** the same shooter and target and a terrain piece with corners (19, 5), (21, 5), (21, 15) and (19, 15) and height 1.9 m
- **WHEN** the shooter checks sight to the target
- **THEN** only the line to the head is clear, and the target is visible

### Requirement: A visible target partly hidden by terrain is in cover
A visible target model SHALL be in cover from a shooter when at least one of its five lines is blocked by a terrain piece.

#### Scenario: Head over a low wall
- **GIVEN** a shooter and a target, each with a 1 m base and Height 2 m, on the ground at (10, 10) and (30, 10), and a terrain piece with corners (19, 5), (21, 5), (21, 15) and (19, 15) and height 1.9 m
- **WHEN** the shooter checks sight to the target
- **THEN** the target is visible and in cover

#### Scenario: Hidden target has no cover result
- **GIVEN** the same shooter and target and the same piece with height 3 m
- **WHEN** the shooter checks sight to the target
- **THEN** the target is not visible, and the check reports no cover because the target can't be shot

### Requirement: Models never give cover
A line blocked only by models SHALL not put a target model in cover. Why: with every model blocking sight, cover from models would put nearly every target in a crowded fight in cover, and cover should be a choice about terrain.

#### Scenario: Partly hidden by a model only
- **GIVEN** a shooter and a target, each with a 1 m base and Height 2 m, on the ground at (10, 10) and (30, 10), and an enemy model with a 1 m base and Height 1.5 m at (20, 10)
- **WHEN** the shooter checks sight to the target
- **THEN** the target is visible and not in cover

### Requirement: High ground
A shooter SHALL be on high ground against a target model when the bottom of the shooter's base stands at least 2 m above the bottom of the target's base. Why: 2 m is about one storey, a difference a player can see; a step or a crate shouldn't count.

#### Scenario: Exactly 2 m higher
- **GIVEN** a shooter at elevation 2 m and a target at elevation 0
- **WHEN** the shooter checks sight to the target
- **THEN** the shooter is on high ground

#### Scenario: Just under 2 m higher
- **GIVEN** a shooter at elevation 1.9 m and a target at elevation 0
- **WHEN** the shooter checks sight to the target
- **THEN** the shooter is not on high ground

#### Scenario: Target higher than the shooter
- **GIVEN** a shooter at elevation 0 and a target at elevation 3 m
- **WHEN** the shooter checks sight to the target
- **THEN** the shooter is not on high ground

### Requirement: Sight checks report each line
A sight check SHALL report the eye point, each of the five sight points, whether each line is clear, blocked by terrain or blocked only by models, and the visible, cover and high ground results. Why: players need to see why a target is hidden or in cover, and the UI draws it from this report.

#### Scenario: Report of a low wall
- **GIVEN** a shooter and a target, each with a 1 m base and Height 2 m, on the ground at (10, 10) and (30, 10), and a terrain piece with corners (19, 5), (21, 5), (21, 15) and (19, 15) and height 1.9 m
- **WHEN** the shooter checks sight to the target
- **THEN** the report gives eye (10, 10, 2), the head (30, 10, 2) clear, the chest (30, 10, 1) and the three base points blocked by terrain, visible, in cover, and not on high ground
