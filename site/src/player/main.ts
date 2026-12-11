// The film player page: fetches and checks the kit zip, opens the WebGPU player on the canvas,
// and wires the controls and drag-and-drop to it.
import init, { Player } from "../wasm/player/stunt_player_wasm.js";
import { FilmCache, type CachesLike } from "./library/cache";
import { readCatalogue, type Film } from "./library/catalogue";
import { Library } from "./library/dialog";
import wasmUrl from "../wasm/player/stunt_player_wasm_bg.wasm?url";
import type { FitReply } from "./fit-worker.ts";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const canvas = $<HTMLCanvasElement>("view");
const credits = $<HTMLCanvasElement>("credits").getContext("2d")!;
const stage = $<HTMLDivElement>("stage");
const status = $<HTMLDivElement>("status");
const filmSelect = $<HTMLSelectElement>("film");
const lookSelect = $<HTMLSelectElement>("look");
const qualitySelect = $<HTMLSelectElement>("quality");
const shapesSelect = $<HTMLSelectElement>("shapes");
const cameraSelect = $<HTMLSelectElement>("camera");
const frameBox = $<HTMLDivElement>("frame");
const cameraNote = $<HTMLDivElement>("camera-note");
const speedSelect = $<HTMLSelectElement>("speed");
const playButton = $<HTMLButtonElement>("play");
const soundButton = $<HTMLButtonElement>("sound");
const seek = $<HTMLInputElement>("seek");
const time = $<HTMLSpanElement>("time");
const marks = $<HTMLDivElement>("marks");
const recordButton = $<HTMLButtonElement>("record");

/** `?debug` in the address turns on the shape inspector (#2249): click an object to see its shape. */
const debug = new URLSearchParams(location.search).has("debug");
const pickBox = $<HTMLDivElement>("pick-box");
const inspector = $<HTMLElement>("inspector");

/** The player's quality presets, from the lightest to the sharpest. */
const QUALITIES = ["low", "standard", "high"] as const;
type Quality = (typeof QUALITIES)[number];
const isQuality = (value: string | null): value is Quality =>
  value !== null && (QUALITIES as readonly string[]).includes(value);
const QUALITY_KEY = "stunt-reel-player-quality";

/** The preset this visit starts on: `?quality=` wins for the visit, then the remembered one. */
function startQuality(): Quality {
  const asked = new URLSearchParams(location.search).get("quality");
  if (isQuality(asked)) return asked;
  try {
    const remembered = localStorage.getItem(QUALITY_KEY);
    if (isQuality(remembered)) return remembered;
  } catch {
    // Storage refused (a private window): start at standard.
  }
  return "standard";
}

/** The preset in force; `low` draws fewer pixels than the display's own ratio. */
let quality = startQuality();
qualitySelect.value = quality;

function say(text: string, error = false) {
  status.textContent = text;
  status.classList.toggle("error", error);
}

const hex = (bytes: ArrayBuffer) => [...new Uint8Array(bytes)].map((b) => b.toString(16).padStart(2, "0")).join("");

async function fetchKit(): Promise<Uint8Array> {
  const { kitUrl, kitSha256 } = document.body.dataset;
  const response = await fetch(kitUrl!);
  if (!response.ok) throw new Error(`could not download the demo kit (${response.status} ${kitUrl})`);
  const bytes = await response.arrayBuffer();
  const sum = hex(await crypto.subtle.digest("SHA-256", bytes));
  if (sum !== kitSha256) throw new Error(`the demo kit's checksum is ${sum}, not the pinned ${kitSha256}`);
  return new Uint8Array(bytes);
}

/** On Android, Advanced Protection can turn WebGPU off (so can Chrome's GPU blocklist): say so. */
function androidHint() {
  const link = document.createElement("a");
  link.href = "https://support.google.com/android/answer/16339980";
  link.textContent = "Advanced Protection";
  status.append(" On Android, ", link, " may turn WebGPU off; chrome://gpu shows whether it is enabled.");
}

/** The adapter must offer clip-distances, which the classic look's shaders enable. */
async function webgpuProblem(): Promise<string | null> {
  if (!("gpu" in navigator)) return "This browser has no WebGPU. Try desktop Chrome.";
  const adapter = await (navigator as any).gpu.requestAdapter({ powerPreference: "high-performance" });
  if (!adapter) return "WebGPU is present but offered no adapter: it may be turned off, or this GPU is not supported.";
  if (!adapter.features.has("clip-distances")) return "This browser's WebGPU lacks the clip-distances feature the player needs. Try desktop Chrome.";
  return null;
}

let player: Player;
/** Scripts chosen in the film library, by catalogue id, for the Film menu's `lib:<id>` entries. */
const scripts = new Map<string, Uint8Array>();
/** The page's own wasm memory, for the memory figures (#2136). */
let wasmMemory: WebAssembly.Memory | null = null;
/** A film the visitor dropped: `all` is null for a lone script, which plays on the open models. */
let dropped: { name: string; flm: Uint8Array; all: Uint8Array | null } | null = null;

// Open models (ADR 0068): a worker fits them as soon as the page starts and posts them here.
// A film that needs them before they arrive waits, with a note, and loads when they do.
type OpenState = "loading" | "ready" | "failed";
let openState: OpenState = "loading";
let openError = "";
/** Encoded models that arrived before the player opened. */
let openBytes: Uint8Array | null = null;
/** The film the visitor chose is waiting for the open models. */
let waitingForModels = false;

/** Load figures for the measurements in the web player journal, read with `window.playerStats`. */
const stats: Record<string, number> = {};
(window as unknown as { playerStats: typeof stats }).playerStats = stats;
let paused = false;
let seeking = false; // the seek bar is held, so playback must not move it

// Sound: the film's own effects, decoded from its .ALL archive into one buffer per sample,
// played at their cue times through one voice per mixer channel.
let audio: AudioContext | null = null;
let soundOn = false;
let master: GainNode | null;
let audioOut: MediaStreamAudioDestinationNode | null;
const buffers = new Map<number, AudioBuffer>();
const voices: (AudioBufferSourceNode | null)[] = [null, null];

/** Fills `buffers` with a buffer per sample the loaded film can play, ready to start at a cue. */
function buildBuffers() {
  buffers.clear();
  if (!audio) return;
  for (const id of player.sound_ids()) {
    const pcm = player.sound_samples(id);
    if (pcm.length === 0) continue;
    const buffer = audio.createBuffer(1, pcm.length, Player.sound_rate());
    buffer.copyToChannel(pcm, 0);
    buffers.set(id, buffer);
  }
}

/** Stops every voice and forgets it: a seek, a step, a cut jump or a film load asks for it. */
function stopVoices() {
  for (let channel = 0; channel < voices.length; channel++) {
    try {
      voices[channel]?.stop();
    } catch {
      // A source that already ended or stopped throws: there is nothing left to stop.
    }
    voices[channel] = null;
  }
}

/** Plays a cue's sample on its mixer channel at the film's speed, replacing that channel's voice. */
function playCue(id: number, channel: number, gain: number, looped: boolean) {
  const buffer = buffers.get(id);
  if (!audio || !master || !buffer) return;
  try {
    voices[channel]?.stop();
  } catch {
    // Already ended or stopped.
  }
  voices[channel] = null;
  const source = audio.createBufferSource();
  source.buffer = buffer;
  source.loop = looped;
  source.playbackRate.value = Number(speedSelect.value);
  const g = audio.createGain();
  g.gain.value = gain;
  source.connect(g).connect(master);
  source.onended = () => {
    if (voices[channel] === source) voices[channel] = null;
  };
  source.start();
  voices[channel] = source;
}

/** Turns the film's sound on or off; the first press makes the audio context inside the click. */
function toggleSound() {
  soundOn = !soundOn;
  if (soundOn) {
    if (!audio) {
      audio = new AudioContext();
      master = audio.createGain();
      master.connect(audio.destination);
      audioOut = audio.createMediaStreamDestination();
      master.connect(audioOut);
    }
    buildBuffers();
    if (!paused) audio.resume().catch(() => {});
  } else {
    stopVoices();
    audio?.suspend().catch(() => {});
  }
  soundButton.textContent = soundOn ? "Sound on" : "Sound off";
  soundButton.setAttribute("aria-pressed", String(soundOn));
}

/** Fits the canvas's drawing size to its displayed size, in device pixels; `low` stops at 1. */
function fitCanvas() {
  const device = window.devicePixelRatio || 1;
  const scale = quality === "low" ? Math.min(device, 1) : device;
  const width = Math.max(1, Math.round(canvas.clientWidth * scale));
  const height = Math.max(1, Math.round(canvas.clientHeight * scale));
  if (canvas.width !== width || canvas.height !== height) {
    canvas.width = width;
    canvas.height = height;
    player?.resize(width, height);
  }
}

/** Whether the chosen film is a script with no `.ALL`: one from the library, or a lone dropped `.FLM`. */
function isScript() {
  const film = filmSelect.value;
  return film.startsWith("lib:") || (film === "dropped" && dropped !== null && dropped.all === null);
}

/** Whether the chosen film draws on the open models: a script, or a film switched to them. */
function needsOpenModels() {
  const film = filmSelect.value;
  if (isScript()) return true;
  return shapesSelect.value === "open";
}

/** Says the open models are still on their way, or why they never came. */
function sayOpenModelsPending() {
  if (openState === "failed") say(`The open models could not load, so this film cannot play: ${openError}`, true);
  else say("Fitting the open models for this film; it starts as soon as they are ready…");
}

function load() {
  const look = lookSelect.value;
  const film = filmSelect.value;
  syncShapes();
  if (needsOpenModels() && !player.has_open_models()) {
    waitingForModels = true;
    sayOpenModelsPending();
    return;
  }
  waitingForModels = false;
  const started = performance.now();
  try {
    if (film.startsWith("kit:")) {
      player.load_kit_film(film.slice(4), look, shapesSelect.value);
    } else if (film.startsWith("lib:")) {
      player.load_script(scripts.get(film.slice(4))!, look);
    } else if (dropped?.all) {
      player.load_film(dropped.flm, dropped.all, look);
    } else if (dropped) {
      player.load_script(dropped.flm, look);
    }
  } catch (error) {
    say(`Could not load the film: ${error}`, true);
    return;
  }
  stats.filmLoadMs = performance.now() - started;
  if (wasmMemory) stats.pageHeapBytes = wasmMemory.buffer.byteLength;
  closeInspector(); // the new scene's objects are not the old one's
  seek.max = String(player.total_ticks());
  drawMarks();
  listFilmCameras();
  player.set_paused(paused);
  player.set_speed(Number(speedSelect.value));
  if (audio) buildBuffers();
  const [playable, total] = player.sound_cue_counts();
  const soundNote = total === 0
    ? " It has no sound cues."
    : playable === 0
      ? ` None of its ${total} sound cues has a sample in its archive, so it plays silent.`
      : ` ${playable} of its ${total} sound cues have a sample${soundOn ? "" : "; click Sound off to turn sound on"}.`;
  const standIns = player.on_open_models() ? " Drawn with stand-in models, not the original shapes." : "";
  say(`${filmSelect.selectedOptions[0].text}: ${(player.total_ticks() / Player.ticks_per_second()).toFixed(1)} s, loaded in ${Math.round(performance.now() - started)} ms.${standIns}${soundNote}`);
}

/** The Shapes picker (D12): a film with its own .ALL chooses between it and the open models; a
 *  script has only the open models. The open option says so while they are on their way. */
function syncShapes() {
  const script = isScript();
  const open = shapesSelect.querySelector<HTMLOptionElement>('option[value="open"]')!;
  open.text = openState === "ready" ? "Open models" : openState === "loading" ? "Open models (loading…)" : "Open models (failed)";
  shapesSelect.value = script ? "open" : shapesChoice;
  shapesSelect.disabled = script || !player;
}

function changeShapes() {
  shapesChoice = shapesSelect.value;
  syncShapes();
  if (needsOpenModels() && !player.has_open_models()) {
    waitingForModels = true;
    sayOpenModelsPending();
    return;
  }
  waitingForModels = false;
  const started = performance.now();
  try {
    player.set_shapes(shapesSelect.value);
  } catch (error) {
    say(`Could not switch the shapes: ${error}`, true);
    return;
  }
  closeInspector();
  stats.shapesSwitchMs = performance.now() - started;
  if (wasmMemory) stats.pageHeapBytes = wasmMemory.buffer.byteLength;
  say(shapesSelect.value === "open"
    ? `Open models in ${Math.round(stats.shapesSwitchMs)} ms: drawn with stand-in models, not the original shapes.`
    : `The film's own shapes in ${Math.round(stats.shapesSwitchMs)} ms.`);
}

/** The visitor's own Shapes choice, which a film with its .ALL keeps; kit films start on their own (D12). */
let shapesChoice = "own";

/** Hands encoded open models to the player, then plays a film that was waiting for them. */
function takeOpenModels(bytes: Uint8Array) {
  const started = performance.now();
  try {
    player.set_open_models(bytes);
  } catch (error) {
    openState = "failed";
    openError = String(error);
    syncShapes();
    if (waitingForModels) sayOpenModelsPending();
    return;
  }
  stats.decodeMs = performance.now() - started;
  stats.modelsBytes = bytes.byteLength;
  if (wasmMemory) stats.pageHeapBytes = wasmMemory.buffer.byteLength;
  openState = "ready";
  syncShapes();
  // The chosen film and shapes load afresh: the waiting choice may not be the film playing.
  if (waitingForModels) load();
}

/** Starts the worker that fits the open models from the site's open-assets zip, handing it the
 *  page's compiled wasm `module` so the module is downloaded and compiled once. */
function startFit(module: WebAssembly.Module) {
  const { openUrl, openSha256 } = document.body.dataset;
  if (!openUrl || !openSha256) {
    openState = "failed";
    openError = "this build of the site has no open-model assets";
    return;
  }
  const started = performance.now();
  const worker = new Worker(new URL("./fit-worker.ts", import.meta.url), { type: "module" });
  worker.onmessage = (event: MessageEvent<FitReply>) => {
    const reply = event.data;
    if (!reply.ok) {
      openState = "failed";
      openError = reply.error;
      if (player) syncShapes();
      if (waitingForModels) sayOpenModelsPending();
      return;
    }
    Object.assign(stats, {
      openZipBytes: reply.zipBytes,
      openFetchMs: reply.fetchMs,
      openFitMs: reply.fitMs,
      workerHeapBytes: reply.heapBytes,
      openReadyMs: performance.now() - started,
    });
    if (player) takeOpenModels(reply.models);
    else openBytes = reply.models;
  };
  worker.onerror = (event) => {
    openState = "failed";
    openError = event.message || "the worker stopped";
    if (player) syncShapes();
    if (waitingForModels) sayOpenModelsPending();
  };
  worker.postMessage({ url: new URL(openUrl, location.href).href, sha256: openSha256, module });
}

/** The seek bar's event marks, one per event the player lists, by kind code (#2245). */
const markKinds: [string, string][] = [["cut", "Camera cut"], ["explosion", "Explosion"], ["title", "Title"]];

function drawMarks() {
  const ticks = player.event_ticks();
  const kinds = player.event_kinds();
  const total = Math.max(1, player.total_ticks());
  marks.replaceChildren(
    ...[...ticks].map((tick, i) => {
      const [kind, name] = markKinds[kinds[i]] ?? ["cut", "Event"];
      const mark = document.createElement("span");
      mark.className = `mark ${kind}`;
      mark.style.left = `${(100 * tick) / total}%`;
      mark.title = `${name}, ${(tick / Player.ticks_per_second()).toFixed(2)} s`;
      mark.addEventListener("click", () => {
        player.seek(tick);
        showTime(true);
      });
      return mark;
    }),
  );
}

/** Puts the clock's tick on the seek bar (unless it is held, or `force`) and in the time
 *  readout, in hundredths while paused so a one-tick step shows. */
function showTime(force = false) {
  const t = player.tick();
  if (force || !seeking) seek.value = String(Math.round(t));
  time.textContent = `${(t / Player.ticks_per_second()).toFixed(paused ? 2 : 1)} s`;
}

function setPaused(on: boolean) {
  paused = on;
  player.set_paused(paused);
  playButton.textContent = paused ? "Play" : "Pause";
  if (audio && soundOn) (on ? audio.suspend() : audio.resume()).catch(() => {});
}

/** ←/→ pause and step one tick; , and . jump to the previous and next camera cut. */
function wireSeekKeys() {
  const ignored = (event: KeyboardEvent) => {
    const target = event.target;
    if (target instanceof HTMLSelectElement || target instanceof HTMLTextAreaElement) return true;
    return target instanceof HTMLInputElement && target.type !== "range";
  };
  document.addEventListener("keydown", (event) => {
    if (event.ctrlKey || event.metaKey || event.altKey || ignored(event)) return;
    if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      event.preventDefault(); // also stops a focused seek bar's own step
      if (!paused) setPaused(true);
      player.step(event.key === "ArrowLeft" ? -1 : 1);
    } else if (event.key === "," || event.key === ".") {
      event.preventDefault();
      const moved = event.key === "," ? player.previous_cut() : player.next_cut();
      if (!moved) say(event.key === "," ? "No camera cut before this point." : "No camera cut after this point.");
    } else {
      return;
    }
    showTime(true); // a focused seek bar counts as held until keyup
  });
}

function changeLook() {
  const started = performance.now();
  try {
    player.set_look(lookSelect.value);
  } catch (error) {
    say(`Could not switch the look: ${error}`, true);
    return;
  }
  closeInspector();
  say(`${lookSelect.selectedOptions[0].text} look in ${Math.round(performance.now() - started)} ms; the first frames may stutter while the browser compiles its shaders.`);
}

/** The Quality picker: the preset takes effect at once, is remembered, and refits the canvas. */
function changeQuality() {
  const value = qualitySelect.value as Quality;
  const started = performance.now();
  try {
    player.set_quality(value);
  } catch (error) {
    qualitySelect.value = quality;
    say(`Could not switch the quality: ${error}`, true);
    return;
  }
  quality = value;
  try {
    localStorage.setItem(QUALITY_KEY, value);
  } catch {
    // Storage refused (a private window): the choice lasts this visit only.
  }
  fitCanvas();
  say(`${qualitySelect.selectedOptions[0].text} quality in ${Math.round(performance.now() - started)} ms.`);
}

/** Lists the loaded film's own cameras under the picker's Film cameras group. A chosen camera
 *  the new film lacks falls back to the film's cuts. */
function listFilmCameras() {
  const group = cameraSelect.querySelector<HTMLOptGroupElement>("#film-cameras")!;
  const names = player.film_cameras();
  const chosen = cameraSelect.value; // replacing the options can drop the selection
  group.replaceChildren(...names.map((name) => new Option(`Camera ${name.slice("camera-".length)}`, name)));
  group.hidden = names.length === 0;
  if (!chosen.startsWith("camera-") || names.includes(chosen)) {
    cameraSelect.value = chosen;
  } else {
    cameraSelect.value = "film";
    changeCamera();
  }
}

/** Orbit and Free take the picture's pointer and wheel; the film's cameras do not. */
const steerable = () => cameraSelect.value === "orbit" || cameraSelect.value === "free";

/** Camera choice: Orbit and Free take the picture's pointer, wheel and (Free) the WASD keys. */
function changeCamera() {
  try {
    player.set_camera(cameraSelect.value);
  } catch (error) {
    say(`Could not switch the camera: ${error}`, true);
    return;
  }
  cameraSelect.blur(); // so the movement keys reach the page, not the picker
  const steering = steerable();
  frameBox.classList.toggle("steerable", steering);
  if (!steering) {
    pointers.clear();
    held.clear();
    sendMove();
  }
}

const pointers = new Map<number, { x: number; y: number }>();
let pinchSpan = 0;
const held = new Set<string>();

function pointerSpan() {
  const [a, b] = [...pointers.values()];
  return Math.hypot(a.x - b.x, a.y - b.y);
}

function sendMove() {
  const axis = (plus: string, minus: string) => Number(held.has(plus)) - Number(held.has(minus));
  player.set_move(axis("w", "s"), axis("d", "a"), axis("e", "q"), held.has("shift"));
}

/** One pointer drags (the mouse, or one finger); two fingers pinch, which scales the orbit's
 *  distance or moves the free camera. The wheel does the same; Free also flies with WASD. */
function wireSteering() {
  const steering = steerable;
  frameBox.addEventListener("pointerdown", (event) => {
    if (!steering()) return;
    frameBox.setPointerCapture(event.pointerId);
    pointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
    frameBox.classList.add("steering");
    if (pointers.size === 2) pinchSpan = pointerSpan();
  });
  frameBox.addEventListener("pointermove", (event) => {
    const previous = pointers.get(event.pointerId);
    if (!previous || !steering()) return;
    const next = { x: event.clientX, y: event.clientY };
    pointers.set(event.pointerId, next);
    if (pointers.size === 1) {
      player.drag(next.x - previous.x, next.y - previous.y);
    } else if (pointers.size === 2) {
      const span = pointerSpan();
      // Fingers moving apart bring the view closer: a factor below 1.
      if (pinchSpan > 0 && span > 0) player.zoom(pinchSpan / span);
      pinchSpan = span;
    }
  });
  const release = (event: PointerEvent) => {
    pointers.delete(event.pointerId);
    if (pointers.size === 0) frameBox.classList.remove("steering");
    pinchSpan = pointers.size === 2 ? pointerSpan() : 0;
  };
  frameBox.addEventListener("pointerup", release);
  frameBox.addEventListener("pointercancel", release);
  frameBox.addEventListener(
    "wheel",
    (event) => {
      if (!steering()) return;
      event.preventDefault();
      // deltaMode 0 is pixels (about 100 a notch); lines and pages are rarer and coarser.
      const notches = event.deltaY / (event.deltaMode === 0 ? 100 : 3);
      player.zoom(Math.exp(0.15 * Math.max(-8, Math.min(8, notches))));
    },
    { passive: false },
  );
  // Keys are read by position (event.code), so WASD sits right on AZERTY and other layouts.
  const keyOf: Record<string, string> = { KeyW: "w", KeyA: "a", KeyS: "s", KeyD: "d", KeyQ: "q", KeyE: "e", ShiftLeft: "shift", ShiftRight: "shift" };
  const typing = (event: KeyboardEvent) =>
    event.target instanceof HTMLElement && /^(INPUT|TEXTAREA)$/.test(event.target.tagName);
  document.addEventListener("keydown", (event) => {
    if (cameraSelect.value !== "free" || typing(event) || event.ctrlKey || event.metaKey || event.altKey) return;
    const key = keyOf[event.code];
    if (key) held.add(key);
    if (event.shiftKey) held.add("shift");
    else held.delete("shift");
    sendMove();
  });
  document.addEventListener("keyup", (event) => {
    const key = keyOf[event.code];
    if (key) held.delete(key);
    if (!event.shiftKey) held.delete("shift");
    // A key released while Cmd is down sends no keyup on macOS, so letting go of Cmd frees all.
    if (event.key === "Meta") held.clear();
    sendMove();
  });
  window.addEventListener("blur", () => {
    held.clear();
    sendMove();
  });
}

/** What `Player.pick` returns, as JSON. */
interface Inspection {
  shape: string;
  archive: string;
  role: string;
  placements: number;
  rect: [number, number, number, number];
}

/** Puts the dashed box at `rect` (canvas CSS pixels), or hides it. */
function placePickBox(rect: ArrayLike<number> | undefined) {
  pickBox.hidden = !rect;
  if (!rect) return;
  const [x, y, width, height] = Array.from(rect);
  Object.assign(pickBox.style, { left: `${x}px`, top: `${y}px`, width: `${width}px`, height: `${height}px` });
}

function closeInspector() {
  player?.clear_pick();
  inspector.hidden = true;
  placePickBox(undefined);
}

/** A click or tap on the picture picks the object under it and fills the panel; one on nothing
 *  closes it. A drag that steers the camera is not a click. */
function wireInspector() {
  frameBox.classList.add("inspecting");
  player.set_inspecting(true);
  let down: { x: number; y: number } | null = null;
  frameBox.addEventListener("pointerdown", (event) => {
    down = { x: event.clientX, y: event.clientY };
  });
  frameBox.addEventListener("click", (event) => {
    if (inspector.contains(event.target as Node)) return;
    if (down && Math.hypot(event.clientX - down.x, event.clientY - down.y) > 4) return;
    const box = canvas.getBoundingClientRect();
    const json = player.pick(event.clientX - box.left, event.clientY - box.top, box.width, box.height);
    if (!json) {
      closeInspector();
      return;
    }
    const picked: Inspection = JSON.parse(json);
    $("inspect-shape").textContent = picked.shape;
    $("inspect-archive").textContent = picked.archive;
    $("inspect-role").textContent = picked.role;
    $("inspect-placements").textContent = String(picked.placements);
    inspector.hidden = false;
    placePickBox(picked.rect);
  });
  $("inspect-copy").addEventListener("click", () => {
    navigator.clipboard?.writeText($("inspect-shape").textContent ?? "").catch(() => say("Could not copy to the clipboard.", true));
  });
  $("inspect-close").addEventListener("click", closeInspector);
}

/** Plays a film the library chose: a kit film from the Film menu, a script under its own entry. */
function playFromLibrary(film: Film, script: Uint8Array | null, _cached: boolean) {
  if (!script) {
    filmSelect.value = `kit:${film.name.replace(/\.FLM$/i, "").toUpperCase()}`;
    load();
    return;
  }
  scripts.set(film.id, script);
  const value = `lib:${film.id}`;
  let option = filmSelect.querySelector<HTMLOptionElement>(`option[value="${value}"]`);
  if (!option) {
    option = new Option(film.title ? `${film.name}: ${film.title}` : film.name, value);
    filmSelect.add(option);
  }
  filmSelect.value = value;
  load();
}

/**
 * Opens the film library when the address asks with `?films` or names a film with `?film=<id>`,
 * which then plays. It stays behind the address until the owner settles the long films' memory
 * (#2136: up to 1.5 GiB of wasm heap). A catalogue that does not load leaves the page as it was.
 */
async function startLibrary() {
  const params = new URLSearchParams(location.search);
  const wanted = params.get("film");
  if (!params.has("films") && !wanted) return;
  let library: Library;
  try {
    const response = await fetch(document.body.dataset.catalogueUrl!);
    if (!response.ok) throw new Error(`${response.status}`);
    const catalogue = readCatalogue(await response.json());
    const base = new URL(import.meta.env.BASE_URL.replace(/\/?$/, "/"), location.href).href;
    const caches = (globalThis as { caches?: CachesLike }).caches;
    const cache = new FilmCache(caches ?? noCaches, base);
    library = new Library({ catalogue, cache, base, play: playFromLibrary, say });
    await library.start();
  } catch (error) {
    say(`Could not load the film library: ${error instanceof Error ? error.message : error}`, true);
    return;
  }
  const button = $<HTMLButtonElement>("films");
  button.hidden = false;
  button.addEventListener("click", () => library.open());
  if (wanted) {
    if (library.film(wanted)) await library.choose(wanted);
    else say(`No film ${wanted} in the library.`, true);
  }
}

/** Cache Storage where the page has none (an insecure origin): every film is fetched afresh. */
const noCaches: CachesLike = {
  open: () => Promise.reject(new Error("no Cache Storage")),
  delete: () => Promise.resolve(false),
};

async function drop(files: FileList) {
  const byExt = (ext: string) => [...files].find((f) => f.name.toUpperCase().endsWith(ext));
  const flm = byExt(".FLM");
  const all = byExt(".ALL");
  if (!flm) {
    say("Drop a film's .FLM, with its .ALL if it has one.", true);
    return;
  }
  dropped = { name: flm.name, flm: new Uint8Array(await flm.arrayBuffer()), all: all ? new Uint8Array(await all.arrayBuffer()) : null };
  showDropped(`${flm.name} (yours)`);
  // A dropped .ALL is the film's own look; without one the film plays on the open models.
  if (dropped.all) shapesChoice = "own";
  load();
}

/** Lists the dropped film as `label` in the film picker and chooses it. */
function showDropped(label: string) {
  let option = filmSelect.querySelector<HTMLOptionElement>('option[value="dropped"]');
  if (!option) {
    option = new Option("", "dropped");
    filmSelect.add(option);
  }
  option.text = label;
  filmSelect.value = "dropped";
}

/** Records the canvas as it is drawn, from the moment of the click until the next click (#2246). */
let recorder: MediaRecorder | null = null;

function startRecording() {
  const type = ["video/webm;codecs=vp9", "video/webm"].find((t) => MediaRecorder.isTypeSupported(t)) ?? "video/webm";
  const stream = canvas.captureStream(30);
  if (soundOn && audioOut) for (const track of audioOut.stream.getAudioTracks()) stream.addTrack(track);
  const next = new MediaRecorder(stream, { mimeType: type });
  const chunks: Blob[] = []; // this clip's own buffer, so a quick restart cannot mix two clips
  next.ondataavailable = (event) => {
    if (event.data.size > 0) chunks.push(event.data);
  };
  next.onstop = () => {
    const url = URL.createObjectURL(new Blob(chunks, { type: "video/webm" }));
    const name = filmSelect.selectedOptions[0].text.replace(/[^A-Za-z0-9]+/g, "-").replace(/^-+|-+$/g, "") || "film";
    const link = document.createElement("a");
    link.href = url;
    link.download = `${name}-clip.webm`;
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 10_000);
  };
  next.start(1000);
  recorder = next;
  recordButton.textContent = "Stop recording";
  say(`Recording the picture${soundOn && audioOut ? " and its sound" : ""}. Click Stop recording to save the clip as a WebM file.`);
}

function stopRecording() {
  recorder?.stop();
  recorder = null;
  recordButton.textContent = "Record clip";
  say("Clip saved as a WebM download.");
}

let last = performance.now();
function tick(now: number) {
  fitCanvas();
  player.frame(Math.min(0.25, (now - last) / 1000));
  last = now;
  const stop = player.take_sound_stop();
  const cues = player.take_cues();
  if (stop) stopVoices();
  if (soundOn && !paused) for (let i = 0; i + 3 < cues.length; i += 4) playCue(cues[i], cues[i + 1], cues[i + 2], cues[i + 3] === 1);
  const text = player.take_credits_image();
  if (text) credits.putImageData(new ImageData(new Uint8ClampedArray(text), 320, 200), 0, 0);
  showTime();
  if (!inspector.hidden) placePickBox(player.picked_rect(canvas.clientWidth, canvas.clientHeight));
  const standIn = !player.camera_in_film();
  cameraNote.hidden = !standIn;
  if (standIn) {
    const text = `${cameraSelect.selectedOptions[0].text} is not in the film now: showing the film's camera`;
    if (cameraNote.textContent !== text) cameraNote.textContent = text;
  }
  requestAnimationFrame(tick);
}

async function main() {
  const problem = await webgpuProblem();
  if (problem) {
    say(problem, true);
    if (/Android/i.test(navigator.userAgent) && !problem.includes("clip-distances")) androidHint();
    return;
  }
  say("Downloading the player and the demo kit…");
  const kitBytes = fetchKit();
  const module = await WebAssembly.compileStreaming(fetch(wasmUrl));
  startFit(module);
  const [wasm, kit] = await Promise.all([init({ module_or_path: module }), kitBytes]);
  wasmMemory = wasm.memory;
  fitCanvas();
  player = await Player.open(canvas, kit);
  player.resize(canvas.width, canvas.height);
  if (quality !== "standard") player.set_quality(quality);
  if (openBytes) {
    takeOpenModels(openBytes);
    openBytes = null;
  }
  load();

  for (const control of [filmSelect, lookSelect, qualitySelect, cameraSelect, speedSelect, playButton, soundButton, seek]) control.disabled = false;
  if (typeof MediaRecorder !== "undefined" && typeof canvas.captureStream === "function") {
    recordButton.disabled = false;
    recordButton.addEventListener("click", () => (recorder ? stopRecording() : startRecording()));
  } else {
    recordButton.title = "This browser cannot record video from the canvas.";
  }
  cameraSelect.addEventListener("change", changeCamera);
  wireSteering();
  if (debug) wireInspector();
  filmSelect.addEventListener("change", load);
  shapesSelect.addEventListener("change", changeShapes);
  lookSelect.addEventListener("change", changeLook);
  qualitySelect.addEventListener("change", changeQuality);
  speedSelect.addEventListener("change", () => {
    player.set_speed(Number(speedSelect.value));
    for (const voice of voices) if (voice) voice.playbackRate.value = Number(speedSelect.value);
  });
  soundButton.addEventListener("click", toggleSound);
  playButton.addEventListener("click", () => setPaused(!paused));
  wireSeekKeys();
  for (const held of ["pointerdown", "keydown"]) seek.addEventListener(held, () => (seeking = true));
  for (const done of ["pointerup", "pointercancel", "keyup", "change"]) seek.addEventListener(done, () => (seeking = false));
  seek.addEventListener("input", () => player.seek(Number(seek.value)));
  stage.addEventListener("dragover", (event) => {
    event.preventDefault();
    stage.classList.add("dragging");
  });
  stage.addEventListener("dragleave", () => stage.classList.remove("dragging"));
  stage.addEventListener("drop", (event) => {
    event.preventDefault();
    stage.classList.remove("dragging");
    if (event.dataTransfer) drop(event.dataTransfer.files);
  });
  requestAnimationFrame(tick);
  await startLibrary();
}

/** Fullscreen: the whole #player element (controls and stage) goes fullscreen; where the
 *  browser cannot fullscreen an element (iPhone Safari), it fills the viewport instead. */
const player$ = $<HTMLElement>("player");
const fullscreenButton = $<HTMLButtonElement>("fullscreen");
let filling = false; // the viewport-fill fallback is on
const canFullscreen = typeof player$.requestFullscreen === "function" && document.fullscreenEnabled === true;

function inFullscreen() {
  return filling || document.fullscreenElement === player$;
}

function syncFullscreenButton() {
  fullscreenButton.textContent = inFullscreen() ? "Exit fullscreen" : "Fullscreen";
}

function setFill(on: boolean) {
  filling = on;
  player$.classList.toggle("fill", on);
  syncFullscreenButton();
}

async function enterFullscreen() {
  if (canFullscreen) {
    try {
      await player$.requestFullscreen();
      return;
    } catch {
      // The browser refused (no user gesture, or the page is embedded): fall back below.
    }
  }
  setFill(true);
}

async function exitFullscreen() {
  try {
    if (document.fullscreenElement) await document.exitFullscreen();
  } catch {
    // Already left (the browser exited on its own): the fallback still needs turning off.
  }
  setFill(false);
}

function toggleFullscreen() {
  if (inFullscreen()) exitFullscreen();
  else enterFullscreen();
}

fullscreenButton.addEventListener("click", toggleFullscreen);
document.addEventListener("fullscreenchange", () => {
  filling = false; // the browser's own fullscreen replaces the fallback
  player$.classList.remove("fill");
  syncFullscreenButton();
});
document.addEventListener("keydown", (event) => {
  if (event.ctrlKey || event.metaKey || event.altKey || event.repeat) return;
  if (event.key === "f" || event.key === "F") {
    event.preventDefault();
    toggleFullscreen();
  } else if (event.key === "Escape" && filling) {
    setFill(false);
  }
});

main().catch((error) => say(`The player could not start: ${error}`, true));
