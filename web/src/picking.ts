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
