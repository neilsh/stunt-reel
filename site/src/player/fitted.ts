// The fitted open models kept between visits (ADR 0078): the bytes a fit worker encoded, in Cache
// Storage under an address naming everything that made them, so a later visit reads them instead
// of fitting again. No DOM and no wasm, so `bun test` covers it with a stand-in store.
import type { CachesLike } from "./library/cache";

/** The cache's name; a new version would start an empty cache beside it. */
export const FITTED_CACHE = "stunt-reel-fitted-v1";

/** What a fit is made from: `build` is the wasm's content-hashed address, `zips` the sha256 of
 *  each zip in the order fitted, and `order` the shape-pack order, absent for the default. */
export interface FitInputs {
  build: string;
  zips: readonly string[];
  order?: string;
}

/** The address the models fitted from `inputs` are kept under, below the page's own `page`. */
export function fittedKey(page: string, { build, zips, order }: FitInputs): string {
  const key = new URL("fitted", page);
  key.search = new URLSearchParams({ build: build.split("/").pop()!, zips: zips.join(","), order: order ?? "" }).toString();
  key.hash = "";
  return key.href;
}

/** Keeps `models` under `key` as the only entry: others are of an older build, order or set of
 *  zips. A store that refuses (a full disk, a private window) leaves the next visit to fit. */
export async function keepFitted(caches: CachesLike | undefined, key: string, models: Blob): Promise<void> {
  if (!caches) return;
  try {
    const cache = await caches.open(FITTED_CACHE);
    // The old entry goes first, so the two never need room at once.
    for (const { url } of await cache.keys()) if (url !== key) await cache.delete(url);
    await cache.put(key, new Response(models));
  } catch (error) {
    console.warn(`the fitted open models could not be kept for the next visit: ${error}`);
  }
}

/** Reads kept models, each entry once however many fits ask for it while it is being read. */
export class FittedModels {
  private readonly reading = new Map<string, Promise<Uint8Array | null>>();

  constructor(private readonly caches: CachesLike | undefined) {}

  /** The models under `key`, or null when none are kept or the store cannot be read. */
  get(key: string): Promise<Uint8Array | null> {
    let read = this.reading.get(key);
    if (!read) {
      read = this.read(key);
      this.reading.set(key, read);
      void read.then(() => this.reading.delete(key));
    }
    return read;
  }

  private async read(key: string): Promise<Uint8Array | null> {
    if (!this.caches) return null;
    try {
      const kept = await (await this.caches.open(FITTED_CACHE)).match(key);
      return kept ? new Uint8Array(await kept.arrayBuffer()) : null;
    } catch {
      return null;
    }
  }

  /** Forgets the models kept, which did not decode; a store that refuses still holds them. */
  async clear(): Promise<void> {
    await this.caches?.delete(FITTED_CACHE).catch(() => false);
  }
}
