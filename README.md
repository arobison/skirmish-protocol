# Skirmish Protocol

A turn-based tabletop tactical battle game: two players field squads of units on a grid-free battlefield, then take turns moving, shooting and fighting in close combat, with dice deciding the outcome. Think miniatures wargaming, played on a screen.

Everything here is original: the setting, factions, units and rules are our own, not taken from any existing game.

> Working title. The name, setting and tech stack are all still open.

## Game concept (early)

- **Turn-based, two players.** Players alternate turns (or activations); each turn has phases such as move, shoot and assault.
- **Squads and units.** Armies are built from units with stats like movement, armor, weapon range and damage, under a points budget.
- **Tactical terrain.** Cover, line of sight and objectives matter as much as raw firepower.
- **Dice-driven resolution.** Attacks resolve through hit, wound and save rolls, so positioning shifts the odds rather than guaranteeing results.
- **Scenarios.** Missions with objectives and a fixed number of rounds decide the winner.

None of this is final. Each rule will be written as an OpenSpec spec before it is built.

## How this repo is built: spec-driven development

This project is an experiment in spec-driven development (SDD) with [OpenSpec](https://github.com/Fission-AI/OpenSpec). The rule is simple: no feature is built until a spec for it exists and has been reviewed.

The loop for each change:

1. **Propose.** Describe the change and generate a proposal, design, spec deltas and a task list under `openspec/changes/<change-name>/`.
2. **Review.** Read and adjust the proposal and specs until they say exactly what should be built.
3. **Apply.** Implement the tasks against the spec.
4. **Archive.** Merge the change's spec deltas into `openspec/specs/`, which becomes the source of truth for how the game works.

### Layout

| Path | What it holds |
| --- | --- |
| `openspec/specs/` | The current, agreed behavior of the game |
| `openspec/changes/` | Proposed changes in progress |
| `openspec/changes/archive/` | Completed changes |
| `openspec/config.yaml` | OpenSpec settings and project-wide constraints |
| `.agents/skills/`, `.claude/skills/` | OpenSpec agent skills (propose, apply, archive, explore and more) |

### Getting started

```sh
npm install -g @fission-ai/openspec   # the skills call the openspec CLI
openspec list                         # see changes in progress
openspec list --specs                 # see the current specs
```

In Claude Code, start a change with `/openspec-propose "your idea"`, then `/openspec-apply-change` and `/openspec-archive-change`.

## Status

Repository and OpenSpec set up. No tech stack chosen and no specs written yet.
