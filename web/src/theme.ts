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
} as const;
