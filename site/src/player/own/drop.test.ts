import { expect, test } from "bun:test";
import { takeFileDrops } from "./drop";

function page() {
  const target = new EventTarget();
  const given: unknown[] = [];
  const hovering: boolean[] = [];
  takeFileDrops(target, (data) => given.push(data), (on) => hovering.push(on));
  const send = (type: string, types: string[], relatedTarget: object | null = null) => {
    const event = Object.assign(new Event(type, { cancelable: true }), { dataTransfer: { types }, relatedTarget });
    target.dispatchEvent(event);
    return event.defaultPrevented;
  };
  return { given, hovering, send };
}

test("takes a drop of files, so the browser does not open it", () => {
  const { given, hovering, send } = page();
  expect(send("dragover", ["Files"])).toBe(true);
  expect(send("drop", ["Files"])).toBe(true);
  expect(given).toHaveLength(1);
  expect(hovering).toEqual([true, false]);
});

test("leaves a drag of text to the browser", () => {
  const { given, send } = page();
  expect(send("dragover", ["text/plain"])).toBe(false);
  expect(send("drop", ["text/plain"])).toBe(false);
  expect(given).toHaveLength(0);
});

test("keeps the outline while the drag moves between elements", () => {
  const { hovering, send } = page();
  send("dragleave", ["Files"], {});
  expect(hovering).toEqual([]);
  send("dragleave", ["Files"]);
  expect(hovering).toEqual([false]);
});
