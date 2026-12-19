// A stand-in for the wasm bridge in client tests (ADR 0025: no wasm, no
// GPU). Each test sets the rules answers its scenario needs; the bridge's
// Rust tests (crates/web-bridge/src/order_tests.rs) check that the real
// rules give those answers. Orders it accepts change the snapshot in the
// plainest way: models move to their paths' ends, actions count down and
// the turn passes on.

import type {
  CheckResult,
  EventJson,
  MoveUsed,
  OpenActions,
  OrderJson,
  OrderResult,
  Owner,
  PathJson,
  Snapshot,
} from './bridge-types';
import type { MatchBridge } from './store';

export type Response = { snapshot: Snapshot; events: EventJson[] };

function other(owner: Owner): Owner {
  return owner === 'A' ? 'B' : 'A';
}

/** The plain response to an accepted order. */
export function plainResponse(order: OrderJson, s: Snapshot): Response {
  const next: Snapshot = structuredClone(s);
  const events: EventJson[] = [];
  const handOver = () => {
    next.activeUnit = null;
    next.actionsLeft = null;
    next.turn = other(s.turn!);
    events.push({ kind: 'turnStarted', player: next.turn });
  };
  if (order.kind === 'place') {
    // The unit stands where it was placed; the other player places next
    // if they have units left, and round 1 starts once nobody has.
    for (const [i, at] of order.positions.entries()) {
      Object.assign(next.models.find((m) => m.unit === order.unit && m.index === i)!, { at, onBattlefield: true });
    }
    const u = next.units.find((v) => v.id === order.unit)!;
    u.modelsLeft = u.startingModels;
    events.push({ kind: 'unitPlaced', unit: order.unit, positions: order.positions });
    const placed = new Set(next.models.filter((m) => m.at !== null).map((m) => m.unit));
    const left = (owner: Owner) => next.units.filter((v) => v.owner === owner && !placed.has(v.id)).map((v) => v.id);
    const turnTo = [other(order.player), order.player].find((p) => left(p).length > 0) ?? null;
    next.placing = turnTo;
    next.unplaced = turnTo ? left(turnTo) : [];
    if (!turnTo) {
      Object.assign(next, { phase: 'playing', round: 1, turn: 'A' });
      events.push({ kind: 'deploymentEnded' });
    }
    return { snapshot: next, events };
  }
  if (order.kind === 'endActivation') {
    events.push({ kind: 'activationEnded', unit: s.activeUnit! });
    handOver();
  } else if (order.kind === 'pass') {
    events.push({ kind: 'passed', player: order.player, automatic: false });
    handOver();
  } else if (order.kind === 'act') {
    const { unit, action } = order;
    if (s.activeUnit === null) {
      next.units.find((u) => u.id === unit)!.activatedThisRound = true;
      next.activeUnit = unit;
      next.actionsLeft = 2;
      next.eligibleUnits = next.eligibleUnits.filter((id) => id !== unit);
      events.push({ kind: 'unitActivated', unit });
    }
    events.push({ kind: 'actionTaken', unit, action });
    if (action.kind === 'move' || action.kind === 'withdraw') {
      moveModels(next, unit, action.paths);
      events.push({ kind: 'unitMoved', unit, paths: action.paths });
    }
    next.actionsLeft = (next.actionsLeft ?? 2) - 1;
    if (next.actionsLeft === 0 || action.kind === 'withdraw') {
      events.push({ kind: 'activationEnded', unit });
      handOver();
    }
  }
  return { snapshot: next, events };
}

/** Stands each model of `unit` at its path's end. */
export function moveModels(s: Snapshot, unit: number, paths: PathJson[]): void {
  for (const p of paths) {
    const m = s.models.find((v) => v.unit === unit && v.index === p.model)!;
    m.at = p.points[p.points.length - 1]!;
  }
}

export class FakeBridge implements MatchBridge {
  /** The actions each unit has open; units not listed have none. */
  readonly open = new Map<number, Partial<OpenActions>>();
  /** The rules' reason for refusing an order, or null to accept it. */
  refuse: (order: OrderJson) => string | null = () => null;
  moveUsedFor: (unit: number, paths: PathJson[]) => MoveUsed | null = () => null;
  chargeNeedsFor: (unit: number, paths: PathJson[]) => number | null = () => null;
  /** What an accepted order does. */
  respond: (order: OrderJson, s: Snapshot) => Response = plainResponse;
  readonly applied: OrderJson[] = [];
  readonly checked: OrderJson[] = [];

  constructor(public current: Snapshot) {}

  snapshot(): Snapshot {
    return this.current;
  }

  applyOrder(order: OrderJson): OrderResult {
    const reason = this.refuse(order);
    if (reason !== null) return { result: 'rejected', reason };
    this.applied.push(order);
    const { snapshot, events } = this.respond(order, this.current);
    this.current = snapshot;
    return { result: 'accepted', snapshot, events };
  }

  checkOrder(order: OrderJson): CheckResult {
    this.checked.push(order);
    const reason = this.refuse(order);
    return { ok: reason === null, reason };
  }

  openActions(unit: number): OpenActions {
    return { unit, move: false, charge: false, withdraw: false, shoot: [], fight: [], ...this.open.get(unit) };
  }

  moveUsed(unit: number, paths: PathJson[]): MoveUsed | null {
    return this.moveUsedFor(unit, paths);
  }

  chargeNeeds(unit: number, paths: PathJson[]): number | null {
    return this.chargeNeedsFor(unit, paths);
  }
}
