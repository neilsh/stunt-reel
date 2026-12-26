// The film library dialog (#2415): a plain HTML <dialog> listing the catalogue's films by
// collection, with search, sort, download size or "Cached", and buttons to download every
// hosted film or clear the cached ones. Choosing a film hands it to the page's `play`.
import { FilmCache, recentFilms, rememberFilm } from "./cache";
import {
  ALL, START, alsoIn, collectionNames, filmsInView, formatBytes, formatLength, formatProps, unplayable,
  type Catalogue, type Film, type SortKey, type View,
} from "./catalogue";
import { FilmUnavailable, downloadFilm } from "./download";

export interface LibraryOptions {
  catalogue: Catalogue;
  cache: FilmCache;
  /** The site's base URL, ending in `/`, that films/v1/ sits under. */
  base: string;
  /** Plays a chosen film: a kit film by name, a hosted one with its checked script and whether it was cached. */
  play: (film: Film, script: Uint8Array | null, cached: boolean) => void;
  /** Plays the visitor's own copy of a film their files hold (#2416). */
  playOwn: (film: Film) => void;
  /** Shows a line in the page's status, as an error when *error*. */
  say: (text: string, error?: boolean) => void;
  /** Told of each film chosen here. */
  chosen?: () => void;
  /** Told of each film about to be downloaded; returns what to call if the download fails, with
   *  `failed` true once its message is up, or another film is chosen first. */
  fetching?: (film: Film) => (failed: boolean) => void;
}

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

export class Library {
  private readonly dialog = $<HTMLDialogElement>("library");
  private readonly rows = $<HTMLTableSectionElement>("library-rows");
  private readonly search = $<HTMLInputElement>("library-search");
  private readonly sortSelect = $<HTMLSelectElement>("library-sort");
  private readonly collections = $<HTMLDivElement>("library-collections");
  private readonly count = $<HTMLSpanElement>("library-count");
  private readonly downloadAll = $<HTMLButtonElement>("library-download-all");
  private readonly clear = $<HTMLButtonElement>("library-clear");
  private readonly byId: Map<string, Film>;
  private view: View = { collection: START, query: "", sort: "by" };
  private cached = new Map<string, number>();
  /** The ids of the films the visitor's own files hold. */
  private own = new Set<string>();
  /** Counts choices, so a download that lands after a later one does not play. */
  private choices = 0;
  /** What `fetching` returned for the download on its way. */
  private calledOff: ((failed: boolean) => void) | undefined;
  /** Download all is running, which does not stop a film being chosen. */
  private bulk = false;

  constructor(private readonly options: LibraryOptions) {
    this.byId = new Map(options.catalogue.films.map((f) => [f.id, f]));
    this.collections.replaceChildren(
      ...collectionNames(options.catalogue).map((name) => {
        const button = document.createElement("button");
        button.type = "button";
        button.textContent = name;
        button.addEventListener("click", () => this.show({ ...this.view, collection: name }));
        return button;
      }),
    );
    this.search.addEventListener("input", () => {
      // Searching looks through every film, not only the collection on show.
      const collection = this.search.value.trim() && this.view.collection === START ? ALL : this.view.collection;
      this.show({ ...this.view, collection, query: this.search.value });
    });
    this.sortSelect.addEventListener("change", () => this.show({ ...this.view, sort: this.sortSelect.value as SortKey }));
    this.rows.addEventListener("click", (event) => {
      const id = (event.target as HTMLElement).closest<HTMLTableRowElement>("tr[data-id]")?.dataset.id;
      if (id) void this.choose(id);
    });
    this.rows.addEventListener("keydown", (event) => {
      const id = (event.target as HTMLElement).closest<HTMLTableRowElement>("tr[data-id]")?.dataset.id;
      if (id && (event.key === "Enter" || event.key === " ")) {
        event.preventDefault();
        void this.choose(id);
      }
    });
    this.downloadAll.addEventListener("click", () => void this.fetchAll());
    this.clear.addEventListener("click", () => void this.clearCache());
    $("library-close").addEventListener("click", () => this.dialog.close());
  }

  /** Drops cached films the catalogue no longer hosts, then reads what is cached. */
  async start(): Promise<void> {
    const hosted = this.options.catalogue.films.filter((f) => f.status === "hosted").map((f) => f.id);
    await this.options.cache.prune(new Set(hosted)).catch(() => 0);
    await this.refreshCached();
  }

  open(): void {
    this.show(this.view);
    if (!this.dialog.open) this.dialog.showModal();
    this.search.focus();
  }

  /** Takes the ids of the films the visitor's own files hold: Disney's among them join the list. */
  setOwn(ids: Set<string>): void {
    this.own = ids;
    if (this.dialog.open) this.show(this.view);
  }

  /** The film a `?film=` id names, or undefined. */
  film(id: string): Film | undefined {
    return this.byId.get(id);
  }

  /** The id of the demo film the Film menu calls *name*, or undefined. */
  kitFilm(name: string): string | undefined {
    return this.options.catalogue.films.find((f) => f.status === "kit" && f.name.toUpperCase() === `${name}.FLM`)?.id;
  }

  /** Takes note of a film chosen elsewhere: one still downloading here no longer plays. */
  supersede(): void {
    this.choices++;
    this.callOff(false);
  }

  private callOff(failed: boolean) {
    this.calledOff?.(failed);
    this.calledOff = undefined;
  }

  /** Downloads (or reads from the cache), checks and plays film *id*, unless another is chosen
   *  first; whether it was handed over to play. */
  async choose(id: string): Promise<boolean> {
    const film = this.byId.get(id);
    if (!film) return false;
    const blocked = unplayable(film, this.own);
    if (blocked) {
      this.options.say(`${film.name}: ${blocked}.`);
      return false;
    }
    this.dialog.close();
    this.supersede();
    this.options.chosen?.();
    const choice = this.choices;
    if (this.own.has(id)) {
      this.played(film);
      this.options.playOwn(film);
      return true;
    }
    if (film.status === "kit") {
      this.played(film);
      this.options.play(film, null, false);
      return true;
    }
    try {
      let script = await this.options.cache.get(id).catch(() => null);
      let cached = script !== null;
      if (!script) {
        this.options.say(`Downloading ${film.name} (${formatBytes(film.gz)})…`);
        if (choice === this.choices) this.calledOff = this.options.fetching?.(film);
        script = await downloadFilm(this.options.base, id, film.sha256);
        cached = await this.keep(id, script);
      }
      if (choice !== this.choices) return false;
      this.calledOff = undefined; // the film goes on to play
      this.played(film);
      this.options.play(film, script, cached);
      return true;
    } catch (error) {
      if (choice !== this.choices) return false;
      if (error instanceof FilmUnavailable) this.options.say(`${film.name} is not available on this site.`);
      else this.options.say(`Could not get ${film.name}: ${error instanceof Error ? error.message : error}`, true);
      this.callOff(true);
      return false;
    }
  }

  private played(film: Film) {
    rememberFilm(() => localStorage, film.id);
    history.replaceState(null, "", withFilm(location.href, film.id));
  }

  /** Caches a checked script, asking once for storage the browser will not evict; whether it was kept. */
  private async keep(id: string, script: Uint8Array): Promise<boolean> {
    try {
      await this.options.cache.put(id, script);
    } catch {
      // No Cache Storage (an insecure page) or a full disk: the film still plays this time.
      return false;
    }
    this.cached.set(id, script.length);
    if (this.cached.size === 1) await navigator.storage?.persist?.().catch(() => false);
    return true;
  }

  private async fetchAll() {
    if (this.bulk) return;
    this.bulk = true;
    this.downloadAll.disabled = true;
    const wanted = this.options.catalogue.films.filter((f) => f.status === "hosted" && !this.cached.has(f.id));
    let done = 0;
    let failed = 0;
    const next = async () => {
      for (let film = wanted.shift(); film; film = wanted.shift()) {
        try {
          if (!(await this.keep(film.id, await downloadFilm(this.options.base, film.id, film.sha256)))) failed++;
        } catch {
          failed++;
        }
        this.downloadAll.textContent = `Downloading… ${++done}`;
      }
    };
    // A few at a time: one HTTP/2 connection carries them, and a slow film does not stall the rest.
    await Promise.all([next(), next(), next(), next()]);
    this.bulk = false;
    this.downloadAll.disabled = false;
    await this.refreshCached();
    if (failed > 0) this.options.say(`${failed} films could not be downloaded or kept.`, true);
    this.show(this.view);
  }

  private async clearCache() {
    await this.options.cache.clear().catch(() => {});
    await this.refreshCached();
    this.show(this.view);
  }

  private async refreshCached() {
    this.cached = await this.options.cache.sizes().catch(() => new Map());
    const bytes = [...this.cached.values()].reduce((a, b) => a + b, 0);
    this.clear.textContent = this.cached.size > 0 ? `Clear cached films (${this.cached.size}, ${formatBytes(bytes)})` : "Clear cached films";
    this.clear.disabled = this.cached.size === 0;
    const hosted = this.options.catalogue.films.filter((f) => f.status === "hosted");
    const missing = hosted.filter((f) => !this.cached.has(f.id));
    this.downloadAll.textContent = missing.length > 0
      ? `Download all (${missing.length}, ${formatBytes(missing.reduce((a, f) => a + f.gz, 0))})`
      : "All downloaded";
    this.downloadAll.disabled = missing.length === 0;
  }

  private show(view: View) {
    this.view = view;
    for (const button of this.collections.querySelectorAll("button")) {
      button.setAttribute("aria-pressed", String(button.textContent === view.collection));
    }
    const films = filmsInView(this.options.catalogue, view, recentFilms(() => localStorage), new Set(this.cached.keys()), this.own);
    this.count.textContent = `${films.length} ${films.length === 1 ? "film" : "films"}`;
    this.rows.replaceChildren(...films.map((film) => this.row(film)));
  }

  private row(film: Film): HTMLTableRowElement {
    const tr = document.createElement("tr");
    tr.dataset.id = film.id;
    const blocked = unplayable(film, this.own);
    if (blocked) tr.className = "unplayable";
    else tr.tabIndex = 0;
    const cell = (text: string, className = "") => {
      const td = document.createElement("td");
      td.textContent = text;
      if (className) td.className = className;
      tr.append(td);
      return td;
    };
    const name = cell(film.name, "name");
    const also = alsoIn(film);
    if (also) {
      const small = document.createElement("small");
      small.textContent = also;
      name.append(document.createElement("br"), small);
    }
    cell(film.title);
    cell(film.author);
    cell(film.year);
    cell(film.collections.join(", "));
    cell(formatLength(film.ticks), "num");
    cell(formatProps(film.props), "num");
    const own = this.own.has(film.id);
    cell(own ? "Yours" : film.status === "kit" ? "Demo" : this.cached.has(film.id) ? "Cached" : formatBytes(film.gz), "num");
    cell(blocked ?? (own ? "Plays from your files" : film.status === "kit" ? "Plays from the demo kit" : "Ready"));
    return tr;
  }
}

/** *href* with `?film=` set to *id*, or without it for null, keeping its other parameters,
 *  except that a linked moment (`t`, `paused`) goes when the film changes. */
export function withFilm(href: string, id: string | null): string {
  const url = new URL(href);
  if (url.searchParams.get("film") !== id) {
    url.searchParams.delete("t");
    url.searchParams.delete("paused");
  }
  if (id === null) url.searchParams.delete("film");
  else url.searchParams.set("film", id);
  return url.href;
}
