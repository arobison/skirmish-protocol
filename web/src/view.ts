// The live battlefield: the WebGPU renderer, lights, the HUD and the DOM
// events. Everything it decides is in scene.ts, camera.ts, controller.ts,
// panel.ts, orders.ts and plan.ts, which are tested without a GPU (ADR
// 0025); this file is checked by hand on a WebGPU browser.

import {
  AmbientLight,
  Color,
  DirectionalLight,
  PerspectiveCamera,
  Scene,
  WebGPURenderer,
} from 'three/webgpu';
import { PRIMARY, SECONDARY, ViewController } from './controller';
import { meters } from './format';
import { OrderInput } from './orders';
import { renderPanel } from './panel';
import { pickModel, pickPoint } from './picking';
import { type BattlefieldView, buildBattlefield, drawPlan, markSelection, toWorld } from './scene';
import type { MatchStore } from './store';
import { theme } from './theme';

export async function showBattlefield(root: HTMLElement, store: MatchStore): Promise<void> {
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
  const turnBar = doc.createElement('section');
  turnBar.className = 'turn-bar';
  const unitOrders = doc.createElement('section');
  unitOrders.className = 'unit-orders';
  unitOrders.hidden = true;
  side.append(panel, unitOrders);
  root.append(canvas, hud, turnBar, side);

  const renderer = new WebGPURenderer({ canvas, antialias: true });
  await renderer.init();
  renderer.setPixelRatio(window.devicePixelRatio);

  const scene = new Scene();
  scene.background = new Color(theme.background);
  const first = store.snapshot;
  const table = { width: meters(first.width), depth: meters(first.depth) };
  scene.add(new AmbientLight(0xffffff, 0.6));
  const sun = new DirectionalLight(0xffffff, 1.6);
  sun.position.copy(toWorld(table.width * 0.2, -table.depth * 0.3, 60));
  sun.target.position.copy(toWorld(table.width / 2, table.depth / 2));
  scene.add(sun, sun.target);

  let view: BattlefieldView = buildBattlefield(first);
  scene.add(view.root, view.plan);

  const camera = new PerspectiveCamera(45, 1, 0.1, 1000);
  const resize = () => {
    const { clientWidth: w, clientHeight: h } = canvas;
    renderer.setSize(w, h, false);
    camera.aspect = w / Math.max(h, 1);
    controller?.resized();
  };
  let controller: ViewController | undefined;
  camera.aspect = canvas.clientWidth / Math.max(canvas.clientHeight, 1);
  camera.updateProjectionMatrix();

  /** Redraws the marks, the plan and the panel for the selection and plan as they stand. */
  const redraw = () => {
    markSelection(view, orders.selected, orders.markedTargets);
    drawPlan(view, store.snapshot, orders.preview());
    renderPanel(panel, store.snapshot, orders.selected);
  };
  const orders: OrderInput = new OrderInput({ bar: turnBar, controls: unitOrders, store, onChange: () => redraw() });
  // After every order, the battlefield is drawn again as the match now stands.
  store.subscribe((snapshot) => {
    scene.remove(view.root, view.plan);
    view = buildBattlefield(snapshot);
    scene.add(view.root, view.plan);
    redraw();
  });

  const ndc = (x: number, y: number) => {
    const rect = canvas.getBoundingClientRect();
    return { x: ((x - rect.left) / rect.width) * 2 - 1, y: -((y - rect.top) / rect.height) * 2 + 1 };
  };
  controller = new ViewController({
    table,
    camera,
    pick: (x, y) => pickModel(view, camera, ndc(x, y)),
    pickPoint: (x, y) => pickPoint(view, camera, ndc(x, y)),
    onSelect: (key) => orders.select(key),
    orders,
  });
  resize();
  new ResizeObserver(resize).observe(canvas);

  canvas.addEventListener('contextmenu', (e) => e.preventDefault());
  canvas.addEventListener('pointerdown', (e) => {
    if (e.button !== PRIMARY && e.button !== SECONDARY) return;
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
    if (e.target instanceof HTMLInputElement) return;
    if (e.key === 'Enter' && e.target instanceof HTMLButtonElement) return;
    controller.key(e.key);
  });
  topDownButton.addEventListener('click', () => controller.toggleTopDown());

  await renderer.setAnimationLoop(() => renderer.render(scene, camera));
}
