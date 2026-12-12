import { expect, test } from "bun:test";
import { createPreviewStrip, type PreviewHost } from "./previews";

/** A minimal DOM element: enough of append, remove, hidden and click for the strip. */
class FakeElement {
  readonly children: FakeElement[] = [];
  parent: FakeElement | null = null;
  hidden = false;
  textContent = "";
  type = "";
  width = 0;
  height = 0;
  private readonly clicks: (() => void)[] = [];

  constructor(readonly tagName: string) {}

  append(...nodes: FakeElement[]) {
    for (const node of nodes) {
      node.parent = this;
      this.children.push(node);
    }
  }

  remove() {
    if (!this.parent) return;
    const at = this.parent.children.indexOf(this);
    if (at >= 0) this.parent.children.splice(at, 1);
    this.parent = null;
  }

  addEventListener(type: string, listener: () => void) {
    if (type === "click") this.clicks.push(listener);
  }

  click() {
    for (const listener of this.clicks) listener();
  }
}

/** A document whose elements are the fake above. */
class FakeDocument {
  createElement(tagName: string) {
    return new FakeElement(tagName);
  }
}

/** A strip over a fake container and host, with every call it makes recorded. */
function recorder(names: string[]) {
  const container = new FakeElement("div");
  container.hidden = true;
  const previews: HTMLCanvasElement[] = [];
  const chosen: number[] = [];
  const calls = { set: 0, cleared: 0 };
  const host: PreviewHost = {
    film_cameras: () => names,
    set_previews: (canvases) => {
      calls.set++;
      previews.push(...canvases);
    },
    clear_previews: () => void calls.cleared++,
  };
  const strip = createPreviewStrip({
    container: container as unknown as HTMLElement,
    host,
    choose: (index) => void chosen.push(index),
    document: new FakeDocument() as unknown as Document,
  });
  return { names, container, previews, chosen, calls, strip };
}

test("open builds one button per camera and hands the canvases over in order", () => {
  const { container, previews, calls, strip } = recorder(["camera-1", "camera-2", "camera-3"]);
  strip.open();

  expect(strip.isOpen).toBe(true);
  expect(container.hidden).toBe(false);
  expect(container.children).toHaveLength(3);
  expect(container.children.map((button) => button.tagName)).toEqual(["button", "button", "button"]);
  expect(container.children.map((button) => button.type)).toEqual(["button", "button", "button"]);
  expect(container.children.map((button) => button.children[1].textContent))
    .toEqual(["camera-1", "camera-2", "camera-3"]);

  expect(previews).toHaveLength(3);
  expect(calls.set).toBe(1);
  for (const [index, canvas] of previews.entries()) {
    expect(canvas.width).toBe(160);
    expect(canvas.height).toBe(120);
    expect(canvas).toBe(container.children[index].children[0] as unknown as HTMLCanvasElement);
  }
});

test("open twice builds the buttons and sets the previews once", () => {
  const { container, previews, calls, strip } = recorder(["camera-1"]);
  strip.open();
  strip.open();
  expect(container.children).toHaveLength(1);
  expect(previews).toHaveLength(1);
  expect(calls.set).toBe(1);
});

test("close removes the buttons, hides the strip and clears the host's previews", () => {
  const { container, calls, strip } = recorder(["camera-1", "camera-2"]);
  strip.open();
  strip.close();

  expect(strip.isOpen).toBe(false);
  expect(container.hidden).toBe(true);
  expect(container.children).toEqual([]);
  expect(calls.cleared).toBe(1);

  strip.close();
  expect(calls.cleared).toBe(1);
});

test("a closed refresh does nothing", () => {
  const { container, previews, calls, strip } = recorder(["camera-1"]);
  strip.refresh();

  expect(strip.isOpen).toBe(false);
  expect(container.hidden).toBe(true);
  expect(container.children).toEqual([]);
  expect(previews).toEqual([]);
  expect(calls.set).toBe(0);
  expect(calls.cleared).toBe(0);
});

test("clicking a button chooses that camera's index", () => {
  const { container, chosen, strip } = recorder(["camera-1", "camera-2", "camera-3"]);
  strip.open();
  container.children[1].click();
  container.children[2].click();

  expect(chosen).toEqual([1, 2]);
});

test("no cameras opens an empty strip and never sets previews", () => {
  const { container, previews, calls, strip } = recorder([]);
  strip.open();

  expect(strip.isOpen).toBe(true);
  expect(container.hidden).toBe(false);
  expect(container.children).toEqual([]);
  expect(previews).toEqual([]);
  expect(calls.set).toBe(0);

  strip.close();
  expect(container.hidden).toBe(true);
});

test("an open refresh closes and reopens with the host's current cameras", () => {
  const { names, container, previews, calls, strip } = recorder(["camera-1"]);
  strip.open();
  names.push("camera-2");
  strip.refresh();

  expect(strip.isOpen).toBe(true);
  expect(container.hidden).toBe(false);
  expect(container.children).toHaveLength(2);
  expect(previews).toHaveLength(3);
  expect(calls.set).toBe(2);
  expect(calls.cleared).toBe(1);
});
