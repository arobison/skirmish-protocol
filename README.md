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

1. **Explore** (`/openspec-explore`). Map the problem and the codebase before committing to an approach.
2. **Propose** (`/openspec-propose`). Draft `proposal.md`, `specs/`, `design.md` and `tasks.md` under `openspec/changes/<change-name>/`, then review and adjust them until they say exactly what should be built.
3. **Apply** (`/openspec-apply-change`). Implement the tasks against the spec.
4. **Verify** (`/openspec-verify-change`). Check that the implementation matches the spec.
5. **Archive** (`/openspec-archive-change`). Merge the change's spec deltas into `openspec/specs/`, which becomes the source of truth for how the game works.

### Layout

| Path | What it holds |
| --- | --- |
| `openspec/specs/` | The current, agreed behavior of the game |
| `openspec/changes/` | Proposed changes in progress |
| `openspec/changes/archive/` | Completed changes |
| `docs/vision.md` | What the game is for and its design pillars |
| `docs/decisions/` | Architecture decision records (ADRs): decisions every later change must follow |
| `scripts/fitness/` | CI checks that enforce ADRs (run by `.github/workflows/fitness.yml`) |
| `openspec/config.yaml` | OpenSpec settings and project-wide constraints, game glossary and artifact rules |
| `AGENTS.md` | How to write and review specs, with sources (`CLAUDE.md` imports it) |
| `.agents/skills/`, `.claude/skills/` | OpenSpec agent skills: explore, propose, apply, verify, archive, plus update-change and sync-specs |

### Getting started

```sh
npm install -g @fission-ai/openspec   # the skills call the openspec CLI
openspec list                         # see changes in progress
openspec list --specs                 # see the current specs
```

In Claude Code, run the loop above: `/openspec-explore`, `/openspec-propose "your idea"`, `/openspec-apply-change`, `/openspec-verify-change`, `/openspec-archive-change`.

The verify workflow is not in OpenSpec's default `core` profile. If you re-run `openspec init` or `openspec update` on a new machine, first run `openspec config set profile custom` and `openspec config set workflows '["propose","explore","apply","verify","update","sync","archive"]'`, or it will drop the verify skill.

## Status

Repository and OpenSpec set up. Stack: Rust, compiled to WebAssembly for the browser, with WebGPU rendering and online multiplayer. First change, `add-attack-resolution` (dice and attack resolution), is built and archived in `openspec/specs/`. The ranked backlog lives in GitHub issues: see the [first playable milestone](https://github.com/arobison/skirmish-protocol/issues/21). Next: `add-turn-sequence` (#7).
