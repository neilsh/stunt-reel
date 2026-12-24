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

/** An order zip: the files a pack's rows reference that neither the base nor the pack's film zip
 *  holds, fetched only when the visitor's order is not the default and holds the pack (#2403). */
export interface OrderZip {
  pack: string;
  url: string;
  sha256: string;
}

/** The order zips in `open-assets.json`'s `order` list, each named below `base`. */
export function orderZips(manifest: { order?: { pack: string; name: string; sha256: string }[] }, base: string): OrderZip[] {
  return (manifest.order ?? []).map(({ pack, name, sha256 }) => ({ pack, url: `${base}${name}`, sha256 }));
}

/** The film zips of `lazy` a film drawing the actor shapes `filmIds` needs that are not in `done`
 *  (by url): fitted already, being fitted, or failed. A pack the order leaves out is never fetched. */
export function zipsToFetch(
  filmIds: Iterable<number>,
  lazy: readonly LazyZip[],
  done: ReadonlySet<string>,
  order: readonly string[] | null = null,
): LazyZip[] {
  const ids = new Set(filmIds);
  return lazy.filter((zip) => !done.has(zip.url) && (order === null || order.includes(zip.pack)) && zip.ids.some((id) => ids.has(id)));
}

/** The order zips a non-default `order` needs: those of the packs it holds. The default order
 *  needs none (the base zip holds its files). */
export function orderZipsToFetch(order: readonly string[], isDefault: boolean, zips: readonly OrderZip[]): OrderZip[] {
  return isDefault ? [] : zips.filter((zip) => order.includes(zip.pack));
}

/** `order` less every film pack whose zip has not been fetched (`fetched`, by pack): such a
 *  pack's table is not in the zips the fit gets. */
export function effectiveOrder(order: readonly string[], film: readonly LazyZip[], fetched: ReadonlySet<string>): string[] {
  const filmPacks = new Set(film.map((zip) => zip.pack));
  return order.filter((pack) => !filmPacks.has(pack) || fetched.has(pack));
}

/** Numbers each fit, so a reply from an older one than the latest started is dropped. */
export class FitGeneration {
  private latest = 0;
  private landed = 0;

  /** Starts a fit and returns its number. */
  next(): number {
    return ++this.latest;
  }

  /** Whether `generation` is the latest fit started. */
  isCurrent(generation: number): boolean {
    return generation === this.latest;
  }

  /** Records that `generation`'s models are on the page. */
  land(generation: number): void {
    this.landed = generation;
  }

  /** Whether the models on the page are the latest fit's: none is running, and it did not fail. */
  get settled(): boolean {
    return this.landed === this.latest;
  }
}
