import { expect, test } from "bun:test";
import { formatMs, type Loading, LoadingScreen, LoadSteps, painted, Switches, type SwitchKind, type StepNames, type Visibility } from "./loading";

const STEPS: StepNames = [["script", "Film script"], ["models", "Open models"], ["build", "Island and film"]];

test("steps keep their order, and only one that ran has a time", () => {
  const steps = new LoadSteps(STEPS);
  steps.start("script", 100, "55 kB");
  steps.finish("script", 400);
  steps.finish("script", 900, "another"); // a second end changes nothing
  steps.finish("models", 900, "kept from your last visit");
  steps.start("unknown", 900);
  steps.finish("unknown", 900);
  expect(steps.all.map((s) => [s.name, s.state, s.detail, s.ms])).toEqual([
    ["script", "done", "55 kB", 300],
    ["models", "done", "kept from your last visit", 0],
    ["build", "waiting", "", 0],
  ]);
});

test("a step keeps its start and the detail set while it waited, and resets", () => {
  const steps = new LoadSteps(STEPS);
  steps.detail("models", "downloading");
  steps.start("models", 10);
  steps.start("models", 500, "again");
  steps.detail("models", "fitting");
  steps.finish("models", 1010);
  steps.detail("models", "late");
  expect(steps.all[1]).toMatchObject({ state: "done", detail: "fitting", ms: 1000 });
  steps.reset("models");
  expect(steps.all[1]).toMatchObject({ state: "waiting", detail: "", ms: 0 });
});

test("times read as milliseconds, then seconds, and nothing under one millisecond", () => {
  expect([0.4, 12.6, 1234].map(formatMs)).toEqual(["", "13 ms", "1.2 s"]);
});

/** A panel over a view that records what it is told. */
function screen() {
  const shown: (Loading | null)[] = [];
  const held: boolean[] = [];
  const panels = new LoadingScreen((panel) => shown.push(panel), (on) => held.push(on), () => 0);
  return { panels, shown, held };
}

test("only the panel's latest load draws on it or takes it away", () => {
  const { panels, shown, held } = screen();
  const first = panels.show("A", "", STEPS);
  const second = panels.show("B", "", STEPS);
  const draws = shown.length;
  first.start("build");
  first.name("A again", "");
  first.hide();
  expect(shown.length).toBe(draws);
  expect(panels.current).toBe(second);
  second.hide();
  expect(panels.current).toBeNull();
  expect(held).toEqual([true, false]);
});

test("a film load holds the old picture until its own is drawn; a switch holds nothing", () => {
  const { panels, held } = screen();
  const film = panels.show("A", "", STEPS);
  panels.frameDrawn(); // still loading
  expect(panels.held).toBe(true);
  film.done();
  panels.frameDrawn();
  expect(panels.current).toBeNull();
  const look = panels.show("Modern look", "A", STEPS, "switch");
  expect(panels.held).toBe(false);
  look.done();
  panels.frameDrawn();
  expect(panels.current).toBeNull();
  expect(held).toEqual([true, false]);
});

test("nothing shows once the player has stopped", () => {
  const { panels, shown } = screen();
  panels.show("A", "", STEPS);
  panels.stop();
  const late = panels.show("B", "", STEPS);
  late.start("build");
  expect(panels.current).toBeNull();
  expect(shown.at(-1)).toBeNull();
});

/** A page to ask `painted` about, hidden or shown. */
function page(hidden = false) {
  const listeners = new Set<() => void>();
  return {
    hidden,
    listeners,
    addEventListener: (_: string, listener: () => void) => listeners.add(listener),
    removeEventListener: (_: string, listener: () => void) => listeners.delete(listener),
  };
}

const settled = async (promise: Promise<unknown>) => {
  let done = false;
  void promise.then(() => (done = true));
  await Bun.sleep(1);
  return done;
};

test("painted waits for a frame, then for the task after it", async () => {
  const shown = page();
  let frame = () => {};
  const promise = painted(shown as unknown as Visibility, (callback) => (frame = callback));
  expect(await settled(promise)).toBe(false);
  frame();
  expect(await settled(promise)).toBe(true);
  expect(shown.listeners.size).toBe(0);
});

test("painted does not wait in a tab that is hidden, or becomes so", async () => {
  expect(await settled(painted(page(true) as unknown as Visibility, () => expect.unreachable()))).toBe(true);
  const shown = page();
  const promise = painted(shown as unknown as Visibility, () => {});
  for (const listener of shown.listeners) listener(); // a change that leaves it shown
  expect(await settled(promise)).toBe(false);
  shown.hidden = true;
  for (const listener of shown.listeners) listener();
  expect(await settled(promise)).toBe(true);
  expect(shown.listeners.size).toBe(0);
});

/** The pickers as the page has them: each switch puts its picker's present choice in force. */
function pickers() {
  const { panels } = screen();
  const picker: Record<SwitchKind, string> = { look: "classic", quality: "standard", shapes: "own", lamps: "on" };
  const inForce = { ...picker };
  const paints: (() => void)[] = [];
  const applied: string[] = [];
  let stopped = false;
  const switches = new Switches({
    pending: () => panels.held,
    show: (title) => panels.show(title, "", STEPS, "switch"),
    painted: () => new Promise<void>((resolve) => paints.push(resolve)),
    stopped: () => stopped,
  });
  const choose = (kind: SwitchKind, value: string) => {
    picker[kind] = value;
    return switches.run(kind, value, () => {
      inForce[kind] = picker[kind];
      applied.push(`${kind} ${picker[kind]}`);
    });
  };
  const paint = async () => {
    for (const resolve of paints.splice(0)) resolve();
    await Bun.sleep(0);
  };
  return { panels, switches, choose, paint, picker, inForce, applied, stop: () => (stopped = true) };
}

test("a switch runs after the panel is painted, and the panel goes with its picture", async () => {
  const { panels, choose, paint, applied } = pickers();
  void choose("look", "modern");
  expect(panels.current?.title).toBe("modern");
  expect(applied).toEqual([]);
  await paint();
  expect(applied).toEqual(["look modern"]);
  panels.frameDrawn();
  expect(panels.current).toBeNull();
});

test("a newer switch of a kind replaces the one waiting, and never another kind's", async () => {
  const { choose, paint, applied, inForce, picker } = pickers();
  void choose("look", "modern");
  void choose("quality", "high");
  void choose("look", "smooth");
  await paint();
  expect(applied.sort()).toEqual(["look smooth", "quality high"]);
  expect(inForce).toEqual(picker);
});

test("a superseded switch does not run, and none runs once stopped", async () => {
  const { panels, switches, choose, paint, applied, stop } = pickers();
  void choose("shapes", "open");
  switches.supersede("shapes");
  await paint();
  expect(panels.current).toBeNull();
  void choose("look", "modern");
  stop();
  await paint();
  expect(applied).toEqual([]);
});

test("while a film loads, a switch runs at once and leaves the film's panel", async () => {
  const { panels, choose, applied } = pickers();
  const film = panels.show("A", "", STEPS);
  await choose("look", "modern");
  await choose("quality", "high");
  expect(applied).toEqual(["look modern", "quality high"]);
  expect(panels.current).toBe(film);
});

test("a film chosen while a switch waits keeps the panel, and the switch still runs", async () => {
  const { panels, choose, paint, applied } = pickers();
  void choose("look", "modern");
  const film = panels.show("A", "", STEPS);
  await paint();
  expect(applied).toEqual(["look modern"]);
  panels.frameDrawn();
  expect(panels.current).toBe(film);
});

test("a switch that throws still loses its panel", async () => {
  const { panels, switches, paint } = pickers();
  const failed = switches.run("look", "modern", () => {
    throw new Error("no");
  });
  // Bun's `rejects` blocks until the promise settles, which only `paint` below can do.
  const caught = failed.catch((error: Error) => error.message);
  await paint();
  expect(await caught).toBe("no");
  panels.frameDrawn();
  expect(panels.current).toBeNull();
});
