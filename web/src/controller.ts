// Turns pointer, wheel and key input into camera moves and selection. Plain
// methods rather than DOM listeners, so tests can drive it; main.ts wires
// the DOM events to it.

import type { PerspectiveCamera } from 'three/webgpu';
import {
  type Orbit,
  type Table,
  TopDownToggle,
  applyOrbit,
  firstView,
  panScreen,
  rotate,
  zoom,
} from './camera';
import { PressTracker } from './picking';

/** Degrees the camera turns per pixel dragged. */
export const DEGREES_PER_PIXEL = 0.3;
/** Meters panned per pixel, per meter of camera distance. */
const PAN_PER_PIXEL_PER_METER = 0.0015;
/** Meters zoomed per wheel pixel, per meter of camera distance. */
const ZOOM_PER_PIXEL_PER_METER = 0.001;

export const PRIMARY = 0;
export const SECONDARY = 2;

export interface ViewControllerOptions {
  table: Table;
  camera: PerspectiveCamera;
  /** The model key under a screen point (CSS pixels), or null. */
  pick: (x: number, y: number) => string | null;
  /** Called whenever the selection changes. */
  onSelect: (key: string | null) => void;
  /** The spot of the table or a terrain piece under a screen point, in tenths, or null. */
  pickPoint?: (x: number, y: number) => { x: number; y: number } | null;
  /** The order being planned, which takes clicks, Escape and Enter while it is open. */
  orders?: OrderRouting;
}

/** What the controller needs from the order controls (spec: order-input). */
export interface OrderRouting {
  /** Whether an order is being planned now. */
  readonly planning: boolean;
  clickModel(key: string): void;
  clickSpot(spot: { x: number; y: number }, shift: boolean): void;
  /** Drops the plan; returns whether there was one. */
  cancel(): boolean;
  undoSegment(): boolean;
  confirm(): boolean;
}

export class ViewController {
  orbit: Orbit;
  selected: string | null = null;
  readonly topDown = new TopDownToggle();
  private readonly press = new PressTracker();
  private button: number | null = null;
  private last: { x: number; y: number } | null = null;

  constructor(private readonly options: ViewControllerOptions) {
    this.orbit = firstView(options.table, options.camera);
    applyOrbit(options.camera, this.orbit);
  }

  private setOrbit(o: Orbit, byHand: boolean): void {
    if (byHand) this.topDown.leave();
    this.orbit = o;
    applyOrbit(this.options.camera, o);
  }

  private select(key: string | null): void {
    if (key === this.selected) return;
    this.selected = key;
    this.options.onSelect(key);
  }

  pointerDown(button: number, x: number, y: number): void {
    this.button = button;
    this.last = { x, y };
    this.press.down(x, y);
  }

  pointerMove(x: number, y: number): void {
    if (this.button === null || !this.last) return;
    const dragging = this.press.move(x, y);
    const [dx, dy] = [x - this.last.x, y - this.last.y];
    this.last = { x, y };
    if (!dragging) return;
    const { table } = this.options;
    if (this.button === PRIMARY) {
      this.setOrbit(rotate(this.orbit, -dx * DEGREES_PER_PIXEL, dy * DEGREES_PER_PIXEL), true);
    } else if (this.button === SECONDARY) {
      const scale = this.orbit.distance * PAN_PER_PIXEL_PER_METER;
      this.setOrbit(panScreen(this.orbit, -dx * scale, dy * scale, table), true);
    }
  }

  /** Ends a press; `shift` is whether Shift was held. */
  pointerUp(x: number, y: number, shift = false): void {
    const button = this.button;
    this.pointerMove(x, y);
    const result = this.press.up(x, y);
    this.button = null;
    this.last = null;
    if (result !== 'click' || button !== PRIMARY) return;
    const { orders } = this.options;
    if (!orders?.planning) {
      this.select(this.options.pick(x, y));
      return;
    }
    // While an order is planned, clicks go to the plan, not to selection.
    const key = this.options.pick(x, y);
    if (key !== null) {
      orders.clickModel(key);
      return;
    }
    const spot = this.options.pickPoint?.(x, y) ?? null;
    if (spot) orders.clickSpot(spot, shift);
  }

  wheel(deltaY: number): void {
    const by = deltaY * this.orbit.distance * ZOOM_PER_PIXEL_PER_METER;
    this.setOrbit(zoom(this.orbit, by, this.options.table), true);
  }

  toggleTopDown(): void {
    const { table, camera } = this.options;
    this.setOrbit(this.topDown.toggle(this.orbit, table, camera), false);
  }

  key(key: string): void {
    if (key === 't' || key === 'T') this.toggleTopDown();
    else if (key === 'Escape') {
      // Escape drops a plan first; with none, it clears the selection.
      if (!this.options.orders?.cancel()) this.select(null);
    } else if (key === 'Enter') this.options.orders?.confirm();
    else if (key === 'Backspace') this.options.orders?.undoSegment();
  }

  /** Call when the canvas changes shape: the camera's aspect has changed. */
  resized(): void {
    applyOrbit(this.options.camera, this.orbit);
  }
}
