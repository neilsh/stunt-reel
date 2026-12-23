// The `?detail=dev` and `?detail=stream` window builder (#2494, #3158): a worker that loads
// the playing film once, with the page's own wasm module and its own copy of the inputs, and
// builds and plans the windows it is asked for. Each window's arrays are transferred back for
// the page to install.
import init, { DetailBuilder } from "../wasm/player/stunt_player_wasm.js";

/** What the builder loads from. */
export interface DetailSourceFiles {
  module: WebAssembly.Module;
  kit: Uint8Array;
  flm: Uint8Array;
  models: Uint8Array;
}

/** The first request carries the files, each request a window to build. */
export interface DetailRequest {
  files?: DetailSourceFiles;
  index: number;
  /** The scenery detail to build at first. */
  detail: number;
  /** A plan over this is built again at a lower detail; 0 is no cap. */
  maxBytes: number;
}

export type DetailReply =
  | {
      ok: true;
      index: number;
      /** The scenery detail the window was built at. */
      detail: number;
      /** Instantiating the module and loading the film; 0 after the first request. */
      loadMs: number;
      buildMs: number;
      planMs: number;
      encodeMs: number;
      sourceBytes: number;
      /** The worker's wasm memory, its high-water mark. */
      heapBytes: number;
      meta: Uint8Array;
      vertices: Uint32Array;
      indices: Uint32Array;
      edges: Uint32Array;
      /** When the reply was posted, in ms since the Unix epoch. */
      sentAt: number;
    }
  | { ok: false; index: number; error: string };

let loaded: Promise<{ builder: DetailBuilder; memory: WebAssembly.Memory; loadMs: number }> | null = null;

async function load({ module, kit, flm, models }: DetailSourceFiles) {
  const started = performance.now();
  const wasm = await init({ module_or_path: module });
  const builder = new DetailBuilder(kit, flm, models);
  return { builder, memory: wasm.memory, loadMs: performance.now() - started };
}

self.onmessage = async (event: MessageEvent<DetailRequest>) => {
  const { files, index, detail, maxBytes } = event.data;
  try {
    if (files) loaded = load(files);
    if (!loaded) throw new Error("the builder has no film");
    const { builder, memory, loadMs } = await loaded;
    const built = builder.build(index, detail, maxBytes);
    const meta = built.takeMeta();
    const vertices = built.takeVertices();
    const indices = built.takeIndices();
    const edges = built.takeEdges();
    const { buildMs, planMs, encodeMs, sourceBytes } = built;
    const fitted = built.detail;
    built.free();
    const reply: DetailReply = {
      ok: true,
      index,
      detail: fitted,
      loadMs: files ? loadMs : 0,
      buildMs,
      planMs,
      encodeMs,
      sourceBytes,
      heapBytes: memory.buffer.byteLength,
      meta,
      vertices,
      indices,
      edges,
      sentAt: performance.timeOrigin + performance.now(),
    };
    (self as unknown as Worker).postMessage(reply, [meta.buffer, vertices.buffer, indices.buffer, edges.buffer]);
  } catch (error) {
    (self as unknown as Worker).postMessage({ ok: false, index, error: String(error) } satisfies DetailReply);
  }
};
