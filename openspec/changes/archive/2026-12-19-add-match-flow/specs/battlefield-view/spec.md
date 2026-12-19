# Spec Delta

## REMOVED Requirements

### Requirement: The page starts a match from the starter files
**Reason**: It was a stand-in until players could deploy by hand. Players now pick factions and place their own units ("Setup before any roll" and the deployment requirements in `match-flow`).
**Migration**: The page still loads the starter map and both starter faction files when it opens, so "A rejected file shows its problems" is unchanged. Tests for "Both armies on the table" and "Same layout every time" are removed with the auto-placement; client tests that need units on the table deploy them through placements.
