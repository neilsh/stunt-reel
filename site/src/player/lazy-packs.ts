// Lazily fetched open-model packs (#2491): a pack whose models only some films draw, such as the
// posed people, ships in its own zip, which the page fetches and fits with the base zip only
// once a film on the open models names one of its ids.

/** A lazy pack's zip: its address and pin, and the prop ids its table maps. */
export interface LazyZip {
  pack: string;
  url: string;
  sha256: string;
  ids: number[];
}

/** The lazy zips in `open-assets.json`'s `lazy` list, each named below `base`. */
export function lazyZips(manifest: { lazy?: { pack: string; name: string; sha256: string; ids: number[] }[] }, base: string): LazyZip[] {
  return (manifest.lazy ?? []).map(({ pack, name, sha256, ids }) => ({ pack, url: `${base}${name}`, sha256, ids }));
}

/** The zips of `lazy` a film drawing the actor shapes `filmIds` needs that are not in `done`
 *  (by url): fitted already, being fitted, or failed. */
export function zipsToFetch(filmIds: Iterable<number>, lazy: readonly LazyZip[], done: ReadonlySet<string>): LazyZip[] {
  const ids = new Set(filmIds);
  return lazy.filter((zip) => !done.has(zip.url) && zip.ids.some((id) => ids.has(id)));
}
