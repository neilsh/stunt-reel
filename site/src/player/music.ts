// The film's music on the page (#2920): has the song worker render the film's songs one at a
// time and plays the one the player says is sounding. Which song that is, and from where, is the
// wasm's to say (`stunt-audio`'s playback rules); this only carries it out.
import type { RenderReply, RenderRequest } from "./music-worker.ts";

/** What the music asks the player (the wasm `Player`). */
export interface MusicHost {
  /** Changes when the film brings other songs. */
  song_set(): number;
  /** `[id, percent]` pairs, in the order to render them. */
  song_order(): ArrayLike<number>;
  song_bytes(id: number): Uint8Array;
  timbre_bytes(): Uint8Array;
  /** `[id, percent, looped, offset, length]` of the song that should be sounding, or nothing. */
  song_now(): ArrayLike<number>;
}

/** The parts of an `AudioContext` the music uses. */
export type MusicContext = Pick<AudioContext, "sampleRate" | "createBuffer" | "createBufferSource" | "createGain">;

/** The parts of the song worker the music uses. */
export type SongWorker = Pick<Worker, "postMessage" | "onmessage" | "onerror">;

const songKey = (id: number, percent: number) => `${id}:${percent}`;

/** The limiter's threshold and ratio, and the gain that takes back the make-up gain the Web
 *  Audio compressor adds of its own for them. */
const LIMIT_DB = -2;
const LIMIT_RATIO = 20;
const MAKE_UP = (10 ** ((LIMIT_DB - LIMIT_DB / LIMIT_RATIO) / 20)) ** 0.6;

/**
 * A limiter for the whole mix, into `outputs`; returns its input. Music at the game's level
 * beside effects at full loudness passes full scale, which the output would clip: this turns
 * the mix down for those moments and the 0.25 s release after them, so quieter sound just after
 * a peak is turned down too.
 */
export function limiter(
  context: Pick<AudioContext, "createDynamicsCompressor" | "createGain">,
  ...outputs: AudioNode[]
): AudioNode {
  const squeeze = context.createDynamicsCompressor();
  squeeze.threshold.value = LIMIT_DB;
  squeeze.knee.value = 0;
  squeeze.ratio.value = LIMIT_RATIO;
  squeeze.attack.value = 0; // its look-ahead still eases into a peak
  squeeze.release.value = 0.25;
  const trim = context.createGain();
  trim.gain.value = MAKE_UP;
  squeeze.connect(trim);
  for (const output of outputs) trim.connect(output);
  return squeeze;
}

export class Music {
  private readonly level: GainNode;
  /** The loaded film's songs rendered so far; null for one that renders to nothing. */
  private readonly rendered = new Map<string, AudioBuffer | null>();
  private set: number | null = null;
  /** The song asked of the worker and not yet back. */
  private pending: string | null = null;
  private source: AudioBufferSourceNode | null = null;
  private on = false;
  private broken = false;
  private speed = 1;

  constructor(
    private readonly context: MusicContext,
    output: AudioNode,
    private readonly worker: SongWorker,
    private readonly host: MusicHost,
    private readonly module: WebAssembly.Module,
    gain: number,
  ) {
    this.level = context.createGain();
    this.level.gain.value = gain;
    this.level.connect(output);
    worker.onmessage = (event: MessageEvent<RenderReply>) => this.arrived(event.data);
    worker.onerror = (event) => {
      this.broken = true;
      console.warn(`the music cannot be rendered: ${event.message || "the worker stopped"}`);
    };
  }

  /** Sound was turned on or off. */
  setOn(on: boolean) {
    this.on = on;
    if (!on) this.stop();
    else this.ask();
  }

  /** Call each frame before the player's actions: drops the songs of the film before. */
  sync() {
    const set = this.host.song_set();
    if (set === this.set) return;
    this.stop();
    this.set = set;
    this.rendered.clear();
    this.pending = null; // an old film's song still on its way is dropped on arrival
    this.ask();
  }

  /** Plays the song `now` states, replacing any other; one not rendered yet starts on arrival. */
  start(now: ArrayLike<number>) {
    this.stop();
    if (this.on) this.play(now);
  }

  stop() {
    try {
      this.source?.stop();
    } catch {
      // A source that already ended or stopped throws: there is nothing left to stop.
    }
    this.source = null;
  }

  /** The film's playback speed, which the song's speed and pitch follow. */
  setSpeed(speed: number) {
    this.speed = speed;
    if (this.source) this.source.playbackRate.value = speed;
  }

  private play(now: ArrayLike<number>) {
    const [id, percent, looped, offset, length] = Array.from(now);
    const buffer = this.rendered.get(songKey(id, percent));
    if (!buffer) return;
    const source = this.context.createBufferSource();
    source.buffer = buffer;
    if (looped === 1) {
      // Round at the song's end, not at the end of the release tail rendered past it.
      source.loop = true;
      source.loopStart = 0;
      source.loopEnd = length;
    }
    source.playbackRate.value = this.speed;
    source.connect(this.level);
    source.onended = () => {
      if (this.source === source) this.source = null;
    };
    source.start(0, offset);
    this.source = source;
  }

  /** Asks the worker for the next song not yet rendered, one at a time. */
  private ask() {
    if (!this.on || this.broken || this.pending !== null || this.set === null) return;
    const order = this.host.song_order();
    for (let i = 0; i + 1 < order.length; i += 2) {
      const [id, percent] = [order[i], order[i + 1]];
      const key = songKey(id, percent);
      if (this.rendered.has(key)) continue;
      this.pending = key;
      this.worker.postMessage({
        module: this.module,
        song: this.host.song_bytes(id),
        bank: this.host.timbre_bytes(),
        percent,
        rate: this.context.sampleRate,
        set: this.set,
        key,
      } satisfies RenderRequest);
      return;
    }
  }

  private arrived(reply: RenderReply) {
    if (reply.set !== this.set) return;
    this.pending = null;
    let buffer: AudioBuffer | null = null;
    if (!reply.ok) console.warn(`a song could not be rendered: ${reply.error}`);
    else if (reply.pcm.length > 0) {
      buffer = this.context.createBuffer(1, reply.pcm.length, this.context.sampleRate);
      buffer.copyToChannel(reply.pcm as Float32Array<ArrayBuffer>, 0);
    }
    this.rendered.set(reply.key, buffer);
    // Start it only if it is the song that should be sounding now and none is.
    if (this.on && !this.source) {
      const now = this.host.song_now();
      if (now.length > 0 && songKey(now[0], now[1]) === reply.key) this.play(now);
    }
    this.ask();
  }
}
