// The live page: the WebGPU renderer, lights, the HUD and the DOM events,
// around a match from setup to result. Everything it decides is in
// scene.ts, camera.ts, controller.ts, panel.ts, orders.ts, plan.ts,
// formation.ts, deploy-panel.ts and match-flow.ts, which are tested
// without a GPU (ADR 0025); this file is checked by hand on a WebGPU
// browser.

import { CSS2DObject, CSS2DRenderer } from 'three/addons/renderers/CSS2DRenderer.js';
import {
  AmbientLight,
  Color,
  DirectionalLight,
  Group,
  PerspectiveCamera,
  Scene,
  WebGPURenderer,
} from 'three/webgpu';
import type { Snapshot } from './bridge-types';
import { PRIMARY, SECONDARY, ViewController } from './controller';
import { meters } from './format';
import { MatchFlow, type StartSession } from './match-flow';
import { renderPanel } from './panel';
import { pickModel, pickPoint, pickPreview, pickTable } from './picking';
import { type BattlefieldView, buildBattlefield, drawPlan, drawPreview, markSelection, toWorld } from './scene';
import { theme } from './theme';

/** How high above the ground an objective's label floats, in meters. */
const LABEL_HEIGHT = 2.2;

export interface MatchPageFiles {
  /** The faction names, in file order. */
  factions: string[];
  /** The table with no match on it. */
  table: Snapshot;
  start: StartSession;
}

function section(doc: Document, className: string): HTMLElement {
  const el = doc.createElement('section');
  el.className = className;
  el.hidden = true;
  return el;
}

export async function showMatchPage(root: HTMLElement, files: MatchPageFiles): Promise<void> {
  const doc = root.ownerDocument;
  root.replaceChildren();

  const canvas = doc.createElement('canvas');
  canvas.className = 'battlefield';
  const hud = doc.createElement('div');
  hud.className = 'hud';
  const topDownButton = doc.createElement('button');
  topDownButton.type = 'button';
  topDownButton.textContent = 'Top-down (T)';
  topDownButton.title = 'Look straight down at the battlefield, or back (T)';
  hud.append(topDownButton);
  const side = doc.createElement('div');
  side.className = 'side';
  const panel = doc.createElement('aside');
  panel.className = 'panel';
  panel.hidden = true;
  const elements = {
    setup: section(doc, 'setup notice'),
    banner: section(doc, 'roll-banner'),
    deploy: section(doc, 'deploy-panel'),
    matchBar: section(doc, 'match-bar'),
    turnBar: section(doc, 'turn-bar'),
    unitOrders: section(doc, 'unit-orders'),
    summary: section(doc, 'round-summary'),
    endScreen: section(doc, 'end-screen notice'),
  };
  side.append(elements.banner, elements.deploy, panel, elements.unitOrders);
  const top = doc.createElement('div');
  top.className = 'top';
  top.append(elements.matchBar, elements.turnBar);
  root.append(canvas, hud, top, side, elements.summary, elements.setup, elements.endScreen);

  const renderer = new WebGPURenderer({ canvas, antialias: true });
  await renderer.init();
  renderer.setPixelRatio(window.devicePixelRatio);
  const labelRenderer = new CSS2DRenderer();
  labelRenderer.domElement.className = 'labels';
  root.insertBefore(labelRenderer.domElement, hud);

  const scene = new Scene();
  scene.background = new Color(theme.background);
  const first = files.table;
  const table = { width: meters(first.width), depth: meters(first.depth) };
  scene.add(new AmbientLight(0xffffff, 0.6));
  const sun = new DirectionalLight(0xffffff, 1.6);
  sun.position.copy(toWorld(table.width * 0.2, -table.depth * 0.3, 60));
  sun.target.position.copy(toWorld(table.width / 2, table.depth / 2));
  scene.add(sun, sun.target);

  let view: BattlefieldView = buildBattlefield(first);
  scene.add(view.root, view.plan);
  let selected: string | null = null;

  const camera = new PerspectiveCamera(45, 1, 0.1, 1000);
  let controller: ViewController | undefined;
  const resize = () => {
    const { clientWidth: w, clientHeight: h } = canvas;
    renderer.setSize(w, h, false);
    labelRenderer.setSize(w, h);
    camera.aspect = w / Math.max(h, 1);
    controller?.resized();
  };
  camera.aspect = canvas.clientWidth / Math.max(canvas.clientHeight, 1);
  camera.updateProjectionMatrix();

  /** Redraws the marks, the plan or preview and the panel as they stand. */
  const redraw = () => {
    const s = flow.snapshot;
    const orders = flow.orders;
    markSelection(view, orders?.selected ?? selected, orders?.markedTargets ?? []);
    if (flow.deploying) drawPreview(view, s, flow.deploy!.preview());
    else drawPlan(view, s, orders?.preview() ?? null);
    renderPanel(panel, s, orders?.selected ?? selected);
  };
  const flow: MatchFlow = new MatchFlow({
    elements,
    factions: files.factions,
    table: files.table,
    start: files.start,
    // After every order, and on a new match, the battlefield is drawn again as it now stands.
    onSnapshot: (s) => {
      // A new match starts with nothing selected: model keys repeat from match to match.
      if (s.phase === 'setup') {
        selected = null;
        if (controller) controller.selected = null;
      }
      scene.remove(view.root, view.plan);
      view = buildBattlefield(s);
      scene.add(view.root, view.plan);
      redraw();
    },
    onChange: () => redraw(),
  });

  // One label over each objective's post, kept across redraws.
  const labels = new Group();
  first.objectives.forEach((o, i) => {
    const label = new CSS2DObject(flow.labels.elements[i]!);
    label.position.copy(toWorld(meters(o.at.x), meters(o.at.y), LABEL_HEIGHT));
    labels.add(label);
  });
  scene.add(labels);

  const ndc = (x: number, y: number) => {
    const rect = canvas.getBoundingClientRect();
    return { x: ((x - rect.left) / rect.width) * 2 - 1, y: -((y - rect.top) / rect.height) * 2 + 1 };
  };
  controller = new ViewController({
    table,
    camera,
    // While deploying, a click picks a previewed model or the table under it.
    pick: (x, y) => (flow.deploying ? pickPreview(view, camera, ndc(x, y)) : pickModel(view, camera, ndc(x, y))),
    pickPoint: (x, y) => (flow.deploying ? pickTable(view, camera, ndc(x, y)) : pickPoint(view, camera, ndc(x, y))),
    onSelect: (key) => {
      selected = key;
      if (flow.orders) flow.orders.select(key);
      else redraw();
    },
    orders: flow.routing,
  });
  resize();
  new ResizeObserver(resize).observe(canvas);

  canvas.addEventListener('contextmenu', (e) => e.preventDefault());
  canvas.addEventListener('pointerdown', (e) => {
    if (e.button !== PRIMARY && e.button !== SECONDARY) return;
    // The canvas takes no focus, so drop it from any HUD button: Enter then places or confirms.
    if (doc.activeElement instanceof HTMLElement) doc.activeElement.blur();
    canvas.setPointerCapture(e.pointerId);
    controller.pointerDown(e.button, e.clientX, e.clientY);
  });
  canvas.addEventListener('pointermove', (e) => controller.pointerMove(e.clientX, e.clientY));
  canvas.addEventListener('pointerup', (e) => controller.pointerUp(e.clientX, e.clientY, e.shiftKey));
  canvas.addEventListener(
    'wheel',
    (e) => {
      e.preventDefault();
      controller.wheel(e.deltaY);
    },
    { passive: false },
  );
  doc.addEventListener('keydown', (e) => {
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLSelectElement) return;
    if (e.key === 'Enter' && e.target instanceof HTMLButtonElement) return;
    controller.key(e.key);
  });
  topDownButton.addEventListener('click', () => controller.toggleTopDown());

  await renderer.setAnimationLoop(() => {
    renderer.render(scene, camera);
    labelRenderer.render(scene, camera);
  });
}
