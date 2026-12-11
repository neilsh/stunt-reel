// The film library's catalogue as films/catalogue-<hash>.json (#2415): built from data/films/ by
// the same call the player page names it with.
import { catalogueFile } from "../../player/library/source";

export function getStaticPaths() {
  return [{ params: { file: catalogueFile().file } }];
}

export function GET() {
  return new Response(catalogueFile().json, { headers: { "content-type": "application/json" } });
}
