// Formatting only: the page never works out a rules value (ADR 0025).

/** Tenths of a meter as meters for drawing. */
export function meters(tenths: number): number {
  return tenths / 10;
}

/** Tenths of a meter as text: 62 -> "6.2 m", 60 -> "6 m". */
export function metersText(tenths: number): string {
  return `${meters(tenths)} m`;
}

/** A target number as text: 3 -> "3+". */
export function targetText(n: number): string {
  return `${n}+`;
}

/** A player as text: "A" -> "Player A". */
export function playerText(owner: 'A' | 'B'): string {
  return `Player ${owner}`;
}

/** A stable key for a model: its unit id and place in the unit. */
export function modelKey(model: { unit: number; index: number }): string {
  return `${model.unit}:${model.index}`;
}
