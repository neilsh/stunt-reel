import { expect, test } from "bun:test";
import { CACHE_NAME, FilmCache, RECENT_LIMIT, rememberFilm, recentFilms, type CacheLike, type CachesLike } from "./cache";

/** An in-memory Cache Storage: one store per name, responses kept as bytes and headers. */
function fakeCaches(): CachesLike & { stores: Map<string, Map<string, { body: Uint8Array; headers: Headers }>> } {
  const stores = new Map<string, Map<string, { body: Uint8Array; headers: Headers }>>();
  return {
    stores,
    async open(name) {
      if (!stores.has(name)) stores.set(name, new Map());
      const store = stores.get(name)!;
      const cache: CacheLike = {
        async match(url) {
          const hit = store.get(url);
          return hit ? new Response(hit.body, { headers: hit.headers }) : undefined;
        },
        async put(url, response) {
          store.set(url, { body: new Uint8Array(await response.arrayBuffer()), headers: response.headers });
        },
        async delete(url) {
          return store.delete(url);
        },
        async keys() {
          return [...store.keys()].map((url) => ({ url }));
        },
      };
      return cache;
    },
    async delete(name) {
      return stores.delete(name);
    },
  };
}

const A = "aaaaaaaaaaaaaaaa";
const B = "bbbbbbbbbbbbbbbb";

test("keeps, lists, prunes and clears films", async () => {
  const caches = fakeCaches();
  const cache = new FilmCache(caches, "https://x/stunt-reel/");
  expect(await cache.get(A)).toBeNull();
  await cache.put(A, new Uint8Array([1, 2, 3]));
  await cache.put(B, new Uint8Array(10));
  expect(await cache.get(A)).toEqual(new Uint8Array([1, 2, 3]));
  expect([...caches.stores.get(CACHE_NAME)!.keys()]).toContain(`https://x/stunt-reel/films/cache/${A}.flm`);
  expect(await cache.sizes()).toEqual(new Map([[A, 3], [B, 10]]));
  expect(await cache.prune(new Set([B]))).toBe(1);
  expect([...(await cache.sizes()).keys()]).toEqual([B]);
  await cache.clear();
  expect(await cache.sizes()).toEqual(new Map());
});

test("Recent puts the newest first, once, and forgets past its limit", () => {
  const data = new Map<string, string>();
  const storage = { getItem: (k: string) => data.get(k) ?? null, setItem: (k: string, v: string) => void data.set(k, v) };
  expect(recentFilms(() => storage)).toEqual([]);
  rememberFilm(() => storage, A);
  rememberFilm(() => storage, B);
  expect(rememberFilm(() => storage, A)).toEqual([A, B]);
  for (let i = 0; i < RECENT_LIMIT + 5; i++) rememberFilm(() => storage, String(i).padStart(16, "0"));
  expect(recentFilms(() => storage)).toHaveLength(RECENT_LIMIT);
  data.set("stunt-reel-recent-films", "not json");
  expect(recentFilms(() => storage)).toEqual([]);
});

test("Recent is empty, and forgets, when storage cannot be named or used", () => {
  const refuse = (): never => {
    throw new DOMException("Access is denied", "SecurityError");
  };
  for (const storage of [refuse, () => ({ getItem: refuse, setItem: refuse })]) {
    expect(recentFilms(storage)).toEqual([]);
    expect(rememberFilm(storage, A)).toEqual([A]);
  }
});
