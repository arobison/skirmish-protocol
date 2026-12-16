# Roadmap

- Owner: Austin
- Last updated: 2026-12-15

The planned order of changes to reach the first playable release described in `docs/vision.md`. Explore sessions start from the next item here. This is an order, not a schedule: reorder it when playtesting or a change's explore session shows a better path, and note why.

Each row is one OpenSpec change unless marked as a spike. A spike lives on a `spike/` branch, answers one question, and is never merged; its result becomes an ADR or a change.

| # | Change | Intent in one sentence | Pillar | Needs |
| --- | --- | --- | --- | --- |
| 0 | `add-attack-resolution` | Resolve an attack from hit roll to damage. | 2, 3, 4 | In progress: PR #2 |
| 1 | `add-turn-sequence` | Play a match as rounds of alternating unit activations. | 1, 5 | 0 |
| 2 | `add-army-data` | Load two factions' units and weapons from data files. | 3 | 0 |
| 3 | spike: battlefield view | Pick the renderer and UI stack (Rust `wgpu` or TypeScript calling WebAssembly) by drawing one map with units. Result: an ADR. | 3 | none, can run now |
| 4 | `add-movement` | Move a unit across the battlefield within its move distance. Includes the integer distance unit (ADR 0004). | 1, 2 | 1, 2 |
| 5 | `add-line-of-sight` | Decide what a unit can see, and when a target is in cover or the attacker is on high ground. | 2 | 4 |
| 6 | `add-shooting` | Let an activated unit shoot a visible target in range, using attack resolution. | 1, 2 | 0, 5 |
| 7 | `add-close-combat` | Let a unit charge into contact and fight. | 1, 2 | 4, 0 |
| 8 | spike: netcode transport | Pick the server runtime and browser transport for online play. Result: an ADR. | 4 | none, can run now |
| 9 | `add-online-match` | Two players join a match by link and play it on the server, which holds the seed. | 4 | 1, 8 |
| 10 | `add-objectives` | Score objectives and end the match after a set number of rounds, with a winner. | 5 | 1, 4 |
| 11 | `add-battlefield-ui` | Show the board, the odds before each action, and the roll log. | 3 | 3, 6, 7 |
| 12 | `add-ai-opponent` | Let a player start a match against a simple AI that plays by the same rules and sees only what a player sees. | 3 | 1, 6, 7, 10 |

The AI comes last because it needs every action it can choose from. A throwaway AI that picks random legal actions is worth building alongside `add-turn-sequence` as a test tool; it is a design.md detail of that change, not a feature.

After 12 the first playable is ready for playtests. Playtests decide unit counts per side, match length tuning, and the next rows.

## Not yet placed

- Army collection and unlocks (paid unlocks are cosmetic only, see `docs/vision.md`).
- Weapon special rules, rerolls and units with mixed stat lines (out of scope in `add-attack-resolution`).
