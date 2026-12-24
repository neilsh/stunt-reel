// The film library's catalogue as films/catalogue-<hash>.json (#2415): built from data/films/ by
// the same call the player page names it with.
// The stable films/catalogue.json alias beside it is what a hosted release copy fetches (#2428),
// since a copy cannot know this deploy's hash; our page keeps the hashed name.
import { catalogueFile } from "../../player/library/source";

export function getStaticPaths() {
  return [{ params: { file: catalogueFile().file } }, { params: { file: "catalogue" } }];
}

export function GET() {
  return new Response(catalogueFile().json, { headers: { "content-type": "application/json" } });
}
