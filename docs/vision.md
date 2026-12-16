# Vision

- Owner: Austin
- Last updated: 2026-12-15
- Status: Draft. Expect it to change as playtesting finds the fun.

This document says what the game is for. It is not a spec: nothing here is checked by tests. Specs, designs and the backlog in GitHub issues are checked against it. Read it before proposing a change (see `AGENTS.md`).

## Pitch

A turn-based tactical wargame that plays like a tabletop miniatures battle on a screen. Two players command small armies on an open battlefield and take turns activating one unit at a time. There is time to think, positioning decides the odds, and the game does the bookkeeping that makes tabletop games slow to learn.

Why it should exist: real-time strategy games in this genre trade the tabletop's slow, deliberate tactics for speed and clicking. This game keeps the tabletop's pace and depth and removes its rulebook overhead.

The setting is a grim, far-future war. Every name, faction, unit, piece of lore and rules text is original (see `openspec/config.yaml`).

## Who it's for

- **Tabletop wargame players** who want the feel of a tabletop battle without the setup, measuring and rules lookups.
- **Newcomers** who like tactics games but bounce off thick rulebooks. The game applies the rules, shows the odds and explains every result.

When the two pull in different directions, pick whichever makes the match more fun. In practice: **keep depth in the decisions and remove it from the bookkeeping.** A rule that only adds steps for the player to track should be automated or cut. A rule that adds a real tactical choice is worth teaching.

## Design pillars

Every proposal names the pillar it serves. A change that works against a pillar needs the owner's sign-off before it is proposed.

1. **Every activation is a real choice.** When a player activates a unit, at least two reasonable options should exist. Alternating activation exists to serve this pillar: both players decide all the time, and nobody waits through a whole enemy turn.
2. **Position shifts the odds; dice never decide alone.** Cover, high ground, range and angles change the numbers in visible ways. A good position should beat a lucky roll more often than not over a match.
3. **Learn it in one match.** The game applies every rule, shows the chance of success before a player commits, and logs why each roll did what it did. A new player should finish their first match knowing why they won or lost.
4. **Fair online play.** The server decides every outcome and holds the dice seed (ADR 0006). Every match can be replayed exactly from its seed and its orders (ADR 0005).
5. **A match fits in one sitting.** Target 40 to 60 minutes for a standard match, including thinking time.

## What sets it apart

- **Alternating unit activations** rather than whole-army turns.
- More to find through playtesting. Add entries here as they are found, and say which pillar each one serves.

The core attack roll (hit, harm, save, damage on d6) is deliberately familiar (ADR 0007). Differences go elsewhere.

## Monetization

Army collection and unlocks are wanted later, possibly with microtransactions. **Paid unlocks are cosmetic only and never change power.** Why: anything that buys power breaks pillar 4 (fair online play).

## Non-goals (for now)

- **Single-player campaign.** Out for now.
- **Real-time play.** Out permanently. This is a turn-based game.
- **Native mobile clients.** Design for a desktop browser window. Revisit if the UX works and would fit a phone or tablet.
- **More than two players.** First playable is 1v1. Larger games may come later, but nothing before then is designed around them.

## First playable

The first release worth playtesting with other people:

- Online 1v1 from day one, server-authoritative (ADR 0006).
- An AI opponent (1vAI), so players can practice alone and developers can playtest without a second person. It plays through the same rules and sees only what a player would see: no seed, no hidden information. A simple, readable opponent is enough at first; a strong one is not a first-playable goal.
- Two factions and one map.
- Alternating unit activations over a fixed number of rounds.
- Movement, shooting, close combat and objectives, enough to win or lose a match.
- A match lasts 40 to 60 minutes.

Unit counts per side are not decided. Find them by playtesting against pillars 1 and 5.

## Open questions

- **Earned (non-paid) unlocks.** Can progression unlock units or wargear that change power, or only options of equal strength? Decide before the first change that touches army building.
- **Unit count per side**, to be found in playtests.
- **Setting details:** faction names and themes.
