## ADDED Requirements

### Requirement: Unit size limit
A faction file SHALL be rejected if any unit has more than 20 models in total, counting every model entry in the unit. Why: under alternating activation, one activation of an oversized unit moves a large part of an army while the other player waits; the cap also stops a mistyped count from creating millions of models.

#### Scenario: Exactly 20 models
- **GIVEN** a unit "Horde" with one model entry of count 19 and one entry with no count
- **WHEN** the file is loaded
- **THEN** the file loads and "Horde" has 20 models

#### Scenario: 21 models across two entries
- **GIVEN** a unit "Horde" with one model entry of count 15 and one of count 6
- **WHEN** the file is loaded
- **THEN** the file is rejected with a problem naming "Horde" and its 21 models

#### Scenario: Mistyped count
- **GIVEN** a unit "Line Squad" with one model entry of count 2000000000
- **WHEN** the file is loaded
- **THEN** the file is rejected with a problem naming "Line Squad" and its 2000000000 models
