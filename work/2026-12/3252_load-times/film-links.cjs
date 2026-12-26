// Opens the built player at the film addresses that end differently (#3255); exits 1 at the first
// that does not end as it should:
//   NODE_PATH=$(npm root -g) node film-links.cjs http://127.0.0.1:4322/stunt-reel/player/
// The site needs the kit under kit/v1/ and films/v1/ holding 747.FLM's .flm.gz.
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

const PLAYER = process.argv[2];
const FILM = "a9cb2f8e1cfbb782"; // 747.FLM
const args = ["--enable-unsafe-webgpu", "--use-angle=vulkan", "--enable-features=Vulkan", "--disable-vulkan-surface"];

(async () => {
  const browser = await chromium.launch({ args });
  const catalogue = await (await fetch(PLAYER)).text().then((html) => html.match(/data-catalogue-url="([^"]+)"/)[1]);
  const { films } = await (await fetch(new URL(catalogue, PLAYER))).json();
  const kit = films.find((film) => film.status === "kit" && film.name !== "CTRY.FLM");

  /** Every film loaded, the status line and the wasm requests of a first visit to `query`. */
  const visit = async (query, wanted, blocked) => {
    const context = await browser.newContext();
    const page = await context.newPage();
    let wasm = 0;
    page.on("request", (request) => /stunt_player_wasm_bg.*\.wasm$/.test(request.url()) && wasm++);
    page.on("pageerror", (error) => assert.fail(error.message));
    if (blocked) await page.route(blocked, (route) => route.fulfill({ status: 404, body: "" }));
    await page.addInitScript(() => {
      window.loads = [];
      new MutationObserver(() => window.loads.push(document.body?.dataset.loadedFilm)).observe(document, { subtree: true, attributeFilter: ["data-loaded-film"] });
    });
    await page.goto(PLAYER + query);
    const end = Date.now() + 40000;
    while ((await page.evaluate(() => document.body.dataset.loadedFilm)) !== wanted) {
      if (Date.now() > end) assert.fail(`${query}: ${JSON.stringify(await page.evaluate(() => [window.loads, document.getElementById("status")?.textContent]))}`);
      await page.waitForTimeout(50);
    }
    await page.waitForTimeout(500);
    const seen = await page.evaluate(() => ({ loads: [...new Set(window.loads)], status: document.getElementById("status").textContent }));
    await context.close();
    assert.equal(wasm, 1, `${query}: ${wasm} wasm downloads`);
    assert.deepEqual(seen.loads, [wanted], query);
    return seen.status;
  };
  const done = (what) => console.log(`ok: ${what}`);

  await visit("", "kit:CTRY");
  done("no film named plays the demo film");
  await visit(`?film=${FILM}`, `lib:${FILM}`);
  done("a film link plays its film, and no other before it");
  await visit(`?film=${kit.id}`, `kit:${kit.name.replace(/\.FLM$/i, "").toUpperCase()}`);
  done("a kit film's link plays it, and no other before it");
  assert.match(await visit("?film=nothing", "kit:CTRY"), /No film nothing/);
  done("an unknown film leaves the demo film, and says so");
  assert.match(await visit(`?film=${FILM}`, "kit:CTRY", `**/${FILM}*`), /747\.FLM/);
  done("a film that does not download leaves the demo film, and says so");
  assert.match(await visit(`?film=${FILM}`, "kit:CTRY", `**${catalogue}`), /film library/);
  done("a library that does not load leaves the demo film, and says so");

  // The library keeps loading after the player has failed, and must not replace its message.
  let page = await (await browser.newContext()).newPage();
  await page.route("**/kit/**", (route) => route.fulfill({ status: 404, body: "" }));
  await page.route(`**${catalogue}`, async (route) => {
    await page.waitForTimeout(3000);
    await route.continue();
  });
  const library = page.waitForResponse(`**${catalogue}`);
  await page.goto(`${PLAYER}?film=${FILM}`);
  await library;
  await page.waitForTimeout(1500);
  const failed = await page.evaluate(() => [document.getElementById("status").textContent, document.getElementById("films").hidden]);
  assert.match(failed[0], /could not start/);
  assert.equal(failed[1], true, "Films… is offered without a player");
  done("a player that cannot start keeps its message, and offers no library");

  page = await (await browser.newContext()).newPage();
  let fail;
  await page.route(`**/${FILM}*`, async (route) => {
    await new Promise((resolve) => (fail = resolve));
    await route.fulfill({ status: 404, body: "" });
  });
  await page.goto(`${PLAYER}?film=${FILM}`);
  await page.waitForFunction(() => !document.getElementById("film").disabled, null, { timeout: 40000 });
  await page.selectOption("#film", `kit:${kit.name.replace(/\.FLM$/i, "").toUpperCase()}`);
  await page.waitForFunction(() => document.body.dataset.loadedFilm, null, { timeout: 40000 });
  const loadedAt = await page.evaluate(() => window.playerStats.filmLoadedAt);
  while (!fail) await page.waitForTimeout(50);
  fail();
  await page.waitForFunction(() => document.getElementById("status").textContent.includes("747.FLM"), null, { timeout: 10000 });
  await page.waitForTimeout(1500);
  assert.equal(await page.evaluate(() => window.playerStats.filmLoadedAt), loadedAt, "the chosen film was loaded again");
  done("a film chosen while the linked one fails is not loaded again");
  await browser.close();
})().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
