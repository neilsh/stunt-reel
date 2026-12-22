// The song worker (#2920): renders one song at a time with the player's own wasm module, so the
// page's thread never does, and posts the samples back, transferred rather than copied. Unlike
// the fitting worker it stays open for the films chosen after.
import init, { render_film_song } from "../wasm/player/stunt_player_wasm.js";

/** One song to render, with the page's compiled wasm. */
export interface RenderRequest {
  module: WebAssembly.Module;
  /** The song's chunk and the timbre bank. */
  song: Uint8Array;
  bank: Uint8Array;
  /** The relative volume to render at, and the output rate. */
  percent: number;
  rate: number;
  /** Sent back: which film's songs these are, and which song. */
  set: number;
  key: string;
}

/** The samples (none for a song that renders to nothing) and the render's time, or why not. */
export type RenderReply =
  | { ok: true; set: number; key: string; pcm: Float32Array; ms: number }
  | { ok: false; set: number; key: string; error: string };

let ready: Promise<unknown> | null = null;

self.onmessage = async (event: MessageEvent<RenderRequest>) => {
  const { module, song, bank, percent, rate, set, key } = event.data;
  try {
    ready ??= init({ module_or_path: module });
    await ready;
    const started = performance.now();
    const pcm = render_film_song(song, bank, percent, rate);
    const reply: RenderReply = { ok: true, set, key, pcm, ms: performance.now() - started };
    (self as unknown as Worker).postMessage(reply, [pcm.buffer]);
  } catch (error) {
    (self as unknown as Worker).postMessage({ ok: false, set, key, error: String(error) } satisfies RenderReply);
  }
};
