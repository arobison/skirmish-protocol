# army-data Specification

## Purpose

Describes how a faction file defines a faction's weapons and its army of units and models, how a file is checked when it is loaded, and how a match is set up from two loaded armies, so later rules can act on units with real stats.

## Requirements

### Requirement: A faction file describes one army
Loading a faction file SHALL produce the faction's name and one army whose units and models appear in the order the file lists them.

#### Scenario: Two-unit army in file order
- **GIVEN** a faction file named "Test Faction A" listing the unit "Line Squad" (5 models) and then the unit "Command Team" (3 models)
- **WHEN** the file is loaded
- **THEN** the army has 2 units, "Line Squad" first with 5 models and "Command Team" second with 3 models

### Requirement: Each model keeps its own stat line
A unit SHALL keep each model's own Resilience, Armor, Ward, Health and weapons, even when they differ from the other models in the unit. Why: mixed units (a leader with troops) are part of the game from the start.

#### Scenario: Leader with a Ward among troops without one
- **GIVEN** a unit with 1 model of Resilience 4, Armor 3+, Ward 5+, Health 3 and the weapons "Pistol" and "Blade", followed by 2 models of Resilience 4, Armor 4+, no Ward, Health 1 and the weapon "Rifle"
- **WHEN** the file is loaded
- **THEN** the first model has Ward 5+, Health 3 and two weapons, and the other two have no Ward, Health 1 and only "Rifle"

### Requirement: Model counts
A model entry SHALL add as many identical models as its count, or one model when it gives no count. Why: ten identical models should be one entry, so a balance change is one edit.

#### Scenario: Ten identical models
- **WHEN** a unit has one model entry with a count of 10
- **THEN** the loaded unit has 10 models with the same stat line and weapons

#### Scenario: Entry without a count
- **WHEN** a unit has one model entry with no count
- **THEN** the loaded unit has 1 model

### Requirement: Weapons are defined once and referred to by name
Every weapon a model carries SHALL be one the same faction file defines by name, or the file is rejected. Why: a weapon's stats live in one place, so rebalancing it changes every model that carries it.

#### Scenario: Shared weapon
- **GIVEN** a faction file that defines "Rifle" with Attacks 2, and two units whose models carry "Rifle"
- **WHEN** the file is loaded
- **THEN** every model in both units has a "Rifle" with Attacks 2

#### Scenario: Misspelled weapon name
- **WHEN** a model in "Line Squad" carries "Rilfe" and the file defines no weapon by that name
- **THEN** the file is rejected with a problem naming "Line Squad", that model entry and "Rilfe"

### Requirement: Weapon names are unique
A faction file SHALL be rejected if it defines two weapons with the same name.

#### Scenario: Weapon defined twice
- **WHEN** a faction file defines "Rifle" twice, once with Power 4 and once with Power 5
- **THEN** the file is rejected with a problem naming "Rifle"

### Requirement: Values must be in range
A faction file SHALL be rejected if any value is out of range: Accuracy, Armor or Ward outside 2+ to 6+; Attacks, Power, Resilience, Damage, Health or a model count below 1; Penetration below 0; or any of them not a whole number. Why: these are the ranges attack resolution accepts, so a loaded army can never cause a rejected attack.

#### Scenario: Accuracy of 1+
- **WHEN** a weapon has Accuracy 1+
- **THEN** the file is rejected with a problem naming that weapon and Accuracy

#### Scenario: Ward of 7+
- **WHEN** a model has Ward 7+
- **THEN** the file is rejected with a problem naming that model entry and Ward

#### Scenario: Model with 0 Health
- **WHEN** a model has Health 0
- **THEN** the file is rejected with a problem naming that model entry and Health

#### Scenario: Count of 0
- **WHEN** a model entry has a count of 0
- **THEN** the file is rejected with a problem naming that model entry and its count

#### Scenario: Negative Penetration
- **WHEN** a weapon has Penetration -1
- **THEN** the file is rejected with a problem naming that weapon and Penetration

#### Scenario: Fractional Power
- **WHEN** a weapon has Power 4.5
- **THEN** the file is rejected with a problem naming that weapon and Power

#### Scenario: Range limits are accepted
- **WHEN** one weapon has Accuracy 2+ and Penetration 0, another has Accuracy 6+, and a model has Armor 6+, Ward 2+ and Health 1
- **THEN** the file loads with those values unchanged

### Requirement: Required values must be present
A faction file SHALL be rejected if it leaves out a required value: the faction's name; a unit's name; a model's Resilience, Armor or Health; or a weapon's Attacks, Accuracy, Power, Penetration or Damage. Why: a silent default (for example Penetration 0) would hide a typo and quietly change the balance.

#### Scenario: Weapon without Penetration
- **WHEN** a weapon gives every value except Penetration
- **THEN** the file is rejected with a problem naming that weapon and Penetration

#### Scenario: Model without Armor
- **WHEN** a model entry gives no Armor
- **THEN** the file is rejected with a problem naming that model entry and Armor

### Requirement: Ward and weapons are optional
A model SHALL load with no Ward or with no weapons when its entry gives none. Why: not every model has a Ward, and some later models (such as a banner bearer) will carry no weapon.

#### Scenario: Model without a Ward
- **WHEN** a model entry gives no Ward
- **THEN** the model loads with no Ward

#### Scenario: Model without weapons
- **WHEN** a model entry carries no weapons
- **THEN** the model loads with no weapons

### Requirement: Unknown fields are rejected
A faction file SHALL be rejected if it contains a field the format does not define. Why: a misspelled stat would otherwise be ignored and the model would load without it.

#### Scenario: Misspelled stat name
- **WHEN** a model entry gives "armour" instead of "armor"
- **THEN** the file is rejected with a problem naming that model entry and "armour"

### Requirement: Armies and units cannot be empty
A faction file SHALL be rejected if its army has no units or any unit has no models.

#### Scenario: Army with no units
- **WHEN** a faction file lists no units
- **THEN** the file is rejected with a problem naming the army

#### Scenario: Unit with no models
- **WHEN** the unit "Line Squad" lists no model entries
- **THEN** the file is rejected with a problem naming "Line Squad"

### Requirement: Every problem is reported with its location
A rejected faction file that is well-formed SHALL report every problem it contains, each naming the file and the unit, model entry, weapon or field where it is. Why: whoever edits the data fixes everything in one pass instead of one problem per attempt.

#### Scenario: Two problems in one file
- **WHEN** a faction file has a weapon with Accuracy 7+ and, in another unit, a model entry with Health 0
- **THEN** the file is rejected with two problems, one naming the weapon and Accuracy and one naming the unit, the model entry and Health

### Requirement: Malformed files
A faction file that is not well-formed (for example an unclosed quote or bracket) SHALL be rejected with one problem naming the file and the line where it stops being readable. Why: past that point the rest of the file can't be read, so no further problems can be found.

#### Scenario: Unclosed quote
- **WHEN** line 7 of a faction file opens a quoted name and never closes it
- **THEN** the file is rejected with one problem naming the file and line 7

### Requirement: A rejected file loads nothing
A faction file with any problem SHALL produce no army, not even its valid units.

#### Scenario: One bad unit among good ones
- **WHEN** a faction file has 3 units and only the third has a problem
- **THEN** loading returns only the problem and no units

### Requirement: A match is set up from two faction files
A match SHALL be set up from one map file, with player A's army from one faction file and player B's army from another, and the same faction file may supply both. Why: mirror matches are fair and are the simplest way to test balance.

#### Scenario: Two different factions
- **GIVEN** map file "Test Field", faction file "Test Faction A" with 2 units and faction file "Test Faction B" with 3 units
- **WHEN** a match is set up with A from the first faction file and B from the second
- **THEN** the match is on "Test Field", player A owns 2 units and player B owns 3, in each file's order

#### Scenario: Mirror match
- **WHEN** a match is set up on "Test Field" with both players using "Test Faction A"
- **THEN** player A owns 2 units and player B owns 2 units with the same stat lines, and all 4 units have different unit ids

### Requirement: Models start at full Health
Every model SHALL start a match at the full Health its stat line gives.

#### Scenario: Leader and troops at start
- **GIVEN** a unit with a leader of Health 3 and 2 troops of Health 1
- **WHEN** a match is set up with that unit
- **THEN** the leader has 3 Health and each trooper has 1 Health

### Requirement: Each model has a base size
Every model entry SHALL give its base diameter in meters, at least 0.1 m and to one decimal place, or the faction file is rejected. Why: base size decides how much room a model takes, so it can't be left to a default.

#### Scenario: Trooper and vehicle bases
- **WHEN** one model entry gives a base of 1.0 m and another a base of 3.5 m
- **THEN** the models load with 1 m and 3.5 m bases

#### Scenario: Missing base
- **WHEN** a model entry gives no base
- **THEN** the file is rejected with a problem naming that model entry and its base

#### Scenario: Base too small or too precise
- **WHEN** one model entry gives a base of 0 and another a base of 1.25
- **THEN** the file is rejected with two problems, each naming its model entry and its base

### Requirement: Each model has a Move
Every model entry SHALL give its Move in meters, at least 0.1 m and to one decimal place, or the faction file is rejected. Why: speed is part of a model's stat line and differs within mixed units.

#### Scenario: Trooper and leader speeds
- **WHEN** one model entry gives Move 6.0 and another Move 7.5
- **THEN** the models load with Move 6 m and 7.5 m

#### Scenario: Missing Move
- **WHEN** a model entry gives no Move
- **THEN** the file is rejected with a problem naming that model entry and Move

#### Scenario: Move of 0 or too precise
- **WHEN** one model entry gives Move 0 and another Move 6.25
- **THEN** the file is rejected with two problems, each naming its model entry and Move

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

### Requirement: Each model has a Height
Every model entry SHALL give its Height in meters, at least 0.1 m and to one decimal place, or the faction file is rejected. Why: Height decides what a model can see over and what hides it, so it can't be left to a default.

#### Scenario: Trooper and walker heights
- **WHEN** one model entry gives Height 2.0 and another Height 4.5
- **THEN** the models load with Height 2 m and 4.5 m

#### Scenario: Missing Height
- **WHEN** a model entry gives no Height
- **THEN** the file is rejected with a problem naming that model entry and its Height

#### Scenario: Height of 0 or too precise
- **WHEN** one model entry gives Height 0 and another Height 2.25
- **THEN** the file is rejected with two problems, each naming its model entry and its Height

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
