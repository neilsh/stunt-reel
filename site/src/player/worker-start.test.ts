import { expect, test } from "bun:test";
import { workerStarter, type WorkerHost } from "./worker-start";

/** A host whose fetch answers when told to, and the workers it spawned. */
function setUp() {
  const spawned: { address: string; posted: unknown[]; terminated: boolean; worker: Worker }[] = [];
  const fetched: { url: string; answer: (status?: number) => void }[] = [];
  const host: WorkerHost = {
    fetch: (url) =>
      new Promise((resolve) => {
        const answer = (status = 200) => resolve({ ok: status === 200, status, blob: async () => new Blob(["script"]) });
        fetched.push({ url, answer });
      }),
    address: () => "blob:script",
    spawn: (address) => {
      const record = { address, posted: [] as unknown[], terminated: false, worker: null as unknown as Worker };
      record.worker = {
        postMessage: (message: unknown) => record.posted.push(message),
        terminate: () => (record.terminated = true),
        onmessage: null,
        onerror: null,
      } as unknown as Worker;
      spawned.push(record);
      return record.worker;
    },
  };
  return { startWorker: workerStarter(host), spawned, fetched };
}

/** Lets the fetch's continuations run. */
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

test("messages posted before the script arrives are delivered in order, then directly", async () => {
  const { startWorker, spawned, fetched } = setUp();
  const worker = startWorker("w.js");
  worker.postMessage(1);
  worker.postMessage(2);
  expect(spawned).toHaveLength(0);
  fetched[0].answer();
  await settle();
  worker.postMessage(3);
  expect(spawned[0].address).toBe("blob:script");
  expect(spawned[0].posted).toEqual([1, 2, 3]);
});

test("the worker's replies and errors reach the handlers", async () => {
  const { startWorker, spawned, fetched } = setUp();
  const worker = startWorker("w.js");
  const seen: unknown[] = [];
  worker.onmessage = (event) => seen.push(event.data);
  worker.onerror = (event) => seen.push(event.message);
  fetched[0].answer();
  await settle();
  spawned[0].worker.onmessage!({ data: "reply" } as MessageEvent);
  spawned[0].worker.onerror!({ message: "crashed" } as ErrorEvent);
  expect(seen).toEqual(["reply", "crashed"]);
});

test("a script that cannot be fetched reports an error, and the next start fetches it again", async () => {
  const { startWorker, spawned, fetched } = setUp();
  const worker = startWorker("w.js");
  const errors: string[] = [];
  worker.onerror = (event) => errors.push(event.message);
  worker.postMessage(1);
  fetched[0].answer(404);
  await settle();
  expect(errors).toHaveLength(1);
  expect(errors[0]).toContain("404 w.js");
  expect(spawned).toHaveLength(0);
  startWorker("w.js");
  expect(fetched).toHaveLength(2);
});

test("terminate before the script arrives starts nothing and reports nothing", async () => {
  const { startWorker, spawned, fetched } = setUp();
  const worker = startWorker("w.js");
  const errors: string[] = [];
  worker.onerror = (event) => errors.push(event.message);
  worker.postMessage(1);
  worker.terminate();
  fetched[0].answer();
  await settle();
  expect(spawned).toHaveLength(0);
  expect(errors).toEqual([]);
});

test("terminate after the start stops the worker, and one script is fetched once", async () => {
  const { startWorker, spawned, fetched } = setUp();
  const first = startWorker("w.js");
  fetched[0].answer();
  await settle();
  first.terminate();
  startWorker("w.js");
  await settle();
  expect(spawned[0].terminated).toBe(true);
  expect(spawned).toHaveLength(2);
  expect(fetched).toHaveLength(1);
});

test("a preloaded script starts its worker without another fetch", async () => {
  const { startWorker, spawned, fetched } = setUp();
  startWorker.preload("w.js");
  fetched[0].answer();
  await settle();
  const worker = startWorker("w.js");
  worker.postMessage(1);
  await Promise.resolve();
  await Promise.resolve();
  expect(spawned[0].posted).toEqual([1]);
  expect(fetched).toHaveLength(1);
});
