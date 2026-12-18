// The live battlefield: the WebGPU renderer, lights, the HUD and the DOM
// events. Everything it decides is in scene.ts, camera.ts, controller.ts
// and panel.ts, which are tested without a GPU (ADR 0025); this file is
// checked by hand on a WebGPU browser.

import {
  AmbientLight,
  Color,
  DirectionalLight,
  PerspectiveCamera,
  Scene,
  WebGPURenderer,
} from 'three/webgpu';
import type { Snapshot } from './bridge-types';
import { PRIMARY, SECONDARY, ViewController } from './controller';
import { meters } from './format';
import { renderPanel } from './panel';
import { pickModel } from './picking';
import { buildBattlefield, markSelection, toWorld } from './scene';
import { theme } from './theme';

export async function showBattlefield(root: HTMLElement, snapshot: Snapshot): Promise<void> {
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
  const panel = doc.createElement('aside');
  panel.className = 'panel';
  panel.hidden = true;
  root.append(canvas, hud, panel);

  const renderer = new WebGPURenderer({ canvas, antialias: true });
  await renderer.init();
  renderer.setPixelRatio(window.devicePixelRatio);

  const scene = new Scene();
  scene.background = new Color(theme.background);
  const table = { width: meters(snapshot.width), depth: meters(snapshot.depth) };
  scene.add(new AmbientLight(0xffffff, 0.6));
  const sun = new DirectionalLight(0xffffff, 1.6);
  sun.position.copy(toWorld(table.width * 0.2, -table.depth * 0.3, 60));
  sun.target.position.copy(toWorld(table.width / 2, table.depth / 2));
  scene.add(sun, sun.target);

  const view = buildBattlefield(snapshot);
  scene.add(view.root);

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

  controller = new ViewController({
    table,
    camera,
    pick: (x, y) => {
      const rect = canvas.getBoundingClientRect();
      const ndc = { x: ((x - rect.left) / rect.width) * 2 - 1, y: -((y - rect.top) / rect.height) * 2 + 1 };
      return pickModel(view, camera, ndc);
    },
    onSelect: (key) => {
      markSelection(view, key);
      renderPanel(panel, snapshot, key);
    },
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
  canvas.addEventListener('pointerup', (e) => controller.pointerUp(e.clientX, e.clientY));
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
    controller.key(e.key);
  });
  topDownButton.addEventListener('click', () => controller.toggleTopDown());

  await renderer.setAnimationLoop(() => renderer.render(scene, camera));
}
