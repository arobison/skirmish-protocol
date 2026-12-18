# Spec Delta

## ADDED Requirements

### Requirement: Ranged weapons have a range
Every ranged weapon, and no close-combat weapon, SHALL give a range in meters, at least 0.1 m and to one decimal place, or the faction file is rejected. Why: range is what makes position matter for shooting, so it can't default.

#### Scenario: Rifle and pistol ranges
- **WHEN** a faction file defines a ranged "Rifle" with range 24.0 and a ranged "Pistol" with range 12.0
- **THEN** the weapons load with ranges 24 m and 12 m

#### Scenario: Ranged weapon without a range
- **WHEN** a ranged weapon gives no range
- **THEN** the file is rejected with a problem naming that weapon and its range

#### Scenario: Blade with a range
- **WHEN** a close-combat "Blade" gives range 2.0
- **THEN** the file is rejected with a problem naming "Blade" and its range

### Requirement: Weapons may be heavy
A weapon SHALL load as heavy when its entry says so, and as not heavy when it says nothing. Why: most weapons aren't heavy, so the flag is opt-in.

#### Scenario: Heavy launcher
- **WHEN** a ranged "Launcher" is marked heavy and a "Rifle" says nothing
- **THEN** the "Launcher" loads as heavy and the "Rifle" as not heavy
