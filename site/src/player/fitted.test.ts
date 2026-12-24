import { expect, test } from "bun:test";
import { FITTED_CACHE, FittedModels, fittedKey, keepFitted } from "./fitted";
import type { CacheLike, CachesLike } from "./library/cache";

/** An in-memory Cache Storage, with how many times an entry was matched. */
function fakeCaches() {
  const entries = new Map<string, Uint8Array>();
  const seen = { matches: 0 };
  const cache: CacheLike = {
    async match(url) {
      seen.matches++;
      const hit = entries.get(url);
      return hit && new Response(hit);
    },
    async put(url, response) {
      entries.set(url, new Uint8Array(await response.arrayBuffer()));
    },
    async delete(url) {
      return entries.delete(url);
    },
    async keys() {
      return [...entries.keys()].map((url) => ({ url }));
    },
  };
  const caches: CachesLike = {
    open: async () => cache,
    async delete(name) {
      expect(name).toBe(FITTED_CACHE);
      entries.clear();
      return true;
    },
  };
  return { caches, entries, seen };
}

const PAGE = "https://x.test/stunt-reel/player/?film=0123456789abcdef#top";
const INPUTS = { build: "/_astro/player.AAAA.wasm", zips: ["base", "people"] };

test("the address names the build, the zips and the order, not the film playing", () => {
  const key = fittedKey(PAGE, INPUTS);
  expect(key).toBe(fittedKey("https://x.test/stunt-reel/player/", INPUTS));
  const others = [
    { ...INPUTS, build: "/_astro/player.BBBB.wasm" },
    { ...INPUTS, zips: ["base"] },
    { ...INPUTS, zips: ["people", "base"] },
    { ...INPUTS, order: "kenney" },
  ];
  expect(new Set([key, ...others.map((inputs) => fittedKey(PAGE, inputs))]).size).toBe(5);
});

test("kept models are read back, and replace the ones before", async () => {
  const { caches, entries } = fakeCaches();
  const models = new FittedModels(caches);
  const [old, now] = ["base", "base,people"].map((zip) => fittedKey(PAGE, { ...INPUTS, zips: [zip] }));
  expect(await models.get(old)).toBeNull();
  await keepFitted(caches, old, new Blob([new Uint8Array([1])]));
  await keepFitted(caches, now, new Blob([new Uint8Array([2, 3])]));
  expect(await models.get(old)).toBeNull();
  expect(await models.get(now)).toEqual(new Uint8Array([2, 3]));
  expect(entries.size).toBe(1);
  await models.clear();
  expect(await models.get(now)).toBeNull();
});

test("two fits asking at once read the entry once", async () => {
  const { caches, seen } = fakeCaches();
  const models = new FittedModels(caches);
  await Promise.all([models.get("k"), models.get("k")]);
  expect(seen.matches).toBe(1);
  await models.get("k");
  expect(seen.matches).toBe(2);
});

test("a missing or refusing store keeps nothing and fails nothing", async () => {
  const refusing: CachesLike = {
    open: () => Promise.reject(new Error("refused")),
    delete: () => Promise.reject(new Error("refused")),
  };
  const warn = console.warn;
  console.warn = () => {};
  try {
    for (const caches of [undefined, refusing]) {
      const models = new FittedModels(caches);
      await keepFitted(caches, "k", new Blob([]));
      expect(await models.get("k")).toBeNull();
      await models.clear();
    }
  } finally {
    console.warn = warn;
  }
});
