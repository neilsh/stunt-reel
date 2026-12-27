// Stills of the web player's canvas at chosen ticks of a film, read in the frame's own callback.
//   node stills.cjs --url URL --film FILE.FLM --ticks 10,29 --out PREFIX
// Writes PREFIX-<tick>.png and prints tick, bytes and SHA-256.
const { chromium } = require("playwright");
const crypto = require("node:crypto");
const fs = require("node:fs");
const path = require("node:path");
const { parseArgs } = require("node:util");
const s = { type: "string" };
const { values: o } = parseArgs({ options: { url: s, film: s, ticks: s, out: s } });

// #3739's page script, which holds the page's frames until `__run` steps them, plus a canvas read.
const page_script = fs
  .readFileSync(path.join(__dirname, "../3739_modern-cpu-frame-prep/instrument.js"), "utf8")
  .replace("if (!P.on) return callback(now);", 'if (!P.on) { callback(now); P.png = document.getElementById("view").toDataURL(); return; }');

(async () => {
  const browser = await chromium.launch({ args: ["--force-device-scale-factor=1", "--enable-unsafe-webgpu", "--use-angle=vulkan", "--enable-features=Vulkan", "--disable-vulkan-surface", "--disable-backgrounding-occluded-windows", "--disable-renderer-backgrounding"] });
  const page = await (await browser.newContext({ viewport: { width: 520, height: 500 }, serviceWorkers: "block" })).newPage();
  await page.addInitScript({ content: page_script });
  await page.addInitScript(`addEventListener("DOMContentLoaded", () => { const s = document.createElement("style"); s.textContent = "#frame{width:320px!important;max-width:none!important}#view{width:320px!important;height:200px!important}"; document.head.append(s); })`);
  await page.goto(`${o.url}?look=modern&quality=standard&prof=cpu&paused=1`);
  await page.waitForFunction(() => document.body.dataset.loadedFilm && window.playerStats.openOnPageAt, null, { timeout: 240000, polling: 500 });
  const before = await page.evaluate(() => document.body.dataset.loadedFilm);
  await page.evaluate(([name, b64]) => {
    const data = new DataTransfer();
    data.items.add(new File([Uint8Array.from(atob(b64), (c) => c.charCodeAt(0))], name));
    document.getElementById("stage").dispatchEvent(new DragEvent("drop", { dataTransfer: data, bubbles: true, cancelable: true }));
  }, [path.basename(o.film), fs.readFileSync(o.film).toString("base64")]);
  await page.waitForFunction((was) => document.body.dataset.loadedFilm !== was, before, { timeout: 240000, polling: 500 });
  await page.evaluate(() => { const p = document.getElementById("play"); if (p.textContent === "Pause") p.click(); window.__prof.gate = true; });
  await page.waitForTimeout(200);
  const run = (tick) => page.evaluate((t) => window.__run([t], true), tick);
  const ticks = o.ticks.split(",").map(Number);
  for (const tick of ticks) await run(tick); // warm-up
  for (const tick of ticks) {
    await run(tick);
    await run(tick);
    const png = Buffer.from((await page.evaluate(() => window.__prof.png)).split(",")[1], "base64");
    fs.writeFileSync(`${o.out}-${tick}.png`, png);
    console.log(tick, png.length, crypto.createHash("sha256").update(png).digest("hex"));
  }
  await browser.close();
})();
