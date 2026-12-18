// @vitest-environment happy-dom
import type { PerspectiveCamera } from 'three/webgpu';
import { describe, expect, test } from 'vitest';
import type { Snapshot } from './bridge-types';
import { applyOrbit } from './camera';
import { PRIMARY, ViewController } from './controller';
import { renderPanel } from './panel';
import { pickModel } from './picking';
import { type BattlefieldView, buildBattlefield, markSelection, toWorld } from './scene';
import { cameraAt, model, snapshot, squad, unit } from './test-fixtures';

const SCREEN = { width: 800, height: 600 };

/** Where a rules point (meters) at a height lands on the fake screen, in pixels. */
function pixel(camera: PerspectiveCamera, x: number, y: number, height: number) {
  const p = toWorld(x, y, height).project(camera);
  return { x: ((p.x + 1) / 2) * SCREEN.width, y: ((1 - p.y) / 2) * SCREEN.height };
}

/** A pick function over the fake screen. */
function picker(view: BattlefieldView, camera: PerspectiveCamera) {
  return (x: number, y: number) =>
    pickModel(view, camera, { x: (x / SCREEN.width) * 2 - 1, y: 1 - (y / SCREEN.height) * 2 });
}

/** A page with a camera looking down at the table and a live panel. */
function page(s: Snapshot) {
  const view = buildBattlefield(s);
  const camera = cameraAt({ x: 30, y: 0, height: 40 }, { x: 30, y: 22, height: 0 });
  camera.aspect = SCREEN.width / SCREEN.height;
  const panel = document.createElement('aside');
  panel.hidden = true;
  const controller = new ViewController({
    table: { width: s.width / 10, depth: s.depth / 10 },
    camera,
    pick: (x, y) => picker(view, camera)(x, y),
    onSelect: (key) => {
      markSelection(view, key);
      renderPanel(panel, s, key);
    },
  });
  // Look at the middle of the table from player A's side.
  controller.orbit = { target: { x: 30, y: 22 }, distance: 45, elevation: 50, azimuth: 0 };
  applyOrbit(camera, controller.orbit);
  /** The pixel at the middle of a model's cylinder. */
  const at = (key: string) => {
    const m = s.models.find((v) => `${v.unit}:${v.index}` === key)!;
    return pixel(camera, m.at!.x / 10, m.at!.y / 10, (m.elevation + m.height / 2) / 10);
  };
  const click = (p: { x: number; y: number }, slip = 0) => {
    controller.pointerDown(PRIMARY, p.x, p.y);
    controller.pointerMove(p.x + slip, p.y);
    controller.pointerUp(p.x + slip, p.y);
  };
  return { view, camera, panel, controller, at, click };
}

function twoUnits(): Snapshot {
  const a = squad(0, 'Line Squad', 'A', 5, 100);
  const b = squad(1, 'Raiders', 'B', 3, 300);
  return snapshot({ units: [a.unit, b.unit], models: [...a.models, ...b.models] });
}

describe('clicking a model', () => {
  // Scenario: Pick an enemy model
  test('pick an enemy model', () => {
    const p = page(twoUnits());
    p.click(p.at('1:1'));
    expect(p.controller.selected).toBe('1:1');
  });

  // Scenario: Two models under the pointer
  test('two models under the pointer', () => {
    // From (30, 2) at 1 m up, looking along y: one model 10 m away, one 20 m.
    const s = snapshot({
      units: [unit(0, 'Near', 'A'), unit(1, 'Far', 'B')],
      models: [model(0, 0, { at: { x: 300, y: 120 } }), model(1, 0, { at: { x: 300, y: 220 } })],
    });
    const view = buildBattlefield(s);
    const camera = cameraAt({ x: 30, y: 2, height: 1 }, { x: 30, y: 22, height: 1 });
    expect(camera.position.distanceTo(toWorld(30, 12, 1))).toBeCloseTo(10);
    expect(camera.position.distanceTo(toWorld(30, 22, 1))).toBeCloseTo(20);
    expect(pickModel(view, camera, { x: 0, y: 0 })).toBe('0:0');
  });

  // Scenario: Model behind terrain
  test('model behind terrain', () => {
    const wall = {
      name: 'Wall',
      corners: [
        { x: 280, y: 100 },
        { x: 320, y: 100 },
        { x: 320, y: 120 },
        { x: 280, y: 120 },
      ],
      height: 30,
    };
    const s = snapshot({
      terrain: [wall],
      units: [unit(0, 'Hidden', 'B')],
      models: [model(0, 0, { at: { x: 300, y: 200 } })],
    });
    const view = buildBattlefield(s);
    const camera = cameraAt({ x: 30, y: 2, height: 1 }, { x: 30, y: 20, height: 1 });
    // The pointer is on the terrain piece, with the model right behind it.
    expect(pickModel(view, camera, { x: 0, y: 0 })).toBeNull();
    // Without the wall the same click would pick it.
    const open = buildBattlefield({ ...s, terrain: [] });
    expect(pickModel(open, camera, { x: 0, y: 0 })).toBe('0:0');
  });
});

describe('a drag never selects', () => {
  // Scenario: Orbit from a model
  test('orbit from a model', () => {
    const p = page(twoUnits());
    p.click(p.at('0:0'));
    expect(p.controller.selected).toBe('0:0');
    const azimuth = p.controller.orbit.azimuth;
    p.click(p.at('0:3'), 40);
    expect(p.controller.selected).toBe('0:0');
    expect(p.controller.orbit.azimuth).not.toBe(azimuth);
  });

  // Scenario: Small slip
  test('small slip', () => {
    const p = page(twoUnits());
    expect(p.controller.selected).toBeNull();
    const azimuth = p.controller.orbit.azimuth;
    p.click(p.at('1:0'), 3);
    expect(p.controller.selected).toBe('1:0');
    expect(p.controller.orbit.azimuth).toBe(azimuth);
  });
});

describe('clearing the selection', () => {
  // Scenario: Click the table
  test('click the table', () => {
    const p = page(twoUnits());
    p.click(p.at('0:2'));
    expect(p.panel.hidden).toBe(false);
    p.click(pixel(p.camera, 50, 22, 0));
    expect(p.controller.selected).toBeNull();
    expect(p.panel.hidden).toBe(true);
  });

  test('clicking a terrain piece or empty space clears it too', () => {
    const s = twoUnits();
    s.terrain = [
      {
        name: 'Block',
        corners: [
          { x: 400, y: 150 },
          { x: 450, y: 150 },
          { x: 450, y: 200 },
          { x: 400, y: 200 },
        ],
        height: 20,
      },
    ];
    const p = page(s);
    p.click(p.at('0:2'));
    p.click(pixel(p.camera, 42.5, 17.5, 2));
    expect(p.controller.selected).toBeNull();
    p.click(p.at('0:2'));
    p.click({ x: 400, y: 2 }); // the sky above the far edge
    expect(p.controller.selected).toBeNull();
  });

  // Scenario: Escape
  test('escape', () => {
    const p = page(twoUnits());
    p.click(p.at('0:2'));
    p.controller.key('Escape');
    expect(p.controller.selected).toBeNull();
    expect(p.panel.hidden).toBe(true);
  });
});

describe('highlight', () => {
  // Scenario: Squad member selected
  test('squad member selected', () => {
    const p = page(twoUnits());
    p.click(p.at('0:1'));
    const marks = [...p.view.models.values()].map((m) => [m.key, m.mark]);
    expect(marks).toEqual([
      ['0:0', 'unit'],
      ['0:1', 'selected'],
      ['0:2', 'unit'],
      ['0:3', 'unit'],
      ['0:4', 'unit'],
      ['1:0', 'none'],
      ['1:1', 'none'],
      ['1:2', 'none'],
    ]);
    const selected = p.view.models.get('0:1')!;
    expect(selected.ring.visible).toBe(true);
    expect(p.view.models.get('1:0')!.ring.visible).toBe(false);
    p.controller.key('Escape');
    expect([...p.view.models.values()].every((m) => m.mark === 'none' && !m.ring.visible)).toBe(true);
  });
});
