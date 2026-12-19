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
    ...over,
  };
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
