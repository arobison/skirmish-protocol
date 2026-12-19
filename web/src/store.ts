// The match as the page knows it: the latest snapshot, and the one way to
// change it, an order through the bridge (ADR 0026). The scene, the panel
// and the order controls redraw from it. Every answer about the rules
// comes from the bridge; the store only keeps and passes them on.

import type {
  CheckResult,
  EventJson,
  MoveUsed,
  OpenActions,
  OrderJson,
  OrderResult,
  PathJson,
  Snapshot,
} from './bridge-types';

/** What the store needs from the bridge: the wasm session, or a fake in tests. */
export interface MatchBridge {
  snapshot(): Snapshot;
  applyOrder(order: OrderJson): OrderResult;
  checkOrder(order: OrderJson): CheckResult;
  openActions(unit: number): OpenActions;
  moveUsed(unit: number, paths: PathJson[]): MoveUsed | null;
  chargeNeeds(unit: number, paths: PathJson[]): number | null;
  /** Frees the match (the wasm session's memory); the bridge is not used after. */
  dispose?(): void;
}

export type StoreListener = (snapshot: Snapshot, events: EventJson[]) => void;

export class MatchStore {
  snapshot: Snapshot;
  private readonly listeners = new Set<StoreListener>();

  constructor(private readonly bridge: MatchBridge) {
    this.snapshot = bridge.snapshot();
  }

  /** Calls `listener` after every accepted order. Returns an unsubscribe. */
  subscribe(listener: StoreListener): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  /** Gives an order. An accepted order updates the snapshot and tells every listener. */
  apply(order: OrderJson): OrderResult {
    const result = this.bridge.applyOrder(order);
    if (result.result === 'accepted') {
      this.snapshot = result.snapshot;
      for (const listener of [...this.listeners]) listener(result.snapshot, result.events);
    }
    return result;
  }

  /** Whether the rules would accept `order` now. Changes nothing. */
  check(order: OrderJson): CheckResult {
    return this.bridge.checkOrder(order);
  }

  openActions(unit: number): OpenActions {
    return this.bridge.openActions(unit);
  }

  moveUsed(unit: number, paths: PathJson[]): MoveUsed | null {
    return this.bridge.moveUsed(unit, paths);
  }

  chargeNeeds(unit: number, paths: PathJson[]): number | null {
    return this.bridge.chargeNeeds(unit, paths);
  }

  /** Ends the match: frees the bridge's session and drops every listener. */
  dispose(): void {
    this.listeners.clear();
    this.bridge.dispose?.();
  }
}
