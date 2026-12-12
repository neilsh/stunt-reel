import { expect, test } from "bun:test";
import { lazyZips, zipsToFetch } from "./lazy-packs";

const people = { pack: "people", url: "/open/open-people-1.zip", sha256: "aa", ids: [0x3b02, 0x3b03] };

test("reads the manifest's lazy zips below the open folder", () => {
  expect(lazyZips({ lazy: [{ pack: "people", name: "open-people-1.zip", sha256: "aa", ids: [0x3b02, 0x3b03] }] }, "/open/")).toEqual([people]);
  expect(lazyZips({}, "/open/")).toEqual([]);
});

test("a film naming a lazy pack's id fetches its zip once", () => {
  expect(zipsToFetch([0x0101, 0x3b03], [people], new Set())).toEqual([people]);
  expect(zipsToFetch([0x0101, 0x3b03], [people], new Set([people.url]))).toEqual([]);
});

test("a film naming none of its ids never fetches it", () => {
  expect(zipsToFetch([0x0101, 0x3b01], [people], new Set())).toEqual([]);
  expect(zipsToFetch([], [people], new Set())).toEqual([]);
});
