// The open-model worker (ADR 0068): fetches the open-assets zips (the base zip, and any lazy
// pack's a film needs, #2491), checks each against its pin, fits the open models with the player's own wasm module and posts them to the page as postcard
// bytes, transferred rather than copied, keeps a copy for the next visit (ADR 0078), then closes so its copy of the models is freed.
import { keepFitted } from "./fitted";
import type { CachesLike } from "./library/cache";
import init, { fit_open_models } from "../wasm/player/stunt_player_wasm.js";

/** Now, in ms since the Unix epoch, so the page can line the worker's stages up with its own. */
const now = () => performance.timeOrigin + performance.now();
/** When the worker's script started to run: the browser's start-up of the worker is before it. */
const scriptAt = now();

/** A zip to fit from: its address and its sha256. */
export interface FitZip {
  url: string;
  sha256: string;
}

/** What the page asks for: the zips, the base zip first, and the page's compiled wasm. */
export interface FitRequest {
  zips: FitZip[];
  module: WebAssembly.Module;
  /** The shape-pack order, comma-separated; absent for the default order (#2403). */
  order?: string;
  /** The address to keep the models under for the next visit; absent to keep none. */
  keepAs?: string;
}

/** The worker's stages, each in ms since the Unix epoch (#2445). */
export interface FitMarks {
  /** The worker's own time origin: the browser starts it here. */
  origin: number;
  /** Its script, the wasm glue included, has loaded and starts to run. */
  script: number;
  /** The page's request, with the module, arrives. */
  request: number;
  /** The module is instantiated, which runs in parallel with the zip's fetch. */
  instantiated: number;
  /** The zips are downloaded; then their checksums. */
  fetched: number;
  checked: number;
  /** The models are fitted; then encoded, just before the reply is posted. */
  fitted: number;
  encoded: number;
}

/** Posted on the way, once the zips are downloaded and checked: the fit starts. */
export interface FitProgress {
  progress: "checked";
  zipBytes: number;
}

/** What the worker posts back at its end: the encoded models with timings, or an error message. */
export type FitReply =
  | { ok: true; models: Uint8Array; zipBytes: number; fetchMs: number; fitMs: number; encodeMs: number; heapBytes: number; marks: FitMarks }
  | { ok: false; error: string };

const hex = (bytes: ArrayBuffer) => [...new Uint8Array(bytes)].map((b) => b.toString(16).padStart(2, "0")).join("");

self.onmessage = async (event: MessageEvent<FitRequest>) => {
  const request = now();
  const { zips: wanted, module, order, keepAs } = event.data;
  try {
    let instantiated = 0;
    const download = async ({ url }: FitZip) => {
      const response = await fetch(url);
      if (!response.ok) throw new Error(`could not download the open models (${response.status} ${url})`);
      return response.arrayBuffer();
    };
    const [wasm, zips] = await Promise.all([
      init({ module_or_path: module }).then((wasm) => ((instantiated = now()), wasm)),
      Promise.all(wanted.map(download)),
    ]);
    const fetched = now();
    for (const [i, zip] of zips.entries()) {
      const { url, sha256 } = wanted[i];
      const sum = hex(await crypto.subtle.digest("SHA-256", zip));
      if (sum !== sha256) throw new Error(`the open models' checksum is ${sum}, not the pinned ${sha256} (${url})`);
    }
    const checked = now();
    const zipBytes = zips.reduce((sum, zip) => sum + zip.byteLength, 0);
    (self as unknown as Worker).postMessage({ progress: "checked", zipBytes } satisfies FitProgress);
    const fitted = fit_open_models(
      zips.map((zip) => new Uint8Array(zip)),
      order,
    );
    const fittedAt = now();
    let models: Uint8Array;
    try {
      models = fitted.encode();
    } finally {
      fitted.free();
    }
    const encoded = now();
    const reply: FitReply = {
      ok: true,
      models,
      zipBytes,
      fetchMs: checked - request,
      fitMs: fittedAt - checked,
      encodeMs: encoded - fittedAt,
      heapBytes: wasm.memory.buffer.byteLength,
      marks: { origin: performance.timeOrigin, script: scriptAt, request, instantiated, fetched, checked, fitted: fittedAt, encoded },
    };
    // Copied before the transfer empties `models`, and written after it, so the page never waits.
    const copy = keepAs === undefined ? null : new Blob([models as BlobPart]);
    (self as unknown as Worker).postMessage(reply, [models.buffer]);
    if (copy) await keepFitted((globalThis as { caches?: CachesLike }).caches, keepAs!, copy);
  } catch (error) {
    (self as unknown as Worker).postMessage({ ok: false, error: String(error) } satisfies FitReply);
  }
  self.close();
};
