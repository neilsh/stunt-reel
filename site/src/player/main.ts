// The film player page: fetches and checks the kit zip, opens the WebGPU player on the canvas,
// and wires the controls, the visitor's own files and game folder, and drag-and-drop to it.
import init, { Player, default_packs, device_lost, film_actor_shapes, sun_presets } from "../wasm/player/stunt_player_wasm.js";
import { FilmCache, type CachesLike } from "./library/cache";
import { formatBytes, formatLength, formatProps, readCatalogue, type Film } from "./library/catalogue";
import { exposeDetailHooks, streamDetail } from "./detail-dev";
import { Library, withFilm } from "./library/dialog";
import { Loading, LoadingScreen, painted, panelView, Switches, type StepNames } from "./loading";
import wasmUrl from "../wasm/player/stunt_player_wasm_bg.wasm?url";
import detailWorkerUrl from "./detail-worker.ts?worker&url";
import fitWorkerUrl from "./fit-worker.ts?worker&url";
import musicWorkerUrl from "./music-worker.ts?worker&url";
import type { FitProgress, FitReply, FitRequest, FitZip } from "./fit-worker.ts";
import { FittedModels, fittedKey } from "./fitted";
import { FpsMeter, formatFps } from "./fps";
import { inspectorPanel, swapButton, type Inspection, type RowLink } from "./inspector";
import { effectiveOrder, FitGeneration, orderZipsToFetch, zipsToFetch, type LazyZip, type OrderZip } from "./lazy-packs";
import { flightMessage, isFlightKey, stickFrom } from "./flight";
import { forPage } from "./keys";
import { runFrames } from "./frames";
import { limiter, Music } from "./music";
import { isDefaultPacks, movePack, readPacks, serializePacks, setKept, refocus, type PackSetting } from "./packs";
import { createPreviewStrip, type PreviewStrip } from "./previews";
import { shapesStep } from "./shapes";
import { libraryBase } from "./remote";
import { keepList } from "./offline";
import { sunLabel } from "./sun";
import { readLink, withMoment, withView, type Link, type View } from "./link";
import { followTab, soundRuns } from "./tab-sound";
import { takeFileDrops } from "./own/drop";
import { filmId, holdFilm, ownLabel, sortOwnFiles, type Held, type OwnFile, type OwnFilm } from "./own/files";
import { folderProblem, forgetFolder, keepFolder, keptFolder, type FolderHandle } from "./own/folder";
import { chosenFiles, droppedFiles, droppedFolder, folderFiles } from "./own/pick";
import { startWorker, type StartedWorker } from "./worker-start";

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
const sunSelect = $<HTMLSelectElement>("sun");
const lampsBox = $<HTMLInputElement>("lamps");
const frameBox = $<HTMLDivElement>("frame");
const cameraNote = $<HTMLDivElement>("camera-note");
const speedSelect = $<HTMLSelectElement>("speed");
const playButton = $<HTMLButtonElement>("play");
const flyButton = $<HTMLButtonElement>("fly");
const flyAgain = $<HTMLButtonElement>("fly-again");
const soundButton = $<HTMLButtonElement>("sound");
const seek = $<HTMLInputElement>("seek");
const time = $<HTMLSpanElement>("time");
const marks = $<HTMLDivElement>("marks");
const recordButton = $<HTMLButtonElement>("record");
const linkButton = $<HTMLButtonElement>("copy-link");
const ownButton = $<HTMLButtonElement>("own");
const ownInput = $<HTMLInputElement>("own-folder");
const reopenButton = $<HTMLButtonElement>("own-reopen");
const forgetButton = $<HTMLButtonElement>("own-forget");
const ownGroup = $<HTMLOptGroupElement>("own-films");
const previewsButton = $<HTMLButtonElement>("previews");
const previewsStrip = $<HTMLDivElement>("previews-strip");

/** `?debug` in the address turns on the shape inspector (#2249): click an object to see its shape. */
const debug = new URLSearchParams(location.search).has("debug");
/** `?detail=dev` (#2494 P0): the modern look loads at classic detail and `window.playerDetail`
 *  installs a detail window's world, built on the page or in a worker, for the bench. */
const detailDev = new URLSearchParams(location.search).get("detail") === "dev";
/** `?detail=stream` (#3158, ADR 0077): a script on the open models opens in Modern at classic
 *  detail and each detail window's world swaps in at a cut, seek, step or wrap. */
const detailStream = new URLSearchParams(location.search).get("detail") === "stream";
/** Asks for the window the stream wants next; `null` without `?detail=stream`. */
let pumpDetail: ReturnType<typeof streamDetail> | null = null;
/** Under either `?detail`, the fitted open models and the playing script, which a worker copies. */
let devModels: Uint8Array | null = null;
let devFlm: Uint8Array | null = null;
/** `?noclip` opens the device without clip-distances, as an adapter lacking them does (#2136). */
const noClip = new URLSearchParams(location.search).has("noclip");
/** `?fps` in the address starts the frame-rate readout on (#2587); `g` toggles it. */
const fpsParam = new URLSearchParams(location.search).get("fps");
/** `?fps=stats` measures into `playerStats` without showing the readout. */
const fpsFlag = fpsParam !== null && fpsParam !== "stats";
let fpsOn = fpsParam !== null;
const fpsMeter = new FpsMeter();
const fpsBox = $<HTMLDivElement>("fps-readout");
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
  if (stopped) return;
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

/** Why WebGPU cannot open here, or null. Without clip-distances the shaders take a variant. */
async function webgpuProblem(): Promise<string | null> {
  if (!("gpu" in navigator)) return "This browser has no WebGPU. Try desktop Chrome.";
  const adapter = await (navigator as any).gpu.requestAdapter({ powerPreference: "high-performance" });
  if (!adapter) return "WebGPU is present but offered no adapter: it may be turned off, or this GPU is not supported.";
  return null;
}

let player: Player;
/** Resolves once `player` is open and takes films. */
let playerReady!: () => void;
const playerOpened = new Promise<void>((resolve) => (playerReady = resolve));
/** The film id the address asks for on arrival, or null. */
const filmAsked = new URLSearchParams(location.search).get("film");
/** The moment and view the address asks for on arrival (link.ts). */
const linked = readLink(location.search);
/** `linked` until the first film loads, or the visitor chooses one. */
let arriving: Link | null = linked;
/** The camera preview strip, made on first use. */
let strip: PreviewStrip | null = null;

/** The strip, made once; its host calls the player only while the strip is open. */
function previewStrip(): PreviewStrip {
  if (!strip) {
    strip = createPreviewStrip({
      container: previewsStrip,
      host: {
        film_cameras: () => player.film_cameras(),
        set_previews: (canvases) => {
          try {
            player.set_previews(canvases);
          } catch (error) {
            say(`Could not open the camera previews: ${error}`, true);
          }
        },
        clear_previews: () => player.clear_previews(),
      },
      choose: (index) => {
        const name = player.film_cameras()[index];
        if (name === undefined) return;
        cameraSelect.value = name;
        cameraSelect.dispatchEvent(new Event("change"));
      },
    });
  }
  return strip;
}

/** Scripts chosen in the film library, by catalogue id, for the Film menu's `lib:<id>` entries. */
const scripts = new Map<string, Uint8Array>();
/** The page's own wasm memory, for the memory figures (#2136). */
let wasmMemory: WebAssembly.Memory | null = null;
/** The films among the visitor's own files (#2416), as the Film menu's `own:<index>` entries. */
let ownFilms: OwnFilm[] = [];
/** Each own film's script, read when the files were given, to id it. */
const ownScripts = new Map<OwnFilm, Uint8Array>();
/** The own films with their scripts' catalogue ids, one per script and `.ALL`. */
const ownHeld: Held[] = [];
/** The first own film of each catalogue id, which the library's rows play. */
const ownById = new Map<string, OwnFilm>();
/** The film library, once it opens. */
let library: Library | null = null;
/** Counts loads, so a load that waited on reading a file yields to a later one. */
let loadCount = 0;

// Open models (ADR 0068): a worker fits them as soon as the page starts and posts them here,
// unless an earlier visit kept them (ADR 0078).
// A film that needs them before they arrive waits, with a note, and loads when they do.
type OpenState = "loading" | "ready" | "failed";
let openState: OpenState = "loading";
let openError = "";
/** Hands over encoded models that arrived before the player opened. */
let landOnOpen: (() => void) | null = null;
/** The models an earlier visit fitted (ADR 0078); none under the dev server, whose wasm address
 *  does not change with its content. */
const fittedModels = new FittedModels(import.meta.env.DEV ? undefined : (globalThis as { caches?: CachesLike }).caches);
/** The film the visitor chose is waiting for the open models. */
let waitingForModels = false;
/** The Film menu value of the film the player holds. */
let loadedFilm = "";
/** The page's compiled wasm, which each fit worker instantiates. */
let wasmModule: WebAssembly.Module | null = null;
/** `wasmModule` once it is downloaded and compiled. */
let compiling: Promise<WebAssembly.Module>;
/** The lazy packs' zips (#2491), fetched only for a film naming one of their ids. */
const lazy: LazyZip[] = JSON.parse(document.body.dataset.openLazy || "[]");
/** Lazy zips asked for, in order, that have not failed: each fit fits all of them. */
const lazyAsked: LazyZip[] = [];
/** Lazy zips (by url) asked for or failed, which a film never asks for again. */
const lazyDone = new Set<string>();
/** Lazy zips (by url) the handed-over models include. */
let lazyFitted = new Set<string>();
/** Numbers the fits, so an older fit's late reply is dropped (#2403). */
const fits = new FitGeneration();
/** Whether any fit's models have landed on the page. */
let modelsLanded = false;
/** The fit worker running. */
let running: { worker: StartedWorker } | null = null;
/** The order zips (#2403), fetched only for a non-default Shape packs order holding their pack. */
const orderList: OrderZip[] = JSON.parse(document.body.dataset.openOrder || "[]");
/** The packs this build offers, from the manifest. */
const knownPacks: string[] = JSON.parse(document.body.dataset.openPacks || "[]");
const PACKS_KEY = "stunt-reel-player-packs";
/** The wasm's default pack order; empty until the module is instantiated. */
let defaultPackNames: string[] = [];
/** The visitor's saved Shape packs setting, read once the defaults are known. */
let packSetting: PackSetting = { order: [], dropped: [] };
/** Whether the saved order is the default (true until a non-default one is read). */
const packsAreDefault = () => defaultPackNames.length === 0 || isDefaultPacks(packSetting, knownPacks, defaultPackNames);

/** Load figures for the measurements in the web player journal, read with `window.playerStats`. */
const stats: Record<string, number> & { flight?: { state: number; takeOverMs: number } } = {};
(window as unknown as { playerStats: typeof stats }).playerStats = stats;

/** Marks a load stage (#2445): `<name>At` in `playerStats`, in ms since the page's navigation
 *  started, and a performance mark of the same name for the browser's own profiler. */
function mark(name: string, at = performance.now()) {
  stats[`${name}At`] = at;
  performance.mark(name, { startTime: at });
}
/** The tick the first moving frame after a load or a look switch must pass; `null` once it has. */
let movingFrom: number | null = null;

/** Marks `firstMovingFrame` at the first frame drawn with its tick past `tick`. */
function awaitMoving(tick: number) {
  delete stats.firstMovingFrameAt;
  movingFrom = tick;
}

let paused = false;
/** The player never started, or the frame loop ended for good: nothing calls the player again,
 *  and its message stays. */
let stopped = false;
let seeking = false; // the seek bar is held, so playback must not move it

// The loading screen (#3406): a film load holds the old picture and its sound while it is up.
const FILM_STEPS: StepNames = [["script", "Film script"], ["models", "Open models"], ["build", "Island and film"]];
/** The page's first load also downloads the player. */
const START_STEPS: StepNames = [["player", "Player"], ...FILM_STEPS];
const START_TITLE = "Stunt Reel";
const loading = new LoadingScreen(panelView($("loading")), (held) => {
  if (stopped || !player) return;
  player.set_paused(paused || held);
  syncAudio();
});
const switches = new Switches({
  pending: () => loading.held,
  show: (title) => {
    const panel = loading.show(title, filmSelect.selectedOptions[0].text, [["build", "Island and film"]], "switch");
    panel.start("build");
    return panel;
  },
  painted,
  stopped: () => stopped,
});
/** What the fit running is doing, and where the landed models came from. */
let fitNote = "";
let modelsNote = "";
/** The panel of the film load waiting for the open models. A Shapes change that waits has none. */
let waitingPanel: Loading | null = null;
/** A load of the menu's film held back by a library download, to make if that fails: one asked
 *  for, and one the models landing asked for, which lapses with the wait. */
let loadOwed = false;
let modelsDue = false;

function noteFit(note: string) {
  fitNote = note;
  loading.current?.detail("models", note);
}

const filmTitle = (film: Film) => (film.title ? `${film.name}: ${film.title}` : film.name);
const propsNote = (film?: Film) => (film?.props === undefined ? "" : `${formatProps(film.props)} props`);
const filmFacts = (film: Film) =>
  [film.author, film.year, formatLength(film.ticks), propsNote(film)].filter(Boolean).join(" · ");

/** The panel for a load of the Film menu's `film`: the one already loading it, else a new one. */
function filmPanel(film: string): Loading {
  let panel = loading.current;
  if (!panel || panel.kind !== "film" || panel.ending || (panel.film !== null && panel.film !== film)) {
    panel = loading.show("", "", FILM_STEPS);
  }
  panel.film = film;
  return panel;
}

/** Shows the download of a library film; what it returns is called if the download fails or
 *  another film is chosen first. */
function fetchingFilm(film: Film): (failed: boolean) => void {
  // Until the player opens, the page's own panel is up, and goes on.
  const panel = (!player && loading.current) || loading.show("", "", FILM_STEPS);
  panel.film = `lib:${film.id}`;
  panel.name(filmTitle(film), filmFacts(film));
  panel.include("models", true); // a library film draws on the open models
  panel.start("script", formatBytes(film.gz));
  const starting = !player;
  return (failed) => {
    if (starting) {
      panel.film = null;
      panel.name(START_TITLE, "");
      panel.reset("script");
      panel.include("models", false);
      return;
    }
    panel.hide();
    // The film this download was to replace: one waiting for the models gets its panel back.
    if (failed && (loadOwed || (waitingForModels && (modelsDue || waitingPanel)))) void loadUnderStatus();
  };
}

/** Whether a library film is downloading under the panel. */
function downloading() {
  const panel = loading.current;
  return !!panel?.film?.startsWith("lib:") && panel.steps.state("script") === "running";
}

/** Loads the menu's film, unless a library film chosen since is downloading: that one takes its
 *  place, and this load is owed if it fails. */
async function loadUnlessDownloading(): Promise<boolean> {
  if (!downloading()) return load();
  loadOwed = true;
  return false;
}

/** Loads the film waiting for the open models, if one is, unless a library download holds it. */
function resumeWaiting() {
  if (!waitingForModels) return;
  if (downloading()) modelsDue = true;
  else void load();
}

/** Loads the menu's film and keeps the status line's message over it. */
async function loadUnderStatus() {
  const [why, error] = [status.textContent ?? "", status.classList.contains("error")];
  if ((await load()) || waitingForModels) say(why, error);
}

// Sound: the film's own effects, decoded from its .ALL archive into one buffer per sample,
// played at their cue times through one voice per mixer channel, and its own songs, which a
// worker renders, through one more. The wasm says what each voice does.
let audio: AudioContext | null = null;
let soundOn = false;
let master: GainNode | null;
let audioOut: MediaStreamAudioDestinationNode | null;
/** The mix's limiter, which a film with songs plays through. */
let limit: AudioNode | null = null;
const buffers = new Map<number, AudioBuffer>();
const voices: (AudioBufferSourceNode | null)[] = [null, null];
/** The music voice, made with the audio context on the first Sound press. */
let music: Music | null = null;

/** Sends the mix to the speakers and the recorder: through the limiter for a film with songs,
 *  and as it is for one without, whose effects then sound as they always have. */
function routeMix() {
  master!.disconnect();
  if (player.has_songs()) master!.connect(limit!);
  else {
    master!.connect(audio!.destination);
    master!.connect(audioOut!);
  }
}

/** Fills `buffers` with a buffer per sample the loaded film can play, ready to start at a cue. */
function buildBuffers() {
  buffers.clear();
  if (!audio) return;
  routeMix();
  for (const id of player.sound_ids()) {
    const pcm = player.sound_samples(id);
    if (pcm.length === 0) continue;
    const buffer = audio.createBuffer(1, pcm.length, Player.sound_rate());
    buffer.copyToChannel(pcm, 0);
    buffers.set(id, buffer);
  }
}

/** Stops the sample on mixer channel `channel` and forgets it. */
function stopVoice(channel: number) {
  try {
    voices[channel]?.stop();
  } catch {
    // A source that already ended or stopped throws: there is nothing left to stop.
  }
  voices[channel] = null;
}

/** Stops every voice: a seek, a step, a cut jump, a wrap or a film load asks for it. */
function stopVoices() {
  for (let channel = 0; channel < voices.length; channel++) stopVoice(channel);
  music?.stop();
}

/** Does what `Player.take_sound_actions` says, six numbers each. */
function carryOut(actions: Float32Array) {
  for (let i = 0; i + 5 < actions.length; i += 6) {
    const [kind, a, b, c, d] = actions.subarray(i, i + 6);
    if (kind === 0) stopVoice(a);
    else if (kind === 1) playCue(a, b, c, d === 1);
    else if (kind === 2) music?.stop();
    else music?.start(actions.subarray(i + 1, i + 6));
  }
}

/** Plays a cue's sample on its mixer channel at the film's speed, replacing that channel's voice. */
function playCue(id: number, channel: number, gain: number, looped: boolean) {
  const buffer = buffers.get(id);
  if (!audio || !master || !buffer) return;
  stopVoice(channel);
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

/** Runs the audio context while sound should be heard, and suspends it otherwise. */
function syncAudio() {
  if (!audio) return;
  (soundRuns(soundOn, paused, document.hidden, loading.held) ? audio.resume() : audio.suspend()).catch(() => {});
}

/** Turns the film's sound on or off; the first press makes the audio context inside the click. */
function toggleSound() {
  soundOn = !soundOn;
  if (soundOn) {
    if (!audio) {
      audio = new AudioContext();
      master = audio.createGain();
      audioOut = audio.createMediaStreamDestination();
      limit = limiter(audio, audio.destination, audioOut);
      const worker = startWorker(musicWorkerUrl);
      music = new Music(audio, master, worker, player, wasmModule!, Player.music_gain());
      music.setSpeed(Number(speedSelect.value));
    }
    buildBuffers();
    // A context made while the film is paused starts running: hold it until the film plays.
    syncAudio();
    music!.sync();
    music!.setOn(true);
    // Mid-film, the song that would be playing starts where it would be.
    player.resume_sound();
  } else {
    music?.setOn(false);
    stopVoices();
    syncAudio();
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

/** The own film the Film menu's `own:<index>` value names, or undefined. */
function ownFilm(value = filmSelect.value): OwnFilm | undefined {
  return value.startsWith("own:") ? ownFilms[Number(value.slice(4))] : undefined;
}

/** Whether the chosen film has its own `.ALL`: a kit film, or one of the visitor's with one. */
function hasArchive() {
  const film = filmSelect.value;
  return film.startsWith("kit:") || (ownFilm()?.all ?? null) !== null;
}

/** Whether the chosen shapes need the open models: they draw a film on the open models, and
 *  draw the shapes a game folder lacks. */
function needsOpenModels() {
  return shapesSelect.value !== "own";
}

/** The actor shapes the film `film` draws; none when its script cannot be read, which its load
 *  then reports. */
function filmShapes(film: string, ownFlm: Uint8Array | undefined): number[] {
  try {
    if (film.startsWith("kit:")) return [...player.kit_film_actor_shapes(film.slice(4))];
    const flm = film.startsWith("lib:") ? scripts.get(film.slice(4)) : ownFlm;
    return flm ? [...film_actor_shapes(flm)] : [];
  } catch {
    return [];
  }
}

/** Starts a fit with the lazy zips the chosen film needs on the open models and nobody asked for
 *  yet (#2491), alongside any fit still running; whether the film must wait for one. */
function waitForLazy(film: string, ownFlm: Uint8Array | undefined) {
  if (shapesSelect.value !== "open" || lazy.length === 0) return false;
  const ids = filmShapes(film, ownFlm);
  const wanted = zipsToFetch(ids, lazy, lazyDone, packSetting.order);
  // Models an earlier visit kept can hold a zip nobody has asked for, which later fits then need
  // too. While another fit runs they are about to be replaced by models without it.
  const fresh = wanted.filter((zip) => !(fits.settled && lazyFitted.has(zip.url)));
  for (const zip of wanted) lazyDone.add(zip.url);
  lazyAsked.push(...wanted);
  if (fresh.length > 0) {
    startFit(fresh);
    return true;
  }
  return zipsToFetch(ids, lazyAsked, lazyFitted, packSetting.order).length > 0;
}

/** Says the open models are still on their way, or why they never came. */
function sayOpenModelsPending() {
  if (openState === "failed") {
    waitingPanel?.hide();
    waitingPanel = null;
    say(`The open models could not load, so this film cannot play: ${openError}`, true);
  } else say("Fitting the open models for this film; it starts as soon as they are ready…");
}

/** An own film's script and its `.ALL`, which is read afresh each time rather than kept. */
async function readOwn(film: OwnFilm) {
  return { flm: ownScripts.get(film) ?? (await film.flm.bytes()), all: film.all ? await film.all.bytes() : null };
}

/** Whether the models the chosen shapes draw `film` on are here. When not, the load waits, and
 *  starts again once they land. */
function modelsHere(film: string, ownFlm: Uint8Array | undefined, panel: Loading): boolean {
  syncShapes();
  // Asked first, so a film chosen before the base fit lands does not wait for it to ask.
  const lazyWait = waitForLazy(film, ownFlm);
  const needed = needsOpenModels();
  const missing = needed && !player.has_open_models();
  panel.include("models", needed || lazyWait);
  if (!missing && !lazyWait) {
    waitingPanel = null;
    if (needed) panel.finish("models", modelsNote);
    return true;
  }
  waitingForModels = true;
  waitingPanel = panel;
  panel.reset("build");
  if (panel.steps.state("models") === "done") panel.reset("models");
  panel.start("models", fitNote);
  if (missing) sayOpenModelsPending();
  else say("Fetching the posed people this film needs; it starts as soon as they are fitted…");
  return false;
}

/** Says why the chosen film did not load, and puts the menu and address back on the one playing. */
function loadFailed(why: string, panel: Loading) {
  panel.hide();
  waitingPanel = null;
  waitingForModels = false; // or the playing film would restart when the models arrive
  if (loadedFilm) {
    filmSelect.value = loadedFilm;
    syncShapes();
    shapesSelect.value = player.shapes(); // what is drawn, not what the failed film was to draw
    keepAddress();
  }
  say(why, true);
}

/** Loads the chosen film; whether it did, rather than failing or waiting for the open models. */
async function load(): Promise<boolean> {
  if (stopped) return false;
  const count = ++loadCount;
  loadOwed = modelsDue = false;
  const film = filmSelect.value;
  const id = listedId();
  const info = id ? library?.film(id) : undefined;
  const panel = filmPanel(film);
  panel.name(info ? filmTitle(info) : filmSelect.selectedOptions[0].text, info ? filmFacts(info) : "");
  // A film the library is downloading is on this step already, with its size.
  panel.start("script", film.startsWith("kit:") ? "in the demo kit" : film.startsWith("own:") ? "your file" : "kept in this browser");
  let own: { flm: Uint8Array; all: Uint8Array | null } | null = null;
  const chosen = ownFilm(film);
  if (chosen) {
    try {
      own = await readOwn(chosen);
    } catch (error) {
      if (stopped || count !== loadCount) return false;
      loadFailed(`Could not read ${chosen.flm.path}: ${error}`, panel);
      return false;
    }
    if (stopped || count !== loadCount) return false; // stopped, or another film was chosen meanwhile
  }
  panel.finish("script");
  // Checked after the file is read: Look or Shapes may have changed meanwhile.
  if (!modelsHere(film, own?.flm, panel)) return false;
  panel.start("build", propsNote(info));
  // The load call blocks the page, so the panel is painted first.
  await painted();
  if (stopped || count !== loadCount) return false;
  // Shapes or the game folder may have changed meanwhile.
  if (!modelsHere(film, own?.flm, panel)) return false;
  waitingForModels = false;
  const look = lookSelect.value;
  const shapes = shapesSelect.value;
  const started = performance.now();
  try {
    if (film.startsWith("kit:")) {
      player.load_kit_film(film.slice(4), look, shapes);
    } else if (film.startsWith("lib:")) {
      player.load_script(scripts.get(film.slice(4))!, look, shapes);
    } else if (own?.all) {
      player.load_film(own.flm, own.all, look, shapes);
    } else if (own) {
      player.load_script(own.flm, look, shapes);
    }
  } catch (error) {
    syncFlight(true);
    loadFailed(`Could not load ${filmSelect.selectedOptions[0].text}: ${error}`, panel);
    return false;
  }
  syncFlight(true); // a load ends a flight
  flyButton.disabled = false;
  stats.filmLoadMs = performance.now() - started;
  panel.finish("build");
  panel.done();
  mark("filmLoaded");
  awaitMoving(0);
  if (detailDev || detailStream) devFlm = (film.startsWith("lib:") ? scripts.get(film.slice(4)) : own?.flm) ?? null;
  if (wasmMemory) stats.pageHeapBytes = wasmMemory.buffer.byteLength;
  // Which film the figures above are for, for the load bench (#2510).
  loadedFilm = film;
  document.body.dataset.loadedFilm = film;
  closeInspector(); // the new scene's objects are not the old one's
  seek.max = String(player.total_ticks());
  drawMarks();
  listFilmCameras();
  player.set_paused(paused);
  player.set_speed(Number(speedSelect.value));
  if (audio) buildBuffers();
  arrive();
  keepView(); // a load can change the camera or shapes without a menu's change
  say(`${filmSelect.selectedOptions[0].text}: ${(player.total_ticks() / Player.ticks_per_second()).toFixed(1)} s, loaded in ${Math.round(performance.now() - started)} ms.${shapesNote()}${soundNote()}`);
  return true;
}

/** Whether `select` offers `value`. */
const offers = (select: HTMLSelectElement, value: string | undefined): value is string =>
  [...select.options].some((option) => option.value === value);

/** Takes the first loaded film to the linked camera and moment, if it is the film the address
 *  names. The camera waits for this, since a film brings its own cameras. */
function arrive() {
  const link = arriving;
  arriving = null;
  if (!link || (filmAsked === null ? picks > 0 : listedId() !== filmAsked)) return;
  if (offers(cameraSelect, link.camera)) {
    cameraSelect.value = link.camera;
    changeCamera();
  }
  if (link.at !== undefined) player.seek(Math.min(link.at * Player.ticks_per_second(), player.total_ticks()));
  if (link.paused) setPaused(true);
}

/** The view the menus show, less their defaults. */
function shownView(): View {
  return {
    look: lookSelect.value === "classic" ? undefined : lookSelect.value,
    camera: cameraSelect.value === "film" ? undefined : cameraSelect.value,
    sun: sunSelect.value === "film" ? undefined : sunSelect.value,
    shapes: shapesChoice === "own" ? undefined : shapesChoice,
  };
}

/** Puts the menus' view in the address, so it can be shared or reloaded. */
function keepView() {
  history.replaceState(null, "", withView(location.href, shownView()));
}

/** Copies a link to this film, moment and view. */
async function copyLink() {
  const id = listedId();
  if (!id || filmSelect.value !== loadedFilm) {
    say("No link for this film: only a loaded film from the library or the demo can be linked.", true);
    return;
  }
  const url = withMoment(withFilm(location.href, id), shownView(), player.tick() / Player.ticks_per_second(), paused);
  try {
    await navigator.clipboard.writeText(url);
    say("Copied a link to this moment.");
  } catch {
    say(`Could not copy to the clipboard. The link to this moment is ${url}`);
  }
}

/** What the status says of the loaded film's sound cues: how many can play, from its `.ALL` or,
 *  without one, from the game folder's sound files. */
function soundNote() {
  const [playable, total] = player.sound_cue_counts();
  if (total === 0) return " It has no sound cues.";
  const archive = player.has_own_shapes();
  if (!archive && !player.has_game_sounds()) {
    return ` None of its ${total} sound cues can play: it came without its .ALL, and no game sound files (MUSIC1.XMA, SNDFX1.SMP, …) are open.`;
  }
  if (playable === 0) {
    const source = archive ? "has a sample or song in its archive" : "is in your game's sound files";
    return ` None of its ${total} sound cues ${source}, so it plays silent.`;
  }
  const source = archive ? "" : " from your game's sound files";
  return ` ${playable} of its ${total} sound cues can play${source}${soundOn ? "" : "; click Sound off to turn sound on"}.`;
}

/** What the status says of the loaded film's shapes: stand-ins, and shapes drawn as boxes. */
function shapesNote() {
  const boxed = player.boxed_shapes();
  const hexes = [...boxed].map((id) => `0x${id.toString(16).toUpperCase().padStart(4, "0")}`);
  const ids = hexes.length > 4 ? `${hexes.slice(0, 4).join(", ")}…` : hexes.join(", ");
  const boxes = boxed.length === 0
    ? ""
    : ` ${boxed.length === 1 ? "One shape" : `${boxed.length} shapes`} (${ids}) ${boxed.length === 1 ? "has no model here and draws as a plain box" : "have no model here and draw as plain boxes"}; a film's own custom shapes are only in its .ALL.`;
  const shapes = player.shapes();
  const own = player.custom_shapes().length === 0 ? "" : " Its own custom shapes come from its .ALL.";
  if (shapes === "open") return ` Drawn with stand-in models, not the original shapes.${own}${boxes}`;
  if (shapes === "game") return ` Drawn with your game's shapes.${boxes}`;
  return boxes;
}

/** The Shapes picker (D12, #2416): a film's own `.ALL` where it has one, the game folder's shapes
 *  once one is open, and the open models, which say so while they are on their way. The
 *  visitor's choice stands where the film offers it; otherwise the first offered, in that order. */
function syncShapes() {
  const offered = [hasArchive() && "own", player?.has_game_shapes() && "game", "open"].filter((s): s is string => !!s);
  for (const option of shapesSelect.options) {
    option.disabled = !offered.includes(option.value);
    if (option.value === "game") option.hidden = !player?.has_game_shapes();
  }
  const open = shapesSelect.querySelector<HTMLOptionElement>('option[value="open"]')!;
  open.text = openState === "ready" ? "Open models" : openState === "loading" ? "Open models (loading…)" : "Open models (failed)";
  shapesSelect.value = offered.includes(shapesChoice) ? shapesChoice : offered[0];
  shapesSelect.disabled = offered.length < 2 || !player;
}

function changeShapes() {
  if (stopped) return;
  switches.supersede("shapes"); // a switch still waiting is for the choice before
  shapesChoice = shapesSelect.value;
  syncShapes();
  const own = ownFilm();
  const step = shapesStep(
    needsOpenModels() && !player.has_open_models(),
    () => waitForLazy(filmSelect.value, own && ownScripts.get(own)),
    loadedFilm,
    filmSelect.value,
  );
  if (step === "models") {
    waitingForModels = true;
    sayOpenModelsPending();
    return;
  }
  if (step === "posed") {
    // The film reloads from its start once the lazy zips are fitted.
    waitingForModels = true;
    say("Fetching the posed people this film needs; it starts as soon as they are fitted…");
    return;
  }
  // The menu's film may never have loaded (it waited for the models, or they failed): load it now.
  if (step === "load") {
    void loadUnlessDownloading();
    return;
  }
  waitingForModels = modelsDue = false;
  waitingPanel?.hide(); // a load still waiting is dropped
  waitingPanel = null;
  const names: Record<string, string> = { open: "Open models", game: "Your game's shapes", own: "The film's own shapes" };
  void switches.run("shapes", names[shapesSelect.value], () => {
    if (filmSelect.value !== loadedFilm) return; // the load on its way reads Shapes
    const started = performance.now();
    try {
      player.set_shapes(shapesSelect.value);
    } catch (error) {
      syncFlight(true);
      say(`Could not switch the shapes: ${error}`, true);
      return;
    }
    syncFlight(true);
    closeInspector();
    stats.shapesSwitchMs = performance.now() - started;
    if (wasmMemory) stats.pageHeapBytes = wasmMemory.buffer.byteLength;
    say(`${names[shapesSelect.value]} in ${Math.round(stats.shapesSwitchMs)} ms.${shapesNote()}`);
  });
}

/** The visitor's own Shapes choice, kept while a film offers it; kit films start on their own (D12). */
let shapesChoice = "own";

/** Hands encoded open models to the player; why it refused them, or null. */
function decodeOpenModels(bytes: Uint8Array): string | null {
  const started = performance.now();
  try {
    player.set_open_models(bytes);
  } catch (error) {
    return String(error);
  }
  stats.decodeMs = performance.now() - started;
  if (detailDev || detailStream) devModels = bytes;
  mark("openOnPage");
  stats.modelsBytes = bytes.byteLength;
  if (wasmMemory) stats.pageHeapBytes = wasmMemory.buffer.byteLength;
  return null;
}

/** Says the open models are there, then plays a film that was waiting for them. */
function openModelsReady() {
  openState = "ready";
  syncShapes();
  closeInspector(); // the panel's rows are the old models'
  // The chosen film and shapes load afresh: the waiting choice may not be the film playing.
  resumeWaiting();
}

/** Gets the open models of the site's open-assets zip, every lazy zip asked for (#2491) and the
 *  order zips the Shape packs order needs (#2403): the ones an earlier visit kept (ADR 0078), else
 *  a worker's fit, handing it the page's compiled wasm so the module is downloaded and compiled
 *  once. `fresh` are the lazy zips this fit adds; `reorder` marks a fit for a changed order. Each fit takes the next
 *  generation and a reply from an older one is dropped; a lazy fit that fails leaves the models
 *  it would have replaced (the film plays on them, its posed people drawn by their generator),
 *  and so does a failed reorder. `lookUp` false fits without looking for kept models. */
function startFit(fresh: LazyZip[] = [], reorder = false, lookUp = true) {
  const { openUrl, openSha256 } = document.body.dataset;
  if (!openUrl || !openSha256) {
    openState = "failed";
    openError = "this build of the site has no open-model assets";
    return;
  }
  const lazyFit = fresh.length > 0;
  const prefix = lazyFit ? "lazy" : "open";
  const generation = fits.next();
  const asked = [...lazyAsked];
  const isDefault = packsAreDefault();
  const extra = orderZipsToFetch(packSetting.order, isDefault, orderList);
  /** What a fit with the lazy zips `packs` reads, and the address its models are kept under. */
  const inputs = (packs: LazyZip[]) => {
    const zips: FitZip[] = [{ url: openUrl, sha256: openSha256 }, ...packs, ...extra].map(({ url, sha256 }) => ({
      url: new URL(url, location.href).href,
      sha256,
    }));
    // The default order stays the wasm's own; another names its packs, less a film pack whose zip
    // this fit lacks.
    // The wasm rejects an empty order, so `generated` stands in when nothing else is fitted.
    const order = isDefault
      ? undefined
      : effectiveOrder(packSetting.order, lazy, new Set(packs.map((zip) => zip.pack))).join(",") || "generated";
    const keepAs = fittedKey(location.href, { build: wasmUrl, zips: zips.map((zip) => zip.sha256), order });
    return { zips, order, keepAs };
  };
  const started = performance.now();
  mark(lazyFit ? "lazyFitSpawn" : "fitSpawn", started);
  // An older fit would only be dropped: stop it rather than fit twice at once.
  running?.worker.terminate();
  running = null;
  let worker: StartedWorker | null = null;
  const failed = (error: string) => {
    if (stopped || !fits.isCurrent(generation)) return;
    if (running?.worker === worker) running = null;
    if (lazyFit) {
      console.warn(`the lazy open models could not load, so their shapes draw as their generators: ${error}`);
      stats.lazyFailed = 1;
      for (const zip of fresh) lazyAsked.splice(lazyAsked.indexOf(zip), 1);
      // The fit this one stopped is fitted again without it.
      if (!modelsLanded) startFit();
      else resumeWaiting();
      return;
    }
    if (reorder && modelsLanded) {
      say(`The open models could not be refitted for the new pack order, so the old ones stay: ${error}`, true);
      resumeWaiting();
      return;
    }
    openState = "failed";
    openError = error;
    if (player) syncShapes();
    if (waitingForModels) sayOpenModelsPending();
  };
  /** Takes the models fitted with the lazy zips `packs`, once the player is open. Models `kept`
   *  by an earlier visit that do not decode are forgotten, and this fit runs instead. */
  const land = (models: Uint8Array, packs: LazyZip[], kept: boolean, zipBytes = 0) => {
    if (stopped || !fits.isCurrent(generation)) return;
    if (!player) {
      landOnOpen = () => land(models, packs, kept, zipBytes);
      return;
    }
    const error = decodeOpenModels(models);
    if (error !== null && kept) {
      console.warn(`the open models kept from an earlier visit do not decode, so they are fitted again: ${error}`);
      void fittedModels.clear();
      startFit(fresh, reorder, false);
      return;
    }
    if (error !== null) return failed(error);
    modelsLanded = true;
    modelsNote = kept ? "kept from your last visit" : `${formatBytes(zipBytes)}, fitted`;
    fits.land(generation);
    lazyFitted = new Set(packs.map((zip) => zip.url));
    openModelsReady();
    // A film playing on the open models redraws with the new ones where it is.
    if (reorder && !waitingForModels && openState === "ready" && player.on_open_models()) {
      try {
        player.reload_keeping_time();
        syncFlight(true);
        closeInspector(); // the new scene's objects are not the old one's
        say("The open models follow the new pack order.");
      } catch (error) {
        syncFlight(true);
        say(`Could not redraw the film with the new pack order: ${error}`, true);
      }
    }
  };
  const onReply = (event: MessageEvent<FitReply | FitProgress>) => {
    if ("progress" in event.data) {
      if (fits.isCurrent(generation)) noteFit("fitting");
      return;
    }
    mark(lazyFit ? "lazyReply" : "openReply");
    if (running?.worker === worker) running = null;
    const reply = event.data;
    if (!reply.ok) return failed(reply.error);
    Object.assign(stats, {
      [`${prefix}ZipBytes`]: reply.zipBytes,
      [`${prefix}FetchMs`]: reply.fetchMs,
      [`${prefix}FitMs`]: reply.fitMs,
      [`${prefix}EncodeMs`]: reply.encodeMs,
      workerHeapBytes: reply.heapBytes,
      [`${prefix}ReadyMs`]: performance.now() - started,
    });
    // The worker's stages on the page's clock: both clocks count from their own origin.
    for (const [name, at] of Object.entries(reply.marks)) {
      mark(`${lazyFit ? "lazyWorker" : "worker"}${name[0].toUpperCase()}${name.slice(1)}`, at - performance.timeOrigin);
    }
    land(reply.models, asked, false, reply.zipBytes);
  };
  void (async () => {
    const isStale = () => stopped || !fits.isCurrent(generation);
    // Models kept with every lazy zip serve any film, so those come first.
    const everything = [...asked, ...lazy.filter((zip) => !asked.includes(zip) && (isDefault || packSetting.order.includes(zip.pack)))];
    for (const packs of lookUp ? (everything.length > asked.length ? [everything, asked] : [asked]) : []) {
      const models = await fittedModels.get(inputs(packs).keepAs);
      if (isStale()) return;
      if (!models) continue;
      mark("modelsRead");
      return land(models, packs, true);
    }
    // A film named in the address draws on these models, so they download beside the wasm; the
    // worker then reads them from the browser's cache.
    if (filmAsked !== null && !wasmModule) for (const { url } of inputs(asked).zips) void fetch(url).then((zip) => zip.arrayBuffer()).catch(() => {});
    const module = await compiling;
    if (isStale()) return;
    worker = startWorker(fitWorkerUrl);
    running = { worker };
    worker.onmessage = onReply;
    worker.onerror = (event) => failed(event.message || "the worker stopped");
    noteFit(lazyFit ? "fetching the posed people this film needs" : "downloading");
    const { zips, order, keepAs } = inputs(asked);
    worker.postMessage({ zips, order, module, keepAs: import.meta.env.DEV ? undefined : keepAs } satisfies FitRequest);
  })().catch((error) => failed(String(error)));
}

/** Saves the Shape packs setting, redraws its list and refits the open models for it. */
function changePacks(next: PackSetting) {
  packSetting = next;
  try {
    localStorage.setItem(PACKS_KEY, serializePacks(next));
  } catch {
    // Storage refused (a private window): the choice lasts this visit only.
  }
  renderPacks();
  // A film pack newly kept may need its zip for the film that is playing.
  const own = ownFilm();
  if (waitForLazy(filmSelect.value, own && ownScripts.get(own))) {
    waitingForModels = true;
    say("Fetching the posed people this film needs; it starts as soon as they are fitted…");
    return;
  }
  say("Refitting the open models for the new pack order…");
  startFit([], true);
}

/** The Shape packs list: a row per pack with a keep box and up/down buttons. */
function renderPacks() {
  const list = $<HTMLOListElement>("pack-list");
  const row = (pack: string, kept: boolean, index: number) => {
    const item = document.createElement("li");
    item.dataset.pack = pack;
    const box = document.createElement("input");
    box.type = "checkbox";
    box.checked = kept;
    box.disabled = kept && packSetting.order.length === 1; // the last kept pack stays
    box.setAttribute("aria-label", `Keep ${pack}`);
    box.addEventListener("change", () => changePacks(setKept(packSetting, pack, box.checked)));
    item.append(box, ` ${pack} `);
    if (kept) {
      for (const [label, delta, aria] of [["↑", -1, "up"], ["↓", 1, "down"]] as const) {
        const button = document.createElement("button");
        button.type = "button";
        button.textContent = label;
        button.setAttribute("aria-label", `Move ${pack} ${aria}`);
        button.disabled = index + delta < 0 || index + delta >= packSetting.order.length;
        button.addEventListener("click", () => changePacks(movePack(packSetting, index, delta)));
        item.append(button);
      }
    }
    return item;
  };
  // Rebuilding the rows drops the focus, which a keyboard user needs back on the same pack.
  const focused = list.contains(document.activeElement) ? (document.activeElement as HTMLElement) : null;
  const rows = [
    ...packSetting.order.map((pack, index) => row(pack, true, index)),
    ...packSetting.dropped.map((pack) => row(pack, false, -1)),
  ];
  list.replaceChildren(...rows);
  if (!focused) return;
  const pack = focused.closest("li")?.dataset.pack;
  const moved = rows.find((item) => item.dataset.pack === pack);
  const controls = [...(moved?.querySelectorAll<HTMLInputElement | HTMLButtonElement>("input, button") ?? [])].map(
    (element) => ({ element, label: element.getAttribute("aria-label"), disabled: element.disabled, button: element.type === "button" }),
  );
  refocus(focused.getAttribute("aria-label"), controls)?.element.focus();
}

/** Reads the saved setting now the defaults are known, and shows the list. */
function setUpPacks() {
  defaultPackNames = default_packs();
  let stored: string | null = null;
  try {
    stored = localStorage.getItem(PACKS_KEY);
  } catch {
    // Storage refused: the default order.
  }
  packSetting = readPacks(stored, knownPacks, defaultPackNames);
  if (knownPacks.length === 0) return;
  renderPacks();
  $<HTMLElement>("packs").hidden = false;
  $<HTMLButtonElement>("packs-reset").addEventListener("click", () =>
    changePacks({ order: defaultPackNames.filter((pack) => knownPacks.includes(pack)), dropped: [] }),
  );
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
  const now = performance.now();
  if (force || paused || now - spokenAt >= 1000) {
    if (seek.getAttribute("aria-valuetext") !== time.textContent) seek.setAttribute("aria-valuetext", time.textContent);
    spokenAt = now;
  }
}

/** Whether a key press is for the page's shortcuts (`forPage`). */
const pageKey = (event: KeyboardEvent) => !stopped && forPage(event.target as HTMLElement | null, $<HTMLDialogElement>("library").open);

let spokenAt = 0;
function setPaused(on: boolean) {
  paused = on;
  player.set_paused(paused || loading.held);
  playButton.textContent = paused ? "Play" : "Pause";
  syncAudio();
}

/** Turns the frame-rate readout on or off; its figures start afresh. */
function setFps(on: boolean, show = on) {
  fpsOn = on;
  fpsBox.hidden = !show;
  fpsMeter.reset();
  if (!on) for (const key of ["fps", "frameMeanMs", "frameWorstMs"]) delete stats[key];
}

/** ←/→ pause and step one tick; , and . jump to the previous and next camera cut. */
function wireSeekKeys() {
  document.addEventListener("keydown", (event) => {
    if (event.ctrlKey || event.metaKey || event.altKey || !pageKey(event)) return;
    if (flightState !== 0 && isFlightKey(event.code)) return; // the arrows are the stick's
    if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      event.preventDefault(); // also stops a focused seek bar's own step
      if (!paused) setPaused(true);
      player.step(event.key === "ArrowLeft" ? -1 : 1);
    } else if (event.key === "," || event.key === ".") {
      event.preventDefault();
      const moved = event.key === "," ? player.previous_cut() : player.next_cut();
      if (!moved) say(event.key === "," ? "No camera cut before this point." : "No camera cut after this point.");
    } else if ((event.key === "g" || event.key === "G") && !event.repeat) {
      setFps(!(fpsOn && !fpsBox.hidden));
    } else {
      return;
    }
    showTime(true);
  });
}

function changeLook() {
  void switches.run("look", `${lookSelect.selectedOptions[0].text} look`, () => {
    const started = performance.now();
    const before = player.tick();
    try {
      player.set_look(lookSelect.value);
    } catch (error) {
      syncFlight(true);
      say(`Could not switch the look: ${error}`, true);
      return;
    }
    syncFlight(true);
    stats.lookSwitchMs = performance.now() - started;
    awaitMoving(before);
    if (wasmMemory) stats.pageHeapBytes = wasmMemory.buffer.byteLength;
    closeInspector();
    say(`${lookSelect.selectedOptions[0].text} look in ${Math.round(performance.now() - started)} ms; the first frames may stutter while the browser compiles its shaders.`);
  });
}

/** The Quality picker: the preset takes effect at once, is remembered, and refits the canvas. */
function changeQuality() {
  void switches.run("quality", `${qualitySelect.selectedOptions[0].text} quality`, () => {
    const value = qualitySelect.value as Quality;
    const started = performance.now();
    try {
      player.set_quality(value);
    } catch (error) {
      syncFlight(true);
      qualitySelect.value = quality;
      say(`Could not switch the quality: ${error}`, true);
      return;
    }
    quality = value;
    syncFlight(true);
    closeInspector(); // the new scene's objects are not the old one's
    try {
      localStorage.setItem(QUALITY_KEY, value);
    } catch {
      // Storage refused (a private window): the choice lasts this visit only.
    }
    fitCanvas();
    say(`${qualitySelect.selectedOptions[0].text} quality in ${Math.round(performance.now() - started)} ms.`);
  });
}

/** Shows the Sun menu and the Lamp light box only in the Modern looks, the ones they change. */
function showModernControls() {
  const modern = ["modern", "smooth"].includes(lookSelect.value);
  $<HTMLLabelElement>("sun-label").hidden = !modern;
  $<HTMLLabelElement>("lamps-label").hidden = !modern;
}

/** Where the Lamp light choice is remembered; only "off" is stored, so the default can apply. */
const LAMPS_KEY = "stunt-reel-player-lamps";

/** The Lamp light box: starts as remembered, and takes effect at once. */
function setUpLamps() {
  let remembered = null;
  try {
    remembered = localStorage.getItem(LAMPS_KEY);
  } catch {
    // Storage refused (a private window): the default applies.
  }
  lampsBox.checked = remembered !== "off";
  if (!lampsBox.checked) player.set_lamp_lights(false);
  lampsBox.disabled = false;
  lampsBox.addEventListener("change", changeLamps);
}

/** Redraws with or without lamp light, and remembers the choice. */
function changeLamps() {
  void switches.run("lamps", "Lamp light", () => {
    const on = lampsBox.checked;
    try {
      player.set_lamp_lights(on);
    } catch (error) {
      syncFlight(true);
      lampsBox.checked = !on;
      say(`Could not switch the lamp light: ${error}`, true);
      return;
    }
    syncFlight(true);
    closeInspector(); // the new scene's objects are not the old one's
    try {
      if (on) localStorage.removeItem(LAMPS_KEY);
      else localStorage.setItem(LAMPS_KEY, "off");
    } catch {
      // Storage refused (a private window): the choice lasts this visit only.
    }
    say(`Lamp light ${on ? "on" : "off"}.`);
  });
}

/** Fills the Sun menu from the player's presets and wires it. */
function setUpSun() {
  sunSelect.replaceChildren(...sun_presets().map((name) => new Option(sunLabel(name), name)));
  // A browser can restore the menu's value across a reload; only the address carries a choice over.
  sunSelect.value = "film";
  sunSelect.disabled = false;
  sunSelect.addEventListener("change", () => player.set_sun(sunSelect.value));
  lookSelect.addEventListener("change", showModernControls);
  showModernControls();
}

/** Lets go of a menu once a pointer has chosen from it, so the movement keys reach the page; a
 *  keyboard choice keeps the focus, so the arrows can go on past the first option. */
function blurAfterPointerChoice(select: HTMLSelectElement) {
  let pointed = false;
  select.addEventListener("pointerdown", () => (pointed = true));
  select.addEventListener("keydown", () => (pointed = false));
  select.addEventListener("change", () => {
    if (pointed) select.blur();
  });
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
  previewStrip().refresh();
}

/** Orbit, Free and a flight take the picture's pointer and wheel; the film's cameras do not. */
const steerable = () => flightState !== 0 || cameraSelect.value === "orbit" || cameraSelect.value === "free";

/** Camera choice: Orbit and Free take the picture's pointer, wheel and (Free) the WASD keys. */
function changeCamera() {
  try {
    player.set_camera(cameraSelect.value);
  } catch (error) {
    say(`Could not switch the camera: ${error}`, true);
    return;
  }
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
  if (stopped) return;
  const axis = (plus: string, minus: string) => Number(held.has(plus)) - Number(held.has(minus));
  player.set_move(axis("w", "s"), axis("d", "a"), axis("e", "q"), held.has("shift"));
}

/** One pointer drags (the mouse, or one finger); two fingers pinch, which scales the orbit's
 *  distance or moves the free camera. The wheel does the same; Free also flies with WASD. */
function wireSteering() {
  const steering = () => !stopped && steerable();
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
  // The Camera menu passes them on too: no camera's name starts with one, and the keyboard's choice of Free stays on it.
  const steers = (event: KeyboardEvent) => event.target === cameraSelect || pageKey(event);
  document.addEventListener("keydown", (event) => {
    if (flightState !== 0 || cameraSelect.value !== "free" || !steers(event) || event.ctrlKey || event.metaKey || event.altKey) return;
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

/** `Player.flight_state` as the page last saw it: 0 while the film plays. */
let flightState = 0;
/** The stick's held keys, by `event.code`. */
const flightKeys = new Set<string>();
/** How long the last takeover held the picture, in ms. */
let takeOverMs = 0;

function sendStick() {
  if (stopped) return;
  const { pitch, roll, throttle } = stickFrom(flightKeys);
  player.set_stick(pitch, roll, throttle);
}

/** Brings the page up to the flight's state, after a frame or a call that may change it, and says
 *  what changed; `quiet` where the caller has its own message. */
function syncFlight(quiet = false) {
  const state = player.flight_state();
  if (state === flightState) return;
  const message = state === 0 ? "Back to the film." : flightMessage(flightState, state);
  // A flight starting or ending swaps the world, whose objects the panel does not show.
  if (state === 0 || flightState === 0) closeInspector();
  flightState = state;
  stats.flight = { state, takeOverMs };
  flyButton.textContent = state === 0 ? "Fly the plane" : "Back to the film";
  flyButton.setAttribute("aria-pressed", String(state !== 0));
  const crashed = state === 3 || state === 4;
  if (!crashed && document.activeElement === flyAgain) frameBox.focus();
  flyAgain.hidden = !crashed;
  if (state === 0) {
    flightKeys.clear();
    pointers.clear();
    frameBox.classList.remove("steering");
  }
  frameBox.classList.toggle("steerable", steerable());
  if (!quiet && message) say(message);
}

/** Hands the visitor the film's plane, and starts a paused film. */
function takeStick() {
  if (stopped || flyButton.disabled || loading.held) return; // the held film is on its way out
  const started = performance.now();
  if (!player.take_stick()) {
    say("There is no plane to fly at this point in the film.");
    return;
  }
  takeOverMs = performance.now() - started;
  last = performance.now(); // the time the flight's scenery took to build is not flown
  // A key held in Free would stay held, and the pointer drags the other camera now.
  held.clear();
  sendMove();
  pointers.clear();
  flightKeys.clear();
  sendStick();
  if (paused) setPaused(false);
  if (soundOn) player.resume_sound(); // the song went on while the scenery built
  frameBox.focus();
  syncFlight();
}

function releaseStick() {
  if (stopped) return;
  player.release_stick();
  syncFlight();
}

function restartFlight() {
  if (stopped) return;
  player.restart_flight();
  sendStick();
  syncFlight();
}

/** Fly the plane or `t` takes and gives back the plane; while flying WASD, the arrows, E and Q
 *  are the stick and `r` starts again. */
function wireFlight() {
  flyButton.addEventListener("click", () => (flightState === 0 ? takeStick() : releaseStick()));
  flyAgain.addEventListener("click", restartFlight);
  document.addEventListener("keydown", (event) => {
    if (event.ctrlKey || event.metaKey || event.altKey || !pageKey(event)) return;
    if (event.code === "KeyT") {
      if (!event.repeat) flightState === 0 ? takeStick() : releaseStick();
      return;
    }
    if (flightState === 0) return;
    if (event.code === "KeyR" && !event.repeat) restartFlight();
    if (!isFlightKey(event.code)) return;
    event.preventDefault(); // the arrows would scroll the page or step the seek bar
    flightKeys.add(event.code);
    sendStick();
  });
  const letGo = () => {
    flightKeys.clear();
    if (flightState !== 0) sendStick();
  };
  document.addEventListener("keyup", (event) => {
    // A key released while Cmd is down sends no keyup on macOS, so letting go of Cmd frees all.
    if (event.key === "Meta") return letGo();
    if (flightKeys.delete(event.code)) sendStick();
  });
  window.addEventListener("blur", letGo);
}

/** Fills the panel's link `id` with `row`; with no address it reads as plain text. */
function showRow(id: string, row: RowLink) {
  const link = $<HTMLAnchorElement>(id);
  link.textContent = row.text;
  if (row.href) link.href = row.href;
  else link.removeAttribute("href");
}

/** Fills the panel's rows about the open model of `picked` (#2280). */
function showOpenModel(picked: Inspection) {
  const panel = inspectorPanel(picked, openState === "failed", document.body.dataset.revision ?? "");
  $("inspect-films").textContent = panel.films;
  $("inspect-films").title = panel.filmsTitle;
  $("inspect-model").textContent = panel.model;
  showRow("inspect-row", panel.row);
  $("inspect-via-term").hidden = $("inspect-via-value").hidden = !panel.via;
  if (panel.via) showRow("inspect-via", panel.via);
}

/** Labels the panel's swap button for `picked`, with why it is disabled under it. */
function showSwap(picked: Inspection) {
  const button = $<HTMLButtonElement>("inspect-swap");
  const { label, disabled, note } = swapButton(picked);
  button.textContent = label;
  button.disabled = disabled;
  $("inspect-swap-note").textContent = note;
  $("inspect-swap-note").hidden = !note;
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
  // What the panel shows, which its swap button acts on.
  let shown: Inspection | null = null;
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
    showOpenModel(picked);
    shown = picked;
    showSwap(picked);
    inspector.hidden = false;
    placePickBox(picked.rect);
  });
  // The player keeps its own pick, so the panel only flips what it shows.
  $("inspect-swap").addEventListener("click", () => {
    if (!shown || !(shown.swapped ? player.revert_swap() : player.swap_picked())) return;
    shown.swapped = !shown.swapped;
    showSwap(shown);
  });
  $("inspect-copy").addEventListener("click", () => {
    navigator.clipboard?.writeText($("inspect-shape").textContent ?? "").catch(() => say("Could not copy to the clipboard.", true));
  });
  $("inspect-close").addEventListener("click", closeInspector);
}

/** Counts the films the visitor has chosen: a `?film=` link, or files still being read, give way. */
let picks = 0;

/** A film chosen outside the library wins over one the library has on its way. */
function supersedeLibrary() {
  picks++;
  library?.supersede();
}

/** Plays a film the library chose, once the player is open: a kit film from the Film menu, a
 *  script under its own entry. */
async function playFromLibrary(film: Film, script: Uint8Array | null, _cached: boolean) {
  if (!player) loading.current?.name(filmTitle(film), filmFacts(film));
  await playerOpened;
  if (!script) {
    filmSelect.value = `kit:${film.name.replace(/\.FLM$/i, "").toUpperCase()}`;
    void load();
    return;
  }
  scripts.set(film.id, script);
  const value = `lib:${film.id}`;
  let option = filmSelect.querySelector<HTMLOptionElement>(`option[value="${value}"]`);
  if (!option) {
    option = new Option(filmTitle(film), value);
    filmSelect.add(option);
  }
  filmSelect.value = value;
  void load();
}

/**
 * Opens the film library and plays the film the address asks for, if any; whether that film is
 * to play. A catalogue that does not load leaves the page as it was, with the kit films.
 */
async function startLibrary(): Promise<boolean> {
  try {
    const response = await fetch(document.body.dataset.catalogueUrl!);
    if (!response.ok) throw new Error(`${response.status}`);
    const catalogue = readCatalogue(await response.json());
    // A release copy's data-remote-base points the library at our site, which serves the kit,
    // the catalogue and the films; on our site it is empty and the page's own base serves them.
    const pageBase = new URL(import.meta.env.BASE_URL.replace(/\/?$/, "/"), location.href).href;
    const base = libraryBase(document.body.dataset.remoteBase, pageBase);
    const caches = (globalThis as { caches?: CachesLike }).caches;
    const cache = new FilmCache(caches ?? noCaches, base);
    library = new Library({ catalogue, cache, base, play: playFromLibrary, playOwn: playOwnFromLibrary, say, chosen: () => picks++, fetching: fetchingFilm });
    library.setOwn(new Set(ownById.keys()));
    await library.start();
  } catch (error) {
    say(`Could not load the film library: ${error instanceof Error ? error.message : error}`, true);
    return false;
  }
  const button = $<HTMLButtonElement>("films");
  void playerOpened.then(() => (button.hidden = false));
  button.addEventListener("click", () => library!.open());
  if (!filmAsked) return false;
  if (library.film(filmAsked)) return picks === 0 ? library.choose(filmAsked) : false; // a film chosen since stands
  say(`No film ${filmAsked} in the library.`, true);
  return false;
}

/** Plays the film the address asks for once `asked` has it, or the Film menu's own, under the
 *  message that says why, when it cannot. A film the visitor chose meanwhile plays on. */
async function playAsked(asked: Promise<boolean>) {
  if ((await asked) || loadCount > 0) return;
  const [why, error] = [status.textContent ?? "", status.classList.contains("error")];
  if (await load()) say(why, error);
}

/** Cache Storage where the page has none (an insecure origin): every film is fetched afresh. */
const noCaches: CachesLike = {
  open: () => Promise.reject(new Error("no Cache Storage")),
  delete: () => Promise.resolve(false),
};

/** The library's id for the Film menu's film, or null for one the library does not list. */
function listedId(): string | null {
  const value = filmSelect.value;
  const own = ownFilm();
  if (own) {
    const id = ownHeld.find((held) => held.film === own)?.id;
    return id && library?.film(id) ? id : null;
  }
  return value.startsWith("lib:") ? value.slice(4) : (library?.kitFilm(value.slice(4)) ?? null);
}

/** Sets `?film=` to the Film menu's film, or clears it for one the library does not list. */
function keepAddress() {
  history.replaceState(null, "", withFilm(location.href, listedId()));
}

/** Plays the visitor's own copy of a library film. */
function playOwnFromLibrary(film: Film) {
  const own = ownById.get(film.id);
  if (!own) return;
  filmSelect.value = `own:${ownFilms.indexOf(own)}`;
  void load();
}

/**
 * Takes the visitor's own files (#2416): a game folder's `RES` files become the game's shapes,
 * its sound files the sounds of films without an `.ALL`, and its films, or films given alone
 * with their `.ALL`s, join the Film menu under Your files. One film given alone plays at once.
 * Nothing leaves the browser. *folder* is the handle they came from, kept for the next visit
 * when it holds the game. It is not waited for: for a folder the browser refuses (Downloads),
 * a drop's handle never arrives.
 */
async function takeOwnFiles(
  files: OwnFile[],
  folder: FolderHandle | Promise<FolderHandle | null> | null = null,
  started = picks, // the count when the visitor gave them, before they were listed
) {
  if (stopped) return;
  const { films, res, sounds } = sortOwnFiles(files);
  if (films.length === 0 && res.length === 0 && sounds.length === 0) {
    say("Give a film's .FLM, with its .ALL if it has one, or a folder holding the game or films.", true);
    return;
  }
  if (res.length > 0) {
    void Promise.resolve(folder).then(async (handle) => {
      if (handle && (await keepFolder(handle))) showKept(handle, true);
    });
  }
  const overtaken = started !== picks; // a film was chosen while the files were listed
  if (films.length === 1 && !overtaken) supersedeLibrary(); // it plays at once, over anything on its way
  const picked = picks;
  const problems: string[] = [];
  const soundFiles = `${sounds.length} sound ${sounds.length === 1 ? "file" : "files"}`;
  // Whether the film on screen may have to take other sounds.
  let soundsChanged = sounds.length > 0;
  if (res.length > 0 || sounds.length > 0) {
    const reading = [res.length > 0 ? `${res.length} .RES files` : "", sounds.length > 0 ? soundFiles : ""].filter(Boolean);
    say(`Reading the game's ${reading.join(" and ")}…`);
    // Read them all before swapping, so a film loading meanwhile never sees half a folder.
    const readAll = (list: OwnFile[]) =>
      Promise.all(list.map((file) => file.bytes().then((bytes) => ({ file, bytes }), (error) => ({ file, error }))));
    const [readRes, readSounds] = await Promise.all([readAll(res), readAll(sounds)]);
    if (stopped) return;
    // A folder's RES files replace everything held; sound files alone replace only the sounds.
    soundsChanged ||= player.has_game_sounds();
    if (res.length > 0) player.clear_game_files();
    else player.clear_game_sounds();
    const add = (read: typeof readRes, keep: (name: string, bytes: Uint8Array) => void) => {
      for (const one of read) {
        try {
          if ("error" in one) throw one.error;
          keep(one.file.path, one.bytes);
        } catch (error) {
          problems.push(`${one.file.path}: ${error}`);
        }
      }
    };
    add(readRes, (name, bytes) => player.add_game_file(name, bytes));
    add(readSounds, (name, bytes) => player.add_game_sound_file(name, bytes));
  }
  // New films join those given before, one entry per script and .ALL (holdFilm).
  let changed = false;
  let given: OwnFilm | undefined; // the entry of the last film given, new or not
  for (const film of films) {
    try {
      const bytes = await film.flm.bytes();
      const id = await filmId(bytes);
      const held = await holdFilm(ownHeld, id, film);
      given = held.entry;
      changed ||= held.changed;
      ownScripts.set(held.entry, bytes);
      if (!ownById.has(id)) ownById.set(id, held.entry);
    } catch (error) {
      problems.push(`${film.flm.path}: ${error}`);
    }
  }
  if (stopped) return;
  const before = ownFilms.length;
  if (changed) {
    ownFilms = ownHeld.map((h) => h.film);
    // Replacing the options drops the selected one; the list only grows, so its value still names it.
    const chosen = filmSelect.value;
    ownGroup.replaceChildren(...ownFilms.map((film, i) => new Option(ownLabel(film, ownFilms), `own:${i}`)));
    filmSelect.value = chosen;
    ownGroup.hidden = false;
    library?.setOwn(new Set(ownById.keys()));
  }
  const game = player.has_game_shapes();
  const parts = [
    films.length > 0 ? `${films.length} ${films.length === 1 ? "film" : "films"} (${ownFilms.length - before} new) in the Film menu under Your files` : "",
    res.length > 0 ? (game ? "your game's shapes, which Shapes can choose" : "no game shapes: none of the .RES files holds any") : "",
    sounds.length > 0 ? `your game's ${soundFiles} (${sounds.map((file) => file.path.slice(file.path.lastIndexOf("/") + 1)).join(", ")}), for films without an .ALL` : "",
  ].filter(Boolean);
  if (films.length === 1 && given && !overtaken && picked === picks) {
    // A film given with its .ALL starts on it, whatever Shapes was left on.
    const choice = shapesChoice;
    if (given.all) shapesChoice = "own";
    filmSelect.value = `own:${ownFilms.indexOf(given)}`;
    keepAddress();
    // A film that fails to load leaves the visitor's Shapes choice as it was.
    if (!(await load()) && !waitingForModels) shapesChoice = choice;
    if (problems.length > 0) say(problems.join("; "), true);
    return;
  }
  // A game folder changes the shapes and sounds a film can take: redraw the chosen film with them.
  const reloaded = ((res.length > 0 && game) || soundsChanged) && (await loadUnlessDownloading());
  // The load's own message is replaced below, so say again what a film without an .ALL now plays.
  const note = reloaded && soundsChanged && !player.has_own_shapes() ? ` ${filmSelect.selectedOptions[0].text}:${soundNote()}` : "";
  const opened = parts.length > 2 ? `${parts.slice(0, -1).join("; ")}; and ${parts[parts.length - 1]}` : parts.join(" and ");
  say(`Opened ${opened}.${note}${problems.length > 0 ? ` Some files could not be read: ${problems.join("; ")}` : ""}`, problems.length > 0);
}

/** The game folder kept for the next visit, or null. */
let kept: FolderHandle | null = null;

/** Offers *folder* to be reopened, unless it is `open` already, and to be forgotten. */
function showKept(folder: FolderHandle | null, open = false) {
  kept = folder;
  reopenButton.textContent = `Reopen ${folder?.name ?? ""}`;
  reopenButton.hidden = !folder || open;
  forgetButton.hidden = !folder;
}

/** Opens *folder*, first asking the visitor's leave (from a click) where the browser wants it. */
async function openFolder(folder: FolderHandle) {
  reopenButton.disabled = true;
  const started = picks;
  try {
    const leave = await folder.requestPermission({ mode: "read" });
    if (leave !== "granted") throw new DOMException(leave, "NotAllowedError");
    say(`Looking through ${folder.name}…`);
    await takeOwnFiles(await folderFiles(folder), folder, started);
  } catch (error) {
    say(folderProblem(folder.name, error), true);
  } finally {
    reopenButton.disabled = false;
  }
}

/** Your files: the browser's folder picker, whose folder can be kept; without one, the file input. */
async function chooseFolder() {
  const pick = (window as unknown as { showDirectoryPicker?(options: { id: string }): Promise<FolderHandle> }).showDirectoryPicker;
  if (!pick) return ownInput.click();
  let folder: FolderHandle;
  try {
    folder = await pick.call(window, { id: "game" });
  } catch (error) {
    // AbortError is a closed picker; any other refusal (an embedded page) leaves the file input.
    if ((error as DOMException).name !== "AbortError") ownInput.click();
    return;
  }
  await openFolder(folder);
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

document.addEventListener("visibilitychange", () => {
  syncAudio();
  if (recorder) followTab(recorder, document.hidden);
});

let last = performance.now();
function tick(now: number) {
  fitCanvas();
  // A frame's time can come before a takeover that set `last` since: no time has passed then.
  const seconds = Math.max(0, now - last) / 1000;
  player.frame(Math.min(0.25, seconds));
  loading.frameDrawn(); // a paused film draws a new picture here too
  // A crash, or models or files handed over, changes the flight.
  syncFlight();
  pumpDetail?.();
  last = Math.max(last, now); // never back past a takeover's `last`
  if (movingFrom !== null && player.tick() > movingFrom) {
    movingFrom = null;
    mark("firstMovingFrame");
  }
  // A longer frame left the film behind the sound: start the song again where the film is.
  if (seconds > 0.25 && soundOn && !paused) player.resume_sound();
  music?.sync();
  const stop = player.take_sound_stop();
  const actions = player.take_sound_actions();
  if (stop) stopVoices();
  if (soundOn) carryOut(actions);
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
  if (fpsOn) {
    if (paused) fpsMeter.reset();
    else fpsMeter.push(now);
    const f = fpsMeter.figures();
    stats.fps = paused ? 0 : (f?.fps ?? 0);
    if (f && !paused) {
      stats.frameMeanMs = f.meanMs;
      stats.frameWorstMs = f.worstMs;
    } else {
      stats.frameMeanMs = 0;
      stats.frameWorstMs = 0;
    }
    const text = formatFps(f, paused);
    if (fpsBox.textContent !== text) fpsBox.textContent = text;
  }
}

/** Ends play for good after the graphics device is lost or a frame throws: stops the sound and a
 *  clip recording, takes the controls away and offers a reload. */
function stopPlaying(error?: unknown) {
  if (error !== undefined) console.error(error);
  soundOn = false;
  stopVoices();
  music?.setOn(false); // a song rendered later would ask the player what sounds now
  pumpDetail?.stop();
  syncAudio();
  if (recorder) stopRecording(); // before the message: it says its own
  stopped = true;
  loading.stop();
  $<HTMLDialogElement>("library").close();
  $<HTMLDivElement>("controls").inert = true;
  stage.inert = true;
  const reload = document.createElement("button");
  reload.type = "button";
  reload.textContent = "Reload";
  reload.addEventListener("click", () => location.reload());
  // `inert` blocks new gestures only: a slider being dragged, a captured pointer's click or an
  // open menu still reaches its handler, so those events stop at the player's root.
  for (const type of ["click", "input", "change"]) {
    const block = (event: Event) => {
      if (event.target !== reload) event.stopImmediatePropagation();
    };
    $<HTMLElement>("player").addEventListener(type, block, true);
  }
  const reason = device_lost() ? "The graphics connection was lost." : "The player stopped on an error.";
  status.replaceChildren(`${reason} Reload the page to go on. `, reload);
  status.classList.add("error");
}

/** The raw saved Shape packs setting, or `null` for none (or unreadable storage). */
function savedPacks(): string | null {
  try {
    return localStorage.getItem(PACKS_KEY);
  } catch {
    return null;
  }
}

async function main() {
  const problem = await webgpuProblem();
  if (problem) {
    say(problem, true);
    if (/Android/i.test(navigator.userAgent)) androidHint();
    return;
  }
  mark("main");
  const starting = loading.show(START_TITLE, "", START_STEPS);
  starting.include("models", false); // until a film that draws on them is known
  starting.start("player", "downloading it and the demo kit");
  startWorker.preload(fitWorkerUrl);
  say("Downloading the player and the demo kit…");
  // The film the address asks for downloads beside the player, and no other plays before it.
  const asked = filmAsked ? startLibrary() : null;
  const kitBytes = fetchKit();
  compiling = WebAssembly.compileStreaming(fetch(wasmUrl));
  // The default order needs no saved setting, so its models are looked for at once; a saved one
  // needs the wasm's defaults to compare with, so its fit waits for the instance (#2403).
  const saved = savedPacks();
  if (saved === null) startFit();
  const module = await compiling;
  mark("compiled");
  wasmModule = module;
  const [wasm, kit] = await Promise.all([init({ module_or_path: module }), kitBytes]);
  mark("instantiated");
  setUpPacks();
  if (saved !== null) startFit();
  wasmMemory = wasm.memory;
  fitCanvas();
  player = await Player.open(canvas, kit, !noClip);
  mark("playerOpen");
  starting.finish("player", "");
  stats.clipDistances = player.clip_distances() ? 1 : 0;
  if (detailDev) {
    player.enable_detail_dev();
    exposeDetailHooks(player, { module, kit, models: () => devModels, flm: () => devFlm }, () => startWorker(detailWorkerUrl));
  } else if (detailStream) {
    player.enable_detail_stream();
    const inputs = { module, kit, models: () => devModels, flm: () => devFlm };
    const failed = (error: unknown) => {
      console.error(`a detail window could not build, so its stretch stays at classic detail: ${error}`);
      stats.detailFailed = 1;
    };
    pumpDetail = streamDetail(player, inputs, failed, () => startWorker(detailWorkerUrl));
  }
  player.resize(canvas.width, canvas.height);
  if (quality !== "standard") player.set_quality(quality);
  // The linked look and shapes go on the menus before the first film loads on them.
  if (offers(lookSelect, linked.look)) lookSelect.value = linked.look;
  if (offers(shapesSelect, linked.shapes)) shapesChoice = linked.shapes;
  // Before the first load, which writes the view back to the address.
  setUpSun();
  setUpLamps();
  if (offers(sunSelect, linked.sun)) {
    sunSelect.value = linked.sun;
    player.set_sun(linked.sun);
  }
  landOnOpen?.();
  landOnOpen = null;
  playerReady();
  if (asked) void playAsked(asked);
  else void load();

  for (const control of [filmSelect, lookSelect, qualitySelect, cameraSelect, speedSelect, playButton, soundButton, seek]) control.disabled = false;
  previewsButton.disabled = false;
  if (typeof MediaRecorder !== "undefined" && typeof canvas.captureStream === "function") {
    recordButton.disabled = false;
    recordButton.addEventListener("click", () => (recorder ? stopRecording() : startRecording()));
  } else {
    recordButton.title = "This browser cannot record video from the canvas.";
  }
  cameraSelect.addEventListener("change", changeCamera);
  previewsButton.addEventListener("click", () => {
    const current = previewStrip();
    previewsButton.setAttribute("aria-pressed", String(!current.isOpen));
    if (current.isOpen) current.close();
    else current.open();
  });
  wireSteering();
  if (debug) wireInspector();
  setFps(fpsOn, fpsFlag);
  filmSelect.addEventListener("change", () => {
    arriving = null;
    supersedeLibrary();
    keepAddress();
    void load();
  });
  shapesSelect.addEventListener("change", changeShapes);
  lookSelect.addEventListener("change", changeLook);
  qualitySelect.addEventListener("change", changeQuality);
  speedSelect.addEventListener("change", () => {
    player.set_speed(Number(speedSelect.value));
    for (const voice of voices) if (voice) voice.playbackRate.value = Number(speedSelect.value);
    music?.setSpeed(Number(speedSelect.value));
  });
  // After each menu's own handler, which may put the old value back.
  for (const select of [shapesSelect, lookSelect, sunSelect, cameraSelect]) select.addEventListener("change", keepView);
  linkButton.disabled = false;
  linkButton.addEventListener("click", () => void copyLink());
  for (const select of [filmSelect, shapesSelect, lookSelect, qualitySelect, speedSelect, sunSelect, cameraSelect]) {
    blurAfterPointerChoice(select);
  }
  soundButton.addEventListener("click", toggleSound);
  playButton.addEventListener("click", () => setPaused(!paused));
  wireSeekKeys();
  wireFlight();
  // Only a pointer holds the bar: a key's step seeks at once, through `input`.
  seek.addEventListener("pointerdown", () => (seeking = true));
  for (const done of ["pointerup", "pointercancel", "change", "blur"]) seek.addEventListener(done, () => (seeking = false));
  seek.addEventListener("input", () => player.seek(Number(seek.value)));
  // Anywhere on the page: the browser opens a drop it is left with.
  takeFileDrops(
    document,
    (data) => {
      // Both read the drop's items before their first await.
      const files = droppedFiles(data);
      const folder = droppedFolder(data);
      const started = picks;
      void files.then(
        (list) => takeOwnFiles(list, folder, started),
        (error) => say(`Could not read the drop: ${error}`, true),
      );
    },
    (hovering) => stage.classList.toggle("dragging", hovering),
  );
  ownButton.disabled = false;
  ownButton.addEventListener("click", () => void chooseFolder());
  reopenButton.addEventListener("click", () => kept && void openFolder(kept));
  forgetButton.addEventListener("click", async () => {
    const name = kept?.name;
    if (!(await forgetFolder())) return say(`Could not forget ${name}.`, true);
    showKept(null);
    say(`Forgot ${name}. Films already opened from it stay until you leave the page.`);
  });
  void keptFolder().then((folder) => folder && !kept && showKept(folder));
  ownInput.addEventListener("change", () => {
    if (ownInput.files) void takeOwnFiles(chosenFiles(ownInput.files));
    ownInput.value = ""; // choosing the same folder again fires change again
  });
  runFrames(tick, device_lost, stopPlaying);
  await (asked ?? startLibrary());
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
  if (event.key !== "Escape" && !pageKey(event)) return;
  if (event.key === "f" || event.key === "F") {
    event.preventDefault();
    toggleFullscreen();
  } else if (event.key === "Escape" && filling && !$<HTMLDialogElement>("library").open) {
    setFill(false);
  }
});

/**
 * Offline play (#2427): registers the worker that keeps the player's build files, the kit and the
 * films' catalogue in Cache Storage, then tells it which hashed files this load used so it drops
 * those of earlier deploys. Needs a secure context; without one the player works online only.
 */
async function enableOffline() {
  // A release copy has no service worker: it carries no kit or films to cache (#2428).
  if (document.body.dataset.remoteBase) return;
  if (!("serviceWorker" in navigator)) return;
  const base = import.meta.env.BASE_URL.replace(/\/?$/, "/");
  try {
    const registration = await navigator.serviceWorker.register(`${base}player/sw.js`, { scope: `${base}player/` });
    const worker = (await navigator.serviceWorker.ready).active ?? registration.active;
    const loaded = performance.getEntriesByType("resource").map((entry) => entry.name);
    const workers = { named: [fitWorkerUrl, musicWorkerUrl], onDemand: [detailWorkerUrl] };
    worker?.postMessage({ type: "keep", ...keepList(document.body.dataset, workers, loaded, location.href) });
  } catch (error) {
    console.warn(`offline play is unavailable: ${error}`);
  }
}

main()
  .then(enableOffline)
  .catch((error) => {
    say(`The player could not start: ${error}`, true);
    stopped = true; // the library may still be loading, and must not replace the message
    loading.stop();
  });
