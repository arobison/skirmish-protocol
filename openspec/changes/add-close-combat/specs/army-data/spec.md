# Spec Delta

## ADDED Requirements

### Requirement: Each weapon has a kind
Every weapon SHALL say whether it is a close-combat weapon or a ranged weapon, or the faction file is rejected. Why: close combat uses only close-combat weapons and shooting only ranged ones, and a silent default would hide a typo.

#### Scenario: One of each kind
- **WHEN** a faction file defines "Rifle" as ranged and "Blade" as close-combat
- **THEN** the file loads with "Rifle" a ranged weapon and "Blade" a close-combat weapon

#### Scenario: Weapon without a kind
- **WHEN** a weapon gives every value except its kind
- **THEN** the file is rejected with a problem naming that weapon and its kind

#### Scenario: Unknown kind
- **WHEN** a weapon gives its kind as "thrown"
- **THEN** the file is rejected with a problem naming that weapon and "thrown"
