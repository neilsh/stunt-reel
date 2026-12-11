// Times load(order) in wasm under Node: node run.mjs <pbench.wasm> <open.zip>
import fs from 'node:fs';
const mod = await WebAssembly.compile(fs.readFileSync(process.argv[2]));
const zip = fs.readFileSync(process.argv[3]);
const imports = {};
for (const im of WebAssembly.Module.imports(mod)) { (imports[im.module] ??= {})[im.name] = () => 0; }
const e = (await WebAssembly.instantiate(mod, imports)).exports;
const ptr = e.alloc(zip.length);
new Uint8Array(e.memory.buffer, ptr, zip.length).set(zip);
if (e.ingest(ptr, zip.length) !== 0) throw new Error('ingest');
for (const code of [0, 1, 2, 3, 4]) {
  let best = Infinity, tris = 0;
  for (let i = 0; i < 7; i++) { const t = performance.now(); tris = e.load(code); best = Math.min(best, performance.now() - t); }
  console.log(`order ${code} tris ${tris} best ms ${best.toFixed(1)}`);
}
