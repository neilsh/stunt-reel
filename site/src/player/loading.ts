// The loading screen over the picture: what is being loaded, step by step.

export type StepState = "waiting" | "running" | "done";
export interface Step { name: string; label: string; state: StepState; detail: string; from: number; ms: number }

/** The steps of one load, in the order shown. */
export class LoadSteps {
  readonly steps: Step[] = [];
  constructor(names: [name: string, label: string][]) {
    for (const [name, label] of names) this.steps.push({ name, label, state: "waiting", detail: "", from: 0, ms: 0 });
  }
  private step(name: string) { return this.steps.find((s) => s.name === name); }
  start(name: string, now: number, detail = "") {
    const s = this.step(name);
    if (!s || s.state !== "waiting") return;
    Object.assign(s, { state: "running", from: now, detail });
  }
  finish(name: string, now: number, detail?: string) {
    const s = this.step(name);
    if (!s || s.state === "done") return;
    if (s.state === "running") s.ms = now - s.from;
    s.state = "done";
    if (detail !== undefined) s.detail = detail;
  }
}

export const formatMs = (ms: number) => (ms < 1 ? "" : ms < 1000 ? `${Math.round(ms)} ms` : `${(ms / 1000).toFixed(1)} s`);

/** Resolves once the browser has painted what the page shows now, or at once in a hidden tab,
 *  which never paints. */
export const painted = () => new Promise<void>((resolve) => {
  if (document.hidden) return resolve();
  document.addEventListener("visibilitychange", () => resolve(), { once: true });
  requestAnimationFrame(() => setTimeout(resolve, 0));
});

const $ = (id: string) => document.getElementById(id)!;

export class LoadingScreen {
  load: LoadSteps | null = null;
  show(title: string, facts: string, names: [string, string][]) {
    this.load = new LoadSteps(names);
    const box = $("loading");
    const again = box.hidden;
    $("loading-title").textContent = title;
    $("loading-facts").textContent = facts;
    box.classList.remove("leaving");
    box.hidden = false;
    if (again) { box.style.animation = "none"; void box.offsetWidth; box.style.animation = ""; }
    this.draw();
  }
  title(title: string, facts: string) { $("loading-title").textContent = title; $("loading-facts").textContent = facts; }
  start(name: string, detail?: string) { this.load?.start(name, performance.now(), detail); this.draw(); }
  finish(name: string, detail?: string) { this.load?.finish(name, performance.now(), detail); this.draw(); }
  /** The last step has started: the next frame drawn is the new picture. */
  get drawing() { return this.load?.steps.at(-1)?.state === "running"; }
  hide() { this.load = null; $("loading").hidden = true; }
  private draw() {
    if (!this.load) return;
    $("loading-steps").replaceChildren(...this.load.steps.map((s) => {
      const li = document.createElement("li");
      li.className = s.state;
      for (const text of [s.label, s.detail, s.state === "done" ? formatMs(s.ms) : ""]) {
        const span = document.createElement("span");
        span.textContent = text;
        li.append(span);
      }
      return li;
    }));
  }
}
