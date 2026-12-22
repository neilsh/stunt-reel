// What the page's limiter does to the film mixes `mix_probe.rs` wrote, in Chromium's
// OfflineAudioContext. Usage, from the repository root, with DIR holding the .fx and .mu files:
//   (cd site && bun build src/player/music.ts --outfile DIR/music.js --format esm)
//   NODE_PATH=$(npm root -g) node work/2026-12/2920_song-playback/limit.cjs DIR
const { chromium } = require("playwright");
const fs = require("fs");
const dir = require("path").resolve(process.argv[2]);

(async () => {
  const browser = await chromium.launch();
  console.log("chromium", browser.version());
  const page = await browser.newPage();
  await page.route("**/probe/**", (route) => {
    const name = route.request().url().split("/probe/")[1];
    const type = name.endsWith(".js") ? "text/javascript" : name.endsWith(".html") ? "text/html" : "application/octet-stream";
    route.fulfill({ contentType: type, body: name.endsWith(".html") ? "<p>probe</p>" : fs.readFileSync(`${dir}/${name}`) });
  });
  await page.goto("http://localhost/probe/x.html");
  for (const film of ["FARMWAR", "AIRSHOW", "DRUGLORD", "JOYRIDE"]) {
    const out = await page.evaluate(async (film) => {
      const { limiter } = await import("/probe/music.js");
      const read = async (e) => new Float32Array(await (await fetch(`/probe/${film}.${e}`)).arrayBuffer());
      const [fx, mu] = [await read("fx"), await read("mu")];
      const run = async (parts, limited) => {
        const context = new OfflineAudioContext(1, fx.length, 48000);
        const master = context.createGain();
        master.connect(limited ? limiter(context, context.destination) : context.destination);
        for (const data of parts) {
          const buffer = context.createBuffer(1, data.length, 48000);
          buffer.copyToChannel(data, 0);
          const source = context.createBufferSource();
          source.buffer = buffer;
          source.connect(master);
          source.start();
        }
        return (await context.startRendering()).getChannelData(0);
      };
      const rms = (d, a, b) => {
        const s = d.subarray(a * 48000, b * 48000);
        let m = 0; for (const v of s) m += v; m /= s.length;
        let q = 0; for (const v of s) q += (v - m) ** 2; return Math.sqrt(q / s.length);
      };
      const peak = (d) => d.reduce((m, v) => Math.max(m, Math.abs(v)), 0);
      const over = (d) => d.reduce((n, v) => n + (Math.abs(v) > 1), 0);
      const db = (v) => (20 * Math.log10(v)).toFixed(2);
      const energy = (d) => d.reduce((e, v) => e + v * v, 0);
      const plain = await run([fx, mu], false), held = await run([fx, mu], true);
      const effects = await run([fx], false), effectsHeld = await run([fx], true);
      const r = {
        peak: [peak(plain).toFixed(3), peak(held).toFixed(3)],
        over: [over(plain), over(held)],
        filmChangeDb: db(Math.sqrt(energy(held) / energy(plain))),
        effectsOnlyChangeDb: db(Math.sqrt(energy(effectsHeld) / energy(effects))),
      };
      if (film === "FARMWAR") {
        r.effectWindowDb = [db(rms(plain, 2.8, 6.7)), db(rms(held, 2.8, 6.7))];
        r.musicWindowDb = [db(rms(plain, 6.9, 9.8)), db(rms(held, 6.9, 9.8))];
      }
      return r;
    }, film);
    console.log(film, "[without, with the limiter]", JSON.stringify(out));
  }
  await browser.close();
})();
