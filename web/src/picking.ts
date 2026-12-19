// Picking: what a click lands on, and whether a press was a click or a drag.

import { type Camera, Raycaster, Vector2 } from 'three/webgpu';
import type { BattlefieldView } from './scene';

/** A press and release more than this many screen pixels apart is a drag. */
export const DRAG_THRESHOLD_PX = 5;

/**
 * The key of the model a click at `ndc` (normalized device coordinates,
 * -1 to 1) lands on, or null. The table, terrain and models are hit
 * together and the nearest hit wins, so terrain in front hides a model.
 */
export function pickModel(view: BattlefieldView, camera: Camera, ndc: { x: number; y: number }): string | null {
  const raycaster = new Raycaster();
  raycaster.setFromCamera(new Vector2(ndc.x, ndc.y), camera);
  const [first] = raycaster.intersectObjects(view.pickables, false);
  const data = first?.object.userData as { kind?: string; key?: string } | undefined;
  return data?.kind === 'model' && data.key ? data.key : null;
}

/**
 * The spot of the table or a terrain piece a click at `ndc` lands on, in
 * tenths of a meter on the battlefield, or null if it lands on a model or
 * nothing. Only the click's place is rounded to tenths; the rules decide
 * what a path to it costs.
 */
export function pickPoint(view: BattlefieldView, camera: Camera, ndc: { x: number; y: number }): { x: number; y: number } | null {
  const raycaster = new Raycaster();
  raycaster.setFromCamera(new Vector2(ndc.x, ndc.y), camera);
  const [first] = raycaster.intersectObjects(view.pickables, false);
  const kind = (first?.object.userData as { kind?: string } | undefined)?.kind;
  if (!first || (kind !== 'table' && kind !== 'terrain')) return null;
  // Three.js x and -z are the rules' x and y (scene.ts).
  return { x: Math.round(first.point.x * 10), y: Math.round(-first.point.z * 10) };
}

/** The key of the previewed model a click at `ndc` lands on (deployment), or null. */
export function pickPreview(view: BattlefieldView, camera: Camera, ndc: { x: number; y: number }): string | null {
  const raycaster = new Raycaster();
  raycaster.setFromCamera(new Vector2(ndc.x, ndc.y), camera);
  const previews = view.pickables.filter((p) => (p.userData as { kind?: string }).kind === 'preview');
  const [first] = raycaster.intersectObjects(previews, false);
  return (first?.object.userData as { key?: string } | undefined)?.key ?? null;
}

/**
 * The spot of the table under a click at `ndc`, in tenths, even when a
 * model or terrain piece is in the way (deployment places on the table),
 * or null off the table.
 */
export function pickTable(view: BattlefieldView, camera: Camera, ndc: { x: number; y: number }): { x: number; y: number } | null {
  const raycaster = new Raycaster();
  raycaster.setFromCamera(new Vector2(ndc.x, ndc.y), camera);
  const [first] = raycaster.intersectObject(view.table, false);
  if (!first) return null;
  return { x: Math.round(first.point.x * 10), y: Math.round(-first.point.z * 10) };
}

/** Tracks one press: a click unless the pointer moves past the threshold. */
export class PressTracker {
  private start: { x: number; y: number } | null = null;
  private dragged = false;

  down(x: number, y: number): void {
    this.start = { x, y };
    this.dragged = false;
  }

  /** Records a move; returns true once the press has become a drag. */
  move(x: number, y: number): boolean {
    if (!this.start) return false;
    if (Math.hypot(x - this.start.x, y - this.start.y) > DRAG_THRESHOLD_PX) this.dragged = true;
    return this.dragged;
  }

  /** Ends the press: 'click', 'drag', or null if no press was in progress. */
  up(x: number, y: number): 'click' | 'drag' | null {
    if (!this.start) return null;
    this.move(x, y);
    const result = this.dragged ? 'drag' : 'click';
    this.start = null;
    this.dragged = false;
    return result;
  }
}
