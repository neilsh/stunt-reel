// The film library's catalogue (#2415): the rows of data/films/catalogue.csv the page can list,
// built into a content-named JSON file at site build time, and the filters, sorts and labels the
// library dialog shows them with. No DOM and no WebGPU, so `bun test` covers it.

/** Bumped when a field changes meaning; the page refuses a catalogue of another schema. */
export const SCHEMA = 2;

/** The collection a kit film is listed under, beside the archive's folders. */
export const DEMO = "Demo";

/** How a listed film can play now. */
export type FilmStatus =
  /** A demo kit film: plays from the kit, as the Film menu's CTRY and INTRO. */
  | "kit"
  /** A hosted community script, drawn with open models. */
  | "hosted"
  /** Binds custom shapes: needs its own `.ALL`, which the archives tier hosts later. */
  | "archive"
  /** Failed the open-model load sweep; `reason` says how. */
  | "fails"
  /** One of Disney's films, never hosted: listed only once the visitor's own files hold it. */
  | "yours";

export interface Film {
  id: string;
  sha256: string;
  /** Its first file name, such as `DOGFITE.FLM`. */
  name: string;
  /** Its other paths under the archive's `Films/`, after the first. */
  also: string[];
  /** The archive folders it sits in, or `Demo` for a kit film. */
  collections: string[];
  ticks: number;
  /** Props the film's scenery walk places at the classic detail; absent when the catalogue has no count. */
  props?: number;
  /** The script's size, raw and gzipped as hosted. */
  bytes: number;
  gz: number;
  status: FilmStatus;
  reason?: string;
  title: string;
  /** The creator's initials only, never a name (plan Q3). */
  author: string;
  year: string;
}

export interface Catalogue {
  schema: number;
  films: Film[];
  /** The hand-checked "Start here" films' ids, in the order listed. */
  start: string[];
}

/** Rows of a CSV file with a header line, as RFC 4180 quotes them; blank lines are skipped. */
export function parseCsv(text: string): Record<string, string>[] {
  const rows: string[][] = [];
  let row: string[] = [];
  let field = "";
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quoted) {
      if (c === '"' && text[i + 1] === '"') {
        field += '"';
        i++;
      } else if (c === '"') {
        quoted = false;
      } else {
        field += c;
      }
    } else if (c === '"') {
      quoted = true;
    } else if (c === ",") {
      row.push(field);
      field = "";
    } else if (c === "\n" || c === "\r") {
      if (c === "\r" && text[i + 1] === "\n") i++;
      row.push(field);
      if (row.length > 1 || row[0] !== "") rows.push(row);
      row = [];
      field = "";
    } else {
      field += c;
    }
  }
  if (field !== "" || row.length > 0) {
    row.push(field);
    rows.push(row);
  }
  const [header, ...body] = rows;
  if (!header) return [];
  return body.map((cells) => Object.fromEntries(header.map((name, i) => [name, cells[i] ?? ""])));
}

/** The ids `data/films/held.toml` holds: each uncommented `id = "<16 hex>"` line. */
export function heldIds(toml: string): Set<string> {
  return new Set([...toml.matchAll(/^\s*id\s*=\s*"([0-9a-f]{16})"/gm)].map((m) => m[1]));
}

const baseName = (path: string) => path.slice(path.lastIndexOf("/") + 1);

const compareText = (a: string, b: string) => a.localeCompare(b, "en", { sensitivity: "base" });

/** Orders two values with a blank one after every other, whichever way the rest sort. */
function blanksLast(a: string, b: string): number {
  if (!a || !b) return Number(!a) - Number(!b);
  return compareText(a, b);
}

/**
 * The listing's default order: by the creator's initials, then the year (as text, which orders
 * four-digit years), then the file name. A film with no creator or no year follows those that
 * have one; a tie falls to the id.
 */
export function byAuthorYearFile(a: Film, b: Film): number {
  return (
    blanksLast(a.author.trim(), b.author.trim()) ||
    blanksLast(a.year.trim(), b.year.trim()) ||
    compareText(a.name, b.name) ||
    compareText(a.id, b.id)
  );
}

/**
 * The catalogue the page lists, from the texts of `data/films/catalogue.csv`, `held.toml`,
 * `loads.csv` and `start-here.csv`. Lists the kit films, the hosted films the held list does not
 * hold, the custom-shape and load-failing community films, greyed out, and Disney's films, which
 * the page shows only when the visitor's own files hold them; never unsorted, unreadable or
 * empty films. Throws on a Start here id that is neither hosted nor held.
 */
export function buildCatalogue(catalogueCsv: string, heldToml: string, loadsCsv: string, startCsv: string): Catalogue {
  const held = heldIds(heldToml);
  const loads = new Map(parseCsv(loadsCsv).map((row) => [row.id, row]));
  const films: Film[] = [];
  for (const row of parseCsv(catalogueCsv)) {
    if (held.has(row.id)) continue;
    let status: FilmStatus;
    let reason: string | undefined;
    if (row.source === "kit") status = "kit";
    else if (row.source === "disney") status = "yours";
    else if (row.source !== "community") continue;
    else if (row.hosting === "hosted") status = "hosted";
    else if (row.hosting === "held:custom-shapes") status = "archive";
    else if (row.hosting === "held:load-fails") {
      status = "fails";
      reason = loads.get(row.id)?.detail || "did not load on open models";
    } else continue;
    const [first, ...also] = row.names.split(";");
    const props = /^\d+$/.test(row.props ?? "") ? Number(row.props) : undefined;
    films.push({
      id: row.id,
      sha256: row.sha256,
      name: baseName(first),
      also,
      collections: status === "kit" ? [DEMO] : row.collection.split(";").filter(Boolean),
      ticks: Number(row.ticks),
      ...(props !== undefined ? { props } : {}),
      bytes: Number(row.flm_bytes),
      gz: Number(row.gz_bytes),
      status,
      ...(reason ? { reason } : {}),
      title: row.title,
      author: row.author,
      year: row.year,
    });
  }
  films.sort(byAuthorYearFile);
  const hosted = new Set(films.filter((f) => f.status === "hosted").map((f) => f.id));
  // A held film leaves Start here with the rest of the page, so a takedown needs one line.
  const start = parseCsv(startCsv).map((row) => row.id).filter((id) => !held.has(id));
  for (const id of start) {
    if (!hosted.has(id)) throw new Error(`data/films/start-here.csv: ${id} is not a hosted film`);
  }
  return { schema: SCHEMA, films, start };
}

/** The catalogue parsed from the page's JSON, refusing another schema. */
export function readCatalogue(json: unknown): Catalogue {
  const catalogue = json as Catalogue;
  if (catalogue?.schema !== SCHEMA || !Array.isArray(catalogue.films)) {
    throw new Error(`the film catalogue's schema is ${catalogue?.schema}, not ${SCHEMA}`);
  }
  return catalogue;
}

/** The collection buttons, in order: the curated ones, then the archive's folders. */
export const START = "Start here";
export const RECENT = "Recent";
export const CACHED = "Cached";
export const ALL = "All";
/** The films the visitor's own files hold (#2416). */
export const YOURS = "Your files";

export function collectionNames(catalogue: Catalogue): string[] {
  const folders = new Set(catalogue.films.flatMap((f) => f.collections).filter((c) => c !== DEMO));
  return [START, RECENT, CACHED, ALL, YOURS, DEMO, ...[...folders].sort()];
}

/** `by` is By, then year, then file name (the default); `length`, `props` and `size` sort by those, props with no count last. */
export type SortKey = "by" | "length" | "props" | "size";

export interface View {
  collection: string;
  query: string;
  sort: SortKey;
}

/**
 * The films *view* shows: those in its collection (Start here and Recent in their own order,
 * unless length, props or size is chosen) whose name, other names, title, creator or year
 * contain every word of the query, case ignored. Disney's films show only when *own*, the ids
 * the visitor's own files hold, has them.
 */
export function filmsInView(
  catalogue: Catalogue,
  view: View,
  recent: string[],
  cached: Set<string>,
  own: Set<string> = new Set(),
): Film[] {
  const byId = new Map(catalogue.films.filter((f) => f.status !== "yours" || own.has(f.id)).map((f) => [f.id, f]));
  const pick = (ids: string[]) => ids.map((id) => byId.get(id)).filter((f): f is Film => f !== undefined);
  let films: Film[];
  let ordered = false;
  if (view.collection === START) {
    films = pick(catalogue.start);
    ordered = true;
  } else if (view.collection === RECENT) {
    films = pick(recent);
    ordered = true;
  } else if (view.collection === CACHED) {
    films = [...byId.values()].filter((f) => cached.has(f.id));
  } else if (view.collection === YOURS) {
    films = [...byId.values()].filter((f) => own.has(f.id));
  } else if (view.collection === ALL) {
    films = [...byId.values()];
  } else {
    films = [...byId.values()].filter((f) => f.collections.includes(view.collection));
  }
  const words = view.query.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length > 0) {
    films = films.filter((f) => {
      const text = [f.name, ...f.also, f.title, f.author, f.year].join(" ").toLowerCase();
      return words.every((w) => text.includes(w));
    });
  }
  if (view.sort === "length") films.sort((a, b) => a.ticks - b.ticks);
  else if (view.sort === "props") films.sort(byProps);
  else if (view.sort === "size") films.sort((a, b) => a.gz - b.gz);
  else if (!ordered) films.sort(byAuthorYearFile);
  return films;
}

/** Fewest props first; a film with no count after every other. */
function byProps(a: Film, b: Film): number {
  if (a.props === undefined || b.props === undefined) return Number(a.props === undefined) - Number(b.props === undefined);
  return a.props - b.props;
}

/** A length in 50 Hz ticks as `m:ss`. */
export function formatLength(ticks: number): string {
  const seconds = Math.round(ticks / 50);
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}

/** A size in bytes as kB or MB, decimal, to two significant figures at least. */
export function formatBytes(bytes: number): string {
  if (bytes < 1_000_000) return `${Math.max(1, Math.round(bytes / 1000))} kB`;
  return `${(bytes / 1_000_000).toFixed(1)} MB`;
}

/** A prop count with a thousands separator, or a dash when there is none. */
export function formatProps(props?: number): string {
  return props === undefined ? "–" : props.toLocaleString("en-US");
}

/** Where the other copies of a film sit, as "also in NewPLAY, OldPLAY", or "". */
export function alsoIn(film: Film): string {
  const folders = [...new Set(film.also.map((p) => p.split("/")[0]))];
  return folders.length > 0 ? `also in ${folders.join(", ")}` : "";
}

/** The line a row shows for a film that cannot be played, or null for one the page offers to
 *  play: a film *own* (the visitor's files' ids) holds is offered from their copy, which may
 *  still fail to load. */
export function unplayable(film: Film, own: Set<string> = new Set()): string | null {
  if (own.has(film.id)) return null;
  if (film.status === "yours") return "Needs your own copy";
  if (film.status === "archive") return "Needs its archive, coming later";
  if (film.status === "fails") return `Does not load: ${film.reason}`;
  return null;
}
