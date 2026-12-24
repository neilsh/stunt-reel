import { expect, test } from "bun:test";
import type { Player } from "../wasm/player/stunt_player_wasm.js";
import { FULL_DETAIL, WINDOW_MAX_BYTES, WORKER_KEEP_BYTES, streamDetail, windowBuilder } from "./detail-dev";
import type { DetailRequest } from "./detail-worker";

/** A builder over fake workers whose replies report `heapBytes`. */
function fake(
  heapBytes: number,
  player = { on_open_models: () => true } as unknown as Player,
  fit: (request: DetailRequest) => number = (request) => request.detail,
) {
  const workers: { requests: DetailRequest[]; terminated: boolean }[] = [];
  const flm = new Uint8Array([1]);
  const models = new Uint8Array([2]);
  const film = { flm };
  const inputs = { module: {} as WebAssembly.Module, kit: new Uint8Array(), flm: () => film.flm, models: () => models };
  const spawn = () => {
    const seen = { requests: [] as DetailRequest[], terminated: false };
    workers.push(seen);
    const worker = {
      onmessage: null as ((event: MessageEvent) => void) | null,
      onerror: null,
      postMessage(request: DetailRequest) {
        seen.requests.push(request);
        queueMicrotask(() => worker.onmessage?.({ data: { ok: true, index: request.index, detail: fit(request), heapBytes } } as MessageEvent));
      },
      terminate() {
        seen.terminated = true;
      },
    };
    return worker as unknown as Worker;
  };
  return { workers, inputs, spawn, film, ...windowBuilder(player, inputs, spawn) };
}

test("a reply over the heap limit ends the worker, and the next request carries the files again", async () => {
  const { build, workers, figures } = fake(WORKER_KEEP_BYTES + 1);
  await build(1);
  expect(workers[0]!.terminated).toBe(true);
  await build(2);
  expect(workers.length).toBe(2);
  expect(workers[1]!.requests[0]!.files).toBeDefined();
  expect(figures).toEqual({ workerHeapBytes: WORKER_KEEP_BYTES + 1, workerPeakBytes: WORKER_KEEP_BYTES + 1, workerLoads: 2 });
});

test("a reply at the heap limit keeps the worker until it is dropped", async () => {
  const { build, drop, workers } = fake(WORKER_KEEP_BYTES);
  await build(1);
  await build(2);
  expect(workers.length).toBe(1);
  expect(workers[0]!.requests[1]!.files).toBeUndefined();
  expect(workers[0]!.terminated).toBe(false);
  drop();
  expect(workers[0]!.terminated).toBe(true);
});

test("a stream ends its worker once the film playing has no windows", async () => {
  let streams = true;
  const player = {
    on_open_models: () => true,
    detail_streams: () => streams,
    detail_request: () => [1, 0],
    detail_built: () => {},
    detail_decode: () => false,
  } as unknown as Player;
  const { inputs, spawn, workers } = fake(1, player);
  (globalThis as { window?: unknown }).window ??= {};
  const pump = streamDetail(player, inputs, () => {}, spawn);
  await pump();
  expect(workers[0]!.terminated).toBe(false);
  streams = false;
  await pump();
  expect(workers[0]!.terminated).toBe(true);
});

test("a pump stopped while a window builds hands it to no one", async () => {
  let built = 0;
  const player = {
    on_open_models: () => true,
    detail_streams: () => true,
    detail_request: () => [1, 0],
    detail_built: () => built++,
    detail_decode: () => false,
    detail_failed: () => built++,
  } as unknown as Player;
  const { inputs, spawn, workers } = fake(1, player);
  (globalThis as { window?: unknown }).window ??= {};
  const pump = streamDetail(player, inputs, () => {}, spawn);
  const building = pump();
  pump.stop();
  await building;
  await pump();
  expect(built).toBe(0);
  expect(workers).toHaveLength(1);
  expect(workers[0]!.terminated).toBe(true);
});

test("the detail a window was built at is asked for again until another film plays", async () => {
  // Every reply over the heap limit, so each build starts a new worker.
  const { build, workers, film, details } = fake(WORKER_KEEP_BYTES + 1, undefined, () => 8);
  await build(3, WINDOW_MAX_BYTES);
  await build(3, WINDOW_MAX_BYTES);
  await build(4, WINDOW_MAX_BYTES);
  const asked = () => workers.map((w) => [w.requests[0]!.detail, w.requests[0]!.maxBytes]);
  expect(asked()).toEqual([
    [FULL_DETAIL, WINDOW_MAX_BYTES],
    [8, WINDOW_MAX_BYTES],
    [FULL_DETAIL, WINDOW_MAX_BYTES],
  ]);
  expect([...details]).toEqual([[3, 8], [4, 8]]);
  film.flm = new Uint8Array([3]);
  await build(3, WINDOW_MAX_BYTES);
  expect(workers[3]!.requests[0]!.detail).toBe(FULL_DETAIL);
});

test("a build with no cap asks for full detail", async () => {
  const { build, workers, details } = fake(1);
  await build(1);
  expect(workers[0]!.requests[0]).toMatchObject({ detail: FULL_DETAIL, maxBytes: 0 });
  expect(details.size).toBe(0);
});
