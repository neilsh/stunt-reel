// The browser's copy of each film fetched (#2415): Cache Storage, one entry per film id holding
// its checked, inflated script, with no size cap (plan: everything hosted is 17 MB). A film's
// bytes never change, so an entry is never stale; only a film the catalogue stops hosting is
// dropped (`prune`). No DOM and no WebGPU, so `bun test` covers it with a stand-in store.

/** The parts of the Cache Storage API the library uses, so a test can stand in for it. */
export interface CacheLike {
  match(request: string): Promise<Response | undefined>;
  put(request: string, response: Response): Promise<void>;
  delete(request: string): Promise<boolean>;
  keys(): Promise<readonly { url: string }[]>;
}

export interface CachesLike {
  open(name: string): Promise<CacheLike>;
  delete(name: string): Promise<boolean>;
}

/** The cache's name; a new version would start an empty cache beside it. */
export const CACHE_NAME = "stunt-reel-films-v1";

const ID = /\/films\/cache\/([0-9a-f]{16})\.flm$/;

export class FilmCache {
  /** *base* is the site's absolute base URL, ending in `/`, under which entries are keyed. */
  constructor(
    private readonly caches: CachesLike,
    private readonly base: string,
  ) {}

  private key(id: string) {
    return `${this.base}films/cache/${id}.flm`;
  }

  private open() {
    return this.caches.open(CACHE_NAME);
  }

  /** Film *id*'s script, or null when it is not cached. */
  async get(id: string): Promise<Uint8Array | null> {
    const response = await (await this.open()).match(this.key(id));
    return response ? new Uint8Array(await response.arrayBuffer()) : null;
  }

  async put(id: string, bytes: Uint8Array): Promise<void> {
    const headers = { "content-type": "application/octet-stream", "content-length": String(bytes.length) };
    await (await this.open()).put(this.key(id), new Response(bytes, { headers }));
  }

  /** The ids cached, with each script's size in bytes. */
  async sizes(): Promise<Map<string, number>> {
    const cache = await this.open();
    const sizes = new Map<string, number>();
    for (const request of await cache.keys()) {
      const id = ID.exec(request.url)?.[1];
      if (!id) continue;
      const length = (await cache.match(request.url))?.headers.get("content-length");
      sizes.set(id, Number(length ?? 0));
    }
    return sizes;
  }

  /** Drops every cached film not in *listed* (the hosted films: so a takedown reaches the cache); how many. */
  async prune(listed: Set<string>): Promise<number> {
    const cache = await this.open();
    let dropped = 0;
    for (const request of await cache.keys()) {
      const id = ID.exec(request.url)?.[1];
      if (id && !listed.has(id) && (await cache.delete(request.url))) dropped++;
    }
    return dropped;
  }

  async clear(): Promise<void> {
    await this.caches.delete(CACHE_NAME);
  }
}

/** The most films the Recent collection remembers. */
export const RECENT_LIMIT = 20;
const RECENT_KEY = "stunt-reel-recent-films";

/** The films played most recently, newest first, from *storage* (`() => localStorage` in the
 *  page, since naming it throws when site data is blocked); none when it cannot be read. */
export function recentFilms(storage: () => Pick<Storage, "getItem">): string[] {
  try {
    const ids = JSON.parse(storage().getItem(RECENT_KEY) ?? "[]");
    return Array.isArray(ids) ? ids.filter((id): id is string => typeof id === "string") : [];
  } catch {
    return [];
  }
}

/** Puts *id* first in the Recent films, dropping the oldest past RECENT_LIMIT; the new list. */
export function rememberFilm(storage: () => Pick<Storage, "getItem" | "setItem">, id: string): string[] {
  const ids = [id, ...recentFilms(storage).filter((other) => other !== id)].slice(0, RECENT_LIMIT);
  try {
    storage().setItem(RECENT_KEY, JSON.stringify(ids));
  } catch {
    // Storage blocked, full or refused (a private window): Recent just forgets.
  }
  return ids;
}
