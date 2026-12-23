// The detail windows' page side (#2494, #3158). `?detail=dev` puts hooks on the page for the
// bench and the swap clip; `?detail=stream` builds the windows the player asks for as the film
// plays (ADR 0077) and offers `stats()` alone. Nothing here runs without one of them.
import type { Player } from "../wasm/player/stunt_player_wasm.js";
import type { DetailReply, DetailRequest } from "./detail-worker.ts";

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
export function exposeDetailHooks(player: Player, inputs: DetailInputs) {
  const build = adoptingBuilder(player, inputs);
  (window as unknown as { playerDetail: unknown }).playerDetail = {
    stats: () => JSON.parse(player.detail_stats() ?? "null"),
    install: (index: number) => JSON.parse(player.dev_install_window(index)),
    build,
  };
}

/** Builds the window the player wants, one at a time: call `pump` once a frame. `failed` hears
 *  of a window the loaded film will draw at classic detail. */
export function streamDetail(player: Player, inputs: DetailInputs, failed: (error: unknown) => void) {
  const build = builder(player, inputs);
  let busy = false;
  (window as unknown as { playerDetail: unknown }).playerDetail = {
    stats: () => JSON.parse(player.detail_stats() ?? "null"),
  };
  return async function pump() {
    if (busy) return;
    const request = player.detail_request();
    if (!request) return;
    const [generation, index] = request;
    busy = true;
    try {
      const { meta, vertices, indices, edges } = await build(index);
      // Copying the arrays in and reading each part are tasks of their own, so a frame can be
      // drawn between them: together they pass 100 ms.
      player.detail_built(generation, index, meta, vertices, indices, edges);
      do await nextTask();
      while (player.detail_decode(generation, index));
    } catch (error) {
      // A film picked meanwhile makes the build no one's: the player says whether it was wanted.
      if (player.detail_failed(generation, index)) failed(error);
    } finally {
      busy = false;
    }
  };
}

const nextTask = () => new Promise((resolve) => setTimeout(resolve, 0));

/** `build(index)` for the hooks: builds in a worker and installs what it sends. */
function adoptingBuilder(player: Player, inputs: DetailInputs) {
  const build = builder(player, inputs);
  return async (index: number) => {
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

/** A window's arrays from one worker, kept while the same film and models play. One build at a
 *  time. */
function builder(player: Player, { module, kit, models, flm }: DetailInputs) {
  let held: { worker: Worker; flm: Uint8Array; models: Uint8Array } | null = null;
  let busy = false;
  const drop = () => {
    held?.worker.terminate();
    held = null;
  };
  return async (index: number) => {
    const fitted = models();
    const script = flm();
    if (!fitted || !script || !player.on_open_models()) throw new Error("no script on the open models is playing");
    if (busy) throw new Error("a window is already building");
    busy = true;
    try {
      if (held && (held.flm !== script || held.models !== fitted)) drop();
      const request: DetailRequest = { index };
      if (!held) {
        held = { worker: new Worker(new URL("./detail-worker.ts", import.meta.url), { type: "module" }), flm: script, models: fitted };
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
      // A film picked while the window built is not the one it was built for.
      if (flm() !== script || models() !== fitted || !player.on_open_models()) throw new Error("the film changed while the window built");
      return { ...reply, receivedAt };
    } catch (error) {
      drop();
      throw error;
    } finally {
      busy = false;
    }
  };
}
