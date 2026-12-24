import { expect, test } from "bun:test";
import { forPage } from "./keys";

test("a text field and a menu keep their keys", () => {
  expect(forPage({ tagName: "INPUT", type: "search" }, false)).toBe(false);
  expect(forPage({ tagName: "SELECT", type: "select-one" }, false)).toBe(false);
});

test("the seek bar, the page and no target leave them to the page", () => {
  expect(forPage({ tagName: "INPUT", type: "range" }, false)).toBe(true);
  expect(forPage({ tagName: "BODY" }, false)).toBe(true);
  expect(forPage(null, false)).toBe(true);
});

test("an open library keeps every key", () => {
  expect(forPage({ tagName: "TR" }, true)).toBe(false);
});
