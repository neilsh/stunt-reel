// The `?detail=dev` measuring worker (#2494 P0): builds and plans one detail window with the
// page's own wasm module, holding its own copy of the inputs, and posts the figures with the
// window's vertex and index bytes, transferred, so the page can time the hand-over.
import init, { measure_window_build } from "../wasm/player/stunt_player_wasm.js";

export interface DetailRequest {
  module: WebAssembly.Module;
  kit: Uint8Array;
  flm: Uint8Array;
  models: Uint8Array;
  index: number;
}

export type DetailReply =
  | {
      ok: true;
      loadMs: number;
      buildMs: number;
      planMs: number;
      heapBuildBytes: number;
      /** The worker's wasm memory at the end, its high-water mark. */
      heapBytes: number;
      sourceBytes: number;
      vertices: Uint8Array;
      indices: Uint8Array;
      /** When the reply was posted, in ms since the Unix epoch. */
      sentAt: number;
    }
  | { ok: false; error: string };

self.onmessage = async (event: MessageEvent<DetailRequest>) => {
  const { module, kit, flm, models, index } = event.data;
  try {
    const wasm = await init({ module_or_path: module });
    const measured = measure_window_build(kit, flm, models, index);
    const vertices = measured.takeVertices();
    const indices = measured.takeIndices();
    const { loadMs, buildMs, planMs, heapBuildBytes, sourceBytes } = measured;
    measured.free();
    const reply: DetailReply = {
      ok: true,
      loadMs,
      buildMs,
      planMs,
      heapBuildBytes,
      heapBytes: wasm.memory.buffer.byteLength,
      sourceBytes,
      vertices,
      indices,
      sentAt: performance.timeOrigin + performance.now(),
    };
    (self as unknown as Worker).postMessage(reply, [vertices.buffer, indices.buffer]);
  } catch (error) {
    (self as unknown as Worker).postMessage({ ok: false, error: String(error) } satisfies DetailReply);
  }
  self.close();
};
