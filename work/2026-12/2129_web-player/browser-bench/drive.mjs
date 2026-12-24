// Times the web player (#2176) in Firefox or Chromium through Puppeteer: the adapter's
// features, first load, each look's switch, frame rate and JS time per frame, and a 30 s
// growth check. Usage: node drive.mjs <firefox|chrome> <browser exe> <player URL> <out dir> [webgpu-prefs|no-prefs]
// HEADED=1 shows the window; MAXIMIZED=1 (with HEADED) draws in it maximized at the display's own
// scaling instead of 1280x800 at 100%.
import puppeteer from "puppeteer-core";
import fs from "node:fs";
import path from "node:path";

const [kind, exe, url, outDir, prefMode = "webgpu-prefs"] = process.argv.slice(2);
if (!url || !outDir) throw new Error("usage: node drive.mjs <firefox|chrome> <exe> <url> <out dir> [webgpu-prefs|no-prefs]");
fs.mkdirSync(outDir, { recursive: true });
const prefs = prefMode === "webgpu-prefs" ? { "dom.webgpu.enabled": true, "gfx.webgpu.ignore-blocklist": true } : {};
const headless = process.env.HEADED ? false : true;
const opts = kind === "firefox"
  ? { browser: "firefox", executablePath: exe, headless, extraPrefsFirefox: prefs }
  : { executablePath: exe, headless, args: (process.env.CHROME_ARGS ?? "").split(" ").filter(Boolean) };
if (process.env.MAXIMIZED) Object.assign(opts, { defaultViewport: null, args: [...(opts.args ?? []), "--start-maximized"] });
const browser = await puppeteer.launch({ ...opts, protocolTimeout: 600000 });
const page = await browser.newPage();
if (!process.env.MAXIMIZED) await page.setViewport({ width: 1280, height: 800 });
page.on("pageerror", (e) => console.log("pageerror:", e.message));

// Wrap requestAnimationFrame before the page runs: log each frame's time and JS time, and
// read the canvas in the same task as a draw when asked (headless screenshots miss WebGPU).
await page.evaluateOnNewDocument(() => {
  const raf = window.requestAnimationFrame.bind(window);
  window.__f = [];
  window.__snap = null;
  window.__snapStrip = null;
  window.requestAnimationFrame = (cb) => raf((t) => {
    const s = performance.now();
    cb(t);
    window.__f.push([t, performance.now() - s]);
    if (window.__snap === "want") {
      window.__snap = document.getElementById("view").toDataURL("image/png");
      window.__snapStrip = [...document.querySelectorAll("#previews-strip canvas")].map((c) => c.toDataURL("image/png"));
    }
  });
});

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const status = () => page.$eval("#status", (e) => e.textContent);
async function waitStatus(re, ms = 300000) {
  for (const end = Date.now() + ms; Date.now() < end; await sleep(200)) {
    const s = await status();
    if (re.test(s)) return s;
  }
  return `TIMEOUT: ${await status()}`;
}
async function frames(ms) {
  await page.evaluate(() => (window.__f.length = 0));
  await sleep(ms);
  return page.evaluate(() => {
    const f = window.__f;
    if (f.length < 2) return { frames: f.length };
    const js = f.map((x) => x[1]).sort((a, b) => a - b);
    const round = (x) => Math.round(x * 100) / 100;
    return {
      frames: f.length,
      fps: round((f.length - 1) / ((f.at(-1)[0] - f[0][0]) / 1000)),
      jsMedianMs: round(js[js.length >> 1]),
      jsP95Ms: round(js[Math.floor(js.length * 0.95)]),
      jsMaxMs: round(js.at(-1)),
    };
  });
}
async function snap(name) {
  await page.evaluate(() => (window.__snap = "want"));
  for (let i = 0; i < 100; i++, await sleep(100)) {
    const s = await page.evaluate(() => window.__snap);
    if (s && s !== "want") return fs.writeFileSync(path.join(outDir, `${name}.png`), Buffer.from(s.split(",")[1], "base64"));
  }
}
async function snapStrip(name, index = 0) {
  await page.evaluate(() => {
    window.__snapStrip = null;
    window.__snap = "want";
  });
  for (let i = 0; i < 100; i++, await sleep(100)) {
    const strip = await page.evaluate(() => window.__snapStrip);
    const s = strip?.[index];
    if (s) return fs.writeFileSync(path.join(outDir, `${name}.png`), Buffer.from(s.split(",")[1], "base64"));
  }
}
const viewSize = () => page.$eval("#view", (c) => `${c.width}x${c.height}`);
const choose = (id, value) => page.evaluate((id, value) => {
  const s = document.getElementById(id);
  s.value = value;
  s.dispatchEvent(new Event("change"));
}, id, value);

const started = Date.now();
await page.goto(url, { waitUntil: "load", timeout: 300000 });
const result = { browser: await browser.version(), prefs: prefMode, userAgent: await browser.userAgent() };
result.adapter = await page.evaluate(async () => {
  if (!navigator.gpu) return "no navigator.gpu";
  const a = await navigator.gpu.requestAdapter({ powerPreference: "high-performance" });
  if (!a) return "no adapter";
  return { features: [...a.features], info: { vendor: a.info?.vendor, architecture: a.info?.architecture, description: a.info?.description } };
});
result.firstLoad = await waitStatus(/loaded in|Could not|lacks|no WebGPU|no adapter|checksum/);
result.firstLoadWallMs = Date.now() - started;
result.firstFrameMs = await page.evaluate(() => window.__f[0]?.[0]);
result.looks = {};
if (/loaded in/.test(result.firstLoad)) {
  for (const film of ["CTRY", "INTRO"]) {
    if (film !== "CTRY") {
      await choose("look", "classic");
      await choose("film", `kit:${film}`);
      result[`${film} load`] = await waitStatus(new RegExp(`${film}.*loaded in`));
    }
    for (const look of ["classic", "modern", "diagnostic"]) {
      if (film !== "CTRY" || look !== "classic") await choose("look", look);
      const switched = await status();
      const first2s = await frames(2000);
      const next6s = await frames(6000);
      await snap(`${film}-${look}`);
      result.looks[`${film} ${look}`] = { status: switched, first2s, next6s };
    }
  }
  // The quality presets (#2137): the modern look of CTRY and INTRO at each preset, timed and
  // shot, from the same film start. Standard is the default, so it runs first.
  result.quality = {};
  for (const quality of ["standard", "low", "high"]) {
    await choose("quality", quality);
    for (const film of ["CTRY", "INTRO"]) {
      await choose("look", "modern");
      await choose("film", `kit:${film}`);
      const loaded = await waitStatus(new RegExp(`${film}.*loaded in`));
      const first2s = await frames(2000);
      const next6s = await frames(6000);
      await snap(`quality-${film}-modern-${quality}`);
      result.quality[`${film} modern ${quality}`] = { status: loaded, first2s, next6s };
    }
  }
  // The camera previews (#2276): paired strip-closed and strip-open timings for CTRY and
  // INTRO in classic and modern at standard quality, plus CTRY on the open models below.
  {
    await choose("quality", "standard");
    result.previews = {};
    for (const film of ["CTRY", "INTRO"]) {
      for (const look of ["classic", "modern"]) {
        await choose("look", look);
        await choose("film", `kit:${film}`);
        await waitStatus(new RegExp(`${film}.*loaded in`));
        const closed = { view: await viewSize(), ...(await frames(6000)) };
        await page.click("#previews");
        await sleep(500);
        const open = { view: await viewSize(), ...(await frames(6000)) };
        await snapStrip(`previews-${film}-${look}`);
        await page.click("#previews");
        result.previews[`${film} ${look}`] = { closed, open };
      }
    }
    // The open models (#2276 plan item 4): CTRY in classic and modern, the same closed/open
    // pair. The shapes toggle reloads the film, so it comes after the kit loop.
    await choose("shapes", "open");
    for (const look of ["classic", "modern"]) {
      await choose("look", look);
      await choose("film", "kit:CTRY");
      await waitStatus(/CTRY.*loaded in/);
      const closed = { view: await viewSize(), ...(await frames(6000)) };
      await page.click("#previews");
      await sleep(500);
      const open = { view: await viewSize(), ...(await frames(6000)) };
      await snapStrip(`previews-CTRY-${look}-open`);
      await page.click("#previews");
      result.previews[`CTRY ${look} open`] = { closed, open };
    }
    await choose("shapes", "own");
  }
  await choose("quality", "standard");
  await choose("film", "kit:CTRY");
  await choose("look", "classic");
  result.growth = [];
  for (let i = 0; i < 6; i++) result.growth.push(await frames(5000));
}
console.log(JSON.stringify(result, null, 1));
fs.writeFileSync(path.join(outDir, "result.json"), JSON.stringify(result, null, 1));
await browser.close();
