// The player's offline worker (#2427). Plain JavaScript because a worker cannot import the
// site's TypeScript: `route` and `prune` copy site/src/player/offline.ts, and offline.test.ts
// checks the two agree. Files named by their content come from the cache first, the player page
// from the network first, everything else from the network.
const CACHE = "stunt-reel-offline-v1";
const BASE = new URL("../", self.location.href).href;

function route(url, base) {
  let u;
  try {
    u = new URL(url);
  } catch {
    return "network";
  }
  if (u.origin !== new URL(base).origin || !u.pathname.startsWith(new URL(base).pathname)) return "network";
  const rel = u.pathname.slice(new URL(base).pathname.length);
  if (/^films\/cache\//.test(rel)) return "network";
  if (/^(_astro|open|kit)\//.test(rel) || /^films\/catalogue-[0-9a-f]{16}\.json$/.test(rel)) return "cache-first";
  if (rel === "player" || rel === "player/" || rel === "player/index.html") return "network-first";
  return "network";
}

async function prune(cache, keep, base) {
  let deleted = 0;
  for (const request of await cache.keys()) {
    if (route(request.url, base) === "cache-first" && !keep.has(request.url) && (await cache.delete(request.url))) deleted++;
  }
  return deleted;
}

async function revalidateKit(cache, url) {
  try {
    const response = await fetch(url, { method: "HEAD", cache: "no-store" });
    if (response.status === 404) await cache.delete(url);
  } catch {
    // Offline: the cached kit stays.
  }
}

async function cacheFirst(event) {
  const cache = await caches.open(CACHE);
  const url = event.request.url;
  const hit = await cache.match(url);
  if (hit) {
    if (new URL(url).pathname.startsWith(new URL(BASE).pathname + "kit/")) event.waitUntil(revalidateKit(cache, url));
    return hit;
  }
  const response = await fetch(event.request);
  if (response.status === 200) await cache.put(url, response.clone());
  return response;
}

// The page is cached without its query, so `player/?film=x` and `player/` share one entry.
function pageKey(url) {
  const u = new URL(url);
  return u.origin + u.pathname;
}

async function networkFirst(event) {
  const cache = await caches.open(CACHE);
  const key = pageKey(event.request.url);
  try {
    const response = await fetch(event.request);
    if (response.status === 200) await cache.put(key, response.clone());
    return response;
  } catch (error) {
    const hit = await cache.match(key);
    if (hit) return hit;
    throw error;
  }
}

self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (event) => event.waitUntil(self.clients.claim()));
self.addEventListener("fetch", (event) => {
  if (event.request.method !== "GET") return;
  const kind = route(event.request.url, BASE);
  if (kind === "cache-first") event.respondWith(cacheFirst(event));
  else if (kind === "network-first") event.respondWith(networkFirst(event));
});
// The page lists itself and the files this load used: those not cached yet (the first visit, which this
// worker did not control) are fetched now. *retain* names files fetched only on demand (the lazy
// and order zips): kept when cached, never fetched here. The other hashed files are old deploys.
async function keep(urls, retain) {
  const cache = await caches.open(CACHE);
  for (const url of urls) {
    const kind = route(url, BASE);
    if (kind === "network") continue;
    const key = kind === "network-first" ? pageKey(url) : url;
    if (await cache.match(key)) continue;
    try {
      const response = await fetch(url);
      if (response.status === 200) await cache.put(key, response);
    } catch {
      // Fetched on a later visit.
    }
  }
  await prune(cache, new Set([...urls, ...retain]), BASE);
}
self.addEventListener("message", (event) => {
  if (event.data?.type === "keep") event.waitUntil(keep(event.data.urls, event.data.retain ?? []));
});
