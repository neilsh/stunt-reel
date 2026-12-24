import { expect, test } from "bun:test";
import type { RenderRequest } from "./music-worker.ts";
import { limiter, Music, type MusicContext, type MusicHost, type SongWorker } from "./music";

/** A source node that records what was asked of it. */
class Source {
  buffer: { length: number } | null = null;
  loop = false;
  loopStart = 0;
  loopEnd = 0;
  playbackRate = { value: 1 };
  onended: (() => void) | null = null;
  startedAt: number | null = null;
  stopped = false;
  connect() {}
  start(_when: number, offset: number) {
    this.startedAt = offset;
  }
  stop() {
    this.stopped = true;
  }
}

/** A player with a film's songs, a worker that answers when told to, and the voices made. */
function setUp() {
  const film = { set: 1, order: [16, 81, 17, 81], now: [] as number[] };
  const host: MusicHost = {
    song_set: () => film.set,
    song_order: () => film.order,
    song_bytes: (id) => new Uint8Array([id]),
    timbre_bytes: () => new Uint8Array([0xff, 0xff]),
    song_now: () => film.now,
  };
  const sources: Source[] = [];
  const gain = { gain: { value: 1 }, connect() {} };
  const context = {
    sampleRate: 48_000,
    createBuffer: (_channels: number, length: number) => ({ length, copyToChannel() {} }),
    createBufferSource: () => {
      const source = new Source();
      sources.push(source);
      return source;
    },
    createGain: () => gain,
  } as unknown as MusicContext;
  const asked: RenderRequest[] = [];
  const worker = { postMessage: (request: RenderRequest) => asked.push(request), onmessage: null, onerror: null } as unknown as SongWorker;
  const music = new Music(context, {} as AudioNode, worker, host, {} as WebAssembly.Module, 2.5);
  /** The worker's reply to the request `index`, with `length` samples. */
  const answer = (index = asked.length - 1, length = 100) => {
    const { set, key } = asked[index];
    worker.onmessage!.call(worker as Worker, { data: { ok: true, set, key, pcm: new Float32Array(length), ms: 1 } } as MessageEvent);
  };
  return { film, music, asked, sources, gain, answer };
}

/** `[id, percent, looped, offset, length]`. */
const song = (id: number, offset = 0, looped = 0) => [id, 81, looped, offset, 2];

test("nothing is asked for until sound is on, then one song at a time", () => {
  const { music, asked, gain, answer } = setUp();
  music.sync();
  expect(asked).toHaveLength(0);
  music.setOn(true);
  expect(asked.map((r) => [r.song[0], r.percent, r.rate])).toEqual([[16, 81, 48_000]]);
  music.sync();
  expect(asked).toHaveLength(1);
  answer();
  expect(asked.map((r) => r.song[0])).toEqual([16, 17]);
  answer();
  expect(asked).toHaveLength(2);
  expect(gain.gain.value).toBe(2.5);
});

test("a seek reorders what is left to render", () => {
  const { film, music, asked, answer } = setUp();
  film.order = [16, 81, 17, 81, 18, 81];
  music.sync();
  music.setOn(true);
  film.order = [18, 81, 16, 81, 17, 81];
  answer();
  expect(asked.map((r) => r.song[0])).toEqual([16, 18]);
});

test("a rendered song starts at its offset, at the film's speed, and replaces the one playing", () => {
  const { music, sources, answer } = setUp();
  music.sync();
  music.setOn(true);
  answer();
  answer();
  music.setSpeed(2);
  music.start(song(16, 0.5));
  expect(sources[0].startedAt).toBe(0.5);
  expect(sources[0].playbackRate.value).toBe(2);
  expect(sources[0].loop).toBe(false);
  music.start(song(17, 0.25, 1));
  expect(sources[0].stopped).toBe(true);
  expect([sources[1].loop, sources[1].loopStart, sources[1].loopEnd]).toEqual([true, 0, 2]);
  music.setSpeed(0.5);
  expect(sources[1].playbackRate.value).toBe(0.5);
  music.stop();
  expect(sources[1].stopped).toBe(true);
});

test("a song that arrives late starts where the film has got to", () => {
  const { film, music, sources, answer } = setUp();
  music.sync();
  music.setOn(true);
  music.start(song(16));
  expect(sources).toHaveLength(0);
  film.now = song(16, 1.5);
  answer();
  expect(sources.map((s) => s.startedAt)).toEqual([1.5]);
});

test("a song that arrives while another plays, or that should not be sounding, is only kept", () => {
  const { film, music, sources, answer } = setUp();
  film.order = [16, 81, 17, 81, 18, 81];
  music.sync();
  music.setOn(true);
  answer(); // 16
  music.start(song(16));
  film.now = song(16, 0.1);
  answer(); // 17, while 16 plays
  expect(sources).toHaveLength(1);
  sources[0].onended!();
  film.now = [];
  answer(); // 18, while nothing should sound
  expect(sources).toHaveLength(1);
  music.start(song(18));
  expect(sources).toHaveLength(2);
});

test("a new film drops the old one's songs, one still on its way included", () => {
  const { film, music, asked, sources, answer } = setUp();
  music.sync();
  music.setOn(true);
  answer(); // 16 of the first film
  film.set = 2;
  film.order = [16, 81];
  music.sync();
  // The new film's own is asked for at once, though 17 is still on its way.
  expect(asked.map((r) => [r.set, r.song[0]])).toEqual([[1, 16], [1, 17], [2, 16]]);
  film.now = song(16);
  music.start(song(16));
  expect(sources).toHaveLength(0);
  answer(1); // the old 17
  expect(sources).toHaveLength(0);
  expect(asked).toHaveLength(3);
  answer(2);
  expect(sources).toHaveLength(1);
});

test("with sound off nothing starts, and turning it on asks for the rest", () => {
  const { film, music, asked, sources, answer } = setUp();
  music.sync();
  music.setOn(true);
  music.setOn(false);
  film.now = song(16, 1);
  answer();
  expect(sources).toHaveLength(0);
  expect(asked).toHaveLength(1);
  music.start(song(16));
  expect(sources).toHaveLength(0);
  music.setOn(true);
  expect(asked.map((r) => r.song[0])).toEqual([16, 17]);
  music.start(song(16, 1));
  expect(sources.map((s) => s.startedAt)).toEqual([1]);
});

test("a song that renders to nothing is not asked for again", () => {
  const { film, music, asked, sources, answer } = setUp();
  film.order = [16, 81];
  music.sync();
  music.setOn(true);
  answer(0, 0);
  music.setOn(true);
  music.start(song(16));
  expect(asked).toHaveLength(1);
  expect(sources).toHaveLength(0);
});

test("the limiter feeds every output through one compressor and takes its make-up gain back", () => {
  const to: unknown[] = [];
  const param = () => ({ value: 0 });
  const squeeze = { threshold: param(), knee: param(), ratio: param(), attack: param(), release: param(), connect: (n: unknown) => to.push(n) };
  const trim = { gain: param(), connect: (n: unknown) => to.push(n) };
  const context = { createDynamicsCompressor: () => squeeze, createGain: () => trim } as unknown as AudioContext;
  const [speakers, recorder] = [{} as AudioNode, {} as AudioNode];
  expect(limiter(context, speakers, recorder)).toBe(squeeze as unknown as AudioNode);
  expect(to).toEqual([trim, speakers, recorder]);
  expect([squeeze.threshold.value, squeeze.ratio.value]).toEqual([-2, 20]);
  // -1.9 dB of its own, to the power 0.6, taken back.
  expect(trim.gain.value).toBeCloseTo(10 ** (-1.14 / 20), 4);
});
