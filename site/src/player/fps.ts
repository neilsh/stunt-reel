/** Frame-rate figures over the meter's retained window. */
export interface FpsFigures {
  fps: number;
  meanMs: number;
  worstMs: number;
}

/** Measures the frame rate from requestAnimationFrame timestamps over a sliding window. */
export class FpsMeter {
  private readonly windowMs: number;
  private samples: number[] = [];

  /** @param windowMs how far back from the newest push samples are kept, in ms. */
  constructor(windowMs = 1000) {
    this.windowMs = windowMs;
  }

  /** Records one frame's rAF timestamp `now` (ms), dropping samples older than `windowMs` before it. */
  push(now: number): void {
    const cutoff = now - this.windowMs;
    while (this.samples.length > 0 && this.samples[0] < cutoff) this.samples.shift();
    this.samples.push(now);
  }

  /** Figures over the retained window, or null with fewer than 2 samples. */
  figures(): FpsFigures | null {
    const count = this.samples.length;
    if (count < 2) return null;
    const oldest = this.samples[0];
    const newest = this.samples[count - 1];
    const span = newest - oldest;
    if (span <= 0) return { fps: 0, meanMs: 0, worstMs: 0 };
    let worstMs = 0;
    for (let i = 1; i < count; i++) worstMs = Math.max(worstMs, this.samples[i] - this.samples[i - 1]);
    return { fps: ((count - 1) / span) * 1000, meanMs: span / (count - 1), worstMs };
  }

  /** Forget all samples (call on pause/resume). */
  reset(): void {
    this.samples = [];
  }
}

/** The readout's text: `paused` while paused, `… fps` before two samples, else the figures. */
export function formatFps(f: FpsFigures | null, paused: boolean): string {
  if (paused) return "paused";
  if (!f) return "… fps";
  return `${Math.round(f.fps)} fps · ${f.meanMs.toFixed(1)} ms avg · ${f.worstMs.toFixed(1)} ms worst`;
}
