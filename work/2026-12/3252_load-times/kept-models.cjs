// Drives the built player through the cases a kept fit can meet (#3254); exits 1 at the first
// that does not end as it should:
//   NODE_PATH=$(npm root -g) node kept-models.cjs http://127.0.0.1:4322/stunt-reel/player/
// The site needs the kit under kit/v1/ and films/v1/ holding the two films' .flm.gz.
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

const PLAYER = process.argv[2];
const PLAIN = "a9cb2f8e1cfbb782"; // 747.FLM names no posed person
const PEOPLE = "2786ba7de2e16ac8"; // ACCIDENT.FLM does
const args = ["--enable-unsafe-webgpu", "--use-angle=vulkan", "--enable-features=Vulkan", "--disable-vulkan-surface"];

(async () => {
  const browser = await chromium.launch({ args });
  const page = await (await browser.newContext()).newPage();
  let refits = 0;
  page.on("console", (message) => message.text().includes("do not decode") && refits++);
  page.on("pageerror", (error) => assert.fail(error.message));

  /** Waits until `read`, run in the page, gives what `want` accepts. */
  const until = async (what, read, want, ms = 40000) => {
    const end = Date.now() + ms;
    for (;;) {
      const got = await page.evaluate(read);
      if (want(got)) return got;
      if (Date.now() > end) assert.fail(`${what}: still ${JSON.stringify(got)}`);
      await page.waitForTimeout(50);
    }
  };
  /** The zips and order each kept entry names. */
  const entries = async () => {
    const keys = await (await caches.open("stunt-reel-fitted-v1")).keys();
    return keys.map(({ url }) => ({ zips: new URL(url).searchParams.get("zips").split(",").length, order: new URL(url).searchParams.get("order") }));
  };
  const kept = (zips, ordered = false) =>
    until(`an entry of ${zips} zips`, entries, (all) => all.length === 1 && all[0].zips === zips && (all[0].order !== "") === ordered);
  const film = (id) => until(`film ${id}`, () => document.body.dataset.loadedFilm, (loaded) => loaded === `lib:${id}`);
  const visit = async (id) => {
    refits = 0;
    await page.goto(id ? `${PLAYER}?film=${id}` : PLAYER);
    if (id) await film(id);
    await until("open models", () => window.playerStats.openOnPageAt, Boolean);
    return page.evaluate(() => ({ read: "modelsReadAt" in window.playerStats, fitted: "openFitMs" in window.playerStats || "lazyFitMs" in window.playerStats }));
  };
  const damage = () =>
    page.evaluate(async () => {
      const cache = await caches.open("stunt-reel-fitted-v1");
      const [key] = await cache.keys();
      await cache.put(key, new Response(new Uint8Array([255, 255, 255, 255])));
    });
  const reorder = () => page.evaluate(() => document.querySelector("#pack-list button[aria-label$='down']").click());
  const done = (what) => console.log(`ok: ${what}`);

  assert.deepEqual(await visit(), { read: false, fitted: true });
  await kept(1);
  done("a first visit fits, and keeps the models");

  assert.deepEqual(await visit(PLAIN), { read: true, fitted: false });
  done("a return visit reads them");

  await damage();
  assert.deepEqual(await visit(PLAIN), { read: true, fitted: true });
  await kept(1);
  assert.equal(refits, 1);
  done("a damaged entry is fitted again");

  await damage();
  await page.addInitScript(() => {
    if (sessionStorage.refuse) CacheStorage.prototype.delete = () => Promise.reject(new Error("refused"));
  });
  await page.evaluate(() => (sessionStorage.refuse = "1"));
  assert.deepEqual(await visit(PLAIN), { read: true, fitted: true });
  await page.waitForTimeout(1500);
  assert.equal(refits, 1);
  await page.evaluate(() => sessionStorage.removeItem("refuse"));
  done("a damaged entry the store will not delete is fitted again once");

  await visit(PEOPLE);
  await kept(2);
  done("a film with posed people adds them to the entry");

  assert.deepEqual(await visit(PLAIN), { read: true, fitted: false });
  done("a film without them reads that entry");

  // The entry holds the people zip, which this page has not asked for, and the new order's fit
  // starts without it; a film that needs it is picked before that fit lands.
  await reorder();
  await page.evaluate((id) => {
    document.getElementById("films").click();
    // The search box looks through every collection.
    const search = document.getElementById("library-search");
    search.value = "ACCIDENT";
    search.dispatchEvent(new Event("input"));
    document.querySelector(`#library tr[data-id="${id}"]`).click();
  }, PEOPLE);
  await film(PEOPLE);
  await kept(4, true);
  done("a film with posed people picked during a refit for a new pack order gets them");

  assert.deepEqual(await visit(PEOPLE), { read: true, fitted: false });
  assert.equal(refits, 0);
  done("the new order's models are read on the next visit");
  await browser.close();
})().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
