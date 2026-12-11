// The visitor's own files (#2416): films and a game folder chosen or dropped on the page, sorted
// into films (each `.FLM` with the `.ALL` beside it) and the game's `RES` files. They stay in the
// browser. No DOM and no WebGPU, so `bun test` covers it.
import { sha256Hex } from "../library/download";

/** A file the visitor gave, by its path under the folder or drop (`/`-separated). */
export interface OwnFile {
  path: string;
  size: number;
  bytes(): Promise<Uint8Array>;
}

/** A film among the visitor's files: its script and, when one sits beside it, its archive. */
export interface OwnFilm {
  /** The script's file name, such as `BALLOON.FLM`. */
  name: string;
  flm: OwnFile;
  all: OwnFile | null;
}

export interface OwnFiles {
  films: OwnFilm[];
  /** The game's `RES` files: those of the one folder holding the most of them. */
  res: OwnFile[];
}

const baseName = (path: string) => path.slice(path.lastIndexOf("/") + 1);
const folderOf = (path: string) => path.slice(0, Math.max(0, path.lastIndexOf("/"))).toUpperCase();
const extension = (path: string) => {
  const name = baseName(path);
  const dot = name.lastIndexOf(".");
  return dot < 0 ? "" : name.slice(dot + 1).toUpperCase();
};
/** The path without its extension, upper-cased: an `.FLM` and its `.ALL` share it. */
const stemKey = (path: string) => path.slice(0, path.length - extension(path).length - 1).toUpperCase();

/**
 * Sorts *files* into films and the game's `RES` files. A `.FLM` takes the `.ALL` of the same
 * name in the same folder, case ignored. Only one folder's `RES` files are kept, the one with
 * the most, so a folder holding two copies of the game gives one set.
 */
export function sortOwnFiles(files: OwnFile[]): OwnFiles {
  const alls = new Map(files.filter((f) => extension(f.path) === "ALL").map((f) => [stemKey(f.path), f]));
  const films = files
    .filter((f) => extension(f.path) === "FLM")
    .map((flm) => ({ name: baseName(flm.path), flm, all: alls.get(stemKey(flm.path)) ?? null }))
    .sort((a, b) => a.flm.path.localeCompare(b.flm.path, "en", { sensitivity: "base" }));
  const byFolder = new Map<string, OwnFile[]>();
  for (const file of files.filter((f) => extension(f.path) === "RES")) {
    const folder = folderOf(file.path);
    byFolder.set(folder, [...(byFolder.get(folder) ?? []), file]);
  }
  const res = [...byFolder.values()].sort((a, b) => b.length - a.length)[0] ?? [];
  return { films, res: res.sort((a, b) => a.path.localeCompare(b.path)) };
}

/** The catalogue id of a script: the first 16 hex digits of its sha256. */
export async function filmId(bytes: Uint8Array): Promise<string> {
  return (await sha256Hex(bytes)).slice(0, 16);
}

/** What the Film menu calls *film*: its path, which tells two films of one name apart. */
export function ownLabel(film: OwnFilm, all: OwnFilm[]): string {
  const clash = all.some((other) => other !== film && other.name.toUpperCase() === film.name.toUpperCase());
  return `${clash ? film.flm.path : film.name} (yours${film.all ? "" : ", no .ALL"})`;
}
