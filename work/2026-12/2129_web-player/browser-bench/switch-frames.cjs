// #3158: switches Modern, Classic, Modern under ?detail=dev, times each, and saves the canvas at
// ticks 100, 1500 and 4000 after each, so two builds compare by file.
//   NODE_PATH=$(npm root -g) node switch-frames.cjs <player URL> <film.FLM> <out prefix>
const { chromium } = require("playwright");
const fs = require("node:fs"), os = require("node:os"), path = require("node:path");
const [url, flm, out] = process.argv.slice(2);
const args = ["--enable-unsafe-webgpu", "--use-angle=vulkan", "--enable-features=Vulkan", "--disable-vulkan-surface"];
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "eq-"));
  fs.copyFileSync(flm, path.join(dir, path.basename(flm)));
  const browser = await chromium.launch({ args });
  const page = await (await browser.newContext({ viewport: { width: 1280, height: 800 } })).newPage();
  page.on("pageerror", (e) => console.error("pageerror:", e.message));
  page.on("console", (m) => m.type() === "error" && console.error("console:", m.text().slice(0, 200)));
  await page.addInitScript(() => {
    const raf = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = (cb) => raf((t) => { cb(t); if (window.__want) { const d = window.__want; window.__want = null; d(document.getElementById("view").toDataURL("image/png")); } });
  });
  await page.goto(url + "?detail=dev");
  await page.waitForFunction(() => window.playerStats?.openOnPageAt && window.playerStats?.filmLoadedAt, null, { timeout: 300000, polling: 100 });
  await page.locator("#own-folder").setInputFiles(dir);
  await page.waitForFunction(() => document.body.dataset.loadedFilm?.startsWith("own:") && window.playerStats.firstMovingFrameAt, null, { timeout: 300000, polling: 100 });
  await sleep(3000);
  await page.evaluate(() => document.getElementById("play").click());
  const result = {};
  for (const [n, look] of ["modern", "classic", "modern"].entries()) {
    result[`${n}-${look}`] = await page.evaluate((look) => {
      const s = document.getElementById("look"); s.value = look; const t = performance.now(); s.dispatchEvent(new Event("change"));
      return Math.round(performance.now() - t);
    }, look);
    for (const tick of [100, 1500, 4000]) {
      const png = await page.evaluate((tick) => new Promise((done) => { const bar = document.getElementById("seek"); bar.value = String(tick); bar.dispatchEvent(new Event("input")); requestAnimationFrame(() => requestAnimationFrame(() => (window.__want = done))); }), tick);
      fs.writeFileSync(`${out}-${n}-${look}-${tick}.png`, Buffer.from(png.split(",")[1], "base64"));
    }
  }
  console.log(JSON.stringify(result));
  await browser.close(); fs.rmSync(dir, { recursive: true });
})();
