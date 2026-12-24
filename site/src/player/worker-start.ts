// Starts a worker from a script the page fetched itself. A `new Worker` on a build asset's address
// does not reach the offline worker, whose scope is `player/`, so it fails offline; the page's own
// `fetch` does, and the script then starts from a blob address.

/** The parts of a `Worker` the player uses. */
export type StartedWorker = Pick<Worker, "postMessage" | "terminate" | "onmessage" | "onerror">;

/** What starting a worker asks of the browser. */
export interface WorkerHost {
  fetch(url: string): Promise<Pick<Response, "ok" | "status" | "blob">>;
  /** The blob address of a fetched script. */
  address(script: Blob): string;
  spawn(address: string): Worker;
}

/** A `startWorker` over `host`, which fetches each script once. */
export function workerStarter(host: WorkerHost) {
  const scripts = new Map<string, Promise<string>>();

  function load(url: string) {
    let script = scripts.get(url);
    if (!script) {
      script = host.fetch(url).then(async (response) => {
        if (!response.ok) throw new Error(`could not download the worker script (${response.status} ${url})`);
        return host.address(await response.blob());
      });
      scripts.set(url, script);
      // A failed fetch is tried again at the next start.
      script.catch(() => scripts.delete(url));
    }
    return script;
  }

  /** The worker at `url`: messages posted before its script arrives are delivered in order, a
   *  script that cannot start is reported through `onerror`, and `terminate` before then starts
   *  nothing. */
  function startWorker(url: string): StartedWorker {
    let worker: Worker | null = null;
    let stopped = false;
    const queue: unknown[] = [];
    const started: StartedWorker = {
      onmessage: null,
      onerror: null,
      postMessage(message: unknown) {
        if (worker) worker.postMessage(message);
        else if (!stopped) queue.push(message);
      },
      terminate() {
        stopped = true;
        queue.length = 0;
        worker?.terminate();
      },
    };
    load(url)
      .then((address) => {
        if (stopped) return;
        worker = host.spawn(address);
        worker.onmessage = (event) => started.onmessage?.call(worker!, event);
        worker.onerror = (event) => started.onerror?.call(worker!, event);
        for (const message of queue.splice(0)) worker.postMessage(message);
      })
      .catch((error) => {
        if (stopped) return;
        stopped = true;
        queue.length = 0;
        worker?.terminate();
        started.onerror?.call(worker!, { message: String(error) } as ErrorEvent);
      });
    return started;
  }

  /** Fetches the script of a worker about to start, so its start does not wait for the download
   *  or for a busy page. A failure is left for the start to report. */
  startWorker.preload = (url: string) => void load(url).catch(() => {});
  return startWorker;
}

const spawn = (address: string) => new Worker(address, { type: "module" });

/** `startWorker` in the browser. The dev server's worker scripts import by path, which a blob
 *  address cannot resolve, so under it they start from their own address. */
export const startWorker: ((url: string) => StartedWorker) & { preload(url: string): void } = import.meta.env?.DEV
  ? Object.assign((url: string) => spawn(url), { preload: () => {} })
  : workerStarter({ fetch: (url) => fetch(url), address: (script) => URL.createObjectURL(script), spawn });
