// The `?detail=dev` hooks (#2494 P0): the bench and the swap clip call `window.playerDetail`.
// Nothing here runs without that query.
import { dev_copy_detail_bytes, type Player } from "../wasm/player/stunt_player_wasm.js";
import type { DetailReply, DetailRequest } from "./detail-worker.ts";

/** What a worker's build needs: the page's wasm, and copies of what the film loaded from. */
export interface DetailInputs {
  module: WebAssembly.Module;
  kit: Uint8Array;
  models: () => Uint8Array | null;
  /** The playing film's script; `null` for a kit film, which the worker does not measure. */
  flm: () => Uint8Array | null;
}

/** Puts `window.playerDetail` on the page: `stats()`, `install(index)` and `measure(index)`. */
export function exposeDetailHooks(player: Player, inputs: DetailInputs) {
  (window as unknown as { playerDetail: unknown }).playerDetail = {
    stats: () => JSON.parse(player.detail_stats() ?? "null"),
    install: (index: number) => JSON.parse(player.dev_install_window(index)),
    measure: (index: number) => measure(inputs, index),
  };
}

/** Builds window `index` in a fresh worker and times its hand-over to the page: the message
 *  with its vertex and index bytes transferred, then their copy into the page's wasm memory. */
async function measure({ module, kit, models, flm }: DetailInputs, index: number) {
  const fitted = models();
  const script = flm();
  if (!fitted || !script) throw new Error("no script on the open models is playing");
  const worker = new Worker(new URL("./detail-worker.ts", import.meta.url), { type: "module" });
  try {
    const reply = await new Promise<DetailReply>((resolve, reject) => {
      worker.onmessage = (event: MessageEvent<DetailReply>) => resolve(event.data);
      worker.onerror = (event) => reject(new Error(event.message || "the worker stopped"));
      worker.postMessage({ module, kit, flm: script, models: fitted, index } satisfies DetailRequest);
    });
    const received = performance.timeOrigin + performance.now();
    if (!reply.ok) throw new Error(reply.error);
    const { vertices, indices, sentAt, ok: _ok, ...figures } = reply;
    const started = performance.now();
    dev_copy_detail_bytes(vertices, indices);
    return {
      ...figures,
      geometryBytes: vertices.byteLength + indices.byteLength,
      transferMs: received - sentAt,
      copyMs: performance.now() - started,
    };
  } finally {
    worker.terminate();
  }
}
