// Same-tick quality shots (#2137): paused CTRY in the modern look, then each Quality preset in
// turn, one PNG per preset, with the time readout recorded before and after each switch.
// Usage: node quality-shots.mjs <chrome exe> <player URL> <out dir>
import puppeteer from "puppeteer-core";
import fs from "node:fs";
import path from "node:path";

const [exe, url, outDir] = process.argv.slice(2);
if (!url || !outDir) throw new Error("usage: node quality-shots.mjs <exe> <url> <out dir>");
fs.mkdirSync(outDir, { recursive: true });
const browser = await puppeteer.launch({
  executablePath: exe,
  headless: true,
  args: (process.env.CHROME_ARGS ?? "").split(" ").filter(Boolean),
  protocolTimeout: 600000,
});
const page = await browser.newPage();
await page.setViewport({ width: 1280, height: 800 });
await page.evaluateOnNewDocument(() => {
  const raf = window.requestAnimationFrame.bind(window);
  window.__snap = null;
  window.requestAnimationFrame = (cb) => raf((t) => {
    cb(t);
    if (window.__snap === "want") window.__snap = document.querySelector("canvas").toDataURL("image/png");
  });
});
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const status = () => page.$eval("#status", (e) => e.textContent);
const time = () => page.$eval("#time", (e) => e.textContent);
async function waitStatus(re, ms = 300000) {
  for (const end = Date.now() + ms; Date.now() < end; await sleep(200)) {
    const s = await status();
    if (re.test(s)) return s;
  }
  return `TIMEOUT: ${await status()}`;
}
async function snap(file) {
  await page.evaluate(() => (window.__snap = "want"));
  for (let i = 0; i < 100; i++, await sleep(100)) {
    const s = await page.evaluate(() => window.__snap);
    if (s && s !== "want") return fs.writeFileSync(path.join(outDir, file), Buffer.from(s.split(",")[1], "base64"));
  }
}
const choose = (id, value) => page.evaluate((id, value) => {
  const s = document.getElementById(id);
  s.value = value;
  s.dispatchEvent(new Event("change"));
}, id, value);

await page.goto(url, { waitUntil: "load", timeout: 300000 });
const loaded = await waitStatus(/loaded in|Could not/);
await choose("look", "modern");
await choose("film", "kit:CTRY");
const reloaded = await waitStatus(/CTRY.*loaded in/);
await sleep(4000);
await page.click("#play");
await sleep(1000);
const log = { loaded, reloaded, presets: [] };
for (const quality of ["standard", "low", "high"]) {
  const before = await time();
  await choose("quality", quality);
  await sleep(2000);
  const after = await time();
  await snap(`CTRY-modern-${quality}-paused.png`);
  log.presets.push({ quality, timeBefore: before, timeAfter: after, status: await status() });
}
console.log(JSON.stringify(log, null, 1));
fs.writeFileSync(path.join(outDir, "log.json"), JSON.stringify(log, null, 1));
await browser.close();
