// The wasm render time of one song in a fresh worker, and its output against native
// `music-wav`. Usage, after `mise run wasm-player`, with DIR holding `vdata.bin`, and for each
// NAME given `NAME.chunk` (the song's chunk) and `NAME.wav` (`music-wav --volume 81` of it):
//   NODE_PATH=$(npm root -g) node work/2026-12/2920_song-playback/render-time.cjs DIR NAME...
const { chromium } = require("playwright");
const fs = require("fs");
const path = require("path");
const [dir, ...names] = [path.resolve(process.argv[2]), ...process.argv.slice(3)];
const wasm = path.resolve("site/src/wasm/player");

(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage();
  await page.route("**/probe/**", (route) => {
    const name = route.request().url().split("/probe/")[1];
    const file = fs.existsSync(`${dir}/${name}`) ? `${dir}/${name}` : `${wasm}/${name}`;
    const type = name.endsWith(".js") ? "text/javascript" : name.endsWith(".wasm") ? "application/wasm" : name.endsWith(".html") ? "text/html" : "application/octet-stream";
    route.fulfill({ contentType: type, body: name.endsWith(".html") ? "<p>probe</p>" : fs.readFileSync(file) });
  });
  await page.goto("http://localhost/probe/x.html");
  console.log("song,chromium,seconds,samples,native_samples,over_one_step,ms_first,ms_later");
  for (const name of names) {
    const out = await page.evaluate(async (name) => {
      const src = `import init, { render_film_song } from "${location.origin}/probe/stunt_player_wasm.js";
        const bytes = async (n) => new Uint8Array(await (await fetch("${location.origin}/probe/" + n)).arrayBuffer());
        await init({ module_or_path: "${location.origin}/probe/stunt_player_wasm_bg.wasm" });
        const song = await bytes("${name}.chunk"), bank = await bytes("vdata.bin");
        const ms = []; let pcm;
        for (let i = 0; i < 6; i++) { const t = performance.now(); pcm = render_film_song(song, bank, 81, 48000); ms.push(performance.now() - t); }
        postMessage({ ms, pcm }, [pcm.buffer]);`;
      const worker = new Worker(URL.createObjectURL(new Blob([src], { type: "text/javascript" })), { type: "module" });
      const data = await new Promise((resolve, reject) => { worker.onmessage = (e) => resolve(e.data); worker.onerror = (e) => reject(e.message); });
      return { ms: data.ms, i16: Array.from(data.pcm, (v) => Math.round(v * 32768)) };
    }, name);
    const native = fs.readFileSync(`${dir}/${name}.wav`).subarray(44);
    let differ = 0;
    for (let i = 0; i < native.length / 2; i++) {
      if (Math.abs(native.readInt16LE(i * 2) - Math.max(-32768, Math.min(32767, out.i16[i]))) > 1) differ++;
    }
    const later = out.ms.slice(1).sort((a, b) => a - b)[2];
    console.log([name, browser.version(), (out.i16.length / 48000).toFixed(2), out.i16.length, native.length / 2, differ, out.ms[0].toFixed(0), later.toFixed(0)].join(","));
  }
  await browser.close();
})();
