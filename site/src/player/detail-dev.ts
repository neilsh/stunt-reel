// The `?detail=dev` hooks (#2494, #3158): the bench and the swap clip call `window.playerDetail`.
// Nothing here runs without that query.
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
  const build = builder(player, inputs);
  (window as unknown as { playerDetail: unknown }).playerDetail = {
    stats: () => JSON.parse(player.detail_stats() ?? "null"),
    install: (index: number) => JSON.parse(player.dev_install_window(index)),
    build,
  };
}

/** `build(index)` over one worker, kept while the same film and models play. One build at a time. */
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
      const received = performance.timeOrigin + performance.now();
      if (!reply.ok) throw new Error(reply.error);
      // A film picked while the window built is not the one it was built for.
      if (flm() !== script || models() !== fitted || !player.on_open_models()) throw new Error("the film changed while the window built");
      const { meta, vertices, indices, edges, sentAt, ok: _ok, index: _index, ...figures } = reply;
      const installed = JSON.parse(player.dev_adopt_window(index, meta, vertices, indices, edges));
      return {
        ...figures,
        ...installed,
        geometryBytes: vertices.byteLength + indices.byteLength + edges.byteLength,
        metaBytes: meta.byteLength,
        transferMs: received - sentAt,
      };
    } catch (error) {
      drop();
      throw error;
    } finally {
      busy = false;
    }
  };
}
