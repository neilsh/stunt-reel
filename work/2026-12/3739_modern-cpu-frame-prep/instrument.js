// Runs before the page's scripts: per-pass GPU timestamps, CPU time of each animation frame and
// of the WebGPU calls in it, and draws skipped by pipeline label. window.__prof holds it all.
(() => {
  const params = new URLSearchParams(location.search);
  const skip = (params.get("skip") || "").split(",").filter(Boolean);
  const gpu = params.get("prof") === "gpu"; // else CPU only: the two are separate runs
  const P = (window.__prof = { on: false, frames: [], labels: new Set(), errors: [] });
  let device, set, resolved, frame = null, next = 0;
  const MAX = 128;
  const free = [];
  const requestDevice = GPUAdapter.prototype.requestDevice;
  GPUAdapter.prototype.requestDevice = async function (d = {}) {
    P.timestamps = this.features.has("timestamp-query");
    P.adapter = `${this.info?.vendor} ${this.info?.architecture} ${this.info?.device}`;
    const want = gpu && P.timestamps ? ["timestamp-query"] : [];
    device = await requestDevice.call(this, { ...d, requiredFeatures: [...(d.requiredFeatures || []), ...want] });
    device.addEventListener("uncapturederror", (e) => P.errors.push(e.error.message.slice(0, 300)));
    if (want.length) {
      set = device.createQuerySet({ type: "timestamp", count: MAX });
      resolved = device.createBuffer({ size: MAX * 8, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC });
    }
    return device;
  };
  const labels = new WeakMap();
  for (const name of ["createRenderPipeline", "createRenderPipelineAsync"]) {
    const make = GPUDevice.prototype[name];
    GPUDevice.prototype[name] = function (d) {
      const label = d.label || "";
      P.labels.add(label);
      const tag = (p) => (labels.set(p, label), p);
      const made = make.call(this, d);
      return made instanceof Promise ? made.then(tag) : tag(made);
    };
  }
  // window.__rewrite is [[from, to], ...] of WGSL text; each `from` counts the shaders it changed.
  const rewrites = window.__rewrite || [];
  P.rewritten = rewrites.map(() => 0);
  const createShaderModule = GPUDevice.prototype.createShaderModule;
  GPUDevice.prototype.createShaderModule = function (d) {
    let code = d.code;
    rewrites.forEach(([was, now], i) => {
      if (code.includes(was)) P.rewritten[i]++;
      code = code.replaceAll(was, now);
    });
    return createShaderModule.call(this, { ...d, code });
  };
  const begin = GPUCommandEncoder.prototype.beginRenderPass;
  GPUCommandEncoder.prototype.beginRenderPass = function (d) {
    if (frame) frame.passes++;
    if (frame && set && next + 2 <= MAX && !d.timestampWrites) {
      frame.marks.push(d.label || "?");
      d = { ...d, timestampWrites: { querySet: set, beginningOfPassWriteIndex: next, endOfPassWriteIndex: next + 1 } };
      next += 2;
    }
    return begin.call(this, d);
  };
  if (skip.length) {
    const current = new WeakMap();
    const setPipeline = GPURenderPassEncoder.prototype.setPipeline;
    GPURenderPassEncoder.prototype.setPipeline = function (p) {
      current.set(this, skip.includes(labels.get(p)));
      return setPipeline.call(this, p);
    };
    for (const name of ["draw", "drawIndexed"]) {
      const real = GPURenderPassEncoder.prototype[name];
      GPURenderPassEncoder.prototype[name] = function (...a) {
        if (!current.get(this)) return real.apply(this, a);
      };
    }
  }
  if (!gpu && params.has("calls")) {
    // Counts only: a clock read around each of thousands of calls would cost more than the call.
    for (const name of ["setPipeline", "setBindGroup", "setVertexBuffer", "setIndexBuffer", "draw", "drawIndexed"]) {
      const real = GPURenderPassEncoder.prototype[name];
      GPURenderPassEncoder.prototype[name] = function (...a) {
        if (frame) frame.calls[name] = (frame.calls[name] || 0) + 1;
        return real.apply(this, a);
      };
    }
  }
  for (const [type, name] of [[GPUQueue, "writeBuffer"], [GPUQueue, "submit"], [GPUCommandEncoder, "finish"]]) {
    const real = type.prototype[name];
    type.prototype[name] = function (...a) {
      if (!frame) return real.apply(this, a);
      const t = performance.now();
      const out = real.apply(this, a);
      frame.ms[name] = (frame.ms[name] || 0) + performance.now() - t;
      if (name === "writeBuffer") frame.bytes += a[4] ?? a[2].byteLength;
      return out;
    };
  }
  const raf = window.requestAnimationFrame.bind(window);
  // Once `P.gate` is set the page draws only when `__run` steps it: one frame a tick.
  const held = [];
  window.requestAnimationFrame = (callback) => (P.gate ? held.push(callback) : raf((now) => (P.gate ? held.push(callback) : callback(now))));
  const step = (callback, now) => {
    if (!P.on) return callback(now);
    frame = { at: performance.now(), ms: {}, calls: {}, bytes: 0, passes: 0, marks: [] };
    next = 0;
    callback(now);
    frame.cpu = performance.now() - frame.at;
    const done = frame;
    frame = null;
    if (!done.passes) return; // another callback of the page's, which drew nothing
    P.frames.push(done);
    if (!set || !next) return;
    const encoder = device.createCommandEncoder();
    const size = next * 8;
    const out = free.pop() || device.createBuffer({ size: MAX * 8, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
    encoder.resolveQuerySet(set, 0, next, resolved, 0);
    encoder.copyBufferToBuffer(resolved, 0, out, 0, size);
    device.queue.submit([encoder.finish()]);
    done.read = out.mapAsync(GPUMapMode.READ, 0, size).then(() => {
      const t = new BigUint64Array(out.getMappedRange(0, size));
      done.gpu = {};
      done.marks.forEach((label, i) => {
        done.gpu[label] = (done.gpu[label] || 0) + Number(t[2 * i + 1] - t[2 * i]) / 1e6;
      });
      done.span = Number(t.reduce((a, b) => (b > a ? b : a)) - t.reduce((a, b) => (b < a ? b : a))) / 1e6;
      // The passes' union: they may overlap on the GPU, so their sum is not elapsed time.
      let end = 0n;
      let covered = 0n;
      const spans = done.marks.map((_, i) => [t[2 * i], t[2 * i + 1]]).sort((a, b) => (a[0] < b[0] ? -1 : 1));
      for (const [from, to] of spans) {
        if (to > end) covered += to - (from > end ? from : end);
        if (to > end) end = to;
      }
      done.union = Number(covered) / 1e6;
      out.unmap();
      free.push(out);
    });
  };
  // Seeks one tick an animation frame, paced on the GPU when `serial`; gives the wall ms a frame.
  window.__run = async (ticks, serial) => {
    const bar = document.getElementById("seek");
    const start = performance.now();
    for (const tick of ticks) {
      bar.value = String(tick);
      bar.dispatchEvent(new Event("input", { bubbles: true }));
      const now = await new Promise((r) => raf(r));
      for (const callback of held.splice(0)) step(callback, now);
      if (serial) await device.queue.onSubmittedWorkDone();
    }
    await device.queue.onSubmittedWorkDone();
    return (performance.now() - start) / ticks.length;
  };
})();
