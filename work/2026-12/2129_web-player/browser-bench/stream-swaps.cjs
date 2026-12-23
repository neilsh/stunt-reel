// `?detail=stream` (#3158): plays a film script on the open models, seeks and pauses, and
// prints which window draws. Headless Chromium on SwiftShader:
//   NODE_PATH=$(npm root -g) node stream-swaps.cjs <player URL> <folder holding the .FLM>
const { chromium } = require("playwright");
const [url, folder] = process.argv.slice(2);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
(async () => {
  const b = await chromium.launch({ args: ["--enable-unsafe-webgpu","--use-angle=vulkan","--enable-features=Vulkan","--disable-vulkan-surface"] });
  const page = await b.newPage({ viewport: { width: 480, height: 400 } });
  const log = [];
  page.on("console", (m) => { if (m.type() === "error" || m.type() === "warning") log.push(m.text().slice(0, 300)); });
  page.on("pageerror", (e) => log.push("pageerror " + e.message));
  await page.goto(`${url}?detail=stream`);
  await page.waitForFunction(() => window.playerStats?.openOnPageAt && window.playerStats?.filmLoadedAt, null, { timeout: 300000 });
  await page.locator("#own-folder").setInputFiles(folder);
  await page.waitForFunction(() => document.body.dataset.loadedFilm?.startsWith("own:"), null, { timeout: 300000 });
  await page.selectOption("#look", "modern");
  const t0 = Date.now();
  const state = () => page.evaluate(() => ({ ...window.playerDetail.stats(), tick: +document.getElementById("seek").value, failed: window.playerStats.detailFailed ?? 0, heap: window.playerStats.pageHeapBytes }));
  let s = await state();
  console.log("windows", JSON.stringify(s.windows));
  let prev = "", lastLog = 0;
  const watch = async (secs, label) => {
    const end = Date.now() + secs * 1000;
    while (Date.now() < end) {
      s = await state();
      const key = `${s.installed}/${s.installs}/${s.failed}`;
      if (key !== prev || Date.now() - lastLog > 8000) { lastLog = Date.now(); console.log(label, ((Date.now() - t0) / 1000).toFixed(1), "tick", s.tick, "installed", s.installed, "installs", s.installs, "failed", s.failed, "winMB", (s.windowBytes/1e6).toFixed(0)); prev = key; }
      await sleep(250);
    }
  };
  const seek = (t) => page.evaluate((t) => { const e = document.getElementById("seek"); e.value = String(t); e.dispatchEvent(new Event("input")); }, t);
  await seek(1200); await watch(45, "seek1200");
  console.log("pause"); await page.click("#play"); await watch(10, "paused"); await seek(100); await watch(25, "paused-seek");
  console.log("resume"); await page.click("#play"); await seek(1700); await watch(40, "seek1700");
  console.log("heapMiB", await page.evaluate(() => window.playerStats.pageHeapBytes / 1048576));
  console.log(log.slice(0, 12).join("\n"));
  await b.close();
})().catch((e) => { console.error(e); process.exit(1); });
