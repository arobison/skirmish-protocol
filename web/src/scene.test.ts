import { Box3, type BufferGeometry, Vector3 } from 'three/webgpu';
import { describe, expect, test } from 'vitest';
import { buildBattlefield } from './scene';
import { pickModel } from './picking';
import { cameraAt, model, snapshot, squad, unit } from './test-fixtures';
import { theme } from './theme';

/** Every distinct ground-plane point (rules x, y) of a geometry, rounded. */
function outline(geometry: BufferGeometry): string[] {
  const pos = geometry.getAttribute('position');
  const points = new Set<string>();
  for (let i = 0; i < pos.count; i++) {
    points.add(`${+pos.getX(i).toFixed(3)},${+(-pos.getZ(i)).toFixed(3)}`);
  }
  return [...points].sort();
}

function box(object: Parameters<Box3['setFromObject']>[0]): Box3 {
  return new Box3().setFromObject(object);
}

function expectBox(b: Box3, min: [number, number, number], max: [number, number, number]) {
  expect(b.min.x).toBeCloseTo(min[0]);
  expect(b.min.y).toBeCloseTo(min[1]);
  expect(b.min.z).toBeCloseTo(min[2]);
  expect(b.max.x).toBeCloseTo(max[0]);
  expect(b.max.y).toBeCloseTo(max[1]);
  expect(b.max.z).toBeCloseTo(max[2]);
}

describe('table, terrain and objectives', () => {
  // Scenario: Table for a 60 by 44 map
  test('table for a 60 by 44 map', () => {
    const view = buildBattlefield(snapshot({ width: 600, depth: 440 }));
    const b = box(view.table);
    // Rules (x, y) is three.js (x, -y): x 0 to 60, y 0 to 44, top at ground level.
    expect(b.min.x).toBeCloseTo(0);
    expect(b.max.x).toBeCloseTo(60);
    expect(-b.max.z).toBeCloseTo(0);
    expect(-b.min.z).toBeCloseTo(44);
    expect(b.max.y).toBeCloseTo(0);
  });

  // Scenario: Ruin drawn as a block
  test('ruin drawn as a block', () => {
    const corners = [
      { x: 190, y: 50 },
      { x: 210, y: 50 },
      { x: 210, y: 150 },
      { x: 190, y: 150 },
    ];
    const view = buildBattlefield(snapshot({ terrain: [{ name: 'Ruin', corners, height: 30 }] }));
    expect(view.terrain).toHaveLength(1);
    const ruin = view.terrain[0]!;
    expect(ruin.userData.name).toBe('Ruin');
    expectBox(box(ruin), [19, 0, -15], [21, 3, -5]);
    // Exactly that outline: its only corners are the four given.
    expect(outline(ruin.geometry)).toEqual(['19,15', '19,5', '21,15', '21,5']);
  });

  // Scenario: Triangle drawn as a block
  test('triangle drawn as a block', () => {
    const corners = [
      { x: 300, y: 200 },
      { x: 340, y: 200 },
      { x: 320, y: 240 },
    ];
    const view = buildBattlefield(snapshot({ terrain: [{ name: 'Rubble', corners, height: 5 }] }));
    const piece = view.terrain[0]!;
    expect(outline(piece.geometry)).toEqual(['30,20', '32,24', '34,20']);
    expectBox(box(piece), [30, 0, -24], [34, 0.5, -20]);
  });

  // Scenario: Map with no terrain drawn
  test('map with no terrain drawn', () => {
    const { unit: u, models } = squad(0, 'Line Squad', 'A', 2, 50);
    const view = buildBattlefield(
      snapshot({
        objectives: [{ name: 'Center', at: { x: 300, y: 220 }, controlRange: 30 }],
        units: [u],
        models,
      }),
    );
    expect(view.terrain).toHaveLength(0);
    const kinds = new Set(view.root.children.map((c) => c.userData.kind as string));
    expect([...kinds].sort()).toEqual(['model', 'model-ring', 'objective', 'objective-ring', 'table']);
  });

  // Scenario: Center objective ring
  test('center objective ring', () => {
    const view = buildBattlefield(
      snapshot({ objectives: [{ name: 'Center', at: { x: 300, y: 220 }, controlRange: 30 }] }),
    );
    const [center] = view.objectives;
    expect(center!.name).toBe('Center');
    const post = box(center!.post);
    expect((post.min.x + post.max.x) / 2).toBeCloseTo(30);
    expect(-(post.min.z + post.max.z) / 2).toBeCloseTo(22);
    expect(post.min.y).toBeCloseTo(0);

    // The ring lies on the ground around (30, 22), 3 m out.
    const ring = center!.ring;
    ring.updateMatrixWorld(true);
    const pos = ring.geometry.getAttribute('position');
    const radii: number[] = [];
    for (let i = 0; i < pos.count; i++) {
      const p = new Vector3(pos.getX(i), pos.getY(i), pos.getZ(i)).applyMatrix4(ring.matrixWorld);
      expect(p.y).toBeCloseTo(0, 1);
      radii.push(Math.hypot(p.x - 30, -p.z - 22));
    }
    const mean = radii.reduce((a, b) => a + b, 0) / radii.length;
    expect(mean).toBeCloseTo(3, 5);
    expect(Math.min(...radii)).toBeGreaterThan(2.9);
    expect(Math.max(...radii)).toBeLessThan(3.1);
  });
});

describe('models', () => {
  // Scenario: Model on the ground
  test('model on the ground', () => {
    const view = buildBattlefield(
      snapshot({
        units: [unit(0, 'Scout', 'A')],
        models: [model(0, 0, { at: { x: 123, y: 47 }, base: 10, height: 20, elevation: 0 })],
      }),
    );
    const drawn = view.models.get('0:0')!;
    expectBox(box(drawn.mesh), [11.8, 0, -5.2], [12.8, 2, -4.2]);
  });

  // Scenario: Model on a terrain piece
  test('model on a terrain piece', () => {
    const view = buildBattlefield(
      snapshot({
        terrain: [
          {
            name: 'Ruin',
            corners: [
              { x: 190, y: 50 },
              { x: 210, y: 50 },
              { x: 210, y: 150 },
              { x: 190, y: 150 },
            ],
            height: 30,
          },
        ],
        units: [unit(0, 'Scout', 'A')],
        models: [model(0, 0, { at: { x: 200, y: 100 }, base: 10, height: 20, elevation: 30 })],
      }),
    );
    const b = box(view.models.get('0:0')!.mesh);
    expect(b.min.y).toBeCloseTo(3);
    expect(b.max.y).toBeCloseTo(5);
  });

  // Scenario: Two armies
  test('two armies', () => {
    const a = squad(0, 'Line Squad', 'A', 3, 50);
    const b = squad(1, 'Raiders', 'B', 3, 390);
    const view = buildBattlefield(snapshot({ units: [a.unit, b.unit], models: [...a.models, ...b.models] }));
    const colors = (id: number) =>
      new Set([...view.models.values()].filter((m) => m.unit === id).map((m) => m.mesh.material.color.getHex()));
    expect(colors(0).size).toBe(1);
    expect(colors(1).size).toBe(1);
    expect([...colors(0)][0]).not.toBe([...colors(1)][0]);
    expect([...colors(0)][0]).toBe(theme.owner.A);
  });

  // Scenario: Unit with losses
  test('unit with losses', () => {
    const s = squad(0, 'Line Squad', 'A', 5, 50, 2);
    const view = buildBattlefield(snapshot({ units: [s.unit], models: s.models }));
    expect([...view.models.values()].filter((m) => m.unit === 0)).toHaveLength(3);
  });

  // Scenario: Whole unit destroyed
  test('whole unit destroyed', () => {
    const gone = squad(0, 'Line Squad', 'A', 3, 50, 3);
    const other = squad(1, 'Raiders', 'B', 1, 390);
    const view = buildBattlefield(
      snapshot({ units: [gone.unit, other.unit], models: [...gone.models, ...other.models] }),
    );
    expect([...view.models.values()].filter((m) => m.unit === 0)).toHaveLength(0);
    // Looking straight down where the unit stood, a click finds no model.
    for (const m of gone.models) {
      const at = { x: m.at!.x / 10, y: m.at!.y / 10 };
      const camera = cameraAt({ x: at.x, y: at.y - 0.01, height: 20 }, { ...at, height: 0 });
      expect(pickModel(view, camera, { x: 0, y: 0 })).toBeNull();
    }
    // The same click on a surviving model finds it.
    const alive = { x: other.models[0]!.at!.x / 10, y: other.models[0]!.at!.y / 10 };
    const camera = cameraAt({ x: alive.x, y: alive.y - 0.01, height: 20 }, { ...alive, height: 0 });
    expect(pickModel(view, camera, { x: 0, y: 0 })).toBe('1:0');
  });
});
