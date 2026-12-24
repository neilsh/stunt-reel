const { chromium } = require("playwright");
const args = ["--enable-unsafe-webgpu","--use-angle=vulkan","--enable-features=Vulkan","--disable-vulkan-surface"];
(async () => {
  const browser = await chromium.launch({ args });
  for (const wait of [0, 90000, 0, 90000]) {
    const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
    const page = await context.newPage();
    page.on("pageerror", (e) => console.log("pageerror", e.message));
    page.on("console", (m) => { if (m.type() === "error") console.log("console", m.text()); });
    await page.addInitScript(() => {
      window.__pipes = [];
      const request = GPUAdapter.prototype.requestDevice;
      GPUAdapter.prototype.requestDevice = async function (d) { return (window.__device = await request.call(this, d)); };
      const real = GPUDevice.prototype.createRenderPipeline;
      GPUDevice.prototype.createRenderPipeline = function (d) { window.__pipes.push(d.label); return real.call(this, d); };
    });
    await page.goto("http://localhost:4322/stunt-reel/player/");
    await page.waitForFunction(() => window.playerStats?.filmLoadedAt, null, { timeout: 300000 });
    const t0 = Date.now();
    await page.waitForTimeout(wait);
    const before = await page.evaluate(() => window.__pipes.length);
    const at = await page.evaluate(() => { const at = performance.now(); delete window.playerStats.firstMovingFrameAt; const s = document.getElementById("look"); s.value = "modern"; s.dispatchEvent(new Event("change")); return at; });
    await page.waitForFunction(() => window.playerStats.firstMovingFrameAt, null, { timeout: 300000 });
    const r = await page.evaluate(async (at) => { await new Promise((d) => requestAnimationFrame(() => requestAnimationFrame(d))); await window.__device.queue.onSubmittedWorkDone(); return { switch: performance.now() - at, pipes: window.__pipes }; }, at);
    console.log("wait", wait, "made before switch", before, "after", r.pipes.length, "distinct", new Set(r.pipes).size, "switchMs", Math.round(r.switch));
    await context.close();
  }
  await browser.close();
})();
