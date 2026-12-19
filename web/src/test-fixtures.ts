// Snapshots for tests, built by hand. Lengths are tenths of a meter, as the
// bridge sends them.

import { PerspectiveCamera } from 'three/webgpu';
import type { ModelView, Owner, Snapshot, UnitView, WeaponView } from './bridge-types';
import { toWorld } from './scene';

export function weapon(over: Partial<WeaponView> = {}): WeaponView {
  return { name: 'Rifle', kind: 'ranged', attacks: 2, accuracy: 4, power: 4, penetration: 0, damage: 1, ...over };
}

export function model(unit: number, index: number, over: Partial<ModelView> = {}): ModelView {
  return {
    unit,
    index,
    onBattlefield: true,
    at: { x: 100 + index * 20, y: 50 + unit * 40 },
    elevation: 0,
    base: 10,
    height: 20,
    health: 1,
    startingHealth: 1,
    move: 60,
    resilience: 4,
    armor: 4,
    ward: null,
    weapons: [weapon()],
    ...over,
  };
}

export function unit(id: number, name: string, owner: Owner, over: Partial<UnitView> = {}): UnitView {
  return { id, name, owner, startingModels: 1, modelsLeft: 1, activatedThisRound: false, hasMoved: false, ...over };
}

export function snapshot(over: Partial<Snapshot> = {}): Snapshot {
  return {
    width: 600,
    depth: 440,
    terrain: [],
    objectives: [],
    units: [],
    models: [],
    turn: 'A',
    activeUnit: null,
    actionsLeft: null,
    eligibleUnits: [],
    phase: 'playing',
    round: 1,
    roundCount: 5,
    placing: null,
    unplaced: [],
    zones: [
      { owner: 'A', min: { x: 0, y: 0 }, max: { x: 600, y: 100 } },
      { owner: 'B', min: { x: 0, y: 340 }, max: { x: 600, y: 440 } },
    ],
    spreadDistance: 20,
    scores: [0, 0],
    control: [],
    lastScoring: null,
    firstPlayerRolls: [],
    result: null,
    ...over,
  };
}

/**
 * A snapshot in deployment: `placing` places next, and every unit listed
 * in `unplaced` is off the table.
 */
export function deploying(over: Partial<Snapshot> = {}): Snapshot {
  const s = snapshot({ phase: 'deploying', round: 0, turn: null, placing: 'A', ...over });
  for (const m of s.models) {
    if (s.unplaced.includes(m.unit)) Object.assign(m, { at: null, onBattlefield: false });
  }
  for (const u of s.units) if (s.unplaced.includes(u.id)) u.modelsLeft = 0;
  return s;
}

/** A unit of `count` models in a row along x, at `y` tenths. */
export function squad(id: number, name: string, owner: Owner, count: number, y: number, lost = 0) {
  const models = Array.from({ length: count }, (_, i) =>
    model(id, i, { at: { x: 100 + i * 20, y }, onBattlefield: i >= lost, health: i >= lost ? 1 : 0 }),
  );
  return { unit: unit(id, name, owner, { startingModels: count, modelsLeft: count - lost }), models };
}

/** A camera at a rules point and height (meters), looking at another. */
export function cameraAt(
  from: { x: number; y: number; height: number },
  to: { x: number; y: number; height: number },
): PerspectiveCamera {
  const camera = new PerspectiveCamera(45, 4 / 3, 0.1, 1000);
  camera.position.copy(toWorld(from.x, from.y, from.height));
  camera.lookAt(toWorld(to.x, to.y, to.height));
  camera.updateMatrixWorld(true);
  camera.updateProjectionMatrix();
  return camera;
}
