# 0006. The server is authoritative and holds the dice seed

- Status: Accepted
- Date: 2026-12-15
- Decided by: Austin
- Source: `add-attack-resolution` design.md, Risks (PR #2)
- Enforced by: not yet; the online match change adds a check

## Context

A client that knows the seed can predict every future roll and choose actions to exploit it. Online play needs one side whose result counts when the two disagree.

## Decision

- In online play the server runs the rules and its results are final. Clients may predict, but they show the server's result when it arrives.
- The server holds the seed and sends only results, never the seed, while a game is in progress. It may reveal the seed after the game ends, for replays.
- Nothing in the rules or dice design may assume the client knows the seed.

## Alternatives considered

- **Peer-to-peer with a shared seed:** rejected; either player can predict rolls.
- **Commit-reveal seed per roll between peers:** rejected for now; more protocol for a two-player game that has a server anyway.

## Consequences

Online play needs a server from the first online match. Local hotseat play can still run the rules in the browser alone.
