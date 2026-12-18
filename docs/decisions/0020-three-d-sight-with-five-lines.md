# 0020. Decide sight in 3D along five lines, with exact integer geometry

- Status: Proposed
- Date: 2026-12-18
- Decided by: Austin (full 3D, five sight points, all models block, terrain-only cover chosen in explore on 2026-12-18; merging the `add-line-of-sight` spec PR accepts it, per ADR 0008)
- Source: `add-line-of-sight` design.md
- Enforced by: `scripts/fitness/rules-crate-purity.sh` (no floats in the rules crate); review

## Context

Shooting, hit allocation and cover all depend on what one model can see of another. The game is shown in 3D, models have different sizes, and terrain has height. The server and browser must agree on every answer (ADR 0006), and rules math is integer-only (ADR 0004, 0016).

## Decision

- Sight is 3D. Terrain pieces are convex outlines raised straight up (prisms). Models are upright cylinders: base by Height, standing at their elevation.
- A sight check draws five lines from the shooter's eye (top center) to the target's head, chest and three base points. A target is visible if any line is clear.
- A line is blocked only by passing strictly inside a solid; touching is clear. Every model blocks except those in the shooter's unit; only terrain gives cover.
- All tests are exact: rationals with integer numerators and denominators, no floats, no epsilon. The only rounding is each base point's coordinates, to the nearest tenth of a meter, ties away from the base center.
- Every later rule that needs sight (shooting, allocation, abilities) uses this one query; none adds its own.

## Alternatives considered

- **2.5D sight in plan view:** cheaper and simpler, but tall models couldn't see over low walls, which the 3D view would contradict.
- **Floats with tolerances:** can differ between platforms and break replays.
- **More points or exact visible area:** costlier, harder to show the player why, and more edge cases.
- **Non-convex terrain:** fewer pieces per map, but clipping gets harder; maps build L-shapes from convex pieces.

## Consequences

- Sight answers are exact and replayable, and the UI can draw the five lines.
- Map authors must split non-convex terrain. Overhangs, bridges and see-through terrain need a later ADR.
- Cost grows with pieces times models; revisit if a large map passes the 1 ms budget.
