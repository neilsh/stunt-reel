// The plane toy: a lil-gui editor over one plane recipe row, built by the stunt-plane-wasm
// generator and drawn with three.js. "Modern" lights the generator's smooth palette colours with a
// sun and sky fill, as the modern look does; "Mode 13h" shows the flat palette colours as built.
import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { GLTFExporter } from "three/examples/jsm/exporters/GLTFExporter.js";
import GUI from "lil-gui";
import init, { build_plane, committed_planes, plane_row_toml } from "../../wasm/plane/stunt_plane_wasm.js";
import * as S from "./schema";

type Plane = { id: number; aircraft: string; min: number[]; max: number[]; spec: any };

await init();
const planes: Plane[] = JSON.parse(committed_planes());

const canvas = document.getElementById("view") as HTMLCanvasElement;
const status = document.getElementById("status")!;
const tomlBox = document.getElementById("toml") as HTMLTextAreaElement;
const guiHost = document.getElementById("gui")!;
const handle = document.getElementById("handle")!;
const phone = window.matchMedia("(max-width: 700px)");

// The phone sheet's handle collapses the controls to give the plane the whole screen.
handle.addEventListener("click", () => {
  const collapsed = document.body.classList.toggle("collapsed");
  handle.textContent = collapsed ? "Show controls" : "Hide controls";
  handle.setAttribute("aria-expanded", String(!collapsed));
});

const renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
renderer.setPixelRatio(window.devicePixelRatio);
const scene = new THREE.Scene();
const camera = new THREE.PerspectiveCamera(40, 1, 0.05, 500);
const controls = new OrbitControls(camera, canvas);
controls.enableDamping = true;
controls.autoRotate = true; // a slow orbit, a turn a minute at 60 fps; the editor can stop it
controls.autoRotateSpeed = 1;

// Sky gradient, as the modern look's sky: horizon haze to a deeper zenith.
const sky = new THREE.Mesh(
  new THREE.SphereGeometry(200, 32, 16),
  new THREE.ShaderMaterial({
    side: THREE.BackSide,
    depthWrite: false,
    vertexShader: "varying vec3 d; void main(){ d = normalize(position); gl_Position = projectionMatrix * modelViewMatrix * vec4(position,1.); }",
    fragmentShader: "varying vec3 d; void main(){ float t = clamp(d.y,0.,1.); gl_FragColor = vec4(mix(vec3(.78,.86,.93), vec3(.33,.55,.82), pow(t,.6)),1.); }",
  }),
);
scene.add(sky);
const ground = new THREE.Mesh(new THREE.CircleGeometry(60, 48), new THREE.MeshBasicMaterial({ color: 0x6f8a55 }));
ground.rotation.x = -Math.PI / 2;
scene.add(ground);
const grid = new THREE.GridHelper(40, 40, 0x56703f, 0x56703f);
grid.position.y = 0.002;
scene.add(grid);
const boxHelper = new THREE.Box3Helper(new THREE.Box3(), 0xffffff);
scene.add(boxHelper);

// Modern: the shade the generator lit each corner with, plus the modern look's sun gain, sky fill
// and a soft highlight; the sun is above, ahead and to the right.
const SUN = new THREE.Vector3(0.45, 0.8, 0.4).normalize();
const modernMaterial = new THREE.ShaderMaterial({
  vertexColors: true,
  side: THREE.DoubleSide,
  uniforms: { sun: { value: SUN } },
  vertexShader: `
    varying vec3 vColor; varying vec3 vNormal; varying vec3 vView;
    void main() {
      vColor = color;
      vNormal = normalize(mat3(modelMatrix) * normal);
      vec4 world = modelMatrix * vec4(position, 1.0);
      vView = normalize(cameraPosition - world.xyz);
      gl_Position = projectionMatrix * viewMatrix * world;
    }`,
  fragmentShader: `
    uniform vec3 sun; varying vec3 vColor; varying vec3 vNormal; varying vec3 vView;
    void main() {
      vec3 n = normalize(vNormal);
      if (!gl_FrontFacing) n = -n;
      float lambert = max(dot(n, sun), 0.0);
      float fill = mix(0.9, 1.05, n.y * 0.5 + 0.5);
      vec3 base = pow(vColor, vec3(2.2));
      vec3 lit = base * (fill * 0.75 + lambert * 0.45) * mix(vec3(1.0), vec3(0.85, 0.92, 1.05), 0.25);
      float spec = pow(max(dot(reflect(-sun, n), vView), 0.0), 40.0) * 0.35;
      gl_FragColor = vec4(pow(lit + spec, vec3(1.0 / 2.2)), 1.0);
    }`,
});
const flatMaterial = new THREE.MeshBasicMaterial({ vertexColors: true, side: THREE.DoubleSide });

const plane = new THREE.Mesh(new THREE.BufferGeometry(), modernMaterial);
scene.add(plane);
let rest = new Float32Array();
let joints = new Float32Array();

const state = {
  pick: 0,
  look: "modern",
  spin: true,
  id: 0,
  aircraft: "",
  min: [-4, 0, -4],
  max: [4, 2, 4],
  spec: {} as any,
};

function rebuild() {
  try {
    const smooth = state.look === "modern";
    const g = build_plane(JSON.stringify(state.spec), new Float32Array(state.min), new Float32Array(state.max), smooth);
    const geometry = new THREE.BufferGeometry();
    rest = g.positions();
    geometry.setAttribute("position", new THREE.BufferAttribute(rest.slice(), 3));
    geometry.setAttribute("color", new THREE.BufferAttribute(Float32Array.from(g.colors(), (c) => c / 255), 3));
    const normals = g.normals();
    if (normals.length) geometry.setAttribute("normal", new THREE.BufferAttribute(normals, 3));
    else geometry.setAttribute("normal", new THREE.BufferAttribute(new Float32Array(rest.length), 3));
    geometry.setIndex(new THREE.BufferAttribute(g.indices(), 1));
    joints = g.joints();
    g.free();
    plane.geometry.dispose();
    plane.geometry = geometry;
    plane.material = smooth ? modernMaterial : flatMaterial;
    boxHelper.box.set(new THREE.Vector3(...state.min), new THREE.Vector3(...state.max));
    status.textContent = `${hex(state.id)} ${state.aircraft} · ${geometry.index!.count / 3} triangles`;
    status.className = "";
  } catch (e) {
    status.textContent = String(e);
    status.className = "error";
  }
}

function hex(id: number) {
  return "0x" + id.toString(16).toUpperCase().padStart(4, "0");
}

function frame(boxMin: number[], boxMax: number[]) {
  const size = Math.max(boxMax[0] - boxMin[0], boxMax[1] - boxMin[1], boxMax[2] - boxMin[2]);
  const c = new THREE.Vector3((boxMin[0] + boxMax[0]) / 2, (boxMin[1] + boxMax[1]) / 2, (boxMin[2] + boxMax[2]) / 2);
  controls.target.copy(c);
  camera.position.set(c.x + size * 1.1, c.y + size * 0.6, c.z + size * 1.3);
  camera.near = size / 100;
  camera.far = size * 200;
  camera.updateProjectionMatrix();
  const s = Math.max(1, size / 4);
  sky.scale.setScalar(s);
  ground.scale.setScalar(s);
  grid.scale.setScalar(s);
}

// Propellers (bank operand 0x14): turn each one's vertices about its pivot and axis from their
// rest positions. Gear hinges (0x18, 0x1A) stay at rest, gear down.
const PROPELLER = 0x14;
const q = new THREE.Quaternion();
const v = new THREE.Vector3();
const axis = new THREE.Vector3();
function spin(t: number) {
  if (!joints.length) return;
  const pos = plane.geometry.getAttribute("position") as THREE.BufferAttribute;
  for (let p = 0; p < joints.length; p += 9) {
    const [px, py, pz, ax, ay, az, off, count, operand] = joints.subarray(p, p + 9);
    if (operand !== PROPELLER) continue;
    q.setFromAxisAngle(axis.set(ax, ay, az), state.spin ? t * 0.02 : 0);
    for (let i = off; i < off + count; i++) {
      v.set(rest[i * 3] - px, rest[i * 3 + 1] - py, rest[i * 3 + 2] - pz).applyQuaternion(q);
      pos.setXYZ(i, v.x + px, v.y + py, v.z + pz);
    }
  }
  pos.needsUpdate = true;
}

// ---- the editor ----
let gui: GUI;
function slider(folder: GUI, obj: any, key: string, r: S.Range, label = key) {
  return folder.add(obj, key, r[0], r[1], r[2]).name(label).onChange(rebuild);
}
function pair(folder: GUI, obj: any, key: string, r: S.Range, names: [string, string]) {
  const proxy = { a: obj[key][0], b: obj[key][1] };
  folder.add(proxy, "a", r[0], r[1], r[2]).name(`${key} ${names[0]}`).onChange((x: number) => { obj[key][0] = x; rebuild(); });
  folder.add(proxy, "b", r[0], r[1], r[2]).name(`${key} ${names[1]}`).onChange((x: number) => { obj[key][1] = x; rebuild(); });
}
function choice(folder: GUI, obj: any, key: string, options: string[]) {
  return folder.add(obj, key, options).onChange(rebuild);
}
function optional(parent: GUI, name: string, make: () => any, fill: (f: GUI, o: any) => void) {
  const f = parent.addFolder(name);
  const toggle = { on: state.spec[name] != null };
  f.add(toggle, "on").name("present").onChange((on: boolean) => {
    if (on) state.spec[name] = make();
    else delete state.spec[name];
    buildGui();
    rebuild();
  });
  if (toggle.on) fill(f, state.spec[name]);
  f.close();
}

// A top-level folder's title without its count, so "wings (2)" stays the same section after an add.
function section(f: GUI) {
  return f._title.replace(/ \(\d+\)$/, "");
}

// Drops wing `i` and the engines on it, renumbering the engines on later wings.
function removeWing(i: number) {
  state.spec.wings.splice(i, 1);
  state.spec.engines = (state.spec.engines ?? [])
    .filter((e: any) => e.on !== i)
    .map((e: any) => (typeof e.on === "number" && e.on > i ? { ...e, on: e.on - 1 } : e));
}

function buildGui() {
  const open = gui ? gui.save() : null;
  // lil-gui's save() keeps values, not which folders are open, so keep the open top-level titles.
  const opened = gui ? new Set(gui.folders.filter((f) => !f._closed).map(section)) : null;
  gui?.destroy();
  gui = new GUI({ title: "Plane", container: guiHost });
  gui.add(state, "pick", Object.fromEntries(planes.map((p, i) => [`${hex(p.id)} ${p.aircraft}`, i]))).name("committed plane").onChange(load);
  gui.add(state, "look", ["modern", "mode13h"]).onChange(rebuild);
  gui.add(state, "spin").name("spin propellers");
  gui.add(controls, "autoRotate").name("orbit camera");
  gui.add({ copy }, "copy").name("Copy as TOML");
  gui.add({ glb }, "glb").name("Download .glb");
  // The box edits as a centre and a size per axis; props/planes.toml keeps min and max.
  const box = gui.addFolder("box (metres, from props/planes.toml)");
  for (const [k, label] of [[0, "x"], [1, "y"], [2, "z"]] as const) {
    const axis = {
      centre: (state.min[k] + state.max[k]) / 2,
      size: state.max[k] - state.min[k],
    };
    const apply = () => {
      state.min[k] = axis.centre - axis.size / 2;
      state.max[k] = axis.centre + axis.size / 2;
      rebuild();
    };
    box.add(axis, "centre", -40, 40, 0.1).name(`centre ${label}`).onChange(apply);
    box.add(axis, "size", 0, 80, 0.1).name(`size ${label}`).onChange(apply);
  }
  box.close();
  const general = gui.addFolder("plane");
  state.spec.gear ??= "taildragger";
  state.spec.struts ??= false;
  choice(general, state.spec, "gear", S.GEARS);
  general.add(state.spec, "struts").onChange(rebuild);

  optional(gui, "fuselage", S.newFuselage, (f, o) => {
    pair(f, o, "z", S.SHARE, ["tail", "nose"]);
    slider(f, o, "y", S.SHARE);
    slider(f, o, "half_width", [0, 0.5, 0.005]);
    slider(f, o, "half_height", [0, 0.5, 0.005]);
    choice(f, o, "profile", S.PROFILES);
    choice(f, o, "nose", S.NOSES);
    choice(f, o, "paint", S.RAMPS);
  });
  optional(gui, "canopy", S.newCanopy, (f, o) => {
    choice(f, o, "kind", S.CANOPIES);
    pair(f, o, "along", S.SHARE, ["back", "front"]);
  });
  optional(gui, "tail", S.newTail, (f, o) => {
    choice(f, o, "kind", S.TAILS);
    slider(f, o, "fin_height", S.SHARE);
    slider(f, o, "fin_chord", S.SHARE, "fin_chord (of fuselage)");
    slider(f, o, "tailplane_span", S.SHARE);
    slider(f, o, "tailplane_chord", S.SHARE, "tailplane_chord (of fuselage)");
    choice(f, o, "paint", S.RAMPS);
  });

  state.spec.wings ??= [];
  const wings = gui.addFolder(`wings (${state.spec.wings.length})`);
  wings.add({ add: () => { state.spec.wings.push(S.newWing()); buildGui(); rebuild(); } }, "add").name("+ add wing");
  state.spec.wings.forEach((w: any, i: number) => {
    const f = wings.addFolder(`wing ${i + 1}`);
    w.gap ??= 0;
    slider(f, w, "mount", S.SIGNED, "mount (low -1, high 1)");
    slider(f, w, "gap", S.SIGNED, "gap (added to mount height)");
    slider(f, w, "along", S.SHARE, "along fuselage");
    slider(f, w, "span", S.SHARE);
    pair(f, w, "chord", S.SHARE, ["root", "tip"]);
    slider(f, w, "sweep", S.SIGNED);
    slider(f, w, "dihedral", S.SIGNED);
    const gull = { on: w.gull != null };
    f.add(gull, "on").name("gull").onChange((on: boolean) => {
      if (on) w.gull = [0.3, 0.1];
      else delete w.gull;
      buildGui();
      rebuild();
    });
    if (w.gull) pair(f, w, "gull", S.SHARE, ["at", "drop"]);
    choice(f, w, "paint", S.RAMPS);
    f.add({ remove: () => { removeWing(i); buildGui(); rebuild(); } }, "remove").name("remove wing");
    f.close();
  });

  state.spec.engines ??= [];
  const engines = gui.addFolder(`engines (${state.spec.engines.length})`);
  engines.add({ add: () => { state.spec.engines.push(S.newEngine()); buildGui(); rebuild(); } }, "add").name("+ add engine");
  state.spec.engines.forEach((e: any, i: number) => {
    const f = engines.addFolder(`engine ${i + 1}`);
    choice(f, e, "kind", S.ENGINES);
    const anchors: Record<string, string | number> = { nose: "nose", fuselage: "fuselage" };
    state.spec.wings.forEach((_: any, w: number) => { anchors[`wing ${w + 1}`] = w; });
    f.add(e, "on", anchors).name("on").onChange(() => { buildGui(); rebuild(); });
    e.mirror ??= false;
    f.add(e, "mirror").name("mirrored pair").onChange(rebuild);
    for (const [k, label] of S.engineAxes(e.on)) {
      f.add(e.at, k, -1, 1, 0.01).name(label).onChange(rebuild);
    }
    slider(f, e, "length", S.SHARE);
    slider(f, e, "radius", [0, 0.5, 0.005]);
    f.add({ remove: () => { state.spec.engines.splice(i, 1); buildGui(); rebuild(); } }, "remove").name("remove engine");
    f.close();
  });
  if (open) {
    try { gui.load(open); } catch { /* the folders changed */ }
  }
  // On a phone one section is open at a time, so the sheet stays short.
  for (const f of gui.folders) {
    f.onOpenClose((changed: GUI) => {
      if (changed !== f || changed._closed || !phone.matches) return;
      for (const other of gui.folders) if (other !== f) other.close();
    });
  }
  if (opened) for (const f of gui.folders) f.open(opened.has(section(f)));
  else if (phone.matches) for (const f of gui.folders) f.close();
}

function load(i: number) {
  const p = planes[i];
  state.pick = i;
  state.id = p.id;
  state.aircraft = p.aircraft;
  state.min = [...p.min];
  state.max = [...p.max];
  state.spec = structuredClone(p.spec);
  gui?.destroy();
  gui = undefined as any;
  buildGui();
  frame(state.min, state.max);
  rebuild();
}

async function copy() {
  try {
    const text = plane_row_toml(JSON.stringify(state.spec), state.id, state.aircraft);
    tomlBox.value = text;
    tomlBox.style.display = "block";
    await navigator.clipboard?.writeText(text);
    status.textContent = "Copied the row as a plane recipe entry.";
    status.className = "";
  } catch (e) {
    status.textContent = String(e);
    status.className = "error";
  }
}

// The plane as built, propellers at rest, in a standard vertex-coloured material, as a binary glTF.
async function glb() {
  try {
    const geometry = plane.geometry.clone();
    geometry.setAttribute("position", new THREE.BufferAttribute(rest.slice(), 3));
    // The flat look builds no normals (zeros here); give the file real ones.
    if (state.look !== "modern") geometry.computeVertexNormals();
    const mesh = new THREE.Mesh(geometry, new THREE.MeshStandardMaterial({ vertexColors: true, side: THREE.DoubleSide }));
    mesh.name = `${hex(state.id)} ${state.aircraft}`;
    const data = (await new GLTFExporter().parseAsync(mesh, { binary: true })) as ArrayBuffer;
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([data], { type: "model/gltf-binary" }));
    a.download = `plane-${hex(state.id)}.glb`;
    a.click();
    URL.revokeObjectURL(a.href);
    geometry.dispose();
  } catch (e) {
    status.textContent = String(e);
    status.className = "error";
  }
}

function resize() {
  const w = canvas.clientWidth, h = canvas.clientHeight;
  renderer.setSize(w, h, false);
  camera.aspect = w / h;
  camera.updateProjectionMatrix();
}
new ResizeObserver(resize).observe(canvas);
resize();
const start = Number(new URLSearchParams(location.search).get("plane") ?? "");
load(Math.max(0, planes.findIndex((p) => p.id === start)));
renderer.setAnimationLoop((t) => {
  spin(t);
  controls.update();
  renderer.render(scene, camera);
});
