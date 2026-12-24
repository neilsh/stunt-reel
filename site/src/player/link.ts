// The player's deep links: what the address says about the view beside `?film=`, which
// library/dialog.ts keeps. No DOM, so `bun test` covers it.

/** The view an address asks for; a menu value left out is the menu's default. */
export interface View {
  look?: string;
  camera?: string;
  sun?: string;
  shapes?: string;
}

/** A link's view and moment. */
export interface Link extends View {
  /** Seconds into the film. */
  at?: number;
  paused: boolean;
}

const VIEW_KEYS = ["look", "camera", "sun", "shapes"] as const;

/** What `search` asks for. A `t` that is not a number of seconds (`12.5` or `12.5s`) is left out;
 *  the menu values are the page's to check against its menus. */
export function readLink(search: string): Link {
  const params = new URLSearchParams(search);
  const link: Link = { paused: params.has("paused") };
  const time = /^(\d+(?:\.\d+)?)s?$/.exec(params.get("t") ?? "");
  if (time) link.at = Number(time[1]);
  for (const key of VIEW_KEYS) {
    const value = params.get(key);
    if (value) link[key] = value;
  }
  return link;
}

/** `href` showing `view`, keeping its other parameters. */
export function withView(href: string, view: View): string {
  const url = new URL(href);
  for (const key of VIEW_KEYS) {
    const value = view[key];
    if (value) url.searchParams.set(key, value);
    else url.searchParams.delete(key);
  }
  return url.href;
}

/** `href` showing `view` at `seconds` into the film, held there if `paused`. */
export function withMoment(href: string, view: View, seconds: number, paused: boolean): string {
  const url = new URL(withView(href, view));
  url.searchParams.set("t", String(Math.round(seconds * 100) / 100));
  if (paused) url.searchParams.set("paused", "1");
  else url.searchParams.delete("paused");
  return url.href;
}
