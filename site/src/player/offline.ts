// The service worker's routing and pruning: a build asset is fetched cache-first, the player page
// network-first, and everything else network. Pure: no DOM and no network, so `bun test` covers
// it with a stand-in store.

import type { CacheLike } from "./library/cache";

/** How the service worker fetches a URL below the site's base. */
export type Route = "cache-first" | "network-first" | "network";

const FILM_JSON = /^films\/catalogue-[0-9a-f]{16}\.json$/;
const FILM_CACHE = /^films\/cache\/[0-9a-f]{16}\.flm$/;

/** *url*'s path below *base*, or null when it is another origin, another path, or unparseable. */
function below(url: string, base: string): string | null {
  let target: URL;
  let root: URL;
  try {
    target = new URL(url);
    root = new URL(base);
  } catch {
    return null;
  }
  if (target.origin !== root.origin || !target.pathname.startsWith(root.pathname)) return null;
  return target.pathname.slice(root.pathname.length);
}

/**
 * How the service worker fetches *url*, both absolute and *base* ending in `/`: a build asset
 * (`_astro/`, `open/`, `kit/`, a catalogue `films/catalogue-<hash>.json`) cache-first, the player page
 * network-first, and the rest network. A film cache entry (`films/cache/<id>.flm`) is the film
 * cache's own, so network.
 */
export function route(url: string, base: string): Route {
  const path = below(url, base);
  if (path === null || FILM_CACHE.test(path)) return "network";
  if (path.startsWith("_astro/") || path.startsWith("open/") || path.startsWith("kit/") || FILM_JSON.test(path)) {
    return "cache-first";
  }
  if (path === "player" || path === "player/" || path === "player/index.html") return "network-first";
  return "network";
}

/** True when *url* is a build asset whose cache entry is safe to serve first: route(url, base) is cache-first. */
export function isHashed(url: string, base: string): boolean {
  return route(url, base) === "cache-first";
}

/** Drops every hashed entry whose full URL is not in *keep*; how many. A non-hashed entry is never dropped. */
export async function prune(cache: CacheLike, keep: ReadonlySet<string>, base: string): Promise<number> {
  let dropped = 0;
  for (const request of await cache.keys()) {
    if (isHashed(request.url, base) && !keep.has(request.url) && (await cache.delete(request.url))) dropped++;
  }
  return dropped;
}

/** The player page's data attributes that name the files it may fetch. */
export interface PageFiles {
  kitUrl?: string;
  catalogueUrl?: string;
  openUrl?: string;
  openLazy?: string;
  openOrder?: string;
}

/**
 * What the page asks the offline worker to keep, as full URLs against *page*: `urls`, fetched if
 * not cached, are *page* itself (which the first visit loaded before the worker was there), the
 * files this load used (*loaded*) and those it may not have fetched yet (the
 * kit, the catalogue, the open zip and `workers.named`); `retain` are fetched only on demand
 * (the lazy and order zips, `workers.onDemand`): kept when cached, never fetched ahead. Every
 * other hashed entry is dropped.
 */
export function keepList(
  files: PageFiles,
  workers: { named: readonly string[]; onDemand: readonly string[] },
  loaded: readonly string[],
  page: string,
): { urls: string[]; retain: string[] } {
  const absolute = (url: string) => new URL(url, page).href;
  const named = [files.kitUrl, files.catalogueUrl, files.openUrl, ...workers.named];
  const zips = [files.openLazy, files.openOrder].flatMap((json) => JSON.parse(json || "[]") as { url: string }[]);
  return {
    urls: [...new Set([page, ...loaded, ...named.filter((url) => url !== undefined && url !== "").map((url) => absolute(url!))])],
    retain: [...zips.map((zip) => zip.url), ...workers.onDemand].map(absolute),
  };
}
