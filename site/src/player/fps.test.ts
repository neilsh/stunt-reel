import { expect, test } from "bun:test";
import { FpsMeter, formatFps } from "./fps";

test("steady 60 Hz pushes over two seconds read about 60 fps", () => {
  const meter = new FpsMeter();
  for (let now = 0; now <= 2000; now += 16.667) meter.push(now);
  const figures = meter.figures()!;
  expect(figures.fps).toBeCloseTo(60, 0);
  expect(figures.meanMs).toBeCloseTo(16.667, 3);
  expect(figures.worstMs).toBeCloseTo(16.667, 3);
});

test("the window drops samples older than its span", () => {
  const meter = new FpsMeter(100);
  meter.push(0);
  meter.push(10);
  meter.push(20);
  meter.push(200);
  expect(meter.figures()).toBeNull();
  meter.push(210);
  expect(meter.figures()).toEqual({ fps: 100, meanMs: 10, worstMs: 10 });
});

test("a 100 ms gap is the worst frame", () => {
  const meter = new FpsMeter();
  for (const now of [0, 16.667, 33.333, 133.333, 150]) meter.push(now);
  expect(meter.figures()!.worstMs).toBeCloseTo(100, 5);
});

test("fewer than two samples have no figures", () => {
  const meter = new FpsMeter();
  expect(meter.figures()).toBeNull();
  meter.push(0);
  expect(meter.figures()).toBeNull();
});

test("reset forgets every sample", () => {
  const meter = new FpsMeter();
  meter.push(0);
  meter.push(16.667);
  expect(meter.figures()).not.toBeNull();
  meter.reset();
  expect(meter.figures()).toBeNull();
});

test("formatFps names the paused, empty and measured cases", () => {
  expect(formatFps({ fps: 60, meanMs: 16.7, worstMs: 20 }, true)).toBe("paused");
  expect(formatFps(null, false)).toBe("… fps");
  expect(formatFps({ fps: 59.94, meanMs: 16.68, worstMs: 100.04 }, false)).toBe("60 fps · 16.7 ms avg · 100.0 ms worst");
});
