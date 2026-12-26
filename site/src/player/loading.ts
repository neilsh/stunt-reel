// The loading screen over the picture (#3406): what is being loaded, step by step. The page comes
// in as arguments, so `bun test` covers it without a DOM.

export type StepState = "waiting" | "running" | "done";

export interface Step {
  name: string;
  label: string;
  /** Whether this load takes the step at all. */
  shown: boolean;
  state: StepState;
  detail: string;
  from: number;
  /** How long it ran, once done; 0 for a step that never ran. */
  ms: number;
}

/** A step's name and its label. */
export type StepNames = [name: string, label: string][];

/** The steps of one load, in the order shown. A step it does not have is ignored. */
export class LoadSteps {
  readonly all: Step[];

  constructor(names: StepNames) {
    this.all = names.map(([name, label]) => ({ name, label, shown: true, state: "waiting", detail: "", from: 0, ms: 0 }));
  }

  private step(name: string) {
    return this.all.find((step) => step.name === name);
  }

  /** Starts a waiting step. */
  start(name: string, now: number, detail?: string) {
    const step = this.step(name);
    if (step?.state !== "waiting") return;
    Object.assign(step, { state: "running", from: now, detail: detail ?? step.detail });
  }

  /** Ends a step, keeping its detail unless one is given; a second end changes nothing. */
  finish(name: string, now: number, detail?: string) {
    const step = this.step(name);
    if (!step || step.state === "done") return;
    if (step.state === "running") step.ms = now - step.from;
    step.state = "done";
    step.detail = detail ?? step.detail;
  }

  state(name: string): StepState | undefined {
    return this.step(name)?.state;
  }

  detail(name: string, detail: string) {
    const step = this.step(name);
    if (step && step.state !== "done") step.detail = detail;
  }

  /** Puts a step back to waiting. */
  reset(name: string) {
    const step = this.step(name);
    if (step) Object.assign(step, { state: "waiting", detail: "", ms: 0 });
  }

  include(name: string, shown: boolean) {
    const step = this.step(name);
    if (step) step.shown = shown;
  }
}

export const formatMs = (ms: number) => (ms < 1 ? "" : ms < 1000 ? `${Math.round(ms)} ms` : `${(ms / 1000).toFixed(1)} s`);

/** A film load holds the old picture and its sound while it is up; a switch does not. */
export type PanelKind = "film" | "switch";

/** One load's hold on the panel: once another has it, or it is hidden, nothing done here shows. */
export class Loading {
  title = "";
  facts = "";
  /** The Film menu value the panel is for; null until one is known. */
  film: string | null = null;
  /** The panel goes once the next frame is drawn. */
  ending = false;
  readonly steps: LoadSteps;

  constructor(private readonly screen: LoadingScreen, readonly kind: PanelKind, names: StepNames) {
    this.steps = new LoadSteps(names);
  }

  name(title: string, facts: string) {
    this.title = title;
    this.facts = facts;
    this.screen.draw(this);
  }

  start(step: string, detail?: string) {
    this.steps.start(step, this.screen.now(), detail);
    this.screen.draw(this);
  }

  finish(step: string, detail?: string) {
    this.steps.finish(step, this.screen.now(), detail);
    this.screen.draw(this);
  }

  detail(step: string, detail: string) {
    this.steps.detail(step, detail);
    this.screen.draw(this);
  }

  reset(step: string) {
    this.steps.reset(step);
    this.screen.draw(this);
  }

  include(step: string, shown: boolean) {
    this.steps.include(step, shown);
    this.screen.draw(this);
  }

  /** The load is done: the next frame drawn is its picture. */
  done() {
    this.ending = true;
  }

  hide() {
    this.screen.hide(this);
  }
}

/** The panel, which shows one load at a time. */
export class LoadingScreen {
  private panel: Loading | null = null;
  private stopped = false;

  constructor(
    /** Puts a load on the page, or takes the panel away. */
    private readonly view: (panel: Loading | null) => void,
    /** Told when the old picture must be held, and when it may go on. */
    private readonly hold: (held: boolean) => void = () => {},
    readonly now: () => number = () => performance.now(),
  ) {}

  /** Gives the panel to a new load, unless the player has stopped. */
  show(title: string, facts: string, names: StepNames, kind: PanelKind = "film"): Loading {
    const panel = new Loading(this, kind, names);
    Object.assign(panel, { title, facts });
    if (!this.stopped) this.set(panel);
    return panel;
  }

  get current() {
    return this.panel;
  }

  /** Whether a film load has the panel. */
  get held() {
    return this.panel?.kind === "film";
  }

  draw(panel: Loading) {
    if (panel === this.panel) this.view(panel);
  }

  hide(panel: Loading) {
    if (panel === this.panel) this.set(null);
  }

  /** A frame has been drawn: a load that is done has its picture up. */
  frameDrawn() {
    if (this.panel?.ending) this.set(null);
  }

  /** Takes the panel away for good: the player has stopped, and its message stays. */
  stop() {
    this.stopped = true;
    this.set(null);
  }

  private set(panel: Loading | null) {
    const was = this.held;
    this.panel = panel;
    this.view(panel);
    if (was !== this.held) this.hold(this.held);
  }
}

/** The view that draws on the panel's element. */
export function panelView(root: HTMLElement) {
  const part = (selector: string) => root.querySelector<HTMLElement>(selector)!;
  const [title, facts, list] = [part("h2"), part("p"), part("ol")];
  return (panel: Loading | null) => {
    root.hidden = !panel;
    if (!panel) return;
    title.textContent = panel.title;
    facts.textContent = panel.facts;
    list.replaceChildren(...panel.steps.all.filter((step) => step.shown).map((step) => {
      const item = document.createElement("li");
      item.className = step.state;
      for (const text of [step.label, step.detail, step.state === "done" ? formatMs(step.ms) : ""]) {
        const span = document.createElement("span");
        span.textContent = text;
        item.append(span);
      }
      return item;
    }));
  };
}

/** The parts of the document `painted` asks. */
export type Visibility = Pick<Document, "hidden" | "addEventListener" | "removeEventListener">;

/** Resolves once the browser has painted what the page shows now, or at once in a hidden tab,
 *  which never paints. */
export function painted(
  page: Visibility = document,
  frame: (callback: () => void) => void = (callback) => requestAnimationFrame(callback),
): Promise<void> {
  return new Promise((resolve) => {
    if (page.hidden) return resolve();
    const done = () => {
      page.removeEventListener("visibilitychange", changed);
      resolve();
    };
    const changed = () => {
      if (page.hidden) done();
    };
    page.addEventListener("visibilitychange", changed);
    // The frame's callback runs before its paint; a task queued there runs after it.
    frame(() => setTimeout(done, 0));
  });
}

/** The pickers whose switch blocks the page. */
export type SwitchKind = "look" | "quality" | "shapes" | "lamps";

/** Runs a picker's switch under the panel: shown, painted, then switched. A newer switch of the
 *  same kind replaces an older one still waiting for its paint. */
export class Switches {
  private readonly turns = new Map<SwitchKind, number>();

  constructor(
    private readonly page: {
      /** Whether a film load is on its way, whose panel a switch leaves alone. */
      pending: () => boolean;
      show: (title: string) => Loading;
      painted: () => Promise<void>;
      stopped: () => boolean;
    },
  ) {}

  /** Drops a switch of `kind` still waiting; returns this turn's number. */
  supersede(kind: SwitchKind): number {
    const turn = (this.turns.get(kind) ?? 0) + 1;
    this.turns.set(kind, turn);
    return turn;
  }

  async run(kind: SwitchKind, title: string, apply: () => void): Promise<void> {
    const turn = this.supersede(kind);
    if (this.page.pending()) return apply();
    const panel = this.page.show(title);
    await this.page.painted();
    // The newer one may show no panel of its own, so this one's goes with it.
    if (this.page.stopped() || this.turns.get(kind) !== turn) return panel.hide();
    try {
      apply();
    } finally {
      panel.done();
    }
  }
}
