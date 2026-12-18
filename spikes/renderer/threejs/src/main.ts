// SPIKE ONLY: the battlefield drawn with three.js (WebGPU, WebGL2 fallback). Throwaway code.
import * as THREE from "three/webgpu";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import init, { scene_json, distance_text } from "./wasm/spike_bridge.js";

type Model = { id: number; player: "A" | "B"; unit: string; x: number; y: number; base: number; height: number };
type Terrain = { name: string; height: number; corners: [number, number][] };
type Zone = { min: [number, number]; max: [number, number] };
type SceneData = { name: string; width: number; depth: number; zones: { a: Zone; b: Zone }; terrain: Terrain[]; models: Model[] };

await init();
const data: SceneData = JSON.parse(scene_json());
const hud = document.getElementById("hud")!;

// Battlefield (x, y) maps to world (x, 0, -y); height is world y.
const renderer = new THREE.WebGPURenderer({ antialias: true });
renderer.setPixelRatio(devicePixelRatio);
renderer.setSize(innerWidth, innerHeight);
renderer.shadowMap.enabled = true;
document.body.prepend(renderer.domElement);
await renderer.init();
const backend = (renderer.backend as { isWebGPUBackend?: boolean }).isWebGPUBackend ? "WebGPU" : "WebGL2";

const scene = new THREE.Scene();
scene.background = new THREE.Color(0x14171c);
const center = new THREE.Vector3(data.width / 2, 0, -data.depth / 2);
const camera = new THREE.PerspectiveCamera(45, innerWidth / innerHeight, 0.5, 500);
camera.position.set(center.x, 50, center.z + 35);
const controls = new OrbitControls(camera, renderer.domElement);
controls.target.copy(center);
controls.maxPolarAngle = Math.PI / 2 - 0.05;
controls.update();

scene.add(new THREE.AmbientLight(0xffffff, 0.5));
const sun = new THREE.DirectionalLight(0xffffff, 2.5);
sun.position.set(center.x + 20, 40, center.z + 10);
sun.target.position.copy(center);
sun.castShadow = true;
Object.assign(sun.shadow.camera, { left: -40, right: 40, top: 40, bottom: -40 });
sun.shadow.mapSize.set(2048, 2048);
scene.add(sun, sun.target);

const table = new THREE.Mesh(new THREE.PlaneGeometry(data.width, data.depth), new THREE.MeshStandardMaterial({ color: 0x525c47 }));
table.rotation.x = -Math.PI / 2;
table.position.copy(center);
table.receiveShadow = true;
scene.add(table);

for (const [zone, color] of [[data.zones.a, 0x3366ff], [data.zones.b, 0xff4d33]] as const) {
  const [w, d] = [zone.max[0] - zone.min[0], zone.max[1] - zone.min[1]];
  const slab = new THREE.Mesh(new THREE.PlaneGeometry(w, d), new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.25 }));
  slab.rotation.x = -Math.PI / 2;
  slab.position.set(zone.min[0] + w / 2, 0.01, -(zone.min[1] + d / 2));
  scene.add(slab);
}

// Terrain: footprint polygon extruded upward. Shape lives in (x, y); rotating
// -90° about x sends y to -z and the extrusion to +y.
const stone = new THREE.MeshStandardMaterial({ color: 0x8c857a });
for (const t of data.terrain) {
  const shape = new THREE.Shape(t.corners.map(([x, y]) => new THREE.Vector2(x, y)));
  const mesh = new THREE.Mesh(new THREE.ExtrudeGeometry(shape, { depth: t.height, bevelEnabled: false }), stone);
  mesh.rotation.x = -Math.PI / 2;
  mesh.castShadow = mesh.receiveShadow = true;
  scene.add(mesh);
}

// Models: cylinders on round bases.
const mats = {
  A: new THREE.MeshStandardMaterial({ color: 0x4073f2 }),
  B: new THREE.MeshStandardMaterial({ color: 0xe64d33 }),
  selected: new THREE.MeshStandardMaterial({ color: 0xffe64d, emissive: 0x806010 }),
};
const meshes: THREE.Mesh[] = [];
for (const m of data.models) {
  const mesh = new THREE.Mesh(new THREE.CylinderGeometry(m.base / 2, m.base / 2, m.height, 32), mats[m.player]);
  mesh.position.set(m.x, m.height / 2, -m.y);
  mesh.castShadow = true;
  mesh.userData.id = m.id;
  meshes.push(mesh);
  scene.add(mesh);
}

// Picking and HUD.
let selected: number | null = null;
let hovered: number | null = null;
const ray = new THREE.Raycaster();
const pick = (e: PointerEvent): number | null => {
  ray.setFromCamera(new THREE.Vector2((e.clientX / innerWidth) * 2 - 1, -(e.clientY / innerHeight) * 2 + 1), camera);
  return ray.intersectObjects(meshes)[0]?.object.userData.id ?? null;
};
const drawHud = () => {
  let html = `<b>${data.name}</b> · ${data.width} m × ${data.depth} m · ${backend}<br>`;
  if (selected === null) html += "Click a model to select it.";
  else {
    const m = data.models[selected];
    html += `Selected: ${m.unit} (${m.player}) at (${m.x} m, ${m.y} m)`;
    if (hovered !== null && hovered !== selected) html += `<br>Distance to ${data.models[hovered].unit}: <b>${distance_text(selected, hovered)}</b>`;
  }
  hud.innerHTML = html;
  meshes.forEach((mesh, i) => (mesh.material = i === selected ? mats.selected : mats[data.models[i].player]));
};
let down = { x: 0, y: 0 };
renderer.domElement.addEventListener("pointerdown", (e) => (down = { x: e.clientX, y: e.clientY }));
renderer.domElement.addEventListener("pointerup", (e) => {
  if (e.button === 0 && Math.hypot(e.clientX - down.x, e.clientY - down.y) < 4) { selected = pick(e); drawHud(); }
});
renderer.domElement.addEventListener("pointermove", (e) => {
  const h = pick(e);
  if (h !== hovered) { hovered = h; drawHud(); }
});
addEventListener("keydown", (e) => {
  if (e.key === "t") { camera.position.set(controls.target.x, 60, controls.target.z + 0.01); controls.update(); }
});
addEventListener("resize", () => {
  camera.aspect = innerWidth / innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(innerWidth, innerHeight);
});
drawHud();
renderer.setAnimationLoop(() => { controls.update(); renderer.render(scene, camera); });
