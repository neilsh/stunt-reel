// Reads the film library's catalogue from data/films/ at site build time (#2415) and names its
// JSON by content, so a page that lists it never sees a stale copy. Node only: the player page
// and the catalogue endpoint call it while Astro builds.
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { buildCatalogue } from "./catalogue";

// Astro builds from site/, so paths are relative to it, as player.astro reads the kit manifest.
const read = (path: string) => (existsSync(path) ? readFileSync(path, "utf8") : "");

let built: { file: string; json: string } | null = null;

/** The catalogue's JSON and its file name, `catalogue-<first 16 hex of its sha256>`. */
export function catalogueFile(): { file: string; json: string } {
  if (!built) {
    const catalogue = buildCatalogue(
      readFileSync("../data/films/catalogue.csv", "utf8"),
      read("../data/films/held.toml"),
      read("../data/films/loads.csv"),
      readFileSync("../data/films/start-here.csv", "utf8"),
    );
    const json = JSON.stringify(catalogue);
    built = { file: `catalogue-${createHash("sha256").update(json).digest("hex").slice(0, 16)}`, json };
  }
  return built;
}
