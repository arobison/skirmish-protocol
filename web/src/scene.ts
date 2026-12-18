// Turns a snapshot into three.js objects. Rules x and y map to three.js x
// and -z, with y up, so looking straight down with player B's edge at the
// top of the screen keeps +x to the right. Lengths become meters.

import {
  BoxGeometry,
  CylinderGeometry,
  ExtrudeGeometry,
  Group,
  Mesh,
  MeshStandardMaterial,
  RingGeometry,
  Shape,
  Vector3,
} from 'three/webgpu';
import type { ModelView, Snapshot } from './bridge-types';
import { meters, modelKey } from './format';
import { theme } from './theme';

/** How thick the table is drawn, below ground level. */
const TABLE_THICKNESS = 0.5;
const POST_HEIGHT = 1.5;
const POST_RADIUS = 0.15;
/** Half the width of an objective's ring line. */
const RING_HALF_WIDTH = 0.05;
/** Lifts flat rings off the table so they don't flicker into it. */
const RING_LIFT = 0.02;

/** A rules point (meters) at a height, as a three.js position. */
export function toWorld(x: number, y: number, height = 0): Vector3 {
  return new Vector3(x, height, -y);
}

/** How a model is marked while a model is selected. */
export type Mark = 'selected' | 'unit' | 'none';

export interface DrawnModel {
  key: string;
  unit: number;
  mesh: Mesh<CylinderGeometry, MeshStandardMaterial>;
  /** The ring at its base that shows a mark. */
  ring: Mesh<RingGeometry, MeshStandardMaterial>;
  mark: Mark;
}

export interface DrawnObjective {
  name: string;
  post: Mesh;
  ring: Mesh<RingGeometry, MeshStandardMaterial>;
}

export interface BattlefieldView {
  root: Group;
  table: Mesh<BoxGeometry, MeshStandardMaterial>;
  terrain: Mesh<ExtrudeGeometry, MeshStandardMaterial>[];
  objectives: DrawnObjective[];
  /** Every drawn model, by key. Destroyed models are not here. */
  models: Map<string, DrawnModel>;
  /** What a click can hit: the table, terrain and models. */
  pickables: Mesh[];
}

function material(color: number): MeshStandardMaterial {
  return new MeshStandardMaterial({ color, roughness: 0.85 });
}

function drawTable(snapshot: Snapshot) {
  const width = meters(snapshot.width);
  const depth = meters(snapshot.depth);
  const table = new Mesh(new BoxGeometry(width, TABLE_THICKNESS, depth), material(theme.table));
  table.position.copy(toWorld(width / 2, depth / 2, -TABLE_THICKNESS / 2));
  table.userData = { kind: 'table' };
  return table;
}

function drawTerrain(snapshot: Snapshot) {
  return snapshot.terrain.map((piece) => {
    const shape = new Shape();
    piece.corners.forEach((c, i) => {
      const [x, y] = [meters(c.x), meters(c.y)];
      if (i === 0) shape.moveTo(x, y);
      else shape.lineTo(x, y);
    });
    shape.closePath();
    const geometry = new ExtrudeGeometry(shape, {
      depth: meters(piece.height),
      bevelEnabled: false,
    });
    // Shape (x, y) extruded along z becomes (x, z, -y): the outline on the
    // ground, raised to its height.
    geometry.rotateX(-Math.PI / 2);
    const mesh = new Mesh(geometry, material(theme.terrain));
    mesh.userData = { kind: 'terrain', name: piece.name };
    return mesh;
  });
}

function flatRing(inner: number, outer: number, color: number) {
  const geometry = new RingGeometry(inner, outer, 64);
  geometry.rotateX(-Math.PI / 2);
  return new Mesh(geometry, material(color));
}

function drawObjectives(snapshot: Snapshot): DrawnObjective[] {
  return snapshot.objectives.map((o) => {
    const [x, y] = [meters(o.at.x), meters(o.at.y)];
    const post = new Mesh(
      new CylinderGeometry(POST_RADIUS, POST_RADIUS, POST_HEIGHT, 12),
      material(theme.objectivePost),
    );
    post.position.copy(toWorld(x, y, POST_HEIGHT / 2));
    post.userData = { kind: 'objective', name: o.name };
    const range = meters(o.controlRange);
    const ring = flatRing(range - RING_HALF_WIDTH, range + RING_HALF_WIDTH, theme.objectiveRing);
    ring.position.copy(toWorld(x, y, RING_LIFT));
    ring.userData = { kind: 'objective-ring', name: o.name, radius: range };
    return { name: o.name, post, ring };
  });
}

function drawModel(model: ModelView, color: number): DrawnModel | null {
  if (!model.onBattlefield || model.at == null) return null;
  const radius = meters(model.base) / 2;
  const height = meters(model.height);
  const bottom = meters(model.elevation);
  const [x, y] = [meters(model.at.x), meters(model.at.y)];
  const mesh = new Mesh(new CylinderGeometry(radius, radius, height, 24), material(color));
  mesh.position.copy(toWorld(x, y, bottom + height / 2));
  const key = modelKey(model);
  mesh.userData = { kind: 'model', key };
  const ring = flatRing(radius + 0.05, radius + 0.2, theme.selectedRing);
  ring.position.copy(toWorld(x, y, bottom + RING_LIFT));
  ring.userData = { kind: 'model-ring', key };
  ring.visible = false;
  return { key, unit: model.unit, mesh, ring, mark: 'none' };
}

/** Builds the three.js objects for a snapshot. */
export function buildBattlefield(snapshot: Snapshot): BattlefieldView {
  const root = new Group();
  const table = drawTable(snapshot);
  const terrain = drawTerrain(snapshot);
  const objectives = drawObjectives(snapshot);
  const owners = new Map(snapshot.units.map((u) => [u.id, u.owner]));
  const models = new Map<string, DrawnModel>();
  for (const model of snapshot.models) {
    const owner = owners.get(model.unit);
    if (owner === undefined) continue;
    const drawn = drawModel(model, theme.owner[owner]);
    if (drawn) models.set(drawn.key, drawn);
  }

  root.add(table, ...terrain);
  for (const o of objectives) root.add(o.post, o.ring);
  for (const m of models.values()) root.add(m.mesh, m.ring);
  root.updateMatrixWorld(true);

  const pickables: Mesh[] = [table, ...terrain, ...[...models.values()].map((m) => m.mesh)];
  return { root, table, terrain, objectives, models, pickables };
}

/**
 * Marks the selected model and the rest of its unit; every other model is
 * unmarked. `selected` null clears every mark.
 */
export function markSelection(view: BattlefieldView, selected: string | null): void {
  const unit = selected == null ? undefined : view.models.get(selected)?.unit;
  for (const m of view.models.values()) {
    m.mark = m.key === selected ? 'selected' : unit !== undefined && m.unit === unit ? 'unit' : 'none';
    const glow = m.mark === 'selected' ? theme.selectedGlow : m.mark === 'unit' ? theme.unitGlow : 0x000000;
    m.mesh.material.emissive.setHex(glow);
    m.mesh.material.emissiveIntensity = m.mark === 'none' ? 0 : 0.35;
    m.ring.visible = m.mark !== 'none';
    m.ring.material.color.setHex(m.mark === 'selected' ? theme.selectedRing : theme.unitRing);
  }
}
