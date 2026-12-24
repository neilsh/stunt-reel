// #3380: a minute's flight of CTRY against a minute of the film, headed Chrome, vsync on.
//   NODE_PATH=<dir with playwright> node measure.cjs <site/dist> <out dir> [rounds] [seconds]
// The dist needs the kit zip under kit/v1/. SHAPES=own measures the film's own .ALL; default open.
const { chromium } = require("playwright");
const fs = require("node:fs");
const http = require("node:http");
const path = require("node:path");

const [dist, out, rounds = "3", seconds = "60"] = process.argv.slice(2);
const SECONDS = Number(seconds);
fs.mkdirSync(out, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm", ".json": "application/json", ".zip": "application/zip", ".svg": "image/svg+xml", ".png": "image/png" };

const server = http.createServer((req, res) => {
  let p = decodeURIComponent(new URL(req.url, "http://x").pathname).replace(/^\/stunt-reel/, "");
  if (p.endsWith("/")) p += "index.html";
  const file = path.join(dist, p);
  if (!file.startsWith(path.resolve(dist)) || !fs.existsSync(file)) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": TYPES[path.extname(file)] ?? "application/octet-stream" });
  fs.createReadStream(file).pipe(res);
});

function instrument() {
  const orig = GPUAdapter.prototype.requestDevice;
  GPUAdapter.prototype.requestDevice = async function (...a) {
    const device = await orig.apply(this, a);
    window.__adapter = [this.info.vendor, this.info.architecture, this.info.description].join("|");
    window.__gpuErrors = [];
    device.addEventListener("uncapturederror", (e) => window.__gpuErrors.push(e.error.message.slice(0, 200)));
    return device;
  };
  // Every frame's gap, measured beside the player's own animation-frame loop.
  window.__gaps = [];
  let last;
  const tick = (now) => {
    if (last !== undefined) window.__gaps.push([now, now - last]);
    last = now;
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
}

function figures(gaps) {
  const s = [...gaps].sort((a, b) => a - b);
  const total = s.reduce((a, b) => a + b, 0);
  return {
    frames: s.length,
    seconds: +(total / 1000).toFixed(2),
    mean: +(total / s.length).toFixed(3),
    p95: +s[Math.ceil(s.length * 0.95) - 1].toFixed(2),
    worst: +s[s.length - 1].toFixed(2),
    over16_7: s.filter((g) => g > 16.7).length,
  };
}

async function run(url, look, round) {
  const browser = await chromium.launch({
    channel: "chrome",
    headless: false,
    args: ["--force_high_performance_gpu", "--start-maximized", "--disable-backgrounding-occluded-windows"],
  });
  try {
    const context = await browser.newContext({ viewport: null, serviceWorkers: "block" });
    const page = await context.newPage();
    const errors = [];
    page.on("console", (m) => m.type() === "error" && errors.push(m.text().slice(0, 300)));
    page.on("pageerror", (e) => errors.push(e.message));
    page.on("response", (r) => r.status() >= 400 && errors.push(`${r.status()} ${r.url()}`));
    await page.addInitScript(instrument);
    await page.goto(url);
    await page.waitForFunction(() => document.body.dataset.loadedFilm && window.playerStats.openOnPageAt !== undefined, null, { timeout: 180000 });
    const defaults = await page.evaluate(() => ({ film: document.body.dataset.loadedFilm, shapes: document.getElementById("shapes").value, look: document.getElementById("look").value, quality: document.getElementById("quality").value }));
    const select = (id, value) =>
      page.evaluate(([id, value]) => {
        const menu = document.getElementById(id);
        if (menu.value === value) return;
        menu.value = value;
        menu.dispatchEvent(new Event("change", { bubbles: true }));
      }, [id, value]);
    await select("film", "kit:CTRY");
    await page.waitForFunction(() => document.body.dataset.loadedFilm === "kit:CTRY");
    await select("shapes", process.env.SHAPES || "open");
    await select("quality", "standard");
    await select("look", look);
    await sleep(10000);
    const pause = () => page.evaluate(() => { const b = document.getElementById("play"); if (b.textContent === "Pause") b.click(); });
    const seek = async (t) => {
      await pause();
      await page.evaluate((t) => { const bar = document.getElementById("seek"); bar.value = String(t); bar.dispatchEvent(new Event("input", { bubbles: true })); }, t);
      await sleep(2000);
    };
    const now = () => page.evaluate(() => performance.now());
    const gapsBetween = (a, b) => page.evaluate(([a, b]) => window.__gaps.filter(([t]) => t > a && t <= b).map(([, g]) => g), [a, b]);

    // The film's own minute.
    await seek(300);
    await page.evaluate(() => document.getElementById("play").click());
    await sleep(500);
    const filmFrom = await now();
    await sleep(SECONDS * 1000);
    const filmTo = await now();
    const film = await gapsBetween(filmFrom, filmTo);
    const filmEnd = await page.evaluate(() => ({ playing: document.getElementById("play").textContent === "Pause", tick: Number(document.getElementById("seek").value), length: Number(document.getElementById("seek").max) }));

    // The flight's minute, taken over at the same tick.
    await seek(300);
    const pressed = await now();
    await page.keyboard.press("t");
    await sleep(500);
    const first = await gapsBetween(pressed, await now());
    const takeover = await page.evaluate(() => window.playerStats.flight);
    const flightFrom = await now();
    const states = [];
    const started = Date.now();
    const hold = async (keys, ms) => {
      for (const k of keys) await page.keyboard.down(k);
      await sleep(ms);
      for (const k of keys) await page.keyboard.up(k);
    };
    // Full throttle and a short climb, then a gentle turn every few seconds to stay over the island.
    await hold(["e"], 1500);
    await hold(["s"], 600);
    let shot = false;
    while (Date.now() - started < SECONDS * 1000) {
      await hold(["a"], 250);
      await sleep(Math.min(3000, Math.max(0, SECONDS * 1000 - (Date.now() - started))));
      states.push(await page.evaluate(() => window.playerStats.flight.state));
      if (!shot && round === 0 && Date.now() - started > 20000) {
        // Outside the timed frames' account: its stall is cut out below.
        const a = await now();
        await page.screenshot({ path: path.join(out, `${look}-flying.png`) });
        await sleep(300);
        shot = [a, await now()];
      }
    }
    const flightTo = await now();
    let flight = shot ? [...(await gapsBetween(flightFrom, shot[0])), ...(await gapsBetween(shot[1], flightTo))] : await gapsBetween(flightFrom, flightTo);
    const info = await page.evaluate(() => {
      const c = document.getElementById("view");
      return { adapter: window.__adapter, canvas: `${c.width}x${c.height}`, css: `${c.clientWidth}x${c.clientHeight}`, dpr: devicePixelRatio, inner: `${innerWidth}x${innerHeight}`, hidden: document.hidden, gpuErrors: window.__gpuErrors.slice(0, 3), shapes: document.getElementById("shapes").value, quality: document.getElementById("quality").value, look: document.getElementById("look").value, status: document.getElementById("status").textContent };
    });
    const row = { look, round, takeOverMs: takeover && +takeover.takeOverMs.toFixed(1), firstFrameMs: +Math.max(...first).toFixed(1), film: figures(film), flight: figures(flight), states: [...new Set(states)], filmEnd, defaults, errors: errors.slice(0, 3), ...info };
    console.log(JSON.stringify(row));
    fs.writeFileSync(path.join(out, `${look}-${round}-gaps.json`), JSON.stringify({ film, flight }));
    return row;
  } finally {
    await browser.close();
  }
}

(async () => {
  await new Promise((r) => server.listen(8380, "127.0.0.1", r));
  const rows = [];
  try {
    for (let round = 0; round < Number(rounds); round++)
      for (const look of round % 2 ? ["modern", "classic"] : ["classic", "modern"]) {
        rows.push(await run("http://127.0.0.1:8380/stunt-reel/player/", look, round));
        fs.writeFileSync(path.join(out, "rows.json"), JSON.stringify(rows, null, 1));
      }
  } finally {
    server.close();
  }
})();
