import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { isHashed, keepList, prune, route, type Route } from "./offline";
import type { CacheLike } from "./library/cache";

/** An in-memory Cache Storage: the URLs it holds, and responses it never reads. */
function fakeCache(...entries: string[]): CacheLike & { store: Set<string> } {
  const store = new Set(entries);
  return {
    store,
    async match(url) {
      return store.has(url) ? new Response() : undefined;
    },
    async put(url) {
      store.add(url);
    },
    async delete(url) {
      return store.delete(url);
    },
    async keys() {
      return [...store].map((url) => ({ url }));
    },
  };
}

const BASE = "https://x.test/stunt-reel/";
const ID = "0123456789abcdef";

test("a build asset is cache-first", () => {
  const cacheFirst: [string, Route][] = [
    [`${BASE}_astro/app.js`, "cache-first"],
    [`${BASE}open/open-people-1.zip`, "cache-first"],
    [`${BASE}kit/kit.zip`, "cache-first"],
    [`${BASE}films/catalogue-${ID}.json`, "cache-first"],
  ];
  for (const [url, expected] of cacheFirst) {
    expect(route(url, BASE)).toBe(expected);
    expect(isHashed(url, BASE)).toBe(true);
  }
});

test("the film cache and everything else are network", () => {
  const network: string[] = [
    `${BASE}films/cache/${ID}.flm`,
    `${BASE}player/sw.js`,
    `${BASE}reading/`,
    `${BASE}`,
    "https://y.test/stunt-reel/_astro/app.js",
    "https://x.test/elsewhere/_astro/app.js",
    "not a url",
  ];
  for (const url of network) {
    expect(route(url, BASE)).toBe("network");
    expect(isHashed(url, BASE)).toBe(false);
  }
});

test("the player page is network-first, whatever its index or query", () => {
  for (const url of [`${BASE}player`, `${BASE}player/`, `${BASE}player/index.html`, `${BASE}player/?film=${ID}`, `${BASE}player#top`]) {
    expect(route(url, BASE)).toBe("network-first");
  }
});

test("a query or fragment does not change a build asset's class", () => {
  expect(route(`${BASE}_astro/app.js?v=2`, BASE)).toBe("cache-first");
  expect(route(`${BASE}open/open-people-1.zip#part`, BASE)).toBe("cache-first");
});

test("prunes stale hashed entries, keeping the listed ones and the player page", async () => {
  const stale = `${BASE}_astro/stale.js`;
  const staleFilm = `${BASE}films/catalogue-${ID}.json`;
  const kept = `${BASE}_astro/keep.js`;
  const player = `${BASE}player/index.html`;
  const unhashed = `${BASE}films/cache/${ID}.flm`;
  const cache = fakeCache(stale, staleFilm, kept, player, unhashed);

  expect(await prune(cache, new Set([kept]), BASE)).toBe(2);
  expect([...cache.store].sort()).toEqual([kept, player, unhashed].sort());
});

test("a kept entry is matched by its full URL", async () => {
  const kept = `${BASE}_astro/keep.js?v=1`;
  const cache = fakeCache(kept);
  expect(await prune(cache, new Set([kept]), BASE)).toBe(0);
  expect([...cache.store]).toEqual([kept]);
});

test("the service worker's own copy of route and prune agrees with offline.ts", async () => {
  const source = readFileSync(new URL("../../public/player/sw.js", import.meta.url), "utf8");
  const self = { location: { href: `${BASE}player/sw.js` }, addEventListener() {} };
  const worker = new Function("self", `${source}\nreturn { route, prune, pageKey };`)(self);
  const urls = [
    `${BASE}_astro/app.js`,
    `${BASE}open/open-assets-${ID}.zip`,
    `${BASE}kit/${ID}.zip`,
    `${BASE}films/catalogue-${ID}.json`,
    `${BASE}films/cache/${ID}.flm`,
    `${BASE}films/other.json`,
    `${BASE}player/`,
    `${BASE}player`,
    `${BASE}player/index.html?x=1`,
    `${BASE}player/sw.js`,
    `${BASE}research/`,
    `https://other.test/stunt-reel/_astro/app.js`,
    "https://x.test/elsewhere/_astro/app.js",
    "not a url",
  ];
  expect(worker.pageKey(`${BASE}player/?film=x#y`)).toBe(`${BASE}player/`);
  for (const url of urls) expect(worker.route(url, BASE)).toBe(route(url, BASE));
  const entries = [`${BASE}_astro/old.js`, `${BASE}_astro/new.js`, `${BASE}player/`];
  const mine = fakeCache(...entries);
  const theirs = fakeCache(...entries);
  const keep = new Set([`${BASE}_astro/new.js`]);
  expect(await worker.prune(theirs, keep, BASE)).toBe(await prune(mine, keep, BASE));
  expect([...theirs.store]).toEqual([...mine.store]);
});

test("the service worker fetches the page and the build files it lacks, the page without its query", async () => {
  const source = readFileSync(new URL("../../public/player/sw.js", import.meta.url), "utf8");
  const self = { location: { href: `${BASE}player/sw.js` }, addEventListener() {} };
  const cache = fakeCache(`${BASE}_astro/have.js`);
  const fetched: string[] = [];
  const fetchStub = async (url: string) => (fetched.push(url), new Response());
  const worker = new Function("self", "caches", "fetch", `${source}\nreturn { keep };`)(self, { open: async () => cache }, fetchStub);
  await worker.keep([`${BASE}player/?film=x`, `${BASE}_astro/have.js`, `${BASE}_astro/new.js`, `${BASE}research/`], []);
  expect(fetched).toEqual([`${BASE}player/?film=x`, `${BASE}_astro/new.js`]);
  expect([...cache.store].sort()).toEqual([`${BASE}_astro/have.js`, `${BASE}_astro/new.js`, `${BASE}player/`]);
});

test("the keep list names the workers' scripts, and keeps the on-demand files without fetching them", () => {
  const files = {
    kitUrl: "/stunt-reel/kit/v1/a.zip",
    catalogueUrl: `/stunt-reel/films/catalogue-${ID}.json`,
    openUrl: "/stunt-reel/open/base.zip",
    openLazy: JSON.stringify([{ url: "/stunt-reel/open/people.zip" }]),
    openOrder: "",
  };
  const workers = { named: ["/stunt-reel/_astro/fit.js", `${BASE}_astro/music.js`], onDemand: ["/stunt-reel/_astro/detail.js"] };
  const loaded = [`${BASE}_astro/app.js`, `${BASE}_astro/fit.js`];
  const { urls, retain } = keepList(files, workers, loaded, `${BASE}player/?film=x`);
  expect(urls).toEqual([
    `${BASE}player/?film=x`,
    `${BASE}_astro/app.js`,
    `${BASE}_astro/fit.js`,
    `${BASE}kit/v1/a.zip`,
    `${BASE}films/catalogue-${ID}.json`,
    `${BASE}open/base.zip`,
    `${BASE}_astro/music.js`,
  ]);
  expect(retain).toEqual([`${BASE}open/people.zip`, `${BASE}_astro/detail.js`]);
});

test("an empty or absent file attribute names nothing", () => {
  const { urls, retain } = keepList({ openUrl: "" }, { named: [], onDemand: [] }, [], `${BASE}player/`);
  expect(urls).toEqual([`${BASE}player/`]);
  expect(retain).toEqual([]);
});
