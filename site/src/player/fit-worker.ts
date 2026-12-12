// The open-model worker (ADR 0068): fetches the open-assets zip, checks it against its pin, fits
// the open models with the player's own wasm module and posts them to the page as postcard
// bytes, transferred rather than copied, then closes so its copy of the models is freed.
import init, { fit_open_models } from "../wasm/player/stunt_player_wasm.js";

/** Now, in ms since the Unix epoch, so the page can line the worker's stages up with its own. */
const now = () => performance.timeOrigin + performance.now();
/** When the worker's script started to run: the browser's start-up of the worker is before it. */
const scriptAt = now();

/** What the page asks for: the zip's address and its sha256, and the page's compiled wasm. */
export interface FitRequest {
  url: string;
  sha256: string;
  module: WebAssembly.Module;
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
  /** The zip is downloaded; then its checksum. */
  fetched: number;
  checked: number;
  /** The models are fitted; then encoded, just before the reply is posted. */
  fitted: number;
  encoded: number;
}

/** What the worker posts back: the encoded models with timings, or an error message. */
export type FitReply =
  | { ok: true; models: Uint8Array; zipBytes: number; fetchMs: number; fitMs: number; encodeMs: number; heapBytes: number; marks: FitMarks }
  | { ok: false; error: string };

const hex = (bytes: ArrayBuffer) => [...new Uint8Array(bytes)].map((b) => b.toString(16).padStart(2, "0")).join("");

self.onmessage = async (event: MessageEvent<FitRequest>) => {
  const request = now();
  const { url, sha256, module } = event.data;
  try {
    let instantiated = 0;
    const [wasm, response] = await Promise.all([
      init({ module_or_path: module }).then((wasm) => ((instantiated = now()), wasm)),
      fetch(url),
    ]);
    if (!response.ok) throw new Error(`could not download the open models (${response.status} ${url})`);
    const zip = await response.arrayBuffer();
    const fetched = now();
    const sum = hex(await crypto.subtle.digest("SHA-256", zip));
    if (sum !== sha256) throw new Error(`the open models' checksum is ${sum}, not the pinned ${sha256}`);
    const checked = now();
    const fitted = fit_open_models(new Uint8Array(zip), undefined);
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
      zipBytes: zip.byteLength,
      fetchMs: checked - request,
      fitMs: fittedAt - checked,
      encodeMs: encoded - fittedAt,
      heapBytes: wasm.memory.buffer.byteLength,
      marks: { origin: performance.timeOrigin, script: scriptAt, request, instantiated, fetched, checked, fitted: fittedAt, encoded },
    };
    (self as unknown as Worker).postMessage(reply, [models.buffer]);
  } catch (error) {
    (self as unknown as Worker).postMessage({ ok: false, error: String(error) } satisfies FitReply);
  }
  self.close();
};
