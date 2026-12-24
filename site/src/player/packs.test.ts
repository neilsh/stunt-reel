import { expect, test } from "bun:test";
import type { PackSetting } from "./packs";
import { isDefaultPacks, movePack, readPacks, serializePacks, setKept, refocus } from "./packs";

const known = ["base", "people", "planes", "cars"];
const defaults = ["base", "people", "planes"];
const fallback: PackSetting = { order: ["base", "people", "planes"], dropped: [] };

test("unknown names leave order and dropped, and duplicates keep the first", () => {
  expect(readPacks('{"order":["cars","gone","base","people"],"dropped":["planes","gone2"]}', known, defaults))
    .toEqual({ order: ["cars", "base", "people"], dropped: ["planes"] });
  expect(readPacks('{"order":["cars","base","cars","people"],"dropped":["planes","planes"]}', known, defaults))
    .toEqual({ order: ["cars", "base", "people"], dropped: ["planes"] });
});

test("a new pack is inserted at its default place: front, middle and after the last", () => {
  const nextKnown = ["a", "b", "c", "d", "x"];
  const nextDefaults = ["a", "b", "c", "d"];
  expect(readPacks('{"order":["b","c","d"],"dropped":[]}', nextKnown, nextDefaults))
    .toEqual({ order: ["a", "b", "c", "d"], dropped: ["x"] });
  expect(readPacks('{"order":["a","c","d"],"dropped":[]}', nextKnown, nextDefaults))
    .toEqual({ order: ["a", "b", "c", "d"], dropped: ["x"] });
  expect(readPacks('{"order":["a","b","c"],"dropped":[]}', nextKnown, nextDefaults))
    .toEqual({ order: ["a", "b", "c", "d"], dropped: ["x"] });
});

test("null, bad JSON and wrong shapes read the default setting", () => {
  expect(readPacks(null, known, defaults)).toEqual(fallback);
  expect(readPacks("", known, defaults)).toEqual(fallback);
  expect(readPacks("not json", known, defaults)).toEqual(fallback);
  expect(readPacks('{"order":"base","dropped":[]}', known, defaults)).toEqual(fallback);
  expect(readPacks('{"order":["base"],"dropped":[1]}', known, defaults)).toEqual(fallback);
  expect(readPacks('{"order":["base"],"dropped":null}', known, defaults)).toEqual(fallback);
  expect(readPacks('["base"]', known, defaults)).toEqual(fallback);
  expect(readPacks("null", known, defaults)).toEqual(fallback);
});

test("a saved order or dropped state naming the old parts pack migrates to stunt-gen", () => {
  const nextKnown = ["stunt-gen", "people"];
  const nextDefaults = ["stunt-gen", "people"];
  expect(readPacks('{"order":["people","parts"],"dropped":[]}', nextKnown, nextDefaults))
    .toEqual({ order: ["people", "stunt-gen"], dropped: [] });
  expect(readPacks('{"order":["people"],"dropped":["parts"]}', nextKnown, nextDefaults))
    .toEqual({ order: ["people"], dropped: ["stunt-gen"] });
  expect(readPacks('{"order":["parts","stunt-gen","people"],"dropped":[]}', nextKnown, nextDefaults))
    .toEqual({ order: ["stunt-gen", "people"], dropped: [] });
});

test("serialize round trips through readPacks", () => {
  const setting: PackSetting = { order: ["cars", "base", "people"], dropped: ["planes"] };
  expect(serializePacks(setting)).toBe('{"order":["cars","base","people"],"dropped":["planes"]}');
  expect(readPacks(serializePacks(setting), known, defaults)).toEqual(setting);
});

test("isDefaultPacks tells the default order from a reorder or a dropped default pack", () => {
  expect(isDefaultPacks(fallback, known, defaults)).toBe(true);
  expect(isDefaultPacks({ order: ["people", "base", "planes"], dropped: [] }, known, defaults)).toBe(false);
  expect(isDefaultPacks({ order: ["base", "people", "planes"], dropped: ["planes"] }, known, defaults)).toBe(false);
  expect(isDefaultPacks({ order: ["base", "people", "planes"], dropped: ["cars"] }, known, defaults)).toBe(true);
});

test("movePack swaps neighbours and leaves both ends unchanged", () => {
  const setting: PackSetting = { order: ["a", "b", "c"], dropped: ["d"] };
  expect(movePack(setting, 0, -1)).toEqual(setting);
  expect(movePack(setting, 2, 1)).toEqual(setting);
  expect(movePack(setting, 0, 1)).toEqual({ order: ["b", "a", "c"], dropped: ["d"] });
  expect(movePack(setting, 2, -1)).toEqual({ order: ["a", "c", "b"], dropped: ["d"] });
  expect(setting).toEqual({ order: ["a", "b", "c"], dropped: ["d"] });
});

test("setKept drops from order and keeps at the end", () => {
  const setting: PackSetting = { order: ["a", "b", "c"], dropped: ["d"] };
  expect(setKept(setting, "b", false)).toEqual({ order: ["a", "c"], dropped: ["d", "b"] });
  expect(setKept(setting, "d", true)).toEqual({ order: ["a", "b", "c", "d"], dropped: [] });
  expect(setKept(setting, "b", true)).toEqual({ order: ["a", "c", "b"], dropped: ["d"] });
  expect(setting).toEqual({ order: ["a", "b", "c"], dropped: ["d"] });
});

test("refocus keeps the control, or moves to a button that still works", () => {
  const control = (label: string, disabled = false, button = true) => ({ label, disabled, button });
  const box = control("Keep a", false, false);
  expect(refocus("Move a up", [box, control("Move a up"), control("Move a down")])?.label).toBe("Move a up");
  expect(refocus("Move a up", [box, control("Move a up", true), control("Move a down")])?.label).toBe("Move a down");
  expect(refocus("Keep a", [box])?.label).toBe("Keep a");
  expect(refocus("Keep a", [control("Keep a", true, false)])).toBeUndefined();
});
