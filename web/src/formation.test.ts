// Formation math (spec: match-flow, "Clicking the table previews the unit
// in formation"). Positions are tenths of a meter.

import { describe, expect, test } from 'vitest';
import { formation, towardEnemy, unitFormation } from './formation';
import { model, snapshot, unit } from './test-fixtures';

const ONE_METER = 10;
const SPREAD = 20;
const bases = (n: number, base = ONE_METER) => Array.from({ length: n }, () => base);
const pts = (list: [number, number][]) => list.map(([x, y]) => ({ x: x * 10, y: y * 10 }));

describe('formation', () => {
  // Scenario: Five-model row
  test('five-model row', () => {
    expect(formation({ x: 300, y: 50 }, bases(5), 1, SPREAD)).toEqual(
      pts([
        [26, 5],
        [28, 5],
        [30, 5],
        [32, 5],
        [34, 5],
      ]),
    );
  });

  // Scenario: Seven models make two rows
  test('seven models make two rows', () => {
    const at = formation({ x: 300, y: 50 }, bases(7), 1, SPREAD);
    expect(at.slice(0, 5)).toEqual(
      pts([
        [26, 6],
        [28, 6],
        [30, 6],
        [32, 6],
        [34, 6],
      ]),
    );
    expect(at.slice(5)).toEqual(
      pts([
        [29, 4],
        [31, 4],
      ]),
    );
  });

  // Scenario: Player B's front row faces south
  test("player B's front row faces south", () => {
    const at = formation({ x: 300, y: 390 }, bases(7), -1, SPREAD);
    expect(at.slice(0, 5).every((p) => p.y === 380)).toBe(true);
    expect(at.slice(5).every((p) => p.y === 400)).toBe(true);
  });

  test('the gap is the widest base, at most the spread distance', () => {
    // 3 m bases: centers 3 m + 2 m apart, not 6 m.
    expect(formation({ x: 300, y: 50 }, bases(2, 30), 1, SPREAD)).toEqual([
      { x: 275, y: 50 },
      { x: 325, y: 50 },
    ]);
    // Mixed bases use the widest.
    expect(formation({ x: 300, y: 50 }, [10, 16], 1, SPREAD).map((p) => p.x)).toEqual([284, 316]);
  });

  test('half tenths round away from the block center', () => {
    // Pitch 25: two models sit 12.5 from the center, rounded to 13.
    expect(formation({ x: 300, y: 50 }, [12, 13], 1, SPREAD).map((p) => p.x)).toEqual([287, 313]);
  });

  test('a one-model unit stands on the click', () => {
    expect(formation({ x: 130, y: 60 }, bases(1), 1, SPREAD)).toEqual([{ x: 130, y: 60 }]);
  });

  test("toward the enemy comes from the snapshot's zones", () => {
    const s = snapshot();
    expect(towardEnemy(s, 'A')).toBe(1);
    expect(towardEnemy(s, 'B')).toBe(-1);
    const flipped = snapshot({ zones: s.zones.map((z) => ({ ...z, owner: z.owner === 'A' ? 'B' : 'A' })) });
    expect(towardEnemy(flipped, 'A')).toBe(-1);
  });

  test("a unit's formation uses its models' bases and the snapshot's spread distance", () => {
    const s = snapshot({
      units: [unit(0, 'Line', 'B', { startingModels: 2 })],
      models: [model(0, 0, { base: 10 }), model(0, 1, { base: 10 })],
      spreadDistance: 5,
    });
    // Gap capped at 0.5 m: centers 1.5 m apart, 0.75 m each side rounded out.
    expect(unitFormation(s, 0, { x: 300, y: 390 })).toEqual([
      { x: 292, y: 390 },
      { x: 308, y: 390 },
    ]);
  });
});
