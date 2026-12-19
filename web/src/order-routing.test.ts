// @vitest-environment happy-dom
// Scenarios of order-input and battlefield-view where clicks and keys go
// through the view controller and picking while an order is planned.

import type { PerspectiveCamera } from 'three/webgpu';
import { describe, expect, test } from 'vitest';
import type { Snapshot } from './bridge-types';
import { applyOrbit } from './camera';
import { PRIMARY, ViewController } from './controller';
import { OrderInput } from './orders';
import { pickModel, pickPoint } from './picking';
import { type BattlefieldView, buildBattlefield, drawPlan, markSelection, toWorld } from './scene';
import { MatchStore } from './store';
import { FakeBridge } from './test-bridge';
import { cameraAt, snapshot, squad } from './test-fixtures';

const SCREEN = { width: 800, height: 600 };

/** A's 3-model "Line Squad" (unit 0) at y 10 m and B's "Raiders" (unit 1) at y 30 m. */
function twoUnits(): Snapshot {
  const a = squad(0, 'Line Squad', 'A', 3, 100);
  const b = squad(1, 'Raiders', 'B', 3, 300);
  return snapshot({ units: [a.unit, b.unit], models: [...a.models, ...b.models], eligibleUnits: [0] });
}

/** The page as view.ts wires it, on a fake screen, without a GPU. */
function page(s: Snapshot) {
  const bridge = new FakeBridge(s);
  bridge.open.set(0, { move: true, charge: true, shoot: [1] });
  const store = new MatchStore(bridge);
  let view: BattlefieldView = buildBattlefield(s);
  const camera = cameraAt({ x: 30, y: 0, height: 40 }, { x: 30, y: 22, height: 0 });
  camera.aspect = SCREEN.width / SCREEN.height;
  const ndc = (x: number, y: number) => ({ x: (x / SCREEN.width) * 2 - 1, y: 1 - (y / SCREEN.height) * 2 });
  const bar = document.createElement('section');
  const controls = document.createElement('section');
  const redraw = () => {
    markSelection(view, orders.selected, orders.markedTargets);
    drawPlan(view, store.snapshot, orders.preview());
  };
  const orders: OrderInput = new OrderInput({ bar, controls, store, onChange: redraw });
  store.subscribe((next) => {
    view = buildBattlefield(next);
    redraw();
  });
  const controller = new ViewController({
    table: { width: s.width / 10, depth: s.depth / 10 },
    camera,
    pick: (x, y) => pickModel(view, camera, ndc(x, y)),
    pickPoint: (x, y) => pickPoint(view, camera, ndc(x, y)),
    onSelect: (key) => orders.select(key),
    orders,
  });
  controller.orbit = { target: { x: 30, y: 22 }, distance: 45, elevation: 50, azimuth: 0 };
  applyOrbit(camera, controller.orbit);
  const pixel = (x: number, y: number, height: number) => {
    const p = toWorld(x, y, height).project(camera as PerspectiveCamera);
    return { x: ((p.x + 1) / 2) * SCREEN.width, y: ((1 - p.y) / 2) * SCREEN.height };
  };
  /** The pixel at the middle of a model's cylinder. */
  const at = (key: string) => {
    const m = store.snapshot.models.find((v) => `${v.unit}:${v.index}` === key)!;
    return pixel(m.at!.x / 10, m.at!.y / 10, (m.elevation + m.height / 2) / 10);
  };
  const click = (p: { x: number; y: number }, shift = false) => {
    controller.pointerDown(PRIMARY, p.x, p.y);
    controller.pointerUp(p.x, p.y, shift);
  };
  return { bridge, store, orders, controller, controls, view: () => view, pixel, at, click };
}

describe('clicks while planning', () => {
  // Scenario: Click an enemy while planning a shot
  test('click an enemy while planning a shot', () => {
    const p = page(twoUnits());
    p.click(p.at('0:0'));
    p.orders.choose('shoot');
    expect(p.view().models.get('1:1')!.mark).toBe('target');
    p.click(p.at('1:1'));
    expect(p.controller.selected).toBe('0:0');
    expect(p.orders.plan!.target).toBe(1);
  });

  // Scenario: Click the table while planning a move
  test('click the table while planning a move', () => {
    const p = page(twoUnits());
    p.click(p.at('0:1'));
    p.orders.choose('move');
    p.click(p.pixel(30, 15, 0));
    expect(p.controller.selected).toBe('0:1');
    const end = p.orders.plan!.end!;
    expect(Math.abs(end.x - 300)).toBeLessThanOrEqual(1);
    expect(Math.abs(end.y - 150)).toBeLessThanOrEqual(1);
    // The planned end bases are drawn, and the unit is still selected.
    expect(p.view().plan.children.length).toBeGreaterThan(0);
    expect(p.view().models.get('0:1')!.mark).toBe('selected');
  });

  test('a planned end base can be clicked to place its model alone', () => {
    const p = page(twoUnits());
    p.click(p.at('0:0'));
    p.orders.choose('move');
    p.click(p.pixel(10, 15, 0));
    // The model planned for (14, 15), standing at (14, 10), placed alone.
    p.click(p.pixel(14, 15, 1));
    expect(p.orders.plan!.placing).toBe(2);
    p.click(p.pixel(16, 12, 0));
    expect(p.orders.preview()!.paths[2]!.points).toHaveLength(1);
    expect(p.orders.preview()!.paths[0]!.points[0]!.y).toBeCloseTo(150, -1);
  });
});

describe('keys while planning', () => {
  // Scenario: Confirm a move
  test('confirm a move', () => {
    const p = page(twoUnits());
    p.click(p.at('0:0'));
    p.orders.choose('move');
    p.orders.clickSpot({ x: 100, y: 140 }, false);
    expect(p.orders.canConfirm).toBe(true);
    p.controller.key('Enter');
    const moved = p.store.snapshot.models.filter((m) => m.unit === 0).map((m) => m.at);
    expect(moved).toEqual([
      { x: 100, y: 140 },
      { x: 120, y: 140 },
      { x: 140, y: 140 },
    ]);
    expect(p.store.snapshot.actionsLeft).toBe(1);
    expect(p.store.snapshot.activeUnit).toBe(0);
    // The battlefield is drawn again as the match now stands.
    expect(-p.view().models.get('0:0')!.mesh.position.z).toBeCloseTo(14);
    expect(p.orders.planning).toBe(false);
  });

  // Scenario: Cancel a planned shot
  test('cancel a planned shot', () => {
    const p = page(twoUnits());
    p.click(p.at('0:0'));
    p.orders.choose('shoot');
    p.click(p.at('1:0'));
    expect(p.orders.plan!.target).toBe(1);
    p.controller.key('Escape');
    expect(p.orders.planning).toBe(false);
    expect(p.bridge.applied).toEqual([]);
    expect(p.controller.selected).toBe('0:0');
    expect(p.controls.querySelector('[data-action="shoot"]')).not.toBeNull();
    // A second Escape clears the selection, as before.
    p.controller.key('Escape');
    expect(p.controller.selected).toBeNull();
  });

  test('backspace takes back the last segment', () => {
    const p = page(twoUnits());
    p.click(p.at('0:0'));
    p.orders.choose('move');
    p.orders.clickSpot({ x: 100, y: 120 }, true);
    p.orders.clickSpot({ x: 120, y: 120 }, true);
    p.controller.key('Backspace');
    expect(p.orders.plan!.end).toEqual({ x: 100, y: 120 });
    expect(p.orders.plan!.bends).toEqual([]);
  });
});
