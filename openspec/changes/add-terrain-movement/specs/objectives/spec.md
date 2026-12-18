# Spec Delta

## MODIFIED Requirements

### Requirement: Models within control range count
A model SHALL count toward an objective when it is not destroyed and the shortest distance from its base, at its elevation, to the objective on the ground is within the control range of 3 m. Why: 3 m is a little more than the spread distance, so a whole unit can crowd an objective without stacking on it; counting height stops a model on a roof from holding the ground below; playtests may tune it.

#### Scenario: Exactly 3 m
- **GIVEN** a model with a 1 m base on the ground whose center is 3.5 m from an objective
- **WHEN** the models counting toward that objective are found
- **THEN** the model counts

#### Scenario: Just outside
- **GIVEN** a model with a 1 m base on the ground whose center is 3.6 m from an objective
- **WHEN** the models counting toward that objective are found
- **THEN** the model does not count

#### Scenario: Base over the objective
- **GIVEN** a model with a 1 m base on the ground whose center is 0.2 m from an objective
- **WHEN** the models counting toward that objective are found
- **THEN** the model counts

#### Scenario: Destroyed model
- **GIVEN** a destroyed model whose base was 1 m from an objective
- **WHEN** the models counting toward that objective are found
- **THEN** the model does not count

#### Scenario: Roof 3 m above the objective
- **GIVEN** a model with a 1 m base at elevation 3 m whose center is 0.2 m across from an objective
- **WHEN** the models counting toward that objective are found
- **THEN** the model counts

#### Scenario: Roof 3.1 m above the objective
- **GIVEN** a model with a 1 m base at elevation 3.1 m whose center is 0.2 m across from an objective
- **WHEN** the models counting toward that objective are found
- **THEN** the model does not count
