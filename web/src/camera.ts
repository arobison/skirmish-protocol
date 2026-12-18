// The orbit camera: plain math over spherical coordinates around the point
// the camera looks at, so the specified limits are testable without a DOM
// (design.md). Points are rules coordinates in meters; angles in degrees.

import { PerspectiveCamera, Vector3 } from 'three/webgpu';
import { toWorld } from './scene';

/** The camera's angle above the table: 10 degrees to straight down. */
export const MIN_ELEVATION = 10;
export const MAX_ELEVATION = 90;
/** The nearest the camera gets to the point it looks at, in meters. */
export const MIN_DISTANCE = 3;
/** The farthest, as a multiple of the battlefield's longer side. */
export const MAX_DISTANCE_PER_SIDE = 1.5;
/** How much of the screen the fitted table may fill, edge to edge. */
const FIT_MARGIN = 0.95;

export interface Table {
  /** Meters along x. */
  width: number;
  /** Meters along y. */
  depth: number;
}

export interface Orbit {
  /** The point the camera looks at, on the table, in meters. */
  target: { x: number; y: number };
  /** Meters from the camera to that point. */
  distance: number;
  /** Degrees above the table: 90 is straight down. */
  elevation: number;
  /** Degrees around the point; 0 puts the camera beyond the y 0 edge. */
  azimuth: number;
}

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const rad = (deg: number) => (deg * Math.PI) / 180;

export function maxDistance(table: Table): number {
  return MAX_DISTANCE_PER_SIDE * Math.max(table.width, table.depth);
}

/** Turns the camera around the point it looks at. */
export function rotate(o: Orbit, azimuthBy: number, elevationBy: number): Orbit {
  return {
    ...o,
    azimuth: (((o.azimuth + azimuthBy) % 360) + 360) % 360,
    elevation: clamp(o.elevation + elevationBy, MIN_ELEVATION, MAX_ELEVATION),
  };
}

/** Moves the camera toward (negative) or away from (positive) the point. */
export function zoom(o: Orbit, by: number, table: Table): Orbit {
  return { ...o, distance: clamp(o.distance + by, MIN_DISTANCE, maxDistance(table)) };
}

/** Moves the point the camera looks at, in meters east (+x) and north (+y). */
export function pan(o: Orbit, east: number, north: number, table: Table): Orbit {
  return {
    ...o,
    target: {
      x: clamp(o.target.x + east, 0, table.width),
      y: clamp(o.target.y + north, 0, table.depth),
    },
  };
}

/**
 * Pans by a screen drag: `right` meters toward the screen's right and `up`
 * meters toward its top, turned into table directions by the azimuth.
 */
export function panScreen(o: Orbit, right: number, up: number, table: Table): Orbit {
  const a = rad(o.azimuth);
  // Screen right is (cos a, sin a) on the table; screen up (forward) is
  // (-sin a, cos a).
  return pan(o, right * Math.cos(a) - up * Math.sin(a), right * Math.sin(a) + up * Math.cos(a), table);
}

/** Where the camera stands, in rules meters, with its height. */
export function cameraPoint(o: Orbit): { x: number; y: number; height: number } {
  const [a, e] = [rad(o.azimuth), rad(o.elevation)];
  const flat = o.distance * Math.cos(e);
  return {
    x: o.target.x + flat * Math.sin(a),
    y: o.target.y - flat * Math.cos(a),
    height: o.distance * Math.sin(e),
  };
}

/** Puts a three.js camera where the orbit says. */
export function applyOrbit(camera: PerspectiveCamera, o: Orbit): void {
  const p = cameraPoint(o);
  camera.position.copy(toWorld(p.x, p.y, p.height));
  if (o.elevation >= MAX_ELEVATION) {
    // Straight down: the screen's top is the way the camera faces.
    const a = rad(o.azimuth);
    camera.up.set(-Math.sin(a), 0, -Math.cos(a));
  } else {
    camera.up.set(0, 1, 0);
  }
  camera.lookAt(toWorld(o.target.x, o.target.y, 0));
  camera.updateMatrixWorld(true);
  camera.updateProjectionMatrix();
}

/** The four table corners as three.js points. */
export function tableCorners(table: Table): Vector3[] {
  return [
    toWorld(0, 0),
    toWorld(table.width, 0),
    toWorld(table.width, table.depth),
    toWorld(0, table.depth),
  ];
}

/** Whether every table corner is on screen. */
export function cornersInView(camera: PerspectiveCamera, table: Table, margin = 1): boolean {
  return tableCorners(table).every((c) => {
    const p = c.clone().project(camera);
    return Math.abs(p.x) <= margin && Math.abs(p.y) <= margin && p.z >= -1 && p.z <= 1;
  });
}

/**
 * The nearest distance, within the zoom limits, at which the whole table
 * is on screen from the orbit's angles.
 */
export function fitDistance(o: Orbit, table: Table, camera: PerspectiveCamera): number {
  const probe = camera.clone();
  const fits = (distance: number) => {
    applyOrbit(probe, { ...o, distance });
    return cornersInView(probe, table, FIT_MARGIN);
  };
  let [lo, hi] = [MIN_DISTANCE, maxDistance(table)];
  if (!fits(hi)) return hi;
  for (let i = 0; i < 40; i++) {
    const mid = (lo + hi) / 2;
    if (fits(mid)) hi = mid;
    else lo = mid;
  }
  return hi;
}

/** The first view: over player A's edge at 45 degrees, the whole table in view. */
export function firstView(table: Table, camera: PerspectiveCamera): Orbit {
  const o: Orbit = {
    target: { x: table.width / 2, y: table.depth / 2 },
    distance: maxDistance(table),
    elevation: 45,
    azimuth: 0,
  };
  return { ...o, distance: fitDistance(o, table, camera) };
}

/** The straight-down view of the whole table, player B's edge at the top. */
export function topDownView(table: Table, camera: PerspectiveCamera): Orbit {
  const o: Orbit = {
    target: { x: table.width / 2, y: table.depth / 2 },
    distance: maxDistance(table),
    elevation: MAX_ELEVATION,
    azimuth: 0,
  };
  return { ...o, distance: fitDistance(o, table, camera) };
}

/**
 * The top-down control. Toggling from a view snaps to top-down and
 * remembers that view; toggling again returns to it. Moving the camera
 * by hand while top-down leaves top-down mode, so the next toggle snaps
 * down from the new view.
 */
export class TopDownToggle {
  private saved: Orbit | null = null;

  get active(): boolean {
    return this.saved !== null;
  }

  toggle(current: Orbit, table: Table, camera: PerspectiveCamera): Orbit {
    if (this.saved) {
      const back = this.saved;
      this.saved = null;
      return back;
    }
    this.saved = { ...current, target: { ...current.target } };
    return topDownView(table, camera);
  }

  /** Forget the remembered view after the player moves the camera. */
  leave(): void {
    this.saved = null;
  }
}
