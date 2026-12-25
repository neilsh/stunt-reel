import { expect, test } from "bun:test";
import { readLink, withMoment, withView } from "./link";

test("readLink reads the moment and the view", () => {
  expect(readLink("?film=abc&t=12.5s&paused=1&look=modern&camera=camera-2&sun=dusk&shapes=open")).toEqual({
    at: 12.5,
    paused: true,
    look: "modern",
    camera: "camera-2",
    sun: "dusk",
    shapes: "open",
  });
  expect(readLink("?film=abc")).toEqual({ paused: false });
});

test("readLink leaves out a time that is not seconds", () => {
  for (const t of ["", "-1", "1:02", "soon", "Infinity"]) expect(readLink(`?t=${t}`).at).toBeUndefined();
});

test("withView sets the given values and clears the rest, keeping other parameters", () => {
  const set = withView("https://x.test/player/?film=abc&sun=dusk&debug", { look: "modern" });
  expect(set).toBe("https://x.test/player/?film=abc&debug=&look=modern");
});

test("withMoment writes a link readLink reads back", () => {
  const url = new URL(withMoment("https://x.test/player/?film=abc&paused=1", { camera: "orbit" }, 3.14159, false));
  expect(readLink(url.search)).toEqual({ at: 3.14, paused: false, camera: "orbit" });
  expect(readLink(new URL(withMoment(url.href, {}, 2, true)).search)).toEqual({ at: 2, paused: true });
});
