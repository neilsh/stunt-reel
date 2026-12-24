// The text of the ?debug inspector's open-model rows and swap button (#2280), from the JSON
// `Player.pick` returns. No DOM, so `bun test` covers it; main.ts only assigns it.

/** What `Player.pick` returns, as JSON. */
export interface Inspection {
  shape: string;
  archive: string;
  role: string;
  placements: number;
  /** Whether the page has the open models, so `films` and `openModel` were looked up. */
  models: boolean;
  films: number | null;
  openModel: OpenModelRow | null;
  /** The version the film draws the shape in as loaded. */
  shows: "game" | "open";
  /** Whether the other version is drawn in this object's place now. */
  swapped: boolean;
  /** Why the other version cannot be drawn; empty when it can. */
  swapReason: string;
  rect: [number, number, number, number];
}

/** The table row that draws a shape's open model, its files below `data/open/`. */
export interface OpenModelRow {
  pack: string;
  draws: string;
  file: string;
  line: number | null;
  viaFile: string | null;
  viaLine: number | null;
}

/** A row's label and its address on the repository; `href` is empty when it cannot be linked. */
export interface RowLink {
  text: string;
  href: string;
}

/** What the panel's open-model rows show; `via` is null when the row leads nowhere else. */
export interface Panel {
  films: string;
  filmsTitle: string;
  model: string;
  row: RowLink;
  via: RowLink | null;
}

const REPOSITORY = "https://github.com/neilsh/stunt-reel";
const FILMS_TITLE = "Distinct films in data/films/catalogue.csv that create this shape id, custom overrides of it included";

/** `file`, at `line`, linked at the build's `revision`, a full commit hash. */
function rowLink(file: string, line: number | null, revision: string): RowLink {
  const path = `data/open/${file}`;
  const linked = /^[0-9a-f]{40}$/.test(revision) && /^[A-Za-z0-9_/-]+\.(toml|csv)$/.test(file);
  return {
    text: line === null ? path : `${path}:${line}`,
    href: linked ? `${REPOSITORY}/blob/${revision}/${path}${line === null ? "" : `#L${line}`}` : "",
  };
}

/** The panel's open-model rows for `picked`; `openFailed` when the open models did not load,
 *  and `revision` is the commit the site was built from, empty when unknown. */
export function inspectorPanel(picked: Inspection, openFailed: boolean, revision: string): Panel {
  if (!picked.models) {
    const text = openFailed ? "open models did not load" : "open models still loading; pick again";
    return { films: text, filmsTitle: "", model: text, row: { text, href: "" }, via: null };
  }
  const known = picked.films !== null;
  const films = known ? `${picked.films} of the catalogued films` : "unknown";
  const filmsTitle = known ? FILMS_TITLE : "";
  const open = picked.openModel;
  if (!open) return { films, filmsTitle, model: "none covers this shape", row: { text: "-", href: "" }, via: null };
  return {
    films,
    filmsTitle,
    model: open.pack ? `${open.draws} (pack ${open.pack})` : open.draws,
    row: rowLink(open.file, open.line, revision),
    via: open.viaFile === null ? null : rowLink(open.viaFile, open.viaLine, revision),
  };
}

/** The swap button, and the note under it that says why it is disabled. */
export interface SwapButton {
  label: string;
  disabled: boolean;
  note: string;
}

/** The swap button for `picked`: a swapped object can always be reverted. */
export function swapButton({ shows, swapped, swapReason }: Pick<Inspection, "shows" | "swapped" | "swapReason">): SwapButton {
  if (swapped) return { label: "Revert", disabled: false, note: "" };
  const label = shows === "game" ? "Show open model" : "Show game shape";
  return { label, disabled: swapReason !== "", note: swapReason };
}
