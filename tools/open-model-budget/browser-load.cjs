// Times the film player's open-model load in headless Chromium on lavapipe (#2510, D2): for each
// film, a fresh browser context opens the player (the kit's default film, or `?film=<id>` from
// the library) and reads window.playerStats once the open models are on the page and that film
// has loaded. Prints one JSON object: the browser's version and each film's figures.
//   NODE_PATH=<dir holding playwright> node browser-load.cjs <player URL> [<name>=<library id> ...]
const { chromium } = require("playwright");

const [url, ...named] = process.argv.slice(2);
if (!url) throw new Error("usage: node browser-load.cjs <player URL> [name=library id ...]");
// The flags that give headless Chromium WebGPU on lavapipe (web player journal, #2176).
const args = ["--enable-unsafe-webgpu", "--use-angle=vulkan", "--enable-features=Vulkan", "--disable-vulkan-surface"];
// The figures kept, all from window.playerStats (site/src/player/main.ts).
const FIGURES = ["openZipBytes", "openFitMs", "openReadyMs", "lazyZipBytes", "lazyFitMs", "lazyReadyMs", "workerHeapBytes", "filmLoadMs", "filmLoadedAt", "pageHeapBytes"];

(async () => {
  const browser = await chromium.launch({ args });
  const result = { browser: browser.version(), films: {} };
  for (const [name, id] of [["", ""], ...named.map((n) => n.split("="))]) {
    const context = await browser.newContext();
    const page = await context.newPage();
    page.on("pageerror", (error) => console.error("pageerror:", error.message));
    const target = id ? `${url}?film=${id}` : url;
    await page.goto(target);
    // Poll on a timer: Playwright's default polls on animation frames, which stall with the page.
    const wanted = id ? `lib:${id}` : null;
    const loaded = await page.waitForFunction(
      (want) => {
        const film = document.body.dataset.loadedFilm;
        const ready = window.playerStats?.openOnPageAt && film && (!want || film === want);
        return ready ? film : null;
      },
      wanted,
      { timeout: 180000, polling: 100 },
    );
    const film = await loaded.jsonValue();
    const stats = await page.evaluate(() => ({ ...window.playerStats }));
    result.films[name || film] = Object.fromEntries(FIGURES.filter((k) => k in stats).map((k) => [k, Math.round(stats[k])]));
    await context.close();
  }
  console.log(JSON.stringify(result, null, 1));
  await browser.close();
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
