// The #2494 P0 browser baseline and its `?detail=dev` prototype, in headless Chromium on
// a software GPU (SwiftShader in the recorded runs). One film per run, its script alone in a fresh folder given to "Your files", so it
// plays on the open models. Uses the cloud container's preinstalled Playwright:
//   NODE_PATH=$(npm root -g) node detail-stream.cjs <mode> <player URL> <film.FLM> <out dir> [arg]
// baseline  three fresh contexts, cold then warm: classic load, switch to Modern, 10 s of play
// dev       the same with ?detail=dev, where Modern loads at classic detail
// windows   ?detail=dev: builds, plans and installs every window on the page's thread
// worker    ?detail=dev: builds the windows in <arg> (indices, comma-separated) in a worker and installs each
// same      ?detail=dev: window <arg> built on the page's thread and in a worker, each drawn
//           paused at five of its ticks; keeps the shots' hashes and whether they match
// profile   ?detail=dev: one switch to Modern under a CDP CPU profile and a Chrome trace, after
//           one unprofiled switch in its own context; prints where the time goes
// stream    ?detail=stream (#3158's bars): three fresh contexts, cold then warm, each classic
//           load, switch to Modern and <arg> s of play (default 60), with each frame that swapped
//           the world: its JavaScript time and the window it put in (null: the classic world)
// seeks     ?detail=stream (#3192): 20 seeks, each to 500 ticks before a large window's start,
//           playing until that window is in or 25 s; the page's and worker's heaps after each.
//           <arg> (indices, comma-separated) replaces the film's windows; each is visited twice
// swaps     ?detail=stream: one such run under a CDP CPU profile; prints where the time of the
//           swapping frames goes, and of each long task over 100 ms
// BENCH_CHANNEL (e.g. chrome), BENCH_HEADED=1 and BENCH_ARGS (space-separated, replacing the
// software-GPU flags) run it on a hardware GPU.
// clip      ?detail=dev: frames across one cut boundary, window <arg> (else the one that
//           changes the most pixels of the first 16), without and with the swap
const { chromium } = require("playwright");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { execSync } = require("node:child_process");
const { createHash } = require("node:crypto");

const [mode, url, flm, outDir, arg] = process.argv.slice(2);
if (!outDir) throw new Error("usage: node detail-stream.cjs <mode> <player URL> <film.FLM> <out dir> [arg]");
// The flags that give headless Chromium WebGPU on a software GPU in this container (journal, #2176).
const args = process.env.BENCH_ARGS?.split(" ").filter(Boolean)
  ?? ["--enable-unsafe-webgpu", "--use-angle=vulkan", "--enable-features=Vulkan", "--disable-vulkan-surface"];
const PLAY_MS = 10000;
const name = path.basename(flm).replace(/\.flm$/i, "");
const folder = fs.mkdtempSync(path.join(os.tmpdir(), `detail-${name}-`));
fs.copyFileSync(flm, path.join(folder, path.basename(flm)));
fs.mkdirSync(outDir, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const round = (x) => Math.round(x * 10) / 10;

// Runs before the page's scripts: long tasks, 10 ms timer gaps, the page's wasm memory (its
// size is its high-water mark), and each animation frame's time and JavaScript time.
function instrument() {
  window.__long = [];
  new PerformanceObserver((list) => {
    for (const e of list.getEntries()) window.__long.push([Math.round(e.startTime), Math.round(e.duration)]);
  }).observe({ type: "longtask", buffered: true });
  window.__gaps = [];
  let last = performance.now();
  setInterval(() => {
    const now = performance.now();
    if (now - last > 100) window.__gaps.push([Math.round(last), Math.round(now - last)]);
    last = now;
  }, 10);
  const instantiate = WebAssembly.instantiate;
  WebAssembly.instantiate = async (...a) => {
    const made = await instantiate(...a);
    const memory = (made.instance ?? made).exports.memory;
    if (memory) window.__memory = memory;
    return made;
  };
  window.__pipelines = [];
  const device = window.GPUDevice?.prototype;
  if (device) {
    const make = device.createRenderPipeline;
    device.createRenderPipeline = function (descriptor) {
      window.__pipelines.push(performance.now());
      return make.call(this, descriptor);
    };
  }
  const raf = window.requestAnimationFrame.bind(window);
  window.__frames = [];
  window.__want = null;
  window.requestAnimationFrame = (cb) => raf((t) => {
    const started = performance.now();
    cb(t);
    const ended = performance.now();
    window.__frames.push([t, started, ended]);
    // `stream` mode: the swap is made inside the player's frame.
    if (window.__swaps) {
      const installed = window.playerDetail?.stats?.()?.installed ?? null;
      if (installed !== window.__installed) window.__swaps.push([started, ended - started, installed]);
      window.__installed = installed;
    }
    if (window.__want) {
      const done = window.__want;
      window.__want = null;
      done(document.getElementById("view").toDataURL("image/png"));
    }
  });
}

const stats = (page) => page.evaluate(() => ({ ...window.playerStats }));
const heap = (page) => page.evaluate(() => window.__memory?.buffer.byteLength ?? 0);
const waitFor = (page, fn, arg_, timeout = 300000) => page.waitForFunction(fn, arg_, { timeout, polling: 100 });
const frames = (page, n) => page.evaluate((n) => new Promise((done) => {
  const goal = window.__frames.length + n;
  const poll = () => (window.__frames.length >= goal ? done() : setTimeout(poll, 5));
  poll();
}), n);

async function rss(browser) {
  const cdp = await browser.newBrowserCDPSession();
  const { processInfo } = await cdp.send("SystemInfo.getProcessInfo");
  await cdp.detach();
  const by = {};
  for (const { id, type } of processInfo) {
    let status;
    // Windows has no /proc: the working set and its peak, in bytes, as PowerShell reads them.
    if (process.platform === "win32") {
      const [now, peak] = execSync(`powershell -NoProfile -Command "$p = Get-Process -Id ${id}; $p.WorkingSet64; $p.PeakWorkingSet64"`)
        .toString().trim().split(/\s+/).map((bytes) => Math.round(Number(bytes) / 2 ** 20));
      const held = (by[type] ??= { rssMiB: 0, peakMiB: 0 });
      held.rssMiB += now;
      held.peakMiB += peak;
      continue;
    }
    try {
      status = fs.readFileSync(`/proc/${id}/status`, "utf8");
    } catch {
      continue;
    }
    const mib = (key) => Math.round(Number(new RegExp(`${key}:\\s+(\\d+)`).exec(status)?.[1] ?? 0) / 1024);
    const held = (by[type] ??= { rssMiB: 0, peakMiB: 0 });
    held.rssMiB += mib("VmRSS");
    held.peakMiB += mib("VmHWM");
  }
  return by;
}

/** `dev` is the `?detail=` value, `true` for `dev`; falsy opens the player plain. */
async function open(page, dev) {
  await page.goto(dev ? `${url}?detail=${dev === true ? "dev" : dev}` : url);
  await ready(page);
}

/** Waits for the kit film the page opens on and for the open models. */
async function ready(page) {
  await waitFor(page, () => window.playerStats?.openOnPageAt && window.playerStats?.filmLoadedAt);
  await sleep(2000);
}

/** Gives the film's folder to "Your files" and waits for it to play, in the classic look. */
async function loadFilm(page) {
  const given = await page.evaluate(() => {
    delete window.playerStats.filmLoadedAt;
    delete window.playerStats.firstMovingFrameAt;
    window.__long.length = 0;
    window.__gaps.length = 0;
    return performance.now();
  });
  await page.locator("#own-folder").setInputFiles(folder);
  await waitFor(page, () => document.body.dataset.loadedFilm?.startsWith("own:") && window.playerStats.firstMovingFrameAt);
  const s = await stats(page);
  return {
    filmLoadMs: round(s.filmLoadMs),
    // From the load call to the first moving frame, and from the files being given to it.
    movingMs: round(s.firstMovingFrameAt - (s.filmLoadedAt - s.filmLoadMs)),
    movingFromFilesMs: round(s.firstMovingFrameAt - given),
    lazyReadyMs: s.lazyReadyMs ? round(s.lazyReadyMs) : null,
  };
}

/** Switches to Modern, waits for a moving picture, then plays `playMs`. */
async function switchModern(page, playMs = PLAY_MS) {
  const changed = await page.evaluate(() => {
    window.__long.length = 0;
    window.__gaps.length = 0;
    delete window.playerStats.firstMovingFrameAt;
    const at = performance.now();
    window.__frames.length = 0;
    const select = document.getElementById("look");
    select.value = "modern";
    select.dispatchEvent(new Event("change"));
    return at;
  });
  await waitFor(page, () => window.playerStats.firstMovingFrameAt);
  await frames(page, 2);
  const s = await stats(page);
  const next = await page.evaluate((at) => window.__frames.find((f) => f[1] > at)?.[2], s.firstMovingFrameAt);
  const switched = await page.evaluate(() => ({ long: [...window.__long], gaps: [...window.__gaps] }));
  const from = await page.evaluate(() => {
    window.__long.length = 0;
    window.__gaps.length = 0;
    window.__frames.length = 0;
    if (window.__swaps) window.__swaps.length = 0;
    return performance.now();
  });
  await sleep(playMs);
  const play = await page.evaluate(() => ({ long: [...window.__long], gaps: [...window.__gaps], frames: window.__frames.map((f) => f[0]), swaps: [...(window.__swaps ?? [])] }));
  const gaps = play.frames.slice(1).map((t, i) => t - play.frames[i]).sort((a, b) => a - b);
  const at = (q) => round(gaps[Math.min(gaps.length - 1, Math.floor(gaps.length * q))] ?? 0);
  return {
    lookSwitchMs: round(s.lookSwitchMs),
    movingMs: round(s.firstMovingFrameAt - changed),
    nextFrameMs: next ? round(next - changed) : null,
    untilMoving: switched,
    play: {
      fromMs: round(from),
      frames: play.frames.length,
      frameP50Ms: at(0.5),
      frameP95Ms: at(0.95),
      frameMaxMs: round(gaps.at(-1) ?? 0),
      longTasks: play.long,
      longOver100: play.long.filter((t) => t[1] > 100).length,
      longestMs: Math.max(0, ...play.long.map((t) => t[1])),
      gapMaxMs: Math.max(0, ...play.gaps.map((t) => t[1])),
      swaps: play.swaps.map(([started, ms, installed]) => ({ atMs: round(started - from), jsMs: round(ms), installed })),
    },
  };
}

/** Classic's frames from the kit film's load while the player compiles Modern's pipelines, which
 * it does once a page: until 8 s have passed and no pipeline has been made for 8 s, at most 90 s. */
async function classicWarm(page) {
  const from = await page.evaluate(() => window.playerStats.filmLoadedAt);
  const state = () => page.evaluate(() => [performance.now(), window.__pipelines.at(-1) ?? 0]);
  let [now, last] = await state();
  while (now - from < 90000 && (now - from < 8000 || now - last < 8000)) {
    await sleep(500);
    [now, last] = await state();
  }
  return page.evaluate((from) => {
    const frames = window.__frames.filter((f) => f[0] >= from);
    const gaps = frames.slice(1).map((f, i) => f[0] - frames[i][0]);
    const made = window.__pipelines.filter((t) => t >= from);
    return {
      windowMs: Math.round(performance.now() - from),
      pipelines: made.length,
      lastPipelineMs: made.length ? Math.round(made.at(-1) - from) : null,
      frames: frames.length,
      frameMaxMs: Math.round(Math.max(0, ...gaps)),
      framesOver50: gaps.filter((g) => g > 50).length,
      stalledMs: Math.round(gaps.filter((g) => g > 50).reduce((a, b) => a + b, 0)),
      longTasks: window.__long.filter((t) => t[0] >= from),
    };
  }, from);
}

async function run(browser, page, label, dev, playMs) {
  const warm = await classicWarm(page);
  const classic = await loadFilm(page);
  classic.warm = warm;
  classic.pageHeapBytes = await heap(page);
  classic.rss = await rss(browser);
  const modern = await switchModern(page, playMs);
  modern.pageHeapBytes = await heap(page);
  const s = await stats(page);
  modern.fitWorkerHeapBytes = s.workerHeapBytes;
  modern.rss = await rss(browser);
  if (dev) modern.detail = await page.evaluate(() => window.playerDetail.stats());
  return { label, classic, modern };
}

async function bench(browser, result, dev, playMs = PLAY_MS) {
  result.runs = [];
  for (let i = 0; i < 3; i++) {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 } });
    const page = await context.newPage();
    page.on("pageerror", (error) => console.error("pageerror:", error.message));
    await page.addInitScript(instrument);
    if (dev === "stream") await page.addInitScript(() => (window.__swaps = []));
    await open(page, dev);
    result.runs.push(await run(browser, page, "cold", dev, playMs));
    console.error(name, i, "cold", JSON.stringify([result.runs.at(-1).classic.movingMs, result.runs.at(-1).modern.movingMs]));
    await page.reload();
    await ready(page);
    result.runs.push(await run(browser, page, "warm", dev, playMs));
    console.error(name, i, "warm", JSON.stringify([result.runs.at(-1).classic.movingMs, result.runs.at(-1).modern.movingMs]));
    await context.close();
  }
}

/** A `?detail=dev` page with the film playing in Modern, then paused. */
async function devPage(browser, viewport = mode === "clip" ? { width: 800, height: 600 } : { width: 1280, height: 800 }) {
  const context = await browser.newContext({ viewport });
  const page = await context.newPage();
  page.on("pageerror", (error) => console.error("pageerror:", error.message));
  await page.addInitScript(instrument);
  await open(page, true);
  await loadFilm(page);
  await sleep(2000);
  await switchModern(page);
  // By script: in a small window the footer lies over the button.
  await page.evaluate(() => document.getElementById("play").click());
  return page;
}

const seek = (page, tick) => page.evaluate((tick) => {
  const bar = document.getElementById("seek");
  bar.value = String(tick);
  bar.dispatchEvent(new Event("input"));
}, tick);

async function windows(browser, result) {
  const page = await devPage(browser);
  result.before = await page.evaluate(() => window.playerDetail.stats());
  result.heapBeforeBytes = await heap(page);
  result.windows = [];
  for (const [index, [start, end]] of result.before.windows.entries()) {
    await seek(page, Math.min(start + 1, end));
    await frames(page, 2);
    const one = await page.evaluate((index) => new Promise((done, failed) => setTimeout(() => {
      try {
        window.__long.length = 0;
        const figures = window.playerDetail.install(index);
        const installed = performance.now();
        const next = () => {
          const frame = window.__frames.find((f) => f[1] >= installed);
          if (!frame) return setTimeout(next, 5);
          // The first frame of the new world, and the tasks of this install and that frame.
          setTimeout(() => done({ ...figures, firstFrameJsMs: frame[2] - frame[1], longTasks: window.__long.map((t) => t[1]) }), 200);
        };
        next();
      } catch (error) {
        failed(error);
      }
    }, 0)), index);
    result.windows.push({ index, ticks: [start, end], ...one, heapBytes: await heap(page) });
    if (index % 10 === 0) console.error(name, "window", index, Math.round(one.buildMs + one.planMs), "ms");
  }
  result.after = await page.evaluate(() => window.playerDetail.stats());
  result.rss = await rss(browser);
}

async function same(browser, result) {
  const page = await devPage(browser);
  const { windows } = await page.evaluate(() => window.playerDetail.stats());
  const index = Number(arg);
  const [start, end] = windows[index];
  result.index = index;
  result.ticks = [0.05, 0.3, 0.5, 0.7, 0.95].map((f) => Math.round(start + f * (end - start)));
  const shots = async () => {
    const hashes = [];
    for (const tick of result.ticks) {
      await seek(page, tick - 1);
      await frames(page, 2);
      await seek(page, tick);
      await frames(page, 4);
      await sleep(300);
      hashes.push(createHash("sha256").update(await page.locator("#view").screenshot()).digest("hex"));
    }
    return hashes;
  };
  result.classic = await shots();
  result.installed = await page.evaluate((index) => window.playerDetail.install(index), index);
  result.page = await shots();
  // Another window in between, so the worker's install changes what is drawn.
  await page.evaluate((index) => window.playerDetail.install(index), (index + 1) % windows.length);
  result.built = [await page.evaluate((index) => window.playerDetail.build(index), index)];
  result.worker = await shots();
  result.built.push(await page.evaluate((index) => window.playerDetail.build(index), index));
  result.same = result.ticks.map((_, i) => result.page[i] === result.worker[i]);
}

async function worker(browser, result) {
  const page = await devPage(browser);
  result.measured = [];
  for (const index of arg.split(",").map(Number)) {
    const one = await page.evaluate((index) => window.playerDetail.build(index), index);
    result.measured.push({ index, ...one });
    console.error(name, "worker", index, JSON.stringify(one));
  }
  result.pageHeapBytes = await heap(page);
}

const TRACE = ["toplevel", "devtools.timeline", "blink.user_timing", "gpu", "gpu.dawn", "disabled-by-default-gpu.dawn", "disabled-by-default-gpu.service"];

/** The profile's self time by function, its time under each function, and its heaviest
 *  stacks, in ms. A recursive function counts once a sample. */
function summarise(profile) {
  const nodes = new Map(profile.nodes.map((n) => [n.id, n]));
  const parent = new Map();
  for (const n of profile.nodes) for (const c of n.children ?? []) parent.set(c, n.id);
  const names = (id) => {
    const out = [];
    for (let at = id; at !== undefined; at = parent.get(at)) out.push(nodes.get(at).callFrame.functionName || "(anonymous)");
    return out;
  };
  const self = {};
  const total = {};
  const stacks = {};
  for (const [i, id] of profile.samples.entries()) {
    const ms = (profile.timeDeltas[i + 1] ?? 0) / 1000;
    const stack = names(id);
    if (stack[0] === "(idle)") continue;
    self[stack[0]] = (self[stack[0]] ?? 0) + ms;
    for (const f of new Set(stack)) total[f] = (total[f] ?? 0) + ms;
    const key = stack.slice(0, 8).join(" < ");
    stacks[key] = (stacks[key] ?? 0) + ms;
  }
  const top = (by, n) => Object.entries(by).sort((a, b) => b[1] - a[1]).slice(0, n).map(([k, v]) => [round(v), k]);
  return { self: top(self, 30), total: top(total, 60), stacks: top(stacks, 25) };
}

/** Time by process, thread and event name over the trace's complete and paired events, in ms. */
function traced(events) {
  const process = {};
  const thread = {};
  for (const e of events) {
    if (e.ph !== "M") continue;
    if (e.name === "process_name") process[e.pid] = e.args.name;
    if (e.name === "thread_name") thread[`${e.pid}/${e.tid}`] = e.args.name;
  }
  const open = new Map();
  const by = {};
  const add = (e, us) => {
    const key = `${process[e.pid] ?? e.pid} | ${thread[`${e.pid}/${e.tid}`] ?? e.tid} | ${e.name}`;
    const held = (by[key] ??= { ms: 0, count: 0, maxMs: 0 });
    held.ms += us / 1000;
    held.count++;
    held.maxMs = Math.max(held.maxMs, us / 1000);
  };
  for (const e of [...events].sort((a, b) => a.ts - b.ts)) {
    if (e.ph === "X") add(e, e.dur ?? 0);
    if (e.ph !== "B" && e.ph !== "E") continue;
    const key = `${e.pid}/${e.tid}`;
    if (!open.has(key)) open.set(key, []);
    if (e.ph === "B") open.get(key).push(e);
    else if (open.get(key).length) {
      const began = open.get(key).pop();
      add(began, e.ts - began.ts);
    }
  }
  return Object.entries(by).sort((a, b) => b[1].ms - a[1].ms).slice(0, 60)
    .map(([k, v]) => [round(v.ms), v.count, round(v.maxMs), k]);
}

async function profile(browser, result) {
  const fresh = async () => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 } });
    const page = await context.newPage();
    page.on("pageerror", (error) => console.error("pageerror:", error.message));
    await page.addInitScript(instrument);
    await open(page, true);
    await loadFilm(page);
    await sleep(3000);
    return { context, page };
  };
  // Unprofiled first: the profiler and the trace slow what they measure.
  const plain = await fresh();
  const first = await switchModern(plain.page, 500);
  result.plain = { lookSwitchMs: first.lookSwitchMs, movingMs: first.movingMs, nextFrameMs: first.nextFrameMs };
  await plain.context.close();
  const { context, page } = await fresh();
  const cdp = await context.newCDPSession(page);
  await cdp.send("Profiler.enable");
  await cdp.send("Profiler.setSamplingInterval", { interval: 500 });
  const trace = path.join(outDir, `${name}-switch-trace.json`);
  await browser.startTracing(page, { path: trace, categories: TRACE });
  await cdp.send("Profiler.start");
  const second = await switchModern(page, 500);
  const { profile: cpu } = await cdp.send("Profiler.stop");
  await browser.stopTracing();
  fs.writeFileSync(path.join(outDir, `${name}-switch.cpuprofile`), JSON.stringify(cpu));
  result.profiled = { lookSwitchMs: second.lookSwitchMs, movingMs: second.movingMs, nextFrameMs: second.nextFrameMs };
  result.cpu = summarise(cpu);
  result.trace = traced(JSON.parse(fs.readFileSync(trace, "utf8")).traceEvents);
  await context.close();
  console.log(JSON.stringify({ plain: result.plain, profiled: result.profiled }));
  for (const [title, rows] of [["total", result.cpu.total], ["self", result.cpu.self], ["stacks", result.cpu.stacks], ["trace: ms, count, max, where", result.trace]]) {
    console.log(`\n## ${title}`);
    for (const row of rows) console.log(row.join("  "));
  }
}

/** Large windows of `ACCIDENT` and `BACKSTAB` to seek to, as the #3159 plan lists them. */
const HEAVY = { ACCIDENT: [6, 7, 9, 10, 13, 25, 26, 27, 30, 31], BACKSTAB: [1, 2, 4, 5, 8, 9, 63, 64, 71, 72] };

async function seeks(browser, result) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 } });
  const page = await context.newPage();
  page.on("pageerror", (error) => console.error("pageerror:", error.message));
  await page.addInitScript(instrument);
  await open(page, "stream");
  await loadFilm(page);
  result.classicHeapBytes = await heap(page);
  result.rssBefore = await rss(browser);
  await switchModern(page, 0);
  const { windows } = await page.evaluate(() => window.playerDetail.stats());
  const wanted = arg ? arg.split(",").map(Number) : HEAVY[name.toUpperCase()];
  if (!wanted) throw new Error(`no windows for ${name}: give them as <arg>`);
  result.seeks = [];
  for (const index of [...wanted, ...wanted]) {
    await seek(page, Math.max(0, windows[index][0] - 500));
    const started = Date.now();
    const installed = await waitFor(page, (index) => window.playerDetail.stats().installed === index, index, 25000)
      .then(() => true, () => false);
    const { workerHeapBytes } = await page.evaluate(() => window.playerDetail.stats());
    const one = { index, installed, waitMs: Date.now() - started, pageHeapBytes: await heap(page), workerHeapBytes };
    result.seeks.push(one);
    console.error(name, "seek", JSON.stringify(one));
  }
  result.stats = await page.evaluate(() => window.playerDetail.stats());
  result.long = await page.evaluate(() => window.__long.filter(([, ms]) => ms > 100));
  result.rss = await rss(browser);
  await context.close();
}

const streamSeconds = () => Number(arg ?? 60) * 1000;

/** The profile's samples that fall in one of the `[startMs, endMs]` page-clock windows, where
 *  `originMs` is the page's clock as the profile started. */
function within(profile, originMs, windows) {
  let at = 0;
  const samples = [];
  const timeDeltas = [0];
  for (const [i, id] of profile.samples.entries()) {
    at += (profile.timeDeltas[i] ?? 0) / 1000;
    const ms = originMs + at;
    if (!windows.some(([a, b]) => ms >= a && ms <= b)) continue;
    samples.push(id);
    timeDeltas.push(profile.timeDeltas[i + 1] ?? 0);
  }
  return { nodes: profile.nodes, samples, timeDeltas };
}

async function swaps(browser, result) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 } });
  const page = await context.newPage();
  page.on("pageerror", (error) => console.error("pageerror:", error.message));
  await page.addInitScript(instrument);
  await page.addInitScript(() => (window.__swaps = []));
  await open(page, "stream");
  await loadFilm(page);
  await sleep(3000);
  await switchModern(page, 0);
  const cdp = await context.newCDPSession(page);
  await cdp.send("Profiler.enable");
  await cdp.send("Profiler.setSamplingInterval", { interval: 500 });
  await page.evaluate(() => {
    window.__swaps.length = 0;
    window.__long.length = 0;
  });
  // Sent together on one session, so the page's clock is read as the profile starts.
  const [{ result: clock }] = await Promise.all([
    cdp.send("Runtime.evaluate", { expression: "performance.now()", returnByValue: true }),
    cdp.send("Profiler.start"),
  ]);
  const origin = clock.value;
  await sleep(streamSeconds());
  const { profile: cpu } = await cdp.send("Profiler.stop");
  const made = await page.evaluate(() => [...window.__swaps]);
  const long = await page.evaluate(() => window.__long.filter(([, ms]) => ms > 100));
  result.swaps = made.map(([started, ms, installed]) => ({ atMs: round(started - origin), jsMs: round(ms), installed }));
  result.cpu = summarise(within(cpu, origin, made.map(([started, ms]) => [started, started + ms])));
  result.long = long.map(([started, ms]) => {
    const { total, stacks } = summarise(within(cpu, origin, [[started, started + ms]]));
    return { atMs: round(started - origin), ms, total: total.slice(0, 30), stacks: stacks.slice(0, 10) };
  });
  await context.close();
  console.log(JSON.stringify(result.swaps));
  for (const task of result.long) {
    console.log(`\n## long task at ${task.atMs}: ${task.ms} ms`);
    for (const row of [...task.total, ...task.stacks]) console.log(row.join("  "));
  }
  for (const title of ["total", "self", "stacks"]) {
    console.log(`\n## ${title}`);
    for (const row of result.cpu[title]) console.log(row.join("  "));
  }
}

const grab = async (page, tick) => {
  await seek(page, tick);
  await frames(page, 2);
  return page.evaluate(() => new Promise((done) => (window.__want = done)));
};
const differing = (page, a, b) => page.evaluate(async ([a, b]) => {
  const read = async (url) => {
    const image = await createImageBitmap(await (await fetch(url)).blob());
    const canvas = new OffscreenCanvas(image.width, image.height);
    canvas.getContext("2d").drawImage(image, 0, 0);
    return canvas.getContext("2d").getImageData(0, 0, image.width, image.height).data;
  };
  const [p, q] = [await read(a), await read(b)];
  let n = 0;
  for (let i = 0; i < p.length; i += 4) if (p[i] !== q[i] || p[i + 1] !== q[i + 1] || p[i + 2] !== q[i + 2]) n++;
  return n;
}, [a, b]);
const save = (file, data) => fs.writeFileSync(path.join(outDir, file), Buffer.from(data.split(",")[1], "base64"));

async function clip(browser, result) {
  return clipOne(browser, result, arg ? Number(arg) : await survey(browser, result));
}

/** The window, of the film's second to seventeenth, whose world changes the most pixels 25
 *  ticks past its cut: every classic frame is read first, as an install stays on the page. */
async function survey(browser, result) {
  const page = await devPage(browser);
  const list = (await page.evaluate(() => window.playerDetail.stats())).windows;
  const candidates = list.map((w, i) => i).slice(1, 17).filter((i) => list[i][1] - list[i][0] > 100);
  const classic = [];
  for (const i of candidates) classic.push(await grab(page, list[i][0] + 25));
  result.survey = [];
  for (const [n, i] of candidates.entries()) {
    await page.evaluate((i) => window.playerDetail.install(i), i);
    result.survey.push([i, await differing(page, classic[n], await grab(page, list[i][0] + 25))]);
  }
  await page.context().close();
  const [index] = [...result.survey].sort((a, b) => b[1] - a[1])[0];
  console.error(name, "survey", JSON.stringify(result.survey), "chose", index);
  return index;
}

/** Frames from 2 s before window `index`'s cut to 4 s after it, every fourth tick (12.5 a
 *  second): `before` stays on the classic world, `after` swaps the window's world in at the
 *  cut. */
async function clipOne(browser, result, index) {
  const page = await devPage(browser);
  const list = (await page.evaluate(() => window.playerDetail.stats())).windows;
  const [start, end] = list[index];
  const ticks = [];
  for (let t = Math.max(0, start - 100); t < Math.min(end, start + 200); t += 4) ticks.push(t);
  const classic = [];
  for (const t of ticks) classic.push(await grab(page, t));
  // The control: the same tick on the same world draws the same pixels.
  result.controlPixels = await differing(page, classic[0], await grab(page, ticks[0]));
  console.error(name, "classic frames done; control", result.controlPixels);
  await seek(page, start);
  await frames(page, 2);
  result.install = await page.evaluate((index) => window.playerDetail.install(index), index);
  let changed = 0;
  result.pixels = [];
  for (const [n, t] of ticks.entries()) {
    const swapped = t < start ? classic[n] : await grab(page, t);
    const file = String(n).padStart(4, "0");
    save(`before-${file}.png`, classic[n]);
    save(`after-${file}.png`, swapped);
    if (swapped !== classic[n]) changed++;
    if (t >= start && (t - start) % 40 === 0) result.pixels.push([t, await differing(page, classic[n], swapped)]);
  }
  Object.assign(result, { index, ticks: [ticks[0], ticks.at(-1)], cutTick: start, framesChanged: changed, frames: ticks.length });
}

(async () => {
  const browser = await chromium.launch({ args, channel: process.env.BENCH_CHANNEL, headless: !process.env.BENCH_HEADED });
  const result = {
    mode,
    film: name,
    commit: execSync("git rev-parse --short HEAD", { cwd: __dirname }).toString().trim(),
    chromium: browser.version(),
  };
  const probe = await browser.newPage();
  await probe.goto(url);
  result.adapter = await probe.evaluate(async () => {
    const a = await navigator.gpu?.requestAdapter({ powerPreference: "high-performance" });
    if (!a) return null;
    const { vendor, architecture, device, description, isFallbackAdapter } = a.info;
    return { vendor, architecture, device, description, isFallbackAdapter };
  });
  await probe.context().close();
  try {
    if (mode === "baseline" || mode === "dev") await bench(browser, result, mode === "dev");
    else if (mode === "stream") await bench(browser, result, "stream", streamSeconds());
    else await { windows, worker, same, clip, profile, swaps, seeks }[mode](browser, result);
  } finally {
    fs.writeFileSync(path.join(outDir, `${name}-${mode}.json`), JSON.stringify(result, null, 1));
    await browser.close();
    fs.rmSync(folder, { recursive: true, force: true });
  }
})();
