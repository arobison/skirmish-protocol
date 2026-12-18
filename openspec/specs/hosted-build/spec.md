# hosted-build Specification

## Purpose

Describes what the hosted game shows about the build it runs, so a playtester can report which build they played and the page and match server never run different rules.

## Requirements

### Requirement: The match server reports its build
The match server SHALL answer a version request with the build it was made from: the first 7 characters of its commit id. Why: playtest reports and bug fixes need to name the exact build.

#### Scenario: Version of a deployed build
- **GIVEN** a match server built from commit `1a2b3c4d5e6f`
- **WHEN** it receives a version request
- **THEN** it answers with build `1a2b3c4`

#### Scenario: Local build with no commit
- **GIVEN** a match server built on a developer's machine with no commit id given
- **WHEN** it receives a version request
- **THEN** it answers with build `dev`

### Requirement: The game page shows its build
The game page SHALL show the game's name and the build it was made from. Why: a playtester sees the page, not the server, and should be able to quote the build from a screenshot.

#### Scenario: Page of a deployed build
- **GIVEN** a game built from commit `1a2b3c4d5e6f`
- **WHEN** a player opens the game page
- **THEN** the page shows "Skirmish Protocol" and "build 1a2b3c4"

#### Scenario: Page of a local build
- **GIVEN** a game built with no commit id given
- **WHEN** a player opens the game page
- **THEN** the page shows "build dev"

### Requirement: The page and match server run the same build
The game page and the match server SHALL always report the same build. Why: a page and a server built from different commits could apply different rules (ADR 0002, ADR 0006).

#### Scenario: Page and server agree
- **GIVEN** a game built from commit `9f8e7d6c5b4a`
- **WHEN** a player opens the game page and a version request goes to the match server
- **THEN** both report build `9f8e7d6`

### Requirement: Unknown server requests are refused
The match server SHALL answer a request to an unknown `/api/` path with "not found". Why: a typo in a later client call should fail loudly, not return the game page.

#### Scenario: Unknown server path
- **WHEN** the match server receives a request for `/api/nothing-here`
- **THEN** it answers "not found" (HTTP 404)
