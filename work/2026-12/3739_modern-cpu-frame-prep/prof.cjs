// Per-pass GPU ms, or CPU ms, of the web player on one span of a film.
//   node prof.cjs --url URL --film FILE.FLM --ticks A:B:STEP --mode gpu|cpu [--quality high] [--sun dusk]
//     [--skip label,label] [--size 1280x960] [--gpu nvidia] [--passes 3] [--out FILE.json] [--profile FILE.cpuprofile] [--calls] [--trace FILE.json] [--throttled] [--serial]
//     [--rewrite FILE.json]
const { chromium } = require("playwright");
const fs = require("node:fs");
const path = require("node:path");
const { parseArgs } = require("node:util");
const s = { type: "string" };
const { values: o } = parseArgs({ options: { url: s, film: s, ticks: s, mode: { ...s, default: "gpu" }, quality: { ...s, default: "standard" }, sun: s, skip: s, rewrite: s, size: { ...s, default: "1280x960" }, gpu: s, passes: { ...s, default: "3" }, out: s, profile: s, calls: { type: "boolean" }, software: { type: "boolean" }, trace: s, throttled: { type: "boolean" }, serial: { type: "boolean" } } });
const [from, to, by] = o.ticks.split(":").map(Number);
const ticks = [];
for (let t = from; t < to; t += by) ticks.push(t);
const [width, height] = o.size.split("x").map(Number);
const at = (v, q) => v.toSorted((a, b) => a - b)[Math.min(v.length - 1, Math.floor(v.length * q))];
const median = (v) => v.toSorted((a, b) => a - b)[v.length >> 1];
const mean = (v) => v.reduce((a, b) => a + b, 0) / (v.length || 1);

(async () => {
  const args = ["--force-device-scale-factor=1", "--enable-webgpu-developer-features", "--disable-features=CalculateNativeWinOcclusion", "--disable-backgrounding-occluded-windows", "--disable-renderer-backgrounding"];
  if (o.gpu === "nvidia") args.push("--force_high_performance_gpu");
  // Unthrottled, a software GPU falls ever further behind the page and nothing loads.
  if (!o.software && !o.throttled) args.push("--disable-gpu-vsync", "--disable-frame-rate-limit");
  if (o.software) args.push("--enable-unsafe-webgpu", "--use-angle=vulkan", "--enable-features=Vulkan", "--disable-vulkan-surface");
  const browser = await chromium.launch(o.software ? { args } : { channel: "chrome", headless: false, args });
  const page = await (await browser.newContext({ viewport: { width: width + 200, height: height + 300 }, serviceWorkers: "block" })).newPage();
  const say = (m) => console.error((performance.now() / 1000).toFixed(1), m);
  page.on("pageerror", (e) => console.error("pageerror", e.message));
  if (o.rewrite) await page.addInitScript(`window.__rewrite = ${fs.readFileSync(o.rewrite, "utf8")}`);
  await page.addInitScript({ path: path.join(__dirname, "instrument.js") });
  await page.addInitScript(`addEventListener("DOMContentLoaded", () => { const s = document.createElement("style"); s.textContent = "#frame{width:${width}px!important;max-width:none!important}#view{width:${width}px!important;height:${height}px!important}"; document.head.append(s); })`);
  const query = new URLSearchParams({ look: "modern", quality: o.quality, prof: o.mode, paused: "1" });
  if (o.sun) query.set("sun", o.sun);
  if (o.skip) query.set("skip", o.skip);
  if (o.calls) query.set("calls", "1");
  await page.goto(`${o.url}?${query}`);
  await page.waitForFunction(() => document.body.dataset.loadedFilm && window.playerStats.openOnPageAt, null, { timeout: 240000, polling: 500 });
  say("player ready");
  const before = await page.evaluate(() => document.body.dataset.loadedFilm);
  if (o.film) {
  const bytes = fs.readFileSync(o.film).toString("base64");
  await page.evaluate(([name, b64]) => {
    const data = new DataTransfer();
    data.items.add(new File([Uint8Array.from(atob(b64), (c) => c.charCodeAt(0))], name));
    document.getElementById("stage").dispatchEvent(new DragEvent("drop", { dataTransfer: data, bubbles: true, cancelable: true }));
  }, [path.basename(o.film), bytes]);
  say("dropped");
  await page.waitForFunction((was) => document.body.dataset.loadedFilm !== was, before, { timeout: 240000, polling: 500 });
  }
  await page.evaluate(() => { const p = document.getElementById("play"); if (p.textContent === "Pause") p.click(); window.__prof.gate = true; });
  await page.waitForTimeout(200);
  say("film loaded");
  const run = (serial) => page.evaluate(([t, s]) => window.__run(t, s), [ticks, serial]);
  await run(true); // warm-up
  say("warm");
  const wall = [];
  await page.evaluate(() => (window.__prof.on = true));
  let cdp;
  if (o.profile) {
    cdp = await page.context().newCDPSession(page);
    await cdp.send("Profiler.enable");
    await cdp.send("Profiler.setSamplingInterval", { interval: 200 });
    await cdp.send("Profiler.start");
  }
  for (let i = 0; i < Number(o.passes); i++) wall.push(await run(o.mode === "gpu" || Boolean(o.serial)));
  if (cdp) fs.writeFileSync(o.profile, JSON.stringify((await cdp.send("Profiler.stop")).profile));
  await page.evaluate(() => (window.__prof.on = false));
  if (o.trace) {
    const tracer = await browser.newBrowserCDPSession();
    const events = [];
    tracer.on("Tracing.dataCollected", (e) => events.push(...e.value));
    await tracer.send("Tracing.start", { traceConfig: { includedCategories: ["toplevel", "gpu", "gpu.dawn", "__metadata"] } });
    const start = process.hrtime.bigint();
    await run(Boolean(o.serial));
    const ms = Number(process.hrtime.bigint() - start) / 1e6;
    const ended = new Promise((r) => tracer.once("Tracing.tracingComplete", r));
    await tracer.send("Tracing.end");
    await ended;
    fs.writeFileSync(o.trace, JSON.stringify({ traceEvents: events }));
    const names = new Map(events.filter((e) => e.name === "thread_name" || e.name === "process_name").map((e) => [`${e.name} ${e.pid}${e.name === "thread_name" ? ` ${e.tid}` : ""}`, e.args.name]));
    // A thread's time inside tasks, waits included: the union of its complete events, so nested ones count once.
    const threads = Map.groupBy(events.filter((e) => e.ph === "X" && e.dur), (e) => `${e.pid} ${e.tid}`);
    const busy = [...threads].map(([key, list]) => {
      let end = 0;
      let us = 0;
      for (const e of list.toSorted((a, b) => a.ts - b.ts)) {
        us += Math.max(0, e.ts + e.dur - Math.max(end, e.ts));
        end = Math.max(end, e.ts + e.dur);
      }
      return [`${names.get(`process_name ${key.split(" ")[0]}`)} / ${names.get(`thread_name ${key}`)}`, us / 1000 / ticks.length];
    });
    console.log(`trace pass (${(ms / ticks.length).toFixed(2)} ms/frame wall), ms/frame inside each thread's tasks, waits included:`);
    for (const [name, each] of busy.toSorted((a, b) => b[1] - a[1]).slice(0, 8)) console.log(`  ${each.toFixed(2)} ${name}`);
  }
  const got = await page.evaluate(async () => {
    const P = window.__prof;
    await Promise.all(P.frames.map((f) => f.read));
    return { adapter: P.adapter, timestamps: P.timestamps, errors: P.errors, rewritten: P.rewritten, labels: [...P.labels], frames: P.frames.map(({ read, ...f }) => f), canvas: [document.getElementById("view").width, document.getElementById("view").height] };
  });
  if (o.out) fs.writeFileSync(o.out, JSON.stringify({ options: o, wall, ...got }));
  console.log(got.adapter, "canvas", got.canvas.join("x"), "timestamps", got.timestamps, "frames", got.frames.length, "errors", got.errors.length, got.errors[0] || "");
  if (o.rewrite) console.log("shaders changed by each rewrite:", got.rewritten.join(" "));
  console.log("wall ms/frame by pass:", wall.map((w) => w.toFixed(2)).join(" "));
  const gaps = got.frames.slice(1).map((f, i) => f.at - got.frames[i].at);
  console.log(`frame interval p50 ${at(gaps, 0.5).toFixed(2)} p95 ${at(gaps, 0.95).toFixed(2)} max ${Math.max(...gaps).toFixed(2)}`);
  const col = (f) => { const v = got.frames.map(f); return `mean ${mean(v).toFixed(2)} median ${median(v).toFixed(2)}`; };
  console.log("page frame callback:", col((f) => f.cpu));
  for (const k of ["writeBuffer", "finish", "submit"]) console.log(` ${k}:`, col((f) => f.ms[k] || 0));
  console.log(" bytes written:", col((f) => f.bytes / 1e6), "MB; passes", got.frames.at(-1)?.passes);
  if (o.calls) for (const k of Object.keys(got.frames.at(-1).calls)) console.log(` calls ${k}:`, col((f) => f.calls[k] || 0));
  if (got.frames[0]?.gpu) {
    console.log("GPU first to last pass:", col((f) => f.span));
    console.log("GPU union of passes:", col((f) => f.union));
    for (const k of new Set(got.frames.flatMap((f) => Object.keys(f.gpu)))) console.log(` ${k}:`, col((f) => f.gpu[k] || 0));
  }
  await browser.close();
})();
