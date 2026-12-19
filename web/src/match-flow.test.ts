// @vitest-environment happy-dom
// Scenarios of match-flow on the page: setup, the first-player roll,
// deployment by hand, the match bar, live objective labels, the round
// summary and the end screen. A fake bridge gives each scenario's rules
// answers (test-bridge.ts); crates/web-bridge/src/flow_tests.rs checks the
// real rules give them.

import { describe, expect, test } from 'vitest';
import type { EventJson, ModelView, ObjectiveControl, Owner, ResultView, Snapshot, UnitView } from './bridge-types';
import { ViewController } from './controller';
import { formation } from './formation';
import { type FlowElements, MatchFlow, type StartSession } from './match-flow';
import { buildBattlefield } from './scene';
import { MatchStore } from './store';
import { FakeBridge } from './test-bridge';
import { cameraAt, deploying, model, snapshot, unit } from './test-fixtures';
import { theme } from './theme';

const FACTIONS = ['Ninth Bastion', 'Cinder Host'];
/** Each starter faction's units: name and model count. */
const ROSTERS: [string, number][][] = [
  [
    ['Warden Command', 3],
    ['Bastion Line (1st)', 10],
    ['Bastion Line (2nd)', 10],
    ['Breacher Team', 5],
    ['Outriders', 3],
  ],
  [
    ['Host Caller', 1],
    ['Ash Mob (1st)', 10],
    ['Ash Mob (2nd)', 10],
    ['Cutter Pack', 5],
    ['Brute Gang', 3],
    ['Spike Crew', 3],
  ],
];
const OBJECTIVES = [
  { name: 'North', at: { x: 300, y: 80 }, controlRange: 30 },
  { name: 'Center', at: { x: 300, y: 220 }, controlRange: 30 },
  { name: 'South', at: { x: 300, y: 360 }, controlRange: 30 },
];
const NOBODY: ObjectiveControl = { counts: [0, 0], controller: null };

function table(): Snapshot {
  return snapshot({ phase: 'setup', round: 0, turn: null, objectives: OBJECTIVES });
}

/** Units and unplaced models for player A's roster then player B's. */
function armies(rosters: [string, number][][]): { units: UnitView[]; models: ModelView[] } {
  const units: UnitView[] = [];
  const models: ModelView[] = [];
  rosters.forEach((roster, side) => {
    for (const [name, count] of roster) {
      const id = units.length;
      units.push(unit(id, name, side === 0 ? 'A' : 'B', { startingModels: count, modelsLeft: 0 }));
      for (let i = 0; i < count; i++) models.push(model(id, i, { at: null, onBattlefield: false }));
    }
  });
  return { units, models };
}

/** A match just started with factions `a` and `b`: deploying, `placing` first, nothing placed. */
function started(a: number, b: number, placing: Owner = 'A', over: Partial<Snapshot> = {}): Snapshot {
  const { units, models } = armies([ROSTERS[a]!, ROSTERS[b]!]);
  const unplaced = units.filter((u) => u.owner === placing).map((u) => u.id);
  return deploying({
    objectives: OBJECTIVES,
    units,
    models,
    placing,
    unplaced,
    firstPlayerRolls: [placing === 'A' ? [6, 1] : [1, 6]],
    control: OBJECTIVES.map(() => NOBODY),
    ...over,
  });
}

function sections(): FlowElements {
  const make = () => {
    const el = document.createElement('section');
    document.body.append(el);
    return el;
  };
  document.body.replaceChildren();
  return {
    setup: make(),
    banner: make(),
    deploy: make(),
    matchBar: make(),
    turnBar: make(),
    unitOrders: make(),
    summary: make(),
    endScreen: make(),
  };
}

interface PageOptions {
  /** The snapshot a Start gives for factions a and b. */
  first?: (a: number, b: number) => Snapshot;
  seeds?: bigint[];
}

function page(o: PageOptions = {}) {
  const elements = sections();
  const starts: { a: number; b: number; seed: bigint }[] = [];
  const bridges: FakeBridge[] = [];
  const drawn: Snapshot[] = [];
  const seeds = [...(o.seeds ?? [])];
  let drawnSeeds = 0;
  const start: StartSession = (a, b, seed) => {
    starts.push({ a, b, seed });
    const bridge = new FakeBridge((o.first ?? started)(a, b));
    bridges.push(bridge);
    return new MatchStore(bridge);
  };
  const flow = new MatchFlow({
    elements,
    factions: FACTIONS,
    table: table(),
    start,
    seeds: () => {
      drawnSeeds++;
      return seeds.shift() ?? BigInt(1000 + drawnSeeds);
    },
    onSnapshot: (s) => drawn.push(s),
  });
  const bridge = () => bridges[bridges.length - 1]!;
  const select = (player: Owner) => elements.setup.querySelector<HTMLSelectElement>(`select[data-player="${player}"]`)!;
  const choose = (player: Owner, faction: string) => {
    const el = select(player);
    el.value = String(FACTIONS.indexOf(faction));
    el.dispatchEvent(new Event('change'));
  };
  const press = (el: HTMLElement, action: string) => el.querySelector<HTMLButtonElement>(`button[data-action="${action}"]`)!.click();
  const controller = new ViewController({
    table: { width: 60, depth: 44 },
    camera: cameraAt({ x: 30, y: 0, height: 40 }, { x: 30, y: 22, height: 0 }),
    pick: () => null,
    onSelect: () => {},
    orders: flow.routing,
  });
  /** The next accepted order answers with `over` on top of the snapshot, and `events`. */
  const answer = (over: Partial<Snapshot>, events: EventJson[] = []) => {
    bridge().respond = (_order, s) => ({ snapshot: { ...structuredClone(s), ...over }, events });
  };
  /** Gives an order the fake accepts. */
  const order = () => flow.store!.apply({ kind: 'pass', player: flow.store!.snapshot.turn ?? 'A' });
  return {
    flow,
    elements,
    starts,
    bridge,
    drawn,
    select,
    choose,
    press,
    controller,
    answer,
    order,
    get seedsDrawn() {
      return drawnSeeds;
    },
  };
}

const texts = (el: Element, selector: string) => [...el.querySelectorAll(selector)].map((e) => e.textContent);
const selectedName = (el: HTMLSelectElement) => el.options[el.selectedIndex]!.textContent;

/** A match in round `round`, player A's turn, with control and scores as given. */
function playing(over: Partial<Snapshot> = {}): (a: number, b: number) => Snapshot {
  return (a, b) => {
    const { units, models } = armies([ROSTERS[a]!, ROSTERS[b]!]);
    for (const m of models) Object.assign(m, { at: { x: 100, y: 50 }, onBattlefield: true });
    return snapshot({ objectives: OBJECTIVES, units, models, control: OBJECTIVES.map(() => NOBODY), ...over });
  };
}

describe('setup', () => {
  // Scenario: Page opens on setup
  test('page opens on setup', () => {
    const p = page();
    expect(p.elements.setup.hidden).toBe(false);
    for (const player of ['A', 'B'] as Owner[]) {
      expect([...p.select(player).options].map((o) => o.textContent)).toEqual(['Ninth Bastion', 'Cinder Host']);
    }
    expect(buildBattlefield(p.flow.snapshot).models.size).toBe(0);
    expect(p.elements.banner.hidden).toBe(true);
    expect(p.elements.banner.textContent).toBe('');
    expect(p.starts).toEqual([]);
    expect(p.seedsDrawn).toBe(0);
  });

  // Scenario: Default picks
  test('default picks', () => {
    const p = page();
    expect(selectedName(p.select('A'))).toBe('Ninth Bastion');
    expect(selectedName(p.select('B'))).toBe('Cinder Host');
  });

  // Scenario: Mirror match
  test('mirror match', () => {
    const p = page();
    p.choose('A', 'Cinder Host');
    p.press(p.elements.setup, 'start');
    expect(p.starts.map(({ a, b }) => [a, b])).toEqual([[1, 1]]);
    const units = p.flow.snapshot.units;
    expect(units.filter((u) => u.owner === 'A').length).toBe(6);
    expect(units.filter((u) => u.owner === 'B').length).toBe(6);
    expect(p.elements.setup.hidden).toBe(true);
  });

  // Scenario: Swapped factions
  test('swapped factions', () => {
    const p = page();
    p.choose('A', 'Cinder Host');
    p.choose('B', 'Ninth Bastion');
    p.press(p.elements.setup, 'start');
    expect(p.starts.map(({ a, b }) => [a, b])).toEqual([[1, 0]]);
    // Player A places first and is offered Cinder Host units.
    expect(texts(p.elements.deploy, 'ul.unplaced button')[0]).toBe('Host Caller (1 model)');
    const names = (owner: Owner) => p.flow.snapshot.units.filter((u) => u.owner === owner).map((u) => u.name);
    expect(names('A')).toEqual(ROSTERS[1]!.map(([n]) => n));
    expect(names('B')).toEqual(ROSTERS[0]!.map(([n]) => n));
  });

  // Scenario: Round count shown
  test('round count shown', () => {
    const one = (a: number, b: number) => {
      const s = started(a, b);
      // One unit each, so two placements finish deployment.
      return started(a, b, 'A', {
        units: [s.units[0]!, { ...s.units.find((u) => u.owner === 'B')!, id: 1 }],
        models: [
          ...s.models.filter((m) => m.unit === 0),
          ...s.models.filter((m) => m.unit === s.units.find((u) => u.owner === 'B')!.id).map((m) => ({ ...m, unit: 1 })),
        ],
        unplaced: [0],
      });
    };
    const p = page({ first: one });
    p.press(p.elements.setup, 'start');
    expect(texts(p.elements.matchBar, '.round')).toEqual(['Deployment']);
    p.flow.routing.clickSpot({ x: 300, y: 50 }, false);
    p.controller.key('Enter');
    p.flow.routing.clickSpot({ x: 300, y: 390 }, false);
    p.controller.key('Enter');
    expect(p.flow.snapshot.phase).toBe('playing');
    expect(texts(p.elements.matchBar, '.round')).toEqual(['Round 1 of 5']);
  });

  // Scenario: New match after a finished one
  test('new match after a finished one', () => {
    const p = page({ seeds: [42n, 42n, 42n, 7n] });
    p.press(p.elements.setup, 'start');
    expect(p.starts[0]!.seed).toBe(42n);
    p.answer({ phase: 'ended', result: { winner: 'A', reason: 'score', round: 5 } });
    p.order();
    p.press(p.elements.endScreen, 'new-match');
    p.press(p.elements.setup, 'start');
    expect(p.starts[1]!.seed).not.toBe(42n);
    expect(p.starts[1]!.seed).toBe(7n);
  });

  // Scenario: Play again
  test('play again', () => {
    const p = page();
    p.choose('A', 'Cinder Host');
    p.choose('B', 'Ninth Bastion');
    p.press(p.elements.setup, 'start');
    const placed = structuredClone(p.flow.snapshot);
    for (const m of placed.models) Object.assign(m, { at: { x: 100, y: 50 }, onBattlefield: true });
    p.answer({ ...placed, phase: 'ended', result: { winner: 'B', reason: 'score', round: 5 } });
    p.order();
    expect(buildBattlefield(p.drawn[p.drawn.length - 1]!).models.size).toBeGreaterThan(0);
    p.press(p.elements.endScreen, 'new-match');
    expect(p.elements.setup.hidden).toBe(false);
    expect(p.elements.endScreen.hidden).toBe(true);
    expect(selectedName(p.select('A'))).toBe('Cinder Host');
    expect(selectedName(p.select('B'))).toBe('Ninth Bastion');
    expect(buildBattlefield(p.drawn[p.drawn.length - 1]!).models.size).toBe(0);
    expect(p.flow.store).toBeNull();
  });
});

describe('first-player roll', () => {
  // Scenario: Higher roll
  test('higher roll', () => {
    const p = page({ first: (a, b) => started(a, b, 'A', { firstPlayerRolls: [[5, 3]] }) });
    p.press(p.elements.setup, 'start');
    expect(p.elements.banner.hidden).toBe(false);
    expect(texts(p.elements.banner, 'li')).toEqual(['Player A 5, Player B 3']);
    expect(p.elements.banner.querySelector('p')!.textContent).toBe('Player A places first.');
  });

  // Scenario: Tie rolled again
  test('tie rolled again', () => {
    const p = page({
      first: (a, b) =>
        started(a, b, 'B', {
          firstPlayerRolls: [
            [4, 4],
            [2, 6],
          ],
        }),
    });
    p.press(p.elements.setup, 'start');
    expect(texts(p.elements.banner, 'li')).toEqual(['Player A 4, Player B 4: tie, rolled again', 'Player A 2, Player B 6']);
    expect(p.elements.banner.querySelector('p')!.textContent).toBe('Player B places first.');
  });

  test('the roll is hidden after the first placement', () => {
    const p = page();
    p.press(p.elements.setup, 'start');
    p.flow.routing.clickSpot({ x: 300, y: 50 }, false);
    p.controller.key('Enter');
    expect(p.elements.banner.hidden).toBe(true);
  });
});

describe('deployment zones', () => {
  const zones = {
    width: 600,
    depth: 440,
    zones: [
      { owner: 'A' as Owner, min: { x: 0, y: 0 }, max: { x: 600, y: 100 } },
      { owner: 'B' as Owner, min: { x: 0, y: 340 }, max: { x: 600, y: 440 } },
    ],
  };

  // Scenario: Zones while deploying
  test('zones while deploying', () => {
    const view = buildBattlefield(deploying(zones));
    expect(view.zones.map((z) => z.owner)).toEqual(['A', 'B']);
    const [a, b] = view.zones;
    expect(a!.mesh.material.color.getHex()).toBe(theme.owner.A);
    expect(b!.mesh.material.color.getHex()).toBe(theme.owner.B);
    expect(a!.mesh.geometry.parameters).toMatchObject({ width: 60, height: 10 });
    // Three.js -z is the rules' y: A's zone is centered on y 5 m, B's on y 39 m.
    expect([a!.mesh.position.x, -a!.mesh.position.z]).toEqual([30, 5]);
    expect([b!.mesh.position.x, -b!.mesh.position.z]).toEqual([30, 39]);
    expect(view.root.children).toContain(a!.mesh);
  });

  // Scenario: Zones gone after deployment
  test('zones gone after deployment', () => {
    const view = buildBattlefield(snapshot({ ...zones, phase: 'playing' }));
    expect(view.zones).toEqual([]);
    expect(view.root.children.some((c) => (c.userData as { kind?: string }).kind === 'zone')).toBe(false);
  });
});

describe('placing units', () => {
  // Scenario: First placement
  test('first placement', () => {
    const p = page({ first: (a, b) => started(a, b, 'B') });
    p.press(p.elements.setup, 'start');
    const heading = p.elements.deploy.querySelector('h2')!;
    expect(heading.textContent).toBe('Player B places a unit');
    expect(texts(p.elements.deploy, 'ul.unplaced button')).toEqual([
      'Host Caller (1 model)',
      'Ash Mob (1st) (10 models)',
      'Ash Mob (2nd) (10 models)',
      'Cutter Pack (5 models)',
      'Brute Gang (3 models)',
      'Spike Crew (3 models)',
    ]);
  });

  // Scenario: Placed unit leaves the list
  test('placed unit leaves the list', () => {
    const p = page({ first: (a, b) => started(a, b, 'A', { unplaced: [2, 3, 4] }) });
    p.press(p.elements.setup, 'start');
    expect(texts(p.elements.deploy, 'ul.unplaced button')).toEqual([
      'Bastion Line (2nd) (10 models)',
      'Breacher Team (5 models)',
      'Outriders (3 models)',
    ]);
  });

  // Scenario: Pick the third unit
  test('pick the third unit', () => {
    // Player B has placed everything, so player A places again next.
    const p = page({
      first: (a, b) => {
        const s = started(a, b, 'A', { unplaced: [2, 3, 4] });
        for (const m of s.models) if (![2, 3, 4].includes(m.unit)) Object.assign(m, { at: { x: 100, y: 400 }, onBattlefield: true });
        return s;
      },
    });
    p.press(p.elements.setup, 'start');
    p.elements.deploy.querySelectorAll<HTMLButtonElement>('ul.unplaced button')[2]!.click();
    expect(p.flow.deploy!.pickedUnit).toBe(4);
    p.flow.routing.clickSpot({ x: 300, y: 50 }, false);
    p.press(p.elements.deploy, 'place');
    expect(p.bridge().applied.map((o) => (o.kind === 'place' ? o.unit : null))).toEqual([4]);
    expect(texts(p.elements.deploy, 'ul.unplaced button')).toEqual(['Bastion Line (2nd) (10 models)', 'Breacher Team (5 models)']);
  });

  test('until a unit is picked, the first listed is', () => {
    const p = page({ first: (a, b) => started(a, b, 'A', { unplaced: [2, 3, 4] }) });
    p.press(p.elements.setup, 'start');
    expect(p.flow.deploy!.pickedUnit).toBe(2);
    expect(p.elements.deploy.querySelector('[aria-pressed="true"]')!.textContent).toBe('Bastion Line (2nd) (10 models)');
  });
});

/** A started page where player A's first unit (`size` models with 1 m bases) is picked, and the fake refuses as `refuse` says. */
function placing(size: number, refuse: (positions: { x: number; y: number }[]) => string | null = () => null) {
  const p = page({
    first: () =>
      started(0, 1, 'A', {
        units: [unit(0, 'Line Squad', 'A', { startingModels: size, modelsLeft: 0 }), unit(1, 'Raiders', 'B')],
        models: [
          ...Array.from({ length: size }, (_, i) => model(0, i, { at: null, onBattlefield: false })),
          model(1, 0, { at: null, onBattlefield: false }),
        ],
        unplaced: [0],
      }),
  });
  p.press(p.elements.setup, 'start');
  p.bridge().refuse = (order) => (order.kind === 'place' ? refuse(order.positions) : null);
  return p;
}

const OVER_ZONE = "unit 0 model 0's base would be outside the deployment zone";
const ON_CRATE = (m: number) => `unit 0 model ${m}'s base would be over terrain; units deploy on the ground`;

describe('preview', () => {
  // Scenario: Clicking again moves the preview
  test('clicking again moves the preview', () => {
    const p = placing(5);
    p.flow.routing.clickSpot({ x: 300, y: 50 }, false);
    p.flow.routing.clickSpot({ x: 200, y: 50 }, false);
    expect(p.flow.deploy!.positions).toEqual(formation({ x: 200, y: 50 }, [10, 10, 10, 10, 10], 1, 20));
    expect(p.flow.deploy!.positions!.map((q) => q.x)).toEqual([160, 180, 200, 220, 240]);
    expect(p.bridge().applied).toEqual([]);
    expect(p.flow.deploy!.preview()).toMatchObject({ unit: 0, refused: false });
  });

  test('a preview places nothing and is checked by the rules', () => {
    const p = placing(5);
    p.flow.routing.clickSpot({ x: 300, y: 50 }, false);
    expect(p.bridge().applied).toEqual([]);
    expect(p.bridge().checked).toEqual([{ kind: 'place', player: 'A', unit: 0, positions: p.flow.deploy!.positions }]);
  });
});

describe('moving one previewed model', () => {
  /** A crate from (33, 4) to (36, 7): only the fifth model of a row at (30, 5) stands on it. */
  const crate = (positions: { x: number; y: number }[]) => {
    const i = positions.findIndex((q) => q.x >= 330 && q.x <= 360 && q.y >= 40 && q.y <= 70);
    return i < 0 ? null : ON_CRATE(i);
  };

  // Scenario: Nudge one model off a crate
  test('nudge one model off a crate', () => {
    const p = placing(5, crate);
    p.flow.routing.clickSpot({ x: 300, y: 50 }, false);
    expect(p.flow.deploy!.refused).toBe(true);
    p.flow.routing.clickModel('preview:4');
    expect(p.flow.deploy!.preview()!.picked).toBe(4);
    p.flow.routing.clickSpot({ x: 350, y: 20 }, false);
    expect(p.flow.deploy!.positions).toEqual([
      { x: 260, y: 50 },
      { x: 280, y: 50 },
      { x: 300, y: 50 },
      { x: 320, y: 50 },
      { x: 350, y: 20 },
    ]);
    expect(p.bridge().applied).toEqual([]);
  });

  // Scenario: Nudged preview is checked again
  test('nudged preview is checked again', () => {
    const p = placing(5, crate);
    p.flow.routing.clickSpot({ x: 300, y: 50 }, false);
    expect(p.elements.deploy.querySelector('.refused')).not.toBeNull();
    p.flow.routing.clickModel('preview:4');
    p.flow.routing.clickSpot({ x: 350, y: 20 }, false);
    expect(p.flow.deploy!.refused).toBe(false);
    expect(p.elements.deploy.querySelector('.refused')).toBeNull();
    const last = p.bridge().checked[p.bridge().checked.length - 1]!;
    expect(last.kind === 'place' && last.positions[4]).toEqual({ x: 350, y: 20 });
  });

  // Scenario: New spot resets nudged models
  test('new spot resets nudged models', () => {
    const p = placing(5, crate);
    p.flow.routing.clickSpot({ x: 300, y: 50 }, false);
    p.flow.routing.clickModel('preview:4');
    p.flow.routing.clickSpot({ x: 350, y: 20 }, false);
    p.flow.routing.clickSpot({ x: 200, y: 50 }, false);
    expect(p.flow.deploy!.positions).toEqual(formation({ x: 200, y: 50 }, [10, 10, 10, 10, 10], 1, 20));
  });
});

describe('refused previews', () => {
  // Scenario: Front row over the zone line
  test('front row over the zone line', () => {
    // Zone A ends at y 10 m: a base whose edge passes y 100 tenths is outside.
    const p = placing(7, (positions) => (positions.some((q) => q.y + 5 > 100) ? OVER_ZONE : null));
    p.flow.routing.clickSpot({ x: 300, y: 90 }, false);
    expect(p.flow.deploy!.positions!.slice(0, 5).every((q) => q.y === 100)).toBe(true);
    expect(p.flow.deploy!.preview()!.refused).toBe(true);
    expect(p.elements.deploy.querySelector('.refused')!.textContent).toBe(
      "Refused: Line Squad model 0's base would be outside the deployment zone",
    );
  });

  // Scenario: Preview on a crate
  test('preview on a crate', () => {
    const p = placing(1, (positions) => (positions.some((q) => q.x >= 120 && q.x <= 140 && q.y >= 40 && q.y <= 80) ? ON_CRATE(0) : null));
    p.flow.routing.clickSpot({ x: 130, y: 60 }, false);
    expect(p.flow.deploy!.preview()!.refused).toBe(true);
    expect(p.elements.deploy.querySelector('.refused')!.textContent).toContain('Line Squad model 0');
  });

  // Scenario: Valid preview
  test('valid preview', () => {
    const p = placing(5);
    p.flow.routing.clickSpot({ x: 300, y: 50 }, false);
    expect(p.flow.deploy!.preview()!.refused).toBe(false);
    expect(p.elements.deploy.querySelector('.refused')).toBeNull();
    expect(p.elements.deploy.querySelector<HTMLButtonElement>('button[data-action="place"]')!.disabled).toBe(false);
  });
});

describe('confirming', () => {
  // Scenario: Confirm a valid preview
  test('confirm a valid preview', () => {
    const p = placing(5);
    p.flow.routing.clickSpot({ x: 300, y: 50 }, false);
    const previewed = p.flow.deploy!.positions!;
    p.press(p.elements.deploy, 'place');
    expect(p.bridge().applied).toEqual([{ kind: 'place', player: 'A', unit: 0, positions: previewed }]);
    const s = p.flow.snapshot;
    expect(s.models.filter((m) => m.unit === 0).map((m) => m.at)).toEqual(previewed);
    expect(s.placing).toBe('B');
    expect(p.elements.deploy.querySelector('h2')!.textContent).toBe('Player B places a unit');
    expect(texts(p.elements.deploy, 'ul.unplaced button')).toEqual(['Raiders (1 model)']);
    expect(p.flow.deploy!.positions).toBeNull();
  });

  // Scenario: Confirm with no preview
  test('confirm with no preview', () => {
    const p = placing(5);
    p.controller.key('Enter');
    expect(p.bridge().applied).toEqual([]);
    expect(p.flow.snapshot.placing).toBe('A');
  });

  // Scenario: Confirm a refused preview
  test('confirm a refused preview', () => {
    const p = placing(5, () => OVER_ZONE);
    p.flow.routing.clickSpot({ x: 300, y: 95 }, false);
    expect(p.flow.deploy!.refused).toBe(true);
    p.controller.key('Enter');
    p.press(p.elements.deploy, 'place');
    expect(p.bridge().applied).toEqual([]);
    expect(p.flow.snapshot.placing).toBe('A');
  });

  // Scenario: Cancel a preview
  test('cancel a preview', () => {
    const p = placing(5);
    p.flow.routing.clickSpot({ x: 300, y: 50 }, false);
    p.controller.key('Escape');
    expect(p.flow.deploy!.preview()).toBeNull();
    expect(p.bridge().applied).toEqual([]);
    expect(p.flow.snapshot.placing).toBe('A');
  });
});

describe('match bar', () => {
  // Scenario: Third round
  test('third round', () => {
    const p = page({ first: playing({ round: 2 }) });
    p.press(p.elements.setup, 'start');
    p.answer({ round: 3 }, [{ kind: 'roundStarted', round: 3, firstPlayer: 'A' }]);
    p.order();
    expect(texts(p.elements.matchBar, '.round')).toEqual(['Round 3 of 5']);
  });

  // Scenario: Player B's turn
  test("player B's turn", () => {
    const p = page({ first: playing() });
    p.press(p.elements.setup, 'start');
    p.answer({ turn: 'B' }, [{ kind: 'turnStarted', player: 'B' }]);
    p.order();
    const whose = p.elements.matchBar.querySelector('.whose')!.textContent!;
    expect(whose).toContain('Player B');
    expect(whose).toContain('Cinder Host');
  });

  // Scenario: Turn moves on after an automatic pass
  test('turn moves on after an automatic pass', () => {
    const p = page({ first: playing({ turn: 'B', activeUnit: 5 }) });
    p.press(p.elements.setup, 'start');
    p.answer({ turn: 'B', activeUnit: null }, [
      { kind: 'activationEnded', unit: 5 },
      { kind: 'turnStarted', player: 'A' },
      { kind: 'passed', player: 'A', automatic: true },
      { kind: 'turnStarted', player: 'B' },
    ]);
    p.flow.store!.apply({ kind: 'endActivation', player: 'B' });
    expect(p.elements.matchBar.querySelector('.whose')!.textContent).toBe("Player B's turn (Cinder Host)");
  });

  // Scenario: Scores before any scoring
  test('scores before any scoring', () => {
    const p = page({ first: playing({ round: 1, scores: [0, 0] }) });
    p.press(p.elements.setup, 'start');
    expect(texts(p.elements.matchBar, '.score')).toEqual(['Player A 0', 'Player B 0']);
  });

  // Scenario: Scores after round 1
  test('scores after round 1', () => {
    const p = page({ first: playing() });
    p.press(p.elements.setup, 'start');
    p.answer({ round: 2, scores: [2, 1] });
    p.order();
    expect(texts(p.elements.matchBar, '.score')).toEqual(['Player A 2', 'Player B 1']);
  });

  test('no scores are shown during deployment', () => {
    const p = page();
    p.press(p.elements.setup, 'start');
    expect(texts(p.elements.matchBar, '.score')).toEqual([]);
    expect(p.elements.matchBar.querySelector('.whose')!.textContent).toBe("Player A's placement (Ninth Bastion)");
  });
});

describe('live objective control', () => {
  const control = (north: ObjectiveControl, center: ObjectiveControl, south: ObjectiveControl) => [north, center, south];

  // Scenario: Three against two
  test('three against two', () => {
    const p = page({ first: playing({ control: control(NOBODY, { counts: [3, 2], controller: 'A' }, NOBODY) }) });
    p.press(p.elements.setup, 'start');
    const center = p.flow.labels.elements[1]!;
    expect(center.hidden).toBe(false);
    expect(center.textContent).toBe('Center: Player A, 3 to 2');
    expect(center.dataset.controller).toBe('A');
  });

  // Scenario: Equal counts
  test('equal counts', () => {
    const p = page({ first: playing({ control: control({ counts: [2, 2], controller: null }, NOBODY, NOBODY) }) });
    p.press(p.elements.setup, 'start');
    expect(p.flow.labels.elements[0]!.textContent).toBe('North: nobody, 2 to 2');
    expect(p.flow.labels.elements[0]!.dataset.controller).toBe('none');
  });

  // Scenario: Move onto an objective
  test('move onto an objective', () => {
    const p = page({ first: playing({ scores: [1, 1], turn: 'B' }) });
    p.press(p.elements.setup, 'start');
    expect(p.flow.labels.elements[2]!.textContent).toBe('South: nobody, 0 to 0');
    p.answer({ control: control(NOBODY, NOBODY, { counts: [0, 4], controller: 'B' }) });
    p.flow.store!.apply({ kind: 'act', player: 'B', unit: 6, action: { kind: 'move', paths: [] } });
    expect(p.flow.labels.elements[2]!.textContent).toBe('South: Player B, 0 to 4');
    expect(texts(p.elements.matchBar, '.score')).toEqual(['Player A 1', 'Player B 1']);
  });

  test('labels are hidden on setup and after the match', () => {
    const p = page({ first: playing({ control: control(NOBODY, NOBODY, NOBODY) }) });
    expect(p.flow.labels.elements.every((el) => el.hidden)).toBe(true);
    p.press(p.elements.setup, 'start');
    expect(p.flow.labels.elements.every((el) => !el.hidden)).toBe(true);
    p.answer({ phase: 'ended', result: { winner: null, reason: 'score', round: 5 } });
    p.order();
    expect(p.flow.labels.elements.every((el) => el.hidden)).toBe(true);
  });
});

describe('round summary', () => {
  // Scenario: Split control in round 1
  test('split control in round 1', () => {
    const p = page({ first: playing() });
    p.press(p.elements.setup, 'start');
    expect(p.flow.summary.shown).toBe(false);
    p.answer({ round: 2, scores: [2, 1], lastScoring: { round: 1, control: ['A', 'A', 'B'], gained: [2, 1], scores: [2, 1] } });
    p.order();
    expect(p.flow.summary.shown).toBe(true);
    expect(p.elements.summary.querySelector('h2')!.textContent).toBe('Round 1 scored');
    expect(texts(p.elements.summary, 'ul.control li')).toEqual(['North: Player A', 'Center: Player A', 'South: Player B']);
    expect(texts(p.elements.summary, 'ul.points li')).toEqual(['Player A +2', 'Player B +1']);
    // The next order closes it.
    p.answer({});
    p.order();
    expect(p.flow.summary.shown).toBe(false);
  });

  // Scenario: Nothing held
  test('nothing held', () => {
    const p = page({ first: playing({ round: 2, scores: [2, 1] }) });
    p.press(p.elements.setup, 'start');
    p.answer({ round: 3, lastScoring: { round: 2, control: [null, null, null], gained: [0, 0], scores: [2, 1] } });
    p.order();
    expect(p.elements.summary.querySelector('h2')!.textContent).toBe('Round 2 scored');
    expect(texts(p.elements.summary, 'ul.control li')).toEqual(['North: nobody', 'Center: nobody', 'South: nobody']);
    expect(texts(p.elements.summary, 'ul.points li')).toEqual(['Player A +0', 'Player B +0']);
  });

  // Scenario: No summary after a wipeout
  test('no summary after a wipeout', () => {
    const scored = { round: 2, control: [null, null, null], gained: [0, 0] as [number, number], scores: [0, 0] as [number, number] };
    const p = page({ first: playing({ round: 3, lastScoring: scored }) });
    p.press(p.elements.setup, 'start');
    p.answer({ phase: 'ended', turn: null, result: { winner: 'A', reason: 'wipeout', round: 3 } }, [
      { kind: 'unitDestroyed', unit: 5 },
      { kind: 'matchEnded', winner: 'A' },
    ]);
    p.order();
    expect(p.flow.summary.shown).toBe(false);
    expect(p.elements.endScreen.hidden).toBe(false);
  });

  test('the close button closes it', () => {
    const p = page({ first: playing() });
    p.press(p.elements.setup, 'start');
    p.answer({ lastScoring: { round: 1, control: [null, null, null], gained: [0, 0], scores: [0, 0] } });
    p.order();
    p.press(p.elements.summary, 'close-summary');
    expect(p.flow.summary.shown).toBe(false);
  });
});

describe('end screen', () => {
  function ended(result: ResultView, scores: [number, number]) {
    const p = page({ first: playing({ round: result.round }) });
    p.press(p.elements.setup, 'start');
    expect(p.elements.endScreen.hidden).toBe(true);
    p.answer({ phase: 'ended', turn: null, scores, result });
    p.order();
    expect(p.elements.endScreen.hidden).toBe(false);
    return {
      result: p.elements.endScreen.querySelector('.result')!.textContent,
      scores: p.elements.endScreen.querySelector('.final-scores')!.textContent,
    };
  }

  // Scenario: Won on score
  test('won on score', () => {
    expect(ended({ winner: 'A', reason: 'score', round: 5 }, [7, 5]).result).toBe('Player A wins on score after 5 rounds.');
  });

  // Scenario: Draw on score
  test('draw on score', () => {
    expect(ended({ winner: null, reason: 'score', round: 5 }, [4, 4]).result).toBe(
      'No winner: the scores are level after 5 rounds.',
    );
  });

  // Scenario: Wipeout
  test('wipeout', () => {
    expect(ended({ winner: 'A', reason: 'wipeout', round: 3 }, [0, 0]).result).toBe(
      "Player A wins by destroying all of Player B's units in round 3.",
    );
  });

  // Scenario: Wipeout beats a higher score
  test('wipeout beats a higher score', () => {
    expect(ended({ winner: 'A', reason: 'wipeout', round: 4 }, [1, 8]).result).toBe(
      "Player A wins by destroying all of Player B's units in round 4.",
    );
  });

  // Scenario: Both sides wiped out
  test('both sides wiped out', () => {
    expect(ended({ winner: null, reason: 'bothWipedOut', round: 2 }, [0, 0]).result).toBe(
      'No winner: both armies were destroyed.',
    );
  });

  // Scenario: Final scores after a wipeout
  test('final scores after a wipeout', () => {
    expect(ended({ winner: 'A', reason: 'wipeout', round: 4 }, [1, 8]).scores).toBe('Final scores: Player A 1, Player B 8');
  });
});
