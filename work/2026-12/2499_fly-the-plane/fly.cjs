// The browser checks of flying a film's plane (#2499 PR 3), in headless Chromium on a software
// GPU. The page's clock and animation frames are stepped by hand, so a flight is the same
// whatever the rasteriser's speed and two players at one tick can be compared pixel by pixel.
//   NODE_PATH=$(npm root -g) node fly.cjs <player URL> <CTRY.FLM> <out dir> [check ...]
// CTRY.FLM is the kit's, for the detail-stream check. With no checks named it runs them all.
const { chromium } = require("playwright");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");

const [url, ctryFlm, outDir, ...only] = process.argv.slice(2);
if (!outDir) throw new Error("usage: node fly.cjs <player URL> <CTRY.FLM> <out dir> [check ...]");
fs.mkdirSync(outDir, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const FRAME_MS = 40;

// Runs before the page's scripts: the page's clock and animation frames move only by `__step`,
// and the last worker message is kept so it can be handed over a second time.
function instrument() {
  let now = 0;
  const queue = [];
  performance.now = () => now;
  window.requestAnimationFrame = (callback) => queue.push(callback);
  const frame = (ms) => {
    now += ms;
    for (const callback of queue.splice(0)) callback(now);
  };
  window.__step = (ms, frames = 1) =>
    new Promise((done) => {
      for (let i = 0; i < frames; i++) frame(ms);
      setTimeout(done, 0);
    });
  // A WebGPU canvas is read in the task that drew it.
  window.__grab = (ms) => {
    frame(ms);
    return document.getElementById("view").toDataURL("image/png");
  };
  // A fixed picture size, so two players at one tick can be compared pixel by pixel however
  // their controls and messages wrap.
  addEventListener("DOMContentLoaded", () => {
    const style = document.createElement("style");
    style.textContent = "#frame { width: min(640px, 100vw) !important; }";
    document.head.append(style);
  });
  const Real = window.Worker;
  window.__replies = [];
  window.Worker = class extends Real {
    set onmessage(handler) {
      super.onmessage = (event) => {
        if (event.data?.models) window.__replies.push([handler, { ...event.data }]);
        handler(event);
      };
    }
  };
}

let browser;
const errors = [];

async function open(query = "", viewport = { width: 900, height: 820 }) {
  const context = await browser.newContext({ viewport, serviceWorkers: "block" });
  const page = await context.newPage();
  page.on("console", (m) => m.type() === "error" && errors.push(m.text().slice(0, 300)));
  page.on("pageerror", (e) => errors.push(`pageerror ${e.message}`));
  await page.addInitScript(instrument);
  await page.goto(url + query);
  await until(page, () => document.body.dataset.loadedFilm && window.playerStats.openOnPageAt !== undefined);
  return page;
}

/** Steps frames until `condition` holds in the page. */
async function until(page, condition, arg, seconds = 240) {
  const end = Date.now() + seconds * 1000;
  for (;;) {
    if (await page.evaluate(condition, arg)) return;
    if (Date.now() > end) throw new Error(`timed out waiting for ${condition}`);
    await page.evaluate((ms) => window.__step(ms), FRAME_MS);
    await sleep(20);
  }
}

const step = (page, frames = 1) => page.evaluate(([ms, n]) => window.__step(ms, n), [FRAME_MS, frames]);
const flightState = (page) => page.evaluate(() => window.playerStats.flight?.state ?? 0);
const status = (page) => page.evaluate(() => document.getElementById("status").textContent);
/** Draws one more frame and gives its picture as PNG bytes, saved as `file` when named. */
const shot = async (page, file) => {
  const data = await page.evaluate((ms) => window.__grab(ms), FRAME_MS);
  const png = Buffer.from(data.slice(data.indexOf(",") + 1), "base64");
  if (file) fs.writeFileSync(path.join(outDir, file), png);
  return png;
};

const pause = (page) =>
  page.evaluate(() => {
    const play = document.getElementById("play");
    if (play.textContent === "Pause") play.click();
  });

/** Pauses at `tick` and draws it. */
async function seek(page, tick) {
  await pause(page);
  await page.evaluate((t) => {
    const bar = document.getElementById("seek");
    bar.value = String(t);
    bar.dispatchEvent(new Event("input", { bubbles: true }));
  }, tick);
  await step(page, 2);
}

async function select(page, id, value) {
  await page.evaluate(
    ([id, value]) => {
      const menu = document.getElementById(id);
      menu.value = value;
      menu.dispatchEvent(new Event("change", { bubbles: true }));
    },
    [id, value],
  );
}

async function setUp(page, { film = "kit:CTRY", shapes = "open", look = "classic", tick = 300 } = {}) {
  await select(page, "film", film);
  await until(page, (film) => document.body.dataset.loadedFilm === film, film);
  await select(page, "shapes", shapes);
  await select(page, "look", look);
  await step(page, 2);
  await seek(page, tick);
}

/** Holds `keys` for `frames` frames. */
async function hold(page, keys, frames) {
  for (const key of keys) await page.keyboard.down(key);
  await step(page, frames);
  for (const key of keys) await page.keyboard.up(key);
}

/** Takes the plane at the paused tick, which starts the film. */
async function take(page) {
  await page.keyboard.press("t");
  const state = await flightState(page);
  assert(state === 1 || state === 2, `t gave state ${state}: ${await status(page)}`);
  return state;
}

function assert(condition, what) {
  if (!condition) throw new Error(what);
}

/** Dives with the throttle shut until the plane crashes; the state it ends in. */
async function crash(page) {
  await page.keyboard.down("q");
  let state = 0;
  for (let second = 0; second < 60 && state < 3; second++) {
    await page.keyboard.down("w");
    for (let frame = 0; frame < 25 && state < 3; frame++) {
      if (frame === 8) await page.keyboard.up("w");
      await step(page);
      state = await flightState(page);
    }
    await page.keyboard.up("w");
  }
  await page.keyboard.up("q");
  assert(state >= 3, `no crash in 60 s: state ${state}`);
  return state;
}

/** The film's picture at `tick` from a player that never flew. */
async function untouched(options, tick) {
  const page = await open();
  await setUp(page, { ...options, tick });
  const picture = await shot(page);
  await page.context().close();
  return picture;
}

const checks = {
  async fly() {
    const page = await open();
    await setUp(page);
    await shot(page, "classic-film-300.png");
    const pressed = Date.now();
    await take(page);
    const takeOverMs = Date.now() - pressed; // the page's own clock is stepped here
    await step(page, 2);
    assert((await status(page)).startsWith("You have the plane."), await status(page));
    await shot(page, "classic-takeover.png");
    await hold(page, ["s", "d"], 12);
    await hold(page, ["e"], 40);
    assert((await flightState(page)) === 2, `state ${await flightState(page)} after climbing`);
    const flying = await shot(page, "classic-flying.png");
    const tick = await page.evaluate(() => Number(document.getElementById("seek").value));
    await seek(page, tick);
    assert(!(await shot(page)).equals(await untouched({}, tick)), "the flight draws the film's picture");
    await page.keyboard.press("t");
    await seek(page, tick);
    assert((await status(page)) !== "", "no status");
    const back = await shot(page, "classic-back.png");
    assert(back.equals(await untouched({}, tick)), "the film's picture after the flight differs");
    await page.context().close();
    return { takeOverMs, tick, flyingBytes: flying.length };
  },

  async crash() {
    const page = await open();
    await setUp(page);
    await take(page);
    const state = await crash(page);
    const message = await status(page);
    await step(page, 5);
    await shot(page, "classic-explosion.png");
    await step(page, 40);
    await shot(page, "classic-wreck.png");
    assert(await page.locator("#fly-again").isVisible(), "no Start again button");
    await page.keyboard.press("r");
    assert([1, 2].includes(await flightState(page)), `r gave ${await flightState(page)}`);
    assert(!(await page.locator("#fly-again").isVisible()), "Start again still shows");
    await step(page, 5);
    await page.keyboard.press("t");
    assert((await flightState(page)) === 0, "t did not give the plane back");
    assert((await status(page)) === "Back to the film.", await status(page));
    const tick = 500;
    await seek(page, tick);
    assert((await shot(page)).equals(await untouched({}, tick)), "the film's picture after a crash differs");
    await page.context().close();
    return { state, message };
  },

  async modern() {
    const page = await open();
    await setUp(page, { look: "modern" });
    await shot(page, "modern-film-300.png");
    await take(page);
    await step(page, 2);
    await shot(page, "modern-takeover.png");
    await hold(page, ["s", "d"], 12);
    await hold(page, ["e"], 40);
    await shot(page, "modern-flying.png");
    await crash(page);
    await step(page, 5);
    await shot(page, "modern-explosion.png");
    await page.context().close();
    return {};
  },

  // Each thing that redraws the film ends the flight, with the film's own world back.
  async redraws() {
    const out = {};
    const cases = {
      look: [(page) => select(page, "look", "diagnostic"), { look: "diagnostic" }],
      quality: [(page) => select(page, "quality", "low"), { quality: "low" }],
      shapes: [(page) => select(page, "shapes", "own"), { shapes: "own" }],
      intro: [(page) => select(page, "film", "kit:INTRO"), { film: "kit:INTRO" }],
      packs: [
        async (page) => {
          await page.evaluate(() => document.querySelector("#pack-list button:not([disabled])").click());
          await until(page, () => document.getElementById("status").textContent.includes("follow the new pack order"));
        },
        {},
      ],
    };
    for (const [name, [change, options]] of Object.entries(cases)) {
      const page = await open();
      await setUp(page);
      await take(page);
      await hold(page, ["a"], 10);
      await change(page);
      await step(page, 3);
      assert((await flightState(page)) === 0, `${name}: still flying`);
      assert(!(await page.locator("#fly-again").isVisible()), `${name}: Start again shows`);
      await seek(page, 200);
      const after = await shot(page, `redraw-${name}.png`);
      const fresh = await open();
      if (options.quality) await select(fresh, "quality", options.quality);
      await setUp(fresh, { ...options, tick: 200 });
      if (name === "packs") {
        await change(fresh);
        await seek(fresh, 200);
      }
      out[name] = after.equals(await shot(fresh)) ? "same" : "DIFFERS";
      await fresh.context().close();
      await page.context().close();
    }
    assert(!Object.values(out).includes("DIFFERS"), JSON.stringify(out));
    return out;
  },

  // Open models handed over again mid-flight: the flight ends if its own world was in; the next
  // takeover, before a reload, flies in the film's world, so a further handover leaves it flying.
  async handover() {
    const page = await open();
    await setUp(page);
    await take(page);
    await step(page, 3);
    assert((await page.evaluate(() => window.__replies.length)) > 0, "no worker reply was kept");
    const handOver = async () => {
      await page.evaluate(() => {
        const [handler, data] = window.__replies.at(-1);
        handler({ data });
      });
      await step(page, 3);
    };
    await handOver();
    assert((await flightState(page)) === 0, "the handover did not end the flight");
    assert((await status(page)) === "Back to the film.", await status(page));
    await seek(page, 300);
    const pressed = Date.now();
    await take(page);
    const inTheFilms = Date.now() - pressed;
    await step(page, 2);
    await shot(page, "handover-films-world.png");
    await handOver();
    assert([1, 2].includes(await flightState(page)), "the second takeover did not fly in the film's world");
    await page.context().close();
    return { takeOverMsInTheFilms: inTheFilms };
  },

  async blur() {
    const page = await open();
    await setUp(page);
    await take(page);
    await page.keyboard.down("a");
    await step(page, 5);
    await page.evaluate(() => window.dispatchEvent(new Event("blur")));
    await step(page, 100);
    await pause(page);
    await step(page, 25);
    const centred = await shot(page, "blur.png");
    await page.keyboard.up("a");
    await page.context().close();
    // The same inputs without the key's release event must give the same picture.
    const other = await open();
    await setUp(other);
    await take(other);
    await other.keyboard.down("a");
    await step(other, 5);
    await other.keyboard.up("a");
    await step(other, 100);
    await pause(other);
    await step(other, 25);
    assert(centred.equals(await shot(other)), "a key held through a blur stayed held");
    await other.context().close();
    return {};
  },

  async runway() {
    const page = await open();
    let taken = null;
    for (const tick of [0, 50, 200, 400, 600, 1000, 1500]) {
      await setUp(page, { film: "kit:INTRO", tick });
      await page.keyboard.press("t");
      if ((await flightState(page)) === 1) {
        taken = tick;
        break;
      }
      if ((await flightState(page)) !== 0) await page.keyboard.press("t");
    }
    assert(taken !== null, "no tick of INTRO found with the plane on the ground");
    await step(page, 2);
    await shot(page, "intro-runway.png");
    await hold(page, ["e"], 75);
    await page.keyboard.down("s");
    await until(page, () => window.playerStats.flight.state !== 1, undefined, 120);
    await step(page, 25);
    await page.keyboard.up("s");
    const state = await flightState(page);
    await shot(page, "intro-airborne.png");
    await page.context().close();
    assert(state === 2, `take-off ended in state ${state}`);
    return { tick: taken };
  },

  // A film script on the open models under ?detail=stream: windows install again after a flight.
  async stream() {
    // A small picture: Modern draws slowly on a software GPU.
    const page = await open("?detail=stream&quality=low", { width: 480, height: 600 });
    const folder = fs.mkdtempSync(path.join(os.tmpdir(), "fly-ctry-"));
    fs.copyFileSync(ctryFlm, path.join(folder, "CTRY.FLM"));
    await select(page, "look", "modern");
    await page.locator("#own-folder").setInputFiles(folder);
    await until(page, () => document.body.dataset.loadedFilm?.startsWith("own:"));
    // The windows build in a worker in real time while the page's frames are stepped.
    const stats = () => page.evaluate(() => window.playerDetail.stats());
    const installed = () => page.evaluate(() => window.playerDetail.stats().installed);
    const tick = () => page.evaluate(() => Number(document.getElementById("seek").value));
    /** Plays, seeking to a window's start until that window is in. A window goes in only at a
     *  cut, seek or wrap of a playing film. */
    const install = async (what) => {
      await page.evaluate(() => {
        const play = document.getElementById("play");
        if (play.textContent === "Play") play.click();
      });
      for (const [start] of (await stats()).windows) {
        for (let i = 0; i < 60; i++) {
          if (i % 10 === 0) {
            await page.evaluate((t) => {
              const bar = document.getElementById("seek");
              bar.value = String(t);
              bar.dispatchEvent(new Event("input", { bubbles: true }));
            }, start);
          }
          await step(page);
          await sleep(100);
          if ((await installed()) !== null) return { window: await installed(), tick: await tick() };
        }
      }
      throw new Error(`no window installed ${what}: ${JSON.stringify(await stats())}`);
    };
    const before = await install("before the flight");
    await pause(page);
    await take(page);
    assert((await installed()) === null, "a window stayed in under the flight");
    for (let i = 0; i < 25; i++) await step(page), await sleep(50);
    assert((await installed()) === null, "a window installed during the flight");
    await shot(page, "stream-flying.png");
    await page.keyboard.press("t");
    const after = await install("after the flight");
    await shot(page, "stream-after.png");
    const { installs } = await stats();
    await page.context().close();
    return { before, after, installs };
  },
};

(async () => {
  browser = await chromium.launch({
    args: ["--enable-unsafe-webgpu", "--use-angle=vulkan", "--enable-features=Vulkan", "--disable-vulkan-surface"],
  });
  let failed = false;
  for (const [name, check] of Object.entries(checks)) {
    if (only.length && !only.includes(name)) continue;
    errors.length = 0;
    const started = Date.now();
    try {
      const out = await check();
      assert(errors.length === 0, `console errors: ${errors.join(" | ")}`);
      console.log(`PASS ${name} (${Math.round((Date.now() - started) / 1000)} s) ${JSON.stringify(out)}`);
    } catch (error) {
      failed = true;
      console.log(`FAIL ${name}: ${error.message} ${errors.join(" | ")}`);
      for (const context of browser.contexts()) await context.close();
    }
  }
  await browser.close();
  process.exit(failed ? 1 : 0);
})();
