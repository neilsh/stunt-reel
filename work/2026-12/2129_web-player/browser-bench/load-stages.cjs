// Times the film player's load stages (#2445) in headless Chromium on lavapipe: for each of N
// fresh browser contexts, a cold load and then a warm reload, reading window.playerStats once the
// open models are on the page, with the page's long tasks and the gaps in a 10 ms timer.
// Uses the cloud container's preinstalled Playwright (CommonJS, so NODE_PATH finds it):
//   NODE_PATH=$(npm root -g) node load-stages.cjs http://localhost:4322/stunt-reel/player/ 3 > out.json
const { chromium } = require("playwright");

const [url, runs = "3"] = process.argv.slice(2);
if (!url) throw new Error("usage: node load-stages.cjs <player URL> [runs]");
// The flags that give headless Chromium WebGPU on lavapipe in this container (journal, #2176).
const args = ["--enable-unsafe-webgpu", "--use-angle=vulkan", "--enable-features=Vulkan", "--disable-vulkan-surface"];

(async () => {
  const browser = await chromium.launch({ args });
  const result = { browser: browser.version(), runs: [] };
  const read = async (page, label) => {
    // Poll on a timer: Playwright's default polls on animation frames, which stall with the page.
    await page.waitForFunction(() => window.playerStats?.openOnPageAt && window.playerStats?.filmLoadedAt, null, { timeout: 120000, polling: 100 });
    result.runs.push({ label, ...(await page.evaluate(() => ({ ...window.playerStats, longTasks: window.__long, timerGaps: window.__gaps }))) });
  };
  for (let i = 0; i < Number(runs); i++) {
    const context = await browser.newContext();
    const page = await context.newPage();
    page.on("pageerror", (error) => console.error("pageerror:", error.message));
    await page.addInitScript(() => {
      window.__long = [];
      new PerformanceObserver((list) => {
        for (const e of list.getEntries()) window.__long.push([Math.round(e.startTime), Math.round(e.duration)]);
      }).observe({ type: "longtask", buffered: true });
      // A 10 ms timer that misses 100 ms or more shows the page's thread blocked, task or not.
      window.__gaps = [];
      let last = performance.now();
      setInterval(() => {
        const now = performance.now();
        if (now - last > 100) window.__gaps.push([Math.round(last), Math.round(now - last)]);
        last = now;
      }, 10);
    });
    await page.goto(url);
    await read(page, "cold");
    await page.reload();
    await read(page, "warm");
    await context.close();
  }
  console.log(JSON.stringify(result, null, 1));
  await browser.close();
})();
