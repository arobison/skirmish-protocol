// Where a unit's models would stand if placed around a clicked point
// (spec: match-flow, "Clicking the table previews the unit in formation").
// Only a proposal: the rules check every placement (checkOrder) and may
// refuse it. Everything is in whole tenths of a meter.

import type { Point, Snapshot, Owner } from './bridge-types';

/** Models per row. */
export const ROW_LENGTH = 5;

/** `n / 2`, rounded away from 0, so rounding never brings a model closer to the block center. */
function halfAway(n: number): number {
  return n >= 0 ? Math.ceil(n / 2) : -Math.ceil(-n / 2);
}

/**
 * One position per model, in model order: rows of up to 5, the first row
 * nearest the enemy (`toward` +1 means +y, -1 means -y), each row centered
 * on the click's x and the block centered on its y. Neighbors stand one
 * base apart, edge to edge, side to side and row to row: the widest base
 * in the unit, at most `spread`.
 */
export function formation(at: Point, bases: number[], toward: 1 | -1, spread: number): Point[] {
  const widest = Math.max(0, ...bases);
  const pitch = widest + Math.min(widest, spread);
  const rows = Math.ceil(bases.length / ROW_LENGTH);
  return bases.map((_, i) => {
    const row = Math.floor(i / ROW_LENGTH);
    const inRow = Math.min(ROW_LENGTH, bases.length - row * ROW_LENGTH);
    const col = i % ROW_LENGTH;
    return {
      x: at.x + halfAway((2 * col - (inRow - 1)) * pitch),
      y: at.y + toward * halfAway((rows - 1 - 2 * row) * pitch),
    };
  });
}

/** Which way is toward the enemy for `owner`: from their zone to the other zone. */
export function towardEnemy(snapshot: Snapshot, owner: Owner): 1 | -1 {
  const mid = (o: Owner) => {
    const z = snapshot.zones.find((v) => v.owner === o);
    return z ? z.min.y + z.max.y : 0;
  };
  return mid(owner) <= mid(owner === 'A' ? 'B' : 'A') ? 1 : -1;
}

/** The formation for one of `snapshot`'s units, around `at`. */
export function unitFormation(snapshot: Snapshot, unit: number, at: Point): Point[] {
  const owner = snapshot.units.find((u) => u.id === unit)?.owner ?? 'A';
  const bases = snapshot.models.filter((m) => m.unit === unit).sort((a, b) => a.index - b.index).map((m) => m.base);
  return formation(at, bases, towardEnemy(snapshot, owner), snapshot.spreadDistance);
}
