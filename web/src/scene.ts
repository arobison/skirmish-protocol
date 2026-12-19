// Turns a snapshot into three.js objects. Rules x and y map to three.js x
// and -z, with y up, so looking straight down with player B's edge at the
// top of the screen keeps +x to the right. Lengths become meters.

import {
  BoxGeometry,
  BufferGeometry,
  CylinderGeometry,
  ExtrudeGeometry,
  Group,
  Line,
  LineBasicMaterial,
  Mesh,
  MeshStandardMaterial,
  PlaneGeometry,
  RingGeometry,
  Shape,
  Vector3,
} from 'three/webgpu';
import type { ModelView, Owner, Point, Snapshot } from './bridge-types';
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

/** How a model is marked: selected, the rest of its unit, an open target, or not at all. */
export type Mark = 'selected' | 'unit' | 'target' | 'none';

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

/** A deployment zone drawn on the table (spec: match-flow). */
export interface DrawnZone {
  owner: Owner;
  mesh: Mesh<PlaneGeometry, MeshStandardMaterial>;
}

export interface BattlefieldView {
  root: Group;
  table: Mesh<BoxGeometry, MeshStandardMaterial>;
  /** Both deployment zones while players deploy; empty otherwise. */
  zones: DrawnZone[];
  terrain: Mesh<ExtrudeGeometry, MeshStandardMaterial>[];
  objectives: DrawnObjective[];
  /** Every drawn model, by key. Destroyed models are not here. */
  models: Map<string, DrawnModel>;
  /** What a click can hit: the table, terrain, models and planned bases. */
  pickables: Mesh[];
  /** The planned order's paths and end bases (spec: order-input); add it to the scene beside `root`. */
  plan: Group;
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

/** Lifts zones off the table, below objective rings. */
const ZONE_LIFT = 0.01;

/** Both deployment zones as see-through quads in their owners' colors, only while deploying. */
function drawZones(snapshot: Snapshot): DrawnZone[] {
  if (snapshot.phase !== 'deploying') return [];
  return snapshot.zones.map((z) => {
    const [x0, y0, x1, y1] = [meters(z.min.x), meters(z.min.y), meters(z.max.x), meters(z.max.y)];
    const geometry = new PlaneGeometry(x1 - x0, y1 - y0);
    geometry.rotateX(-Math.PI / 2);
    const material = new MeshStandardMaterial({ color: theme.owner[z.owner], transparent: true, opacity: 0.25 });
    const mesh = new Mesh(geometry, material);
    mesh.position.copy(toWorld((x0 + x1) / 2, (y0 + y1) / 2, ZONE_LIFT));
    mesh.userData = { kind: 'zone', owner: z.owner };
    return { owner: z.owner, mesh };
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
  const zones = drawZones(snapshot);
  const owners = new Map(snapshot.units.map((u) => [u.id, u.owner]));
  const models = new Map<string, DrawnModel>();
  for (const model of snapshot.models) {
    const owner = owners.get(model.unit);
    if (owner === undefined) continue;
    const drawn = drawModel(model, theme.owner[owner]);
    if (drawn) models.set(drawn.key, drawn);
  }

  root.add(table, ...terrain);
  for (const z of zones) root.add(z.mesh);
  for (const o of objectives) root.add(o.post, o.ring);
  for (const m of models.values()) root.add(m.mesh, m.ring);
  root.updateMatrixWorld(true);

  // The plan is drawn beside the battlefield, not in it: it is not part of the match.
  const plan = new Group();
  const pickables: Mesh[] = [table, ...terrain, ...[...models.values()].map((m) => m.mesh)];
  return { root, table, zones, terrain, objectives, models, pickables, plan };
}

const RING_COLOR: Record<Mark, number> = {
  selected: theme.selectedRing,
  unit: theme.unitRing,
  target: theme.targetRing,
  none: theme.unitRing,
};

const GLOW: Record<Mark, number> = {
  selected: theme.selectedGlow,
  unit: theme.unitGlow,
  target: theme.targetGlow,
  none: 0x000000,
};

/**
 * Marks the selected model and the rest of its unit, and every model of
 * the `targets` units; every other model is unmarked. `selected` null
 * and no targets clears every mark.
 */
export function markSelection(view: BattlefieldView, selected: string | null, targets: readonly number[] = []): void {
  const unit = selected == null ? undefined : view.models.get(selected)?.unit;
  for (const m of view.models.values()) {
    m.mark =
      m.key === selected
        ? 'selected'
        : unit !== undefined && m.unit === unit
          ? 'unit'
          : targets.includes(m.unit)
            ? 'target'
            : 'none';
    m.mesh.material.emissive.setHex(GLOW[m.mark]);
    m.mesh.material.emissiveIntensity = m.mark === 'none' ? 0 : 0.35;
    m.ring.visible = m.mark !== 'none';
    m.ring.material.color.setHex(RING_COLOR[m.mark]);
  }
}

/** How the scene is told about a planned order: each path from where its model stands. */
export interface PlanDrawing {
  unit: number;
  paths: { model: number; from: { x: number; y: number }; points: { x: number; y: number }[] }[];
  refused: boolean;
}

/** Lifts path lines off the table so they don't flicker into it. */
const PATH_LIFT = 0.05;

/**
 * Draws a planned order: a line along each path and a see-through base
 * where each model would end, in the warning color if the rules refuse
 * the plan. The end bases can be clicked like the models they stand for.
 * `plan` null clears the drawing.
 */
export function drawPlan(view: BattlefieldView, snapshot: Snapshot, plan: PlanDrawing | null): void {
  for (const child of [...view.plan.children]) view.plan.remove(child);
  view.pickables = view.pickables.filter((p) => !(p.userData as { ghost?: boolean }).ghost);
  if (!plan) return;
  const color = plan.refused ? theme.refused : theme.planned;
  for (const path of plan.paths) {
    const model = snapshot.models.find((m) => m.unit === plan.unit && m.index === path.model);
    if (!model) continue;
    const corners = [path.from, ...path.points].map((p) => toWorld(meters(p.x), meters(p.y), PATH_LIFT));
    const line = new Line(new BufferGeometry().setFromPoints(corners), new LineBasicMaterial({ color }));
    line.userData = { kind: 'plan-path', key: modelKey(model) };
    const end = path.points[path.points.length - 1]!;
    const radius = meters(model.base) / 2;
    const height = meters(model.height);
    const ghostMaterial = new MeshStandardMaterial({ color, transparent: true, opacity: 0.45 });
    const ghost = new Mesh(new CylinderGeometry(radius, radius, height, 24), ghostMaterial);
    ghost.position.copy(toWorld(meters(end.x), meters(end.y), height / 2));
    ghost.userData = { kind: 'model', key: modelKey(model), ghost: true };
    view.plan.add(line, ghost);
    view.pickables.push(ghost);
  }
  view.plan.updateMatrixWorld(true);
}

/** What the scene is told about a deployment preview (deploy-panel.ts). */
export interface PreviewDrawing {
  unit: number;
  positions: Point[];
  refused: boolean;
  /** The previewed model picked to move on its own, if any. */
  picked: number | null;
}

/**
 * Draws a deployment preview: a see-through model at each previewed
 * position, in the warning color if the rules refuse it, the picked model
 * ringed. Each can be clicked (kind "preview", key "preview:<index>").
 * `preview` null clears it.
 */
export function drawPreview(view: BattlefieldView, snapshot: Snapshot, preview: PreviewDrawing | null): void {
  drawPlan(view, snapshot, null);
  if (!preview) return;
  const color = preview.refused ? theme.refused : theme.planned;
  preview.positions.forEach((at, index) => {
    const model = snapshot.models.find((m) => m.unit === preview.unit && m.index === index);
    if (!model) return;
    const radius = meters(model.base) / 2;
    const height = meters(model.height);
    const ghost = new Mesh(
      new CylinderGeometry(radius, radius, height, 24),
      new MeshStandardMaterial({ color, transparent: true, opacity: 0.55 }),
    );
    ghost.position.copy(toWorld(meters(at.x), meters(at.y), height / 2));
    ghost.userData = { kind: 'preview', key: `preview:${index}`, ghost: true };
    view.plan.add(ghost);
    view.pickables.push(ghost);
    if (preview.picked === index) {
      const ring = flatRing(radius + 0.05, radius + 0.2, theme.selectedRing);
      ring.position.copy(toWorld(meters(at.x), meters(at.y), RING_LIFT));
      ring.userData = { kind: 'preview-ring', key: `preview:${index}` };
      view.plan.add(ring);
    }
  });
  view.plan.updateMatrixWorld(true);
}
