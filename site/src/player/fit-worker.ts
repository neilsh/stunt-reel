// The open-model worker (ADR 0068): fetches the open-assets zip, checks it against its pin, fits
// the open models with the player's own wasm module and posts them to the page as postcard
// bytes, transferred rather than copied, then closes so its copy of the models is freed.
import init, { fit_open_models } from "../wasm/player/stunt_player_wasm.js";

/** What the page asks for: the zip's address and its sha256, and the page's compiled wasm. */
export interface FitRequest {
  url: string;
  sha256: string;
  module: WebAssembly.Module;
}

/** What the worker posts back: the encoded models with timings, or an error message. */
export type FitReply =
  | { ok: true; models: Uint8Array; zipBytes: number; fetchMs: number; fitMs: number; heapBytes: number }
  | { ok: false; error: string };

const hex = (bytes: ArrayBuffer) => [...new Uint8Array(bytes)].map((b) => b.toString(16).padStart(2, "0")).join("");

self.onmessage = async (event: MessageEvent<FitRequest>) => {
  const { url, sha256, module } = event.data;
  try {
    const started = performance.now();
    const [wasm, response] = await Promise.all([init({ module_or_path: module }), fetch(url)]);
    if (!response.ok) throw new Error(`could not download the open models (${response.status} ${url})`);
    const zip = await response.arrayBuffer();
    const sum = hex(await crypto.subtle.digest("SHA-256", zip));
    if (sum !== sha256) throw new Error(`the open models' checksum is ${sum}, not the pinned ${sha256}`);
    const fetched = performance.now();
    const models = fit_open_models(new Uint8Array(zip));
    const reply: FitReply = {
      ok: true,
      models,
      zipBytes: zip.byteLength,
      fetchMs: fetched - started,
      fitMs: performance.now() - fetched,
      heapBytes: wasm.memory.buffer.byteLength,
    };
    (self as unknown as Worker).postMessage(reply, [models.buffer]);
  } catch (error) {
    (self as unknown as Worker).postMessage({ ok: false, error: String(error) } satisfies FitReply);
  }
  self.close();
};
