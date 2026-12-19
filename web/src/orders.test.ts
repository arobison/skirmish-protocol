// @vitest-environment happy-dom
// Scenarios of order-input for the order controls, planning, preview,
// confirm and cancel, End activation and Pass. The bridge is a fake that
// gives each scenario's rules answers; crates/web-bridge/src/order_tests.rs
// checks the real rules give them.

import { describe, expect, test } from 'vitest';
import type { EventJson, OrderJson, Snapshot, TotalsJson } from './bridge-types';
import { OrderInput } from './orders';
import { buildBattlefield, drawPlan } from './scene';
import { MatchStore } from './store';
import { FakeBridge, moveModels } from './test-bridge';
import { model, snapshot, unit } from './test-fixtures';

/** A unit with models at these points (tenths). */
function standing(id: number, name: string, owner: 'A' | 'B', at: [number, number][]) {
  return {
    unit: unit(id, name, owner, { startingModels: at.length, modelsLeft: at.length }),
    models: at.map(([x, y], i) => model(id, i, { at: { x, y } })),
  };
}

/** A's "Line Squad" (unit 0) at (10, 5), (11.5, 5) and (13, 5); B's "Raiders" (unit 1). */
function lineSquadAndRaiders(over: Partial<Snapshot> = {}): Snapshot {
  const a = standing(0, 'Line Squad', 'A', [
    [100, 50],
    [115, 50],
    [130, 50],
  ]);
  const b = standing(1, 'Raiders', 'B', [
    [100, 300],
    [120, 300],
  ]);
  return snapshot({
    units: [a.unit, b.unit],
    models: [...a.models, ...b.models],
    eligibleUnits: [0],
    ...over,
  });
}

function setup(s: Snapshot) {
  const bridge = new FakeBridge(s);
  const store = new MatchStore(bridge);
  const bar = document.createElement('section');
  const controls = document.createElement('section');
  const orders = new OrderInput({ bar, controls, store });
  const button = (selector: string) => controls.querySelector<HTMLButtonElement>(selector);
  const action = (kind: string) => button(`[data-action="${kind}"]`);
  const usable = (kind: string) => action(kind) !== null && !action(kind)!.disabled;
  const text = () => `${bar.textContent} ${controls.hidden ? '' : controls.textContent}`;
  const shown = () => !controls.hidden && button('.order-buttons button') !== null;
  return { bridge, store, orders, bar, controls, button, action, usable, text, shown };
}

/** The first point of every planned path, by model. */
function ends(orders: OrderInput) {
  return orders.preview()!.paths.map((p) => [p.model, p.points]);
}

const totals = (hits: number, harms: number, failedSaves: number, modelsDestroyed: number): TotalsJson => ({
  hits,
  harms,
  failedSaves,
  healthRemoved: failedSaves,
  modelsDestroyed,
});

describe('order controls', () => {
  // Scenario: Own eligible unit
  test('own eligible unit', () => {
    const p = setup(lineSquadAndRaiders());
    p.bridge.open.set(0, { move: true });
    p.orders.select('0:0');
    expect(p.shown()).toBe(true);
    expect(p.controls.textContent).toContain('Orders for Line Squad');
  });

  // Scenario: Enemy unit selected
  test('enemy unit selected', () => {
    const p = setup(lineSquadAndRaiders());
    p.orders.select('1:0');
    expect(p.shown()).toBe(false);
    expect(p.controls.hidden).toBe(true);
  });

  // Scenario: Unit that already activated
  test('unit that already activated', () => {
    const s = lineSquadAndRaiders({ eligibleUnits: [] });
    s.units[0]!.activatedThisRound = true;
    const p = setup(s);
    p.orders.select('0:1');
    expect(p.shown()).toBe(false);
    expect(p.controls.textContent).toContain('Line Squad has activated this round.');
  });

  // Scenario: Another unit during an activation
  test('another unit during an activation', () => {
    const s = lineSquadAndRaiders({ activeUnit: 0, actionsLeft: 1, eligibleUnits: [2] });
    s.units[0]!.activatedThisRound = true;
    const scouts = standing(2, 'Scouts', 'A', [[300, 50]]);
    s.units.push(scouts.unit);
    s.models.push(...scouts.models);
    const p = setup(s);
    p.orders.select('2:0');
    expect(p.shown()).toBe(false);
    expect(p.controls.textContent).toContain("Line Squad's activation is in progress.");
  });

  // Scenario: Unit in combat
  test('unit in combat', () => {
    const p = setup(lineSquadAndRaiders());
    // What the rules open to a unit in combat that hasn't acted (order_tests.rs:
    // a_unit_in_combat_can_fight_or_withdraw).
    p.bridge.open.set(0, { withdraw: true, fight: [1] });
    p.orders.select('0:0');
    expect(['fight', 'withdraw'].map(p.usable)).toEqual([true, true]);
    expect(['move', 'charge', 'shoot'].map(p.usable)).toEqual([false, false, false]);
  });

  // Scenario: Unit that already shot
  test('unit that already shot', () => {
    const p = setup(lineSquadAndRaiders({ activeUnit: 0, actionsLeft: 1 }));
    // order_tests.rs: a_unit_that_shot_can_still_move_or_charge.
    p.bridge.open.set(0, { move: true, charge: true });
    p.orders.select('0:0');
    expect(['move', 'charge'].map(p.usable)).toEqual([true, true]);
    expect(p.usable('shoot')).toBe(false);
  });

  // Scenario: Nothing to shoot at
  test('nothing to shoot at', () => {
    const p = setup(lineSquadAndRaiders());
    // order_tests.rs: nothing_to_shoot_at_beyond_range.
    p.bridge.open.set(0, { move: true, charge: true, shoot: [] });
    p.orders.select('0:0');
    expect(p.usable('shoot')).toBe(false);
    p.orders.choose('shoot');
    expect(p.orders.planning).toBe(false);
  });
});

/** Line Squad selected by its model at (10, 5), with Move chosen. */
function planningMove(s = lineSquadAndRaiders()) {
  const p = setup(s);
  p.bridge.open.set(0, { move: true, charge: true });
  p.orders.select('0:0');
  p.orders.choose('move');
  return p;
}

describe('planning a move', () => {
  // Scenario: Squad moves in formation
  test('squad moves in formation', () => {
    const p = planningMove();
    p.orders.clickSpot({ x: 100, y: 90 }, false);
    expect(ends(p.orders)).toEqual([
      [0, [{ x: 100, y: 90 }]],
      [1, [{ x: 115, y: 90 }]],
      [2, [{ x: 130, y: 90 }]],
    ]);
    // Each path is one straight leg from where its model stands: 4 m.
    for (const path of p.orders.preview()!.paths) {
      expect(path.points[0]!.y - path.from.y).toBe(40);
      expect(path.points[0]!.x).toBe(path.from.x);
    }
  });

  // Scenario: Click again replaces the plan
  test('click again replaces the plan', () => {
    const p = planningMove();
    p.orders.clickSpot({ x: 100, y: 90 }, false);
    p.orders.clickSpot({ x: 120, y: 80 }, false);
    expect(ends(p.orders)).toEqual([
      [0, [{ x: 120, y: 80 }]],
      [1, [{ x: 135, y: 80 }]],
      [2, [{ x: 150, y: 80 }]],
    ]);
  });

  // Scenario: Move around a block
  test('move around a block', () => {
    const p = planningMove();
    p.orders.clickSpot({ x: 140, y: 50 }, true);
    p.orders.clickSpot({ x: 140, y: 90 }, true);
    const anchor = p.orders.preview()!.paths[0]!;
    expect([anchor.from, ...anchor.points]).toEqual([
      { x: 100, y: 50 },
      { x: 140, y: 50 },
      { x: 140, y: 90 },
    ]);
    // The rest of the unit bends at the same offset.
    expect(p.orders.preview()!.paths[1]!.points).toEqual([
      { x: 155, y: 50 },
      { x: 155, y: 90 },
    ]);
  });

  // Scenario: Every Shift-click is a possible end
  test('every shift-click is a possible end', () => {
    const p = planningMove();
    p.orders.clickSpot({ x: 140, y: 50 }, true);
    expect(ends(p.orders)[0]).toEqual([0, [{ x: 140, y: 50 }]]);
    // Asked of the rules at once: the plan is complete without another click.
    expect(p.orders.canConfirm).toBe(true);
  });

  // Scenario: Plain click after Shift-clicks starts over
  test('plain click after shift-clicks starts over', () => {
    const p = planningMove();
    p.orders.clickSpot({ x: 140, y: 50 }, true);
    p.orders.clickSpot({ x: 140, y: 90 }, true);
    p.orders.clickSpot({ x: 120, y: 80 }, false);
    expect(ends(p.orders)[0]).toEqual([0, [{ x: 120, y: 80 }]]);
  });

  // Scenario: Take back a leg that ran too far
  test('take back a leg that ran too far', () => {
    const p = planningMove();
    // order_tests.rs: a_refused_order_returns_the_rules_reason. Here the
    // rules refuse any path with a bend, as the 8.5 m path would be.
    p.bridge.refuse = (order) =>
      order.kind === 'act' && 'paths' in order.action && order.action.paths[0]!.points.length > 1
        ? "unit 0 model 0's path is longer than its Move"
        : null;
    p.orders.clickSpot({ x: 140, y: 50 }, true);
    p.orders.clickSpot({ x: 140, y: 95 }, true);
    expect(p.orders.canConfirm).toBe(false);
    p.orders.undoSegment(); // Backspace, routed in order-routing.test.ts
    expect(ends(p.orders)[0]).toEqual([0, [{ x: 140, y: 50 }]]);
    expect(p.orders.canConfirm).toBe(true);
  });

  // Scenario: Take back the only segment
  test('take back the only segment', () => {
    const p = planningMove();
    p.orders.clickSpot({ x: 140, y: 50 }, false);
    p.controls.querySelector<HTMLButtonElement>('[data-plan="undo-segment"]')!.click();
    expect(p.orders.preview()!.paths).toEqual([]);
    expect(p.orders.plan!.kind).toBe('move');
    expect(p.orders.canUndoSegment).toBe(false);
  });

  // Scenario: Pull one model behind cover
  test('pull one model behind cover', () => {
    const p = planningMove();
    p.orders.clickSpot({ x: 100, y: 90 }, false);
    p.orders.clickModel('0:2');
    p.orders.clickSpot({ x: 125, y: 70 }, false);
    expect(ends(p.orders)).toEqual([
      [0, [{ x: 100, y: 90 }]],
      [1, [{ x: 115, y: 90 }]],
      [2, [{ x: 125, y: 70 }]],
    ]);
    expect(p.orders.preview()!.paths[2]!.from).toEqual({ x: 130, y: 50 });
  });

  // Scenario: New unit spot resets single placements
  test('new unit spot resets single placements', () => {
    const p = planningMove();
    p.orders.clickSpot({ x: 100, y: 90 }, false);
    p.orders.clickModel('0:2');
    p.orders.clickSpot({ x: 125, y: 70 }, false);
    p.orders.clickSpot({ x: 100, y: 80 }, false);
    expect(ends(p.orders)).toEqual([
      [0, [{ x: 100, y: 80 }]],
      [1, [{ x: 115, y: 80 }]],
      [2, [{ x: 130, y: 80 }]],
    ]);
  });
});

describe('preview', () => {
  // Scenario: Flat move
  test('flat move', () => {
    const p = planningMove();
    // order_tests.rs: move_used_on_flat_ground.
    p.bridge.moveUsedFor = () => ({ model: 0, used: 42, of: 60 });
    p.orders.clickSpot({ x: 100, y: 92 }, false);
    expect(p.controls.querySelector('.plan-cost')!.textContent).toBe('Move used: 4.2 of 6 m');
    // Each path and each end base is drawn.
    const view = buildBattlefield(p.store.snapshot);
    drawPlan(view, p.store.snapshot, p.orders.preview());
    const ghosts = view.plan.children.filter((c) => (c.userData as { ghost?: boolean }).ghost);
    const lines = view.plan.children.filter((c) => (c.userData as { kind?: string }).kind === 'plan-path');
    expect(ghosts.map((g) => [g.position.x, -g.position.z])).toEqual([
      [10, 9.2],
      [11.5, 9.2],
      [13, 9.2],
    ]);
    expect(lines).toHaveLength(3);
  });

  // Scenario: Move over a block
  test('move over a block', () => {
    const p = planningMove();
    // 4 m along the ground, 1 m up and 1 m down (order_tests.rs:
    // move_used_over_a_block_counts_the_climbs).
    p.bridge.moveUsedFor = () => ({ model: 0, used: 60, of: 60 });
    p.orders.clickSpot({ x: 100, y: 90 }, false);
    expect(p.controls.querySelector('.plan-cost')!.textContent).toBe('Move used: 6 of 6 m');
  });

  // Scenario: Mixed Move in one unit
  test('mixed move in one unit', () => {
    const p = planningMove();
    // order_tests.rs: move_used_picks_the_largest_share.
    p.bridge.moveUsedFor = () => ({ model: 0, used: 40, of: 50 });
    p.orders.clickSpot({ x: 100, y: 90 }, false);
    expect(p.controls.querySelector('.plan-cost')!.textContent).toBe('Move used: 4 of 5 m');
  });
});

/** Refuses any move whose first model's path ends more than 6 m from (10, 5). */
function tooLong(order: OrderJson): string | null {
  if (order.kind !== 'act' || order.action.kind !== 'move') return null;
  const end = order.action.paths[0]!.points.at(-1)!;
  return Math.hypot(end.x - 100, end.y - 50) > 60 ? "unit 0 model 0's path is longer than its Move" : null;
}

describe('refused plans', () => {
  // Scenario: Path longer than Move
  test('path longer than move', () => {
    const p = planningMove();
    // order_tests.rs: a_refused_order_returns_the_rules_reason.
    p.bridge.refuse = tooLong;
    p.orders.clickSpot({ x: 100, y: 111 }, false);
    expect(p.controls.querySelector('.plan.refused')).not.toBeNull();
    expect(p.controls.querySelector('.plan-refused')!.textContent).toBe(
      "Refused: Line Squad model 0's path is longer than its Move.",
    );
    expect(p.button('[data-plan="confirm"]')!.disabled).toBe(true);
    expect(p.orders.confirm()).toBe(false);
    expect(p.bridge.applied).toEqual([]);
  });

  // Scenario: Ending too close to an enemy
  test('ending too close to an enemy', () => {
    const a = standing(0, 'Line Squad', 'A', [[150, 100]]);
    const b = standing(1, 'Raiders', 'B', [[200, 100]]);
    const p = planningMove(snapshot({ units: [a.unit, b.unit], models: [...a.models, ...b.models], eligibleUnits: [0] }));
    // order_tests.rs: ending_too_close_to_an_enemy_is_refused_with_the_reason.
    p.bridge.refuse = () => 'unit 0 model 0 would end within 1.0 m of enemy unit 1 model 0';
    p.orders.clickSpot({ x: 185, y: 100 }, false);
    expect(p.orders.preview()!.refused).toBe(true);
    expect(p.controls.querySelector('.plan-refused')!.textContent).toBe(
      'Refused: Line Squad model 0 would end within 1.0 m of enemy Raiders model 0.',
    );
  });

  // Scenario: Plan fixed by a new click
  test('plan fixed by a new click', () => {
    const p = planningMove();
    p.bridge.refuse = tooLong;
    p.orders.clickSpot({ x: 100, y: 111 }, false);
    expect(p.orders.canConfirm).toBe(false);
    p.orders.clickSpot({ x: 100, y: 100 }, false);
    expect(p.controls.querySelector('.plan.refused')).toBeNull();
    expect(p.orders.preview()!.refused).toBe(false);
    expect(p.button('[data-plan="confirm"]')!.disabled).toBe(false);
  });
});

describe('confirm and cancel', () => {
  // Scenario: Plan left unconfirmed
  test('plan left unconfirmed', () => {
    const p = planningMove();
    const before = structuredClone(p.store.snapshot);
    p.orders.clickSpot({ x: 100, y: 90 }, false);
    expect(p.orders.preview()).not.toBeNull();
    expect(p.bridge.applied).toEqual([]);
    expect(p.store.snapshot).toEqual(before);
    expect(p.store.snapshot.units[0]!.activatedThisRound).toBe(false);
  });

  // "Confirm a move" (Enter) and "Cancel a planned shot" (Escape) go
  // through the keyboard: see order-routing.test.ts.
});

/** A's "Line Squad" (0), B's "Raiders" (1) and "Brutes" (2). */
function threeUnits(over: Partial<Snapshot> = {}): Snapshot {
  const s = lineSquadAndRaiders(over);
  const brutes = standing(2, 'Brutes', 'B', [[300, 300]]);
  s.units.push(brutes.unit);
  s.models.push(...brutes.models);
  return s;
}

describe('targets and charges', () => {
  // Scenario: One target in combat
  test('one target in combat', () => {
    const p = setup(threeUnits());
    // order_tests.rs: shoot_targets_leave_out_a_unit_in_combat.
    p.bridge.open.set(0, { move: true, shoot: [1] });
    p.orders.select('0:0');
    p.orders.choose('shoot');
    expect(p.orders.markedTargets).toEqual([1]);
  });

  // Scenario: Click an unmarked enemy
  test('click an unmarked enemy', () => {
    const p = setup(threeUnits());
    p.bridge.open.set(0, { move: true, shoot: [1] });
    p.bridge.refuse = (o) =>
      o.kind === 'act' && o.action.kind === 'shoot' && o.action.target === 2
        ? "unit 2 is in combat; units in combat can't be shot"
        : null;
    p.orders.select('0:0');
    p.orders.choose('shoot');
    p.orders.clickModel('2:0');
    expect(p.orders.plan!.target).toBeNull();
    expect(p.controls.querySelector('.plan-message')!.textContent).toBe(
      "Can't shoot Brutes: Brutes is in combat; units in combat can't be shot.",
    );
  });

  // Scenario: Fight the only unit within reach
  test('fight the only unit within reach', () => {
    const p = setup(threeUnits());
    p.bridge.open.set(0, { withdraw: true, fight: [1] });
    p.orders.select('0:0');
    p.orders.choose('fight');
    p.orders.clickModel('1:1');
    expect(p.orders.plan!.target).toBe(1);
    expect(p.controls.textContent).toContain('Target: Raiders.');
    expect(p.button('[data-plan="confirm"]')!.disabled).toBe(false);
  });

  /** Line Squad with Charge chosen at Raiders. */
  function charging() {
    const p = setup(threeUnits());
    p.bridge.open.set(0, { move: true, charge: true });
    p.orders.select('0:0');
    p.orders.choose('charge');
    p.orders.clickModel('1:0');
    return p;
  }

  // Scenario: Charge planned
  test('charge planned', () => {
    const p = charging();
    expect(p.orders.plan!.target).toBe(1);
    p.orders.clickSpot({ x: 100, y: 285 }, false);
    expect(p.bridge.checked.at(-1)).toEqual({
      kind: 'act',
      player: 'A',
      unit: 0,
      action: {
        kind: 'charge',
        target: 1,
        paths: [
          { model: 0, points: [{ x: 100, y: 285 }] },
          { model: 1, points: [{ x: 115, y: 285 }] },
          { model: 2, points: [{ x: 130, y: 285 }] },
        ],
      },
    });
  });

  // Scenario: Longest path a whole number
  test('longest path a whole number', () => {
    const p = charging();
    // order_tests.rs: charge_needs_rounds_the_longest_path_up (7 m needs 7).
    p.bridge.chargeNeedsFor = () => 7;
    p.orders.clickSpot({ x: 100, y: 120 }, false);
    expect(p.controls.querySelector('.plan-charge')!.textContent).toBe('The charge needs 7 or more.');
  });

  // Scenario: Longest path one tenth over
  test('longest path one tenth over', () => {
    const p = charging();
    // order_tests.rs: charge_needs_rounds_the_longest_path_up (6.1 m needs 7).
    p.bridge.chargeNeedsFor = () => 7;
    p.orders.clickSpot({ x: 100, y: 111 }, false);
    expect(p.controls.querySelector('.plan-charge')!.textContent).toBe('The charge needs 7 or more.');
  });

  // Scenario: Charge out of dice range
  test('charge out of dice range', () => {
    const p = charging();
    // order_tests.rs: a_charge_past_12_m_is_refused_with_the_reason.
    p.bridge.chargeNeedsFor = () => null;
    p.bridge.refuse = () => "unit 0 model 0's charge path is longer than 12.0 m";
    p.orders.clickSpot({ x: 100, y: 171 }, false);
    expect(p.controls.querySelector('.plan.refused')).not.toBeNull();
    expect(p.controls.querySelector('.plan-refused')!.textContent).toContain('charge path is longer than 12.0 m');
    expect(p.controls.querySelector('.plan-charge')).toBeNull();
  });

  // Scenario: Withdrawal ends too close
  test('withdrawal ends too close', () => {
    const p = setup(threeUnits());
    p.bridge.open.set(0, { withdraw: true, fight: [1] });
    // order_tests.rs: a_withdrawal_ending_too_close_is_refused.
    p.bridge.refuse = () => 'unit 0 model 0 would end within 1.0 m of enemy unit 1 model 0';
    p.orders.select('0:0');
    p.orders.choose('withdraw');
    p.orders.clickSpot({ x: 100, y: 40 }, false);
    expect(p.orders.preview()!.refused).toBe(true);
    expect(p.controls.querySelector('.plan-refused')!.textContent).toContain('would end within 1.0 m of enemy Raiders');
  });
});

describe('the result line', () => {
  /** Line Squad, which can shoot and charge Raiders. */
  function ready() {
    const p = setup(lineSquadAndRaiders());
    p.bridge.open.set(0, { move: true, charge: true, shoot: [1] });
    p.orders.select('0:0');
    return p;
  }

  // Scenario: Shot that destroys a model
  test('shot that destroys a model', () => {
    const p = ready();
    p.bridge.respond = (_order, s) => {
      const next = structuredClone(s);
      // Raiders' first model is destroyed.
      next.models[3]!.onBattlefield = false;
      next.models[3]!.health = 0;
      next.units[1]!.modelsLeft = 1;
      const shot: EventJson = {
        kind: 'unitShot',
        unit: 0,
        target: 1,
        volley: { shooters: [], targets: [0, 1], log: [], totals: totals(4, 3, 2, 1) },
      };
      return { snapshot: next, events: [{ kind: 'unitActivated', unit: 0 }, shot] };
    };
    p.orders.choose('shoot');
    p.orders.clickModel('1:0');
    expect(p.orders.confirm()).toBe(true);
    expect(p.bar.querySelector('.result-line')!.textContent).toBe(
      'Line Squad shot Raiders: 4 hits, 3 harmed, 2 failed saves, 1 model destroyed.',
    );
    const view = buildBattlefield(p.store.snapshot);
    expect(view.models.has('1:0')).toBe(false);
    expect(view.models.has('1:1')).toBe(true);
  });

  /** A charge at Raiders with these dice; it lands if `landed`. */
  function chargeWith(dice: [number, number], landed: boolean, needs: number) {
    const p = ready();
    p.bridge.chargeNeedsFor = () => needs;
    p.bridge.respond = (order, s) => {
      const next = structuredClone(s);
      const events: EventJson[] = [{ kind: 'chargeRolled', unit: 0, target: 1, dice, total: dice[0] + dice[1], landed }];
      if (landed && order.kind === 'act' && order.action.kind === 'charge') {
        moveModels(next, 0, order.action.paths);
        events.push({ kind: 'unitMoved', unit: 0, paths: order.action.paths });
        events.push({
          kind: 'fight',
          attacker: 0,
          defender: 1,
          strikes: { unit: 0, strikers: [0], targets: [0, 1], log: [], totals: totals(2, 1, 1, 1) },
          strikeBack: { unit: 1, strikers: [1], targets: [0, 1, 2], log: [], totals: totals(1, 0, 0, 0) },
        });
      }
      return { snapshot: next, events };
    };
    p.orders.choose('charge');
    p.orders.clickModel('1:0');
    p.orders.clickSpot({ x: 100, y: 285 }, false);
    expect(p.controls.querySelector('.plan-charge')!.textContent).toBe(`The charge needs ${needs} or more.`);
    expect(p.orders.confirm()).toBe(true);
    return p;
  }

  // Scenario: Failed charge
  test('failed charge', () => {
    const p = chargeWith([2, 4], false, 7);
    expect(p.bar.querySelector('.result-line')!.textContent).toBe("Line Squad's charge at Raiders rolled 6 and failed.");
    const view = buildBattlefield(p.store.snapshot);
    expect(view.models.get('0:0')!.mesh.position.z).toBeCloseTo(-5);
  });

  // Scenario: Landed charge and fight
  test('landed charge and fight', () => {
    const p = chargeWith([3, 4], true, 5);
    expect(p.bar.querySelector('.result-line')!.textContent).toBe(
      "Line Squad's charge at Raiders rolled 7 and landed. " +
        'Line Squad fought Raiders: 2 hits, 1 harmed, 1 failed save, 1 model destroyed. ' +
        'Raiders struck back: 1 hit, 0 harmed, 0 failed saves, 0 models destroyed.',
    );
  });
});

describe('ending an activation and passing', () => {
  // Scenario: End after one action
  test('end after one action', () => {
    const s = lineSquadAndRaiders({ activeUnit: 0, actionsLeft: 1, eligibleUnits: [] });
    s.units[0]!.activatedThisRound = true;
    const p = setup(s);
    p.bridge.open.set(0, { move: true });
    p.orders.select('0:0');
    expect(p.shown()).toBe(true);
    p.bar.querySelector<HTMLButtonElement>('[data-order="end"]')!.click();
    expect(p.bridge.applied).toEqual([{ kind: 'endActivation', player: 'A' }]);
    expect(p.store.snapshot.turn).toBe('B');
    expect(p.bar.querySelector('.result-line')!.textContent).toBe("Player B's turn.");
    expect(p.shown()).toBe(false);
  });

  // Scenario: Pass with units left
  test('pass with units left', () => {
    const p = setup(lineSquadAndRaiders());
    p.bar.querySelector<HTMLButtonElement>('[data-order="pass"]')!.click();
    expect(p.bridge.applied).toEqual([{ kind: 'pass', player: 'A' }]);
    expect(p.store.snapshot.turn).toBe('B');
    expect(p.bar.querySelector('.result-line')!.textContent).toBe("Player A passed. Player B's turn.");
  });

  // Scenario: No pass mid-activation
  test('no pass mid-activation', () => {
    const p = setup(lineSquadAndRaiders({ activeUnit: 0, actionsLeft: 1 }));
    p.bridge.open.set(0, { move: true });
    p.orders.select('0:0');
    expect(p.shown()).toBe(true);
    expect(p.bar.querySelector('[data-order="pass"]')).toBeNull();
    expect(p.bar.querySelector('[data-order="end"]')).not.toBeNull();
  });

  // Scenario: Second action ends the activation
  test('second action ends the activation', () => {
    const s = lineSquadAndRaiders({ activeUnit: 0, actionsLeft: 1, eligibleUnits: [] });
    s.units[0]!.activatedThisRound = true;
    const p = planningMove(s);
    p.orders.clickSpot({ x: 100, y: 70 }, false);
    expect(p.orders.confirm()).toBe(true);
    expect(p.bar.querySelector('.result-line')!.textContent).toBe("Line Squad moved. Player B's turn.");
    expect(p.shown()).toBe(false);
    expect(p.orders.selected).toBe('0:0');
  });
});
