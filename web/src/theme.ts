// Colors and styling in one place until a DESIGN.md exists (design.md).

import type { Owner } from './bridge-types';

export const theme = {
  background: 0x1b1e23,
  table: 0x4a5a3f,
  terrain: 0x7a7266,
  objectivePost: 0xe8c547,
  objectiveRing: 0xe8c547,
  owner: { A: 0x3d7fd9, B: 0xd9533d } satisfies Record<Owner, number>,
  /** Emissive tint of the selected model. */
  selectedGlow: 0xffffff,
  /** Emissive tint of the rest of its unit. */
  unitGlow: 0x777777,
  /** The ring at the base of a marked model. */
  selectedRing: 0xffffff,
  unitRing: 0xb0b0b0,
  /** An enemy unit the chosen shot or fight can target. */
  targetRing: 0xff8c1a,
  targetGlow: 0x803c00,
  /** A planned path and end base, and the same when the rules refuse the plan. */
  planned: 0x9be7ff,
  refused: 0xffb020,
} as const;
