// Drives the built player through the loads that end differently and checks the loading screen is
// gone at the end of each, with the right status line (#3406); exits 1 at the first that does not:
//   NODE_PATH=$(npm root -g) node loading-screen.cjs http://127.0.0.1:4322/stunt-reel/player/ [shots]
// The site needs the kit under kit/v1/ and films/v1/ holding ACCIDENT.FLM's and 747.FLM's .flm.gz.
// With a second argument, screenshots of the screen go there.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { chromium } = require("playwright");

const [PLAYER, SHOTS] = process.argv.slice(2);
const LONG = "2786ba7de2e16ac8"; // ACCIDENT.FLM
const SHORT = "a9cb2f8e1cfbb782"; // 747.FLM
const args = ["--enable-unsafe-webgpu", "--use-angle=vulkan", "--enable-features=Vulkan", "--disable-vulkan-surface"];
const WAIT = 90_000;

(async () => {
  const browser = await chromium.launch({ args });
  if (SHOTS) fs.mkdirSync(SHOTS, { recursive: true });
  const done = (what) => console.log(`ok: ${what}`);

  /** A page that records every state the panel goes through. */
  const open = async (context) => {
    const page = await context.newPage();
    page.setDefaultTimeout(WAIT); // a software renderer can hold the page's thread for a long while
    page.on("pageerror", (error) => assert.fail(error.message));
    await page.addInitScript(() => {
      window.panels = [];
      const read = () => {
        const box = document.getElementById("loading");
        if (!box || box.hidden) return;
        const steps = [...box.querySelectorAll("li")].map((li) => [li.className, ...[...li.children].map((s) => s.textContent)]);
        window.panels.push({ title: box.querySelector("h2").textContent, facts: box.querySelector("p").textContent, steps });
      };
      new MutationObserver(read).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ["hidden"] });
    });
    return page;
  };
  const fresh = (options) => browser.newContext({ serviceWorkers: "block", ...options });

  const state = (page) =>
    page.evaluate(() => ({
      hidden: document.getElementById("loading").hidden,
      film: document.body.dataset.loadedFilm,
      status: document.getElementById("status").textContent,
      time: document.getElementById("time").textContent,
      panels: window.panels,
    }));
  const until = async (page, what, test) => {
    const end = Date.now() + WAIT;
    for (;;) {
      const seen = await state(page);
      if (test(seen)) return seen;
      if (Date.now() > end) assert.fail(`${what}: ${JSON.stringify({ ...seen, panels: seen.panels.slice(-2) })}`);
      await page.waitForTimeout(50);
    }
  };
  const loaded = (page, film) => until(page, `waiting for ${film}`, (s) => s.film === film && s.hidden);
  const titles = (seen) => [...new Set(seen.panels.map((p) => p.title))];
  /** The last state each step was shown in. */
  const steps = (seen) => Object.fromEntries(seen.panels.flatMap((p) => p.steps).map(([cls, label, detail]) => [label, [cls, detail]]));
  /** Whether the clock moves. A software renderer draws few frames a second, so a film that
   *  should play gets `WAIT` to show it, and one that should stand still a few seconds. */
  const moving = async (page, expected = true) => {
    const before = (await state(page)).time;
    const end = Date.now() + (expected ? WAIT : 4000);
    while (Date.now() < end) {
      if ((await state(page)).time !== before) return true;
      await page.waitForTimeout(100);
    }
    return false;
  };
  const choose = (page, id) =>
    page.evaluate((id) => {
      document.getElementById("films").click();
      const search = document.getElementById("library-search");
      search.value = id === "a9cb2f8e1cfbb782" ? "747" : "ACCIDENT";
      search.dispatchEvent(new Event("input"));
      document.querySelector(`tr[data-id="${id}"]`).click();
    }, id);

  // First visit, then a visit with the models and the film kept.
  let context = await fresh({ viewport: { width: 900, height: 700 } });
  let page = await open(context);
  await page.goto(`${PLAYER}?film=${LONG}`);
  if (SHOTS) {
    await page.waitForFunction(() => document.querySelector("#loading li.done"), null, { timeout: WAIT });
    await page.screenshot({ path: `${SHOTS}/first-visit.png` });
  }
  let seen = await loaded(page, `lib:${LONG}`);
  assert.match(seen.status, /loaded in \d+ ms/);
  assert.match(titles(seen).at(-1), /ACCIDENT/);
  assert.match(seen.panels.at(-1).facts, /props/);
  assert.match(steps(seen)["Open models"][1], /fitted/);
  assert.equal(steps(seen)["Island and film"][0], "done");
  done("a first visit names the film and ticks off its steps");

  await page.goto(`${PLAYER}?film=${LONG}`);
  seen = await loaded(page, `lib:${LONG}`);
  assert.equal(steps(seen)["Open models"][1], "kept from your last visit");
  assert.equal(steps(seen)["Film script"][1], "kept in this browser");
  done("a kept visit says what it kept");

  await choose(page, SHORT);
  seen = await loaded(page, `lib:${SHORT}`);
  assert.match(titles(seen).at(-1), /747/);
  assert.match(seen.status, /747/);
  assert.equal(await moving(page), true);
  done("a short film chosen from the library ends with its own title, playing");

  await page.click("#play");
  await page.selectOption("#film", "kit:INTRO");
  seen = await loaded(page, "kit:INTRO");
  assert.equal(seen.panels.at(-1).facts.includes("747"), false);
  assert.equal(await page.textContent("#play"), "Play");
  assert.equal(await moving(page, false), false);
  done("a film loaded while paused stays paused");

  await page.selectOption("#look", "modern");
  seen = await until(page, "the look switch", (s) => /Modern look in/.test(s.status) && s.hidden);
  assert.ok(titles(seen).includes("Modern look"));
  done("a look switched while paused loses its panel");

  await page.evaluate(() => {
    const data = new DataTransfer();
    data.items.add(new File([new Uint8Array([1, 2, 3, 4])], "BAD.FLM"));
    document.getElementById("stage").dispatchEvent(new DragEvent("drop", { dataTransfer: data, bubbles: true, cancelable: true }));
  });
  await until(page, "the bad file", (s) => /Could not load/.test(s.status) && s.hidden);
  done("a file that is not a film leaves no panel");
  await context.close();

  // The old film is held while another downloads under the panel, and goes on if that fails.
  context = await fresh({ viewport: { width: 900, height: 700 } });
  page = await open(context);
  let release;
  await page.route(`**/${LONG}*`, async (route) => {
    await new Promise((resolve) => (release = resolve));
    await route.fulfill({ status: 404, body: "" });
  });
  await page.goto(PLAYER);
  await loaded(page, "kit:CTRY");
  await page.waitForFunction(() => !document.getElementById("films").hidden);
  await choose(page, LONG);
  await until(page, "the download's panel", (s) => !s.hidden);
  assert.equal(await moving(page, false), false, "the old film plays on unseen");
  assert.equal(await page.textContent("#play"), "Pause");
  const flying = () => page.getAttribute("#fly", "aria-pressed");
  await page.keyboard.press("t");
  assert.equal(await flying(), "false", "the held film's plane was taken");
  release();
  await until(page, "the failed download", (s) => s.hidden && /ACCIDENT/.test(s.status));
  assert.equal(await moving(page), true);
  done("a download that fails takes its panel away, and the old film goes on");
  await page.keyboard.press("t");
  assert.equal(await flying(), "true", `no flight: ${(await state(page)).status}`);
  done("the old film's plane can be flown once its panel is gone, and not before");
  await context.close();

  // A film chosen from the menu while another downloads takes the panel over.
  context = await fresh();
  page = await open(context);
  release = undefined;
  await page.route(`**/${LONG}*`, async (route) => {
    await new Promise((resolve) => (release = resolve));
    await route.continue();
  });
  await page.goto(PLAYER);
  await loaded(page, "kit:CTRY");
  await page.waitForFunction(() => !document.getElementById("films").hidden);
  await choose(page, LONG);
  await until(page, "the download's panel", (s) => !s.hidden);
  await page.selectOption("#film", "kit:INTRO");
  seen = await loaded(page, "kit:INTRO");
  assert.match(titles(seen).at(-1), /INTRO/);
  while (!release) await page.waitForTimeout(50);
  release();
  await page.waitForTimeout(2000);
  assert.deepEqual([(await state(page)).hidden, (await state(page)).film], [true, "kit:INTRO"]);
  done("a film chosen while another downloads takes its panel, and the late one stays away");
  await context.close();

  // Waits for the models: dropped by going back to the film's own shapes, resumed or not by a
  // library film's download, and kept up through the second fit the posed people take.
  const held = async (pattern) => {
    let open;
    const opened = new Promise((resolve) => (open = resolve));
    await context.route(pattern, async (route) => {
      await opened;
      await route.continue();
    });
    return open;
  };
  const waiting = async (page) => {
    await page.goto(PLAYER);
    await loaded(page, "kit:CTRY");
    await page.selectOption("#shapes", "open");
    await page.selectOption("#film", "kit:INTRO");
    await until(page, "a film waiting for the models", (s) => !s.hidden);
  };

  context = await fresh();
  page = await open(context);
  let models = await held("**/open/*.zip");
  await waiting(page);
  await page.selectOption("#film", "kit:CTRY");
  await until(page, "the wait's panel", (s) => !s.hidden);
  await page.selectOption("#shapes", "own");
  await until(page, "the dropped wait", (s) => s.hidden);
  assert.equal(await moving(page), true);
  models();
  done("going back to the film's own shapes drops the wait and its panel");
  await context.close();

  context = await fresh();
  page = await open(context);
  models = await held("**/open/*.zip");
  let fail;
  await page.route(`**/${LONG}*`, async (route) => {
    await new Promise((resolve) => (fail = resolve));
    await route.fulfill({ status: 404, body: "" });
  });
  await waiting(page);
  await page.waitForFunction(() => !document.getElementById("films").hidden);
  await choose(page, LONG);
  models();
  await page.waitForFunction(() => window.playerStats.openOnPageAt, null, { timeout: WAIT });
  await page.waitForTimeout(1500);
  seen = await state(page);
  assert.deepEqual([seen.hidden, seen.film], [false, "kit:CTRY"], "the waiting film started under the download");
  assert.match(seen.panels.at(-1).title, /ACCIDENT/);
  while (!fail) await page.waitForTimeout(50);
  fail();
  seen = await loaded(page, "kit:INTRO");
  assert.match(seen.status, /ACCIDENT/);
  done("a waiting film holds back while a later one downloads, and plays if that fails");
  await context.close();

  context = await fresh();
  page = await open(context);
  models = await held("**/open/*.zip");
  await page.route(`**/${LONG}*`, (route) => route.fulfill({ status: 404, body: "" }));
  await page.goto(PLAYER);
  await loaded(page, "kit:CTRY");
  await page.selectOption("#shapes", "open"); // the film plays on while this waits
  await page.waitForFunction(() => !document.getElementById("films").hidden);
  await choose(page, LONG);
  await until(page, "the failed download", (s) => s.hidden && /ACCIDENT/.test(s.status));
  await page.waitForTimeout(1500);
  assert.equal((await state(page)).hidden, true, "a panel came back over the playing film");
  assert.equal(await moving(page), true);
  models();
  done("a download that fails leaves a film with only a Shapes change waiting to play on");
  await context.close();

  context = await fresh();
  page = await open(context);
  models = await held("**/open/*.zip");
  fail = undefined;
  await page.route(`**/${LONG}*`, async (route) => {
    await new Promise((resolve) => (fail = resolve));
    await route.fulfill({ status: 404, body: "" });
  });
  await page.goto(PLAYER);
  await loaded(page, "kit:CTRY");
  await page.selectOption("#shapes", "open");
  await page.waitForFunction(() => !document.getElementById("films").hidden);
  await choose(page, LONG);
  models();
  await page.waitForFunction(() => window.playerStats.openOnPageAt, null, { timeout: WAIT });
  await page.selectOption("#shapes", "own"); // the wait the landed models were due to end
  const loads = await page.evaluate(() => window.playerStats.filmLoadedAt);
  while (!fail) await page.waitForTimeout(50);
  fail();
  await until(page, "the failed download", (s) => s.hidden && /ACCIDENT/.test(s.status));
  await page.waitForTimeout(1500);
  assert.equal(await page.evaluate(() => window.playerStats.filmLoadedAt), loads, "the playing film was loaded again");
  done("a Shapes wait dropped under a download leaves the film playing when that fails");
  await context.close();

  context = await fresh();
  page = await open(context);
  models = await held("**/open/*.zip");
  fail = undefined;
  await page.route(`**/${LONG}*`, async (route) => {
    await new Promise((resolve) => (fail = resolve));
    await route.fulfill({ status: 404, body: "" });
  });
  await waiting(page);
  await page.waitForFunction(() => !document.getElementById("films").hidden);
  await choose(page, LONG);
  await page.selectOption("#shapes", "own");
  await page.waitForTimeout(1500);
  seen = await state(page);
  assert.deepEqual([seen.hidden, seen.film], [false, "kit:CTRY"], "the waiting film started under the download");
  assert.match(seen.panels.at(-1).title, /ACCIDENT/);
  while (!fail) await page.waitForTimeout(50);
  fail();
  seen = await loaded(page, "kit:INTRO");
  assert.match(seen.status, /ACCIDENT/);
  models();
  done("a Shapes change under a download waits for it, and its film loads if that fails");
  await context.close();

  context = await fresh();
  page = await open(context);
  const people = await held("**/open/open-people*");
  await page.goto(PLAYER);
  await loaded(page, "kit:CTRY");
  // The first fit has landed, so the posed people take a second one.
  await page.waitForFunction(() => window.playerStats.openOnPageAt && !document.getElementById("films").hidden, null, { timeout: WAIT });
  await choose(page, LONG);
  await page.waitForTimeout(2000);
  seen = await state(page);
  assert.equal(seen.hidden, false);
  assert.equal(steps(seen)["Open models"][0], "running");
  people();
  seen = await loaded(page, `lib:${LONG}`);
  assert.equal(steps(seen)["Open models"][0], "done");
  done("the posed-people wait keeps the open models running until the second fit lands");
  await context.close();

  // A switch during a ?film= download that then fails.
  context = await fresh();
  page = await open(context);
  release = undefined;
  await page.route(`**/${LONG}*`, async (route) => {
    await new Promise((resolve) => (release = resolve));
    await route.fulfill({ status: 404, body: "" });
  });
  await page.goto(`${PLAYER}?film=${LONG}`);
  await page.waitForFunction(() => !document.getElementById("look").disabled, null, { timeout: WAIT });
  await page.selectOption("#look", "modern");
  while (!release) await page.waitForTimeout(50);
  release();
  seen = await loaded(page, "kit:CTRY");
  assert.match(seen.status, /ACCIDENT/);
  assert.equal(await page.inputValue("#look"), "modern");
  done("a switch during a linked film's download, which fails, ends on the demo film");
  await context.close();

  context = await fresh();
  page = await open(context);
  await page.route("**/open/*.zip", (route) => route.fulfill({ status: 404, body: "" }));
  await page.goto(`${PLAYER}?film=${LONG}`);
  await until(page, "the open models failing", (s) => s.hidden && /open models could not load/.test(s.status));
  done("open models that fail take the panel away");
  await context.close();

  context = await fresh();
  page = await open(context);
  await page.route("**/kit/**", (route) => route.fulfill({ status: 404, body: "" }));
  await page.goto(`${PLAYER}?film=${LONG}`);
  await until(page, "the kit failing", (s) => /could not start/.test(s.status));
  await page.waitForTimeout(3000); // the library carries on, and must not put a panel back
  assert.equal((await state(page)).hidden, true);
  done("a player that cannot start leaves no panel");
  await context.close();

  // How the screen fits a narrow window and a short fullscreen one.
  if (SHOTS) {
    for (const [name, viewport, fill] of [["phone", { width: 390, height: 780 }, false], ["sideways", { width: 844, height: 390 }, true]]) {
      context = await fresh({ viewport });
      page = await open(context);
      let go;
      await page.route(`**/${LONG}*`, async (route) => {
        await new Promise((resolve) => (go = resolve));
        await route.continue();
      });
      await page.goto(PLAYER);
      await loaded(page, "kit:CTRY");
      await page.waitForFunction(() => !document.getElementById("films").hidden);
      if (fill) await page.evaluate(() => document.getElementById("player").classList.add("fill"));
      await choose(page, LONG);
      await page.waitForTimeout(800);
      await page.screenshot({ path: `${SHOTS}/${name}.png` });
      go();
      await loaded(page, `lib:${LONG}`);
      await context.close();
    }
  }
  await browser.close();
})().catch((error) => {
  console.error(error.message);
  process.exit(1);
});
