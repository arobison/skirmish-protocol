import { PerspectiveCamera, Vector3 } from 'three/webgpu';
import { describe, expect, test } from 'vitest';
import {
  type Orbit,
  TopDownToggle,
  applyOrbit,
  cameraPoint,
  cornersInView,
  firstView,
  pan,
  rotate,
  zoom,
} from './camera';
import { DEGREES_PER_PIXEL, PRIMARY, ViewController } from './controller';
import { toWorld } from './scene';

const TABLE = { width: 60, depth: 44 };

function camera(): PerspectiveCamera {
  return new PerspectiveCamera(45, 16 / 9, 0.1, 1000);
}

/** Whether the camera looks straight at a rules point on the ground. */
function looksAt(c: PerspectiveCamera, x: number, y: number) {
  const facing = c.getWorldDirection(new Vector3());
  const toward = toWorld(x, y).sub(c.position).normalize();
  return facing.angleTo(toward) < 1e-6;
}

/** Where a rules point on the ground lands on screen, -1 to 1. */
function onScreen(c: PerspectiveCamera, x: number, y: number) {
  return toWorld(x, y).project(c);
}

function controllerAt(o: Orbit) {
  const c = camera();
  const controller = new ViewController({ table: TABLE, camera: c, pick: () => null, onSelect: () => {} });
  controller.orbit = o;
  applyOrbit(c, o);
  return { c, controller };
}

/** A primary-button drag by (dx, dy) pixels. */
function drag(controller: ViewController, dx: number, dy: number) {
  controller.pointerDown(PRIMARY, 400, 300);
  controller.pointerMove(400 + dx, 300 + dy);
  controller.pointerUp(400 + dx, 300 + dy);
}

describe('first view', () => {
  // Scenario: First view of a 60 by 44 map
  test('first view of a 60 by 44 map', () => {
    const c = camera();
    const o = firstView(TABLE, c);
    applyOrbit(c, o);
    expect(cornersInView(c, TABLE)).toBe(true);
    const p = cameraPoint(o);
    expect(p.y).toBeLessThan(0); // beyond the y 0 edge
    expect(p.height).toBeGreaterThan(0); // above the table
    // Looking toward the y 44 edge: it is higher on screen than the y 0 edge.
    expect(onScreen(c, 30, 44).y).toBeGreaterThan(onScreen(c, 30, 0).y);
    expect(c.getWorldDirection(new Vector3()).z).toBeLessThan(0); // toward +y
  });
});

describe('orbit', () => {
  // Scenario: Drag sideways
  test('drag sideways', () => {
    const start: Orbit = { target: { x: 30, y: 22 }, distance: 30, elevation: 45, azimuth: 0 };
    const { c, controller } = controllerAt(start);
    const before = c.position.clone();
    drag(controller, 120, 0);
    expect(controller.orbit.azimuth).not.toBe(0);
    expect(c.position.distanceTo(before)).toBeGreaterThan(1);
    expect(c.position.distanceTo(toWorld(30, 22))).toBeCloseTo(30);
    expect(looksAt(c, 30, 22)).toBe(true);
  });

  // Scenario: Drag down past the limit
  test('drag down past the limit', () => {
    const o: Orbit = { target: { x: 30, y: 22 }, distance: 30, elevation: 12, azimuth: 0 };
    expect(rotate(o, 0, -20).elevation).toBe(10);
    const { controller } = controllerAt(o);
    drag(controller, 0, -20 / DEGREES_PER_PIXEL);
    expect(controller.orbit.elevation).toBe(10);
  });

  // Scenario: Drag up past straight down
  test('drag up past straight down', () => {
    const o: Orbit = { target: { x: 30, y: 22 }, distance: 30, elevation: 85, azimuth: 0 };
    const { c, controller } = controllerAt(o);
    drag(controller, 0, 20 / DEGREES_PER_PIXEL);
    const after = controller.orbit;
    expect(after.elevation).toBe(90);
    expect(c.getWorldDirection(new Vector3()).angleTo(new Vector3(0, -1, 0))).toBeLessThan(1e-6);
  });
});

describe('zoom', () => {
  // Scenario: Zoom in past the limit
  test('zoom in past the limit', () => {
    const o: Orbit = { target: { x: 30, y: 22 }, distance: 4, elevation: 45, azimuth: 0 };
    expect(zoom(o, -2, TABLE).distance).toBe(3);
  });

  // Scenario: Zoom out past the limit
  test('zoom out past the limit', () => {
    const o: Orbit = { target: { x: 30, y: 22 }, distance: 85, elevation: 45, azimuth: 0 };
    expect(zoom(o, 10, TABLE).distance).toBe(90);
  });
});

describe('pan', () => {
  // Scenario: Pan past the east edge
  test('pan past the east edge', () => {
    const o: Orbit = { target: { x: 58, y: 22 }, distance: 30, elevation: 45, azimuth: 0 };
    expect(pan(o, 5, 0, TABLE).target).toEqual({ x: 60, y: 22 });
  });
});

describe('top-down', () => {
  const start: Orbit = { target: { x: 20, y: 10 }, distance: 25, elevation: 40, azimuth: 30 };

  // Scenario: Snap to top-down
  test('snap to top-down', () => {
    const { c, controller } = controllerAt(start);
    controller.key('T');
    const down = controller.orbit;
    expect(down.elevation).toBe(90);
    expect(c.getWorldDirection(new Vector3()).angleTo(new Vector3(0, -1, 0))).toBeLessThan(1e-6);
    expect(cornersInView(c, TABLE)).toBe(true);
    // The y 44 edge is at the top of the screen, x 60 to the right.
    expect(onScreen(c, 0, 44).y).toBeGreaterThan(onScreen(c, 0, 0).y);
    expect(onScreen(c, 60, 44).y).toBeCloseTo(onScreen(c, 0, 44).y);
    expect(onScreen(c, 60, 0).x).toBeGreaterThan(onScreen(c, 0, 0).x);
  });

  // Scenario: Snap back
  test('snap back', () => {
    const { c, controller } = controllerAt(start);
    const before = c.position.clone();
    controller.key('T');
    controller.key('T');
    expect(controller.orbit).toEqual(start);
    expect(c.position.distanceTo(before)).toBeCloseTo(0);
    expect(looksAt(c, 20, 10)).toBe(true);
  });

  test('the top-down button toggles like T', () => {
    const { controller } = controllerAt(start);
    controller.toggleTopDown();
    expect(controller.orbit.elevation).toBe(90);
    controller.toggleTopDown();
    expect(controller.orbit).toEqual(start);
  });

  test('moving the camera by hand leaves top-down', () => {
    const toggle = new TopDownToggle();
    toggle.toggle(start, TABLE, camera());
    toggle.leave();
    expect(toggle.active).toBe(false);
    expect(toggle.toggle(start, TABLE, camera()).elevation).toBe(90);
  });
});
