// Times the open-model load in wasm under Node: node run.mjs <wbench.wasm> <open.zip>
import fs from 'node:fs';
const wasm = fs.readFileSync(process.argv[2]);
const zip = fs.readFileSync(process.argv[3]);
const mod = await WebAssembly.compile(wasm);
const imports = {};
for (const im of WebAssembly.Module.imports(mod)) { (imports[im.module] ??= {})[im.name] = (...a) => { if (!im.name.includes('describe') && !im.name.includes('externref')) console.log('called', im.module, im.name); return 0; }; }
console.log(WebAssembly.Module.imports(mod).map(i=>i.module+'.'+i.name).join(' '));
const instance = await WebAssembly.instantiate(mod, imports);
const e = instance.exports;
const ptr = e.alloc(zip.length);
new Uint8Array(e.memory.buffer, ptr, zip.length).set(zip);
let t = performance.now();
if (e.ingest(ptr, zip.length) !== 0) throw new Error('ingest');
console.log('ingest ms', (performance.now() - t).toFixed(0));
for (let i = 0; i < 3; i++) { t = performance.now(); const r = e.load(); console.log('load', r, 'ms', (performance.now() - t).toFixed(0)); }
if (e.encode) {
  t = performance.now(); e.fit(); console.log('fit ms', (performance.now() - t).toFixed(0));
  for (let i = 0; i < 3; i++) { t = performance.now(); const n = e.encode(); console.log('encode bytes', n, 'ms', (performance.now() - t).toFixed(0)); }
  for (let i = 0; i < 3; i++) { t = performance.now(); const r = e.decode(); console.log('decode', r, 'ms', (performance.now() - t).toFixed(0)); }
}
