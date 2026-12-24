// Times the first moving frame of two builds of the player, interleaved (#3406):
//   NODE_PATH=$(npm root -g) node first-frame.cjs <player url> <other player url> [loads]
// Prints one CSV row per load: build, film, filmLoadedAt, filmLoadMs, firstMovingFrameAt (ms).
// Each build's site needs the kit and ACCIDENT.FLM's and 747.FLM's films/v1/ scripts. A first load
// of each, not timed, fills the caches.
const { chromium } = require("playwright");

const [MAIN, BRANCH, LOADS = "5"] = process.argv.slice(2);
const FILMS = { "747": "a9cb2f8e1cfbb782", ACCIDENT: "2786ba7de2e16ac8" };
const args = ["--enable-unsafe-webgpu", "--use-angle=vulkan", "--enable-features=Vulkan", "--disable-vulkan-surface"];

(async () => {
  const browser = await chromium.launch({ args });
  const builds = [];
  for (const [name, url] of [["main", MAIN], ["branch", BRANCH]]) {
    const context = await browser.newContext({ serviceWorkers: "block", viewport: { width: 900, height: 700 } });
    builds.push({ name, url, context });
  }
  const load = async ({ context, url }, id) => {
    const page = await context.newPage();
    await page.goto(`${url}?film=${id}`);
    await page.waitForFunction(() => window.playerStats?.firstMovingFrameAt, null, { timeout: 90_000 });
    const stats = await page.evaluate(() => window.playerStats);
    await page.close();
    return stats;
  };
  for (const build of builds) for (const id of Object.values(FILMS)) await load(build, id);
  console.log("build,film,filmLoadedAt,filmLoadMs,firstMovingFrameAt");
  for (let i = 0; i < Number(LOADS); i++) {
    for (const [film, id] of Object.entries(FILMS)) {
      for (const build of i % 2 ? [...builds].reverse() : builds) {
        const s = await load(build, id);
        console.log([build.name, film, s.filmLoadedAt, s.filmLoadMs, s.firstMovingFrameAt].map((v) => (typeof v === "number" ? Math.round(v) : v)).join(","));
      }
    }
  }
  await browser.close();
})();
