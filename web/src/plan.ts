// Planning an order from clicks, before it is sent (spec: order-input).
// Pure functions over a plain Plan value, so they are tested without a DOM.
// A plan only builds the order; whether the rules accept it, and what it
// costs, is asked of the bridge.

import type { OrderJson, Owner, PathJson, Point } from './bridge-types';

export type PlanKind = 'move' | 'charge' | 'withdraw' | 'shoot' | 'fight';

export interface Plan {
  kind: PlanKind;
  /** The unit giving the order, and its owner. */
  unit: number;
  player: Owner;
  /** The selected model: the formation is planned from it. */
  anchor: number;
  /** The enemy unit picked, for shoot, fight and charge. */
  target: number | null;
  /** Where the anchor's path bends before its end, in order. */
  bends: Point[];
  /** Where the anchor ends; null until a spot is clicked. */
  end: Point | null;
  /** Models placed on their own: model index to where it ends. */
  singles: ReadonlyMap<number, Point>;
  /** A model of the unit clicked, waiting for the spot to place it on its own. */
  placing: number | null;
}

/** Where each standing model of the planning unit stands: model index to point. */
export type Starts = ReadonlyMap<number, Point>;

export function startPlan(kind: PlanKind, unit: number, player: Owner, anchor: number): Plan {
  return { kind, unit, player, anchor, target: null, bends: [], end: null, singles: new Map(), placing: null };
}

/** Whether the plan is placing paths now: a move, a withdrawal, or a charge with its target. */
export function placesPaths(plan: Plan): boolean {
  return plan.kind === 'move' || plan.kind === 'withdraw' || (plan.kind === 'charge' && plan.target !== null);
}

/** Whether the plan picks an enemy unit next: shoot and fight, or a charge without its target. */
export function picksTarget(plan: Plan): boolean {
  return plan.kind === 'shoot' || plan.kind === 'fight' || (plan.kind === 'charge' && plan.target === null);
}

/**
 * A click on a spot. With a model waiting, that model is placed there on
 * its own. Otherwise a plain click plans the unit
 * straight to the spot in formation, and a Shift-click keeps the path so
 * far, turning its end into a bend and making the spot the new end.
 */
export function clickSpot(plan: Plan, spot: Point, shift: boolean): Plan {
  if (!placesPaths(plan)) return plan;
  if (plan.placing !== null) {
    const singles = new Map(plan.singles);
    singles.set(plan.placing, spot);
    return { ...plan, singles, placing: null };
  }
  if (shift && plan.end) {
    return { ...plan, bends: [...plan.bends, plan.end], end: spot, singles: new Map() };
  }
  return { ...plan, bends: [], end: spot, singles: new Map() };
}

/**
 * Takes back the last segment of the unit's path: the last bend becomes
 * the end again, or, with no bend, nothing is planned. Like a new spot for
 * the unit, it drops models placed on their own.
 */
export function undoSegment(plan: Plan): Plan {
  if (!placesPaths(plan) || plan.end === null) return plan;
  const bends = plan.bends.slice(0, -1);
  const end = plan.bends.length > 0 ? plan.bends[plan.bends.length - 1]! : null;
  return { ...plan, bends, end, singles: new Map(), placing: null };
}

/** A click on a model of the planning unit, while placing paths: it waits for its spot. */
export function clickOwnModel(plan: Plan, index: number): Plan {
  if (!placesPaths(plan)) return plan;
  return { ...plan, placing: index };
}

/** Picks the enemy unit for a shot, fight or charge. */
export function pickTarget(plan: Plan, target: number): Plan {
  if (!picksTarget(plan)) return plan;
  return { ...plan, target };
}

function add(p: Point, by: Point): Point {
  return { x: p.x + by.x, y: p.y + by.y };
}

/**
 * Every model's planned path, in model order. A model placed on its own
 * goes straight to its spot; the rest keep their places relative to the
 * anchor at each bend and at the end.
 */
export function planPaths(plan: Plan, starts: Starts): PathJson[] {
  const anchor = starts.get(plan.anchor);
  const paths: PathJson[] = [];
  for (const [model, start] of [...starts].sort(([a], [b]) => a - b)) {
    const single = plan.singles.get(model);
    if (single) {
      paths.push({ model, points: [single] });
    } else if (plan.end && anchor) {
      const offset = { x: start.x - anchor.x, y: start.y - anchor.y };
      paths.push({ model, points: [...plan.bends, plan.end].map((p) => add(p, offset)) });
    }
  }
  return paths;
}

/** The order the plan gives, or null while it is not complete enough to ask the rules about. */
export function planOrder(plan: Plan, starts: Starts): OrderJson | null {
  const act = (action: Extract<OrderJson, { kind: 'act' }>['action']): OrderJson => ({
    kind: 'act',
    player: plan.player,
    unit: plan.unit,
    action,
  });
  const paths = planPaths(plan, starts);
  switch (plan.kind) {
    case 'shoot':
    case 'fight':
      return plan.target === null ? null : act({ kind: plan.kind, target: plan.target });
    case 'charge':
      return plan.target === null || paths.length === 0 ? null : act({ kind: 'charge', target: plan.target, paths });
    case 'move':
    case 'withdraw':
      return paths.length === 0 ? null : act({ kind: plan.kind, paths });
  }
}
