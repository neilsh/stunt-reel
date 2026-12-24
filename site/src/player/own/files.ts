// The visitor's own files (#2416): films and a game folder chosen or dropped on the page, sorted
// into films (each `.FLM` with the `.ALL` beside it) and the game's `RES` and sound files. They
// stay in the browser. No DOM and no WebGPU, so `bun test` covers it.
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
  /** The game's stock sound files, from that folder; with no `RES` file, from the one folder
   *  holding the most of them. */
  sounds: OwnFile[];
}

/** The game's stock sound files, upper-cased: the AdLib songs and the digital samples
 *  (research/formats/audio/sound-files.md). The copies for other sound settings are left out. */
const SOUND_FILES = new Set(["MUSIC1.XMA", "MUSIC2.XMA", "COMMNSND.SMP", "SNDFX1.SMP", "SNDFX2.SMP"]);

const baseName = (path: string) => path.slice(path.lastIndexOf("/") + 1);
const folderOf = (path: string) => path.slice(0, Math.max(0, path.lastIndexOf("/"))).toUpperCase();
const extension = (path: string) => {
  const name = baseName(path);
  const dot = name.lastIndexOf(".");
  return dot < 0 ? "" : name.slice(dot + 1).toUpperCase();
};
/** Whether `sortOwnFiles` can use the file at *path*; it leaves every other file out. */
export const isUsable = (path: string) =>
  ["FLM", "ALL", "RES"].includes(extension(path)) || SOUND_FILES.has(baseName(path).toUpperCase());
/** The path without its extension, upper-cased: an `.FLM` and its `.ALL` share it. */
const stemKey = (path: string) => path.slice(0, path.length - extension(path).length - 1).toUpperCase();

/** The files of the folder holding the most of *files*, the first such folder on a tie. */
function fullestFolder(files: OwnFile[]): OwnFile[] {
  const byFolder = new Map<string, OwnFile[]>();
  for (const file of files) {
    const folder = folderOf(file.path);
    byFolder.set(folder, [...(byFolder.get(folder) ?? []), file]);
  }
  return [...byFolder.values()].sort((a, b) => b.length - a.length)[0] ?? [];
}

const byPath = (files: OwnFile[]) => files.sort((a, b) => a.path.localeCompare(b.path));

/**
 * Sorts *files* into films and the game's `RES` and sound files. A `.FLM` takes the `.ALL` of
 * the same name in the same folder, case ignored. Only one folder's `RES` files are kept, the
 * one with the most, and only its sound files with them, so a folder holding two copies of the
 * game never mixes them. With no `RES` file, the sound files are those of the folder holding
 * the most.
 */
export function sortOwnFiles(files: OwnFile[]): OwnFiles {
  const alls = new Map(files.filter((f) => extension(f.path) === "ALL").map((f) => [stemKey(f.path), f]));
  const films = files
    .filter((f) => extension(f.path) === "FLM")
    .map((flm) => ({ name: baseName(flm.path), flm, all: alls.get(stemKey(flm.path)) ?? null }))
    .sort((a, b) => a.flm.path.localeCompare(b.flm.path, "en", { sensitivity: "base" }));
  const res = fullestFolder(files.filter((f) => extension(f.path) === "RES"));
  const stock = files.filter((f) => SOUND_FILES.has(baseName(f.path).toUpperCase()));
  const sounds = res.length > 0 ? stock.filter((f) => folderOf(f.path) === folderOf(res[0].path)) : fullestFolder(stock);
  return { films, res: byPath(res), sounds: byPath(sounds) };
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

/** A film the page holds, by its script's catalogue id. */
export interface Held {
  id: string;
  film: OwnFilm;
}

/**
 * Adds *film*, whose script has catalogue id *id*, to *held* unless it is there already: the
 * same script with no `.ALL`, or with the same `.ALL` (by size, then hash). The same script with
 * another `.ALL` is another film (`SIDEM1D` and `SIDEM1S` share one script). A held entry with
 * no `.ALL` takes the one given. Returns the entry the film plays as and whether *held* changed.
 */
export async function holdFilm(held: Held[], id: string, film: OwnFilm): Promise<{ entry: OwnFilm; changed: boolean }> {
  const same = held.filter((h) => h.id === id).map((h) => h.film);
  if (!film.all) {
    const entry = same[0];
    if (entry) return { entry, changed: false };
  } else {
    const bare = same.find((f) => !f.all);
    if (bare) {
      bare.all = film.all;
      return { entry: bare, changed: true };
    }
    for (const other of same) {
      if (other.all!.size === film.all.size && (await sha256Hex(await other.all!.bytes())) === (await sha256Hex(await film.all.bytes()))) {
        return { entry: other, changed: false };
      }
    }
  }
  held.push({ id, film });
  return { entry: film, changed: true };
}
