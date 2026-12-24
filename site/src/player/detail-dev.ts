// The detail windows' page side (#2494, #3158). `?detail=dev` puts hooks on the page for the
// bench and the swap clip; `?detail=stream` builds the windows the player asks for as the film
// plays (ADR 0077) and offers `stats()` alone. Nothing here runs without one of them.
import type { Player } from "../wasm/player/stunt_player_wasm.js";
import type { DetailReply, DetailRequest } from "./detail-worker.ts";
import type { StartedWorker } from "./worker-start.ts";

/** A worker whose heap passes this is ended after its reply: wasm memory never shrinks, and the
 *  next build starts a new one. */
export const WORKER_KEEP_BYTES = 768 * 2 ** 20;

/** The most a streamed window's planned world may hold: the page holds two of them. */
export const WINDOW_MAX_BYTES = 125 * 2 ** 20;

/** The modern look's scenery detail, `MODERN_SCENERY_DETAIL` in the wasm. */
export const FULL_DETAIL = 32;

/** What a worker's build needs: the page's wasm, and copies of what the film loaded from. */
export interface DetailInputs {
  module: WebAssembly.Module;
  kit: Uint8Array;
  models: () => Uint8Array | null;
  /** The playing film's script; `null` for a kit film, which the worker does not build. */
  flm: () => Uint8Array | null;
}

/** Puts `window.playerDetail` on the page: `stats()`, `install(index)`, which builds on the
 *  page's thread, and `build(index)`, which builds in a worker and installs what it sends. */
export function exposeDetailHooks(player: Player, inputs: DetailInputs, spawn: () => StartedWorker) {
  const build = adoptingBuilder(player, inputs, spawn);
  (window as unknown as { playerDetail: unknown }).playerDetail = {
    stats: () => JSON.parse(player.detail_stats() ?? "null"),
    install: (index: number) => JSON.parse(player.dev_install_window(index)),
    build,
  };
}

/** Builds the window the player wants, one at a time: call `pump` once a frame. `failed` hears
 *  of a window the loaded film will draw at classic detail. */
export function streamDetail(player: Player, inputs: DetailInputs, failed: (error: unknown) => void, spawn: () => StartedWorker) {
  const { build, drop, figures, details } = windowBuilder(player, inputs, spawn, () => halted);
  let busy = false;
  let halted = false;
  (window as unknown as { playerDetail: unknown }).playerDetail = {
    stats: () => {
      const stats = JSON.parse(player.detail_stats() ?? "null");
      return stats && { ...stats, ...figures, details: [...details] };
    },
  };
  async function pump() {
    if (busy || halted) return;
    // A film or look with no windows wants no worker, nor the heap it holds.
    if (!player.detail_streams()) {
      drop();
      return;
    }
    const request = player.detail_request();
    if (!request) return;
    const [generation, index] = request;
    busy = true;
    try {
      const { meta, vertices, indices, edges } = await build(index, WINDOW_MAX_BYTES);
      if (halted) return;
      // Copying the arrays in and reading each part are tasks of their own, so a frame can be
      // drawn between them: together they pass 100 ms.
      player.detail_built(generation, index, meta, vertices, indices, edges);
      do await nextTask();
      while (!halted && player.detail_decode(generation, index));
    } catch (error) {
      // A film picked meanwhile makes the build no one's: the player says whether it was wanted.
      if (!halted && player.detail_failed(generation, index)) failed(error);
    } finally {
      busy = false;
    }
  }
  /** Ends the building for good: a window still on its way is not handed to the player. */
  pump.stop = () => {
    halted = true;
    drop();
  };
  return pump;
}

const nextTask = () => new Promise((resolve) => setTimeout(resolve, 0));

/** `build(index)` for the hooks: builds in a worker and installs what it sends. */
function adoptingBuilder(player: Player, inputs: DetailInputs, spawn: () => StartedWorker) {
  const { build } = windowBuilder(player, inputs, spawn);
  return async (index: number) => {
    // No cap: the bench compares the worker's window with the page thread's, at full detail.
    const { meta, vertices, indices, edges, sentAt, receivedAt, ok: _ok, index: _index, ...figures } = await build(index);
    const installed = JSON.parse(player.dev_adopt_window(index, meta, vertices, indices, edges));
    return {
      ...figures,
      ...installed,
      geometryBytes: vertices.byteLength + indices.byteLength + edges.byteLength,
      metaBytes: meta.byteLength,
      transferMs: receivedAt - sentAt,
    };
  };
}

/** `build(index, maxBytes)` gives a window's arrays from one worker, one build at a time, kept while the
 *  same film and models play and its heap stays under [`WORKER_KEEP_BYTES`]; `drop()` ends it.
 *  `figures` are the workers' heap after the last reply, its peak, and the workers started.
 *  `details` is the detail each capped window was built at, asked for again on its next build
 *  until another film or models play. */
export function windowBuilder(player: Player, { module, kit, models, flm }: DetailInputs, spawn: () => StartedWorker, halted: () => boolean = () => false) {
  let held: { worker: StartedWorker; flm: Uint8Array; models: Uint8Array } | null = null;
  let busy = false;
  const details = new Map<number, number>();
  let detailsOf: { flm: Uint8Array; models: Uint8Array } | null = null;
  const drop = () => {
    held?.worker.terminate();
    held = null;
  };
  const figures = { workerHeapBytes: 0, workerPeakBytes: 0, workerLoads: 0 };
  const build = async (index: number, maxBytes = 0) => {
    const fitted = models();
    const script = flm();
    if (!fitted || !script || !player.on_open_models()) throw new Error("no script on the open models is playing");
    if (busy) throw new Error("a window is already building");
    busy = true;
    try {
      if (held && (held.flm !== script || held.models !== fitted)) drop();
      if (detailsOf?.flm !== script || detailsOf.models !== fitted) {
        details.clear();
        detailsOf = { flm: script, models: fitted };
      }
      const detail = (maxBytes && details.get(index)) || FULL_DETAIL;
      const request: DetailRequest = { index, detail, maxBytes };
      if (!held) {
        held = { worker: spawn(), flm: script, models: fitted };
        figures.workerLoads++;
        request.files = { module, kit, flm: script, models: fitted };
      }
      const { worker } = held;
      const reply = await new Promise<DetailReply>((resolve, reject) => {
        worker.onmessage = (event: MessageEvent<DetailReply>) => resolve(event.data);
        worker.onerror = (event) => reject(new Error(event.message || "the worker stopped"));
        worker.postMessage(request);
      });
      const receivedAt = performance.timeOrigin + performance.now();
      if (!reply.ok) throw new Error(reply.error);
      if (maxBytes) details.set(index, reply.detail);
      figures.workerHeapBytes = reply.heapBytes;
      figures.workerPeakBytes = Math.max(figures.workerPeakBytes, reply.heapBytes);
      if (reply.heapBytes > WORKER_KEEP_BYTES) drop();
      // A film picked while the window built is not the one it was built for.
      if (halted() || flm() !== script || models() !== fitted || !player.on_open_models()) throw new Error("the film changed while the window built");
      return { ...reply, receivedAt };
    } catch (error) {
      drop();
      throw error;
    } finally {
      busy = false;
    }
  };
  return { build, drop, figures, details };
}
