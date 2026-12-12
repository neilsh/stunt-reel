// The open-model fit in the film player's own wasm, as its worker runs it (ADR 0068):
// bun tools/open-model-budget/wasm-fit.mjs <glue dir> <open-assets zip>...
// prints one JSON line: the best of three fits in ms and the wasm heap's bytes after them.
// The glue dir is mise run wasm-player's output, site/src/wasm/player.
import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

const [glueDir, ...zipPaths] = process.argv.slice(2);
const glue = await import(pathToFileURL(path.resolve(glueDir, "stunt_player_wasm.js")).href);
const wasm = await glue.default({
  module_or_path: fs.readFileSync(path.resolve(glueDir, "stunt_player_wasm_bg.wasm")),
});
const zips = zipPaths.map((zipPath) => new Uint8Array(fs.readFileSync(zipPath)));
let best = Infinity;
for (let i = 0; i < 3; i++) {
  const started = performance.now();
  glue.fit_open_models(zips).free();
  best = Math.min(best, performance.now() - started);
}
console.log(JSON.stringify({ wasm_fit_ms: Math.round(best * 10) / 10, wasm_heap_bytes: wasm.memory.buffer.byteLength }));
