import { expect, test } from "bun:test";
import { effectiveOrder, FitGeneration, lazyZips, orderZips, orderZipsToFetch, zipsToFetch } from "./lazy-packs";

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

test("a film zip is fetched only when its pack is in the order", () => {
  expect(zipsToFetch([0x3b03], [people], new Set(), ["stunt-gen", "people"])).toEqual([people]);
  expect(zipsToFetch([0x3b03], [people], new Set(), ["stunt-gen", "kenney"])).toEqual([]);
});

const kenney = { pack: "kenney", url: "/open/open-kenney-order-1.zip", sha256: "bb" };

test("reads the manifest's order zips below the open folder", () => {
  expect(orderZips({ order: [{ pack: "kenney", name: "open-kenney-order-1.zip", sha256: "bb" }] }, "/open/")).toEqual([kenney]);
  expect(orderZips({}, "/open/")).toEqual([]);
});

test("order zips are fetched only for a non-default order holding their pack", () => {
  expect(orderZipsToFetch(["kenney", "generated"], true, [kenney])).toEqual([]);
  expect(orderZipsToFetch(["kenney", "generated"], false, [kenney])).toEqual([kenney]);
  expect(orderZipsToFetch(["generated"], false, [kenney])).toEqual([]);
});

test("the effective order leaves out a film pack whose zip is not fetched", () => {
  const order = ["stunt-gen", "people", "kenney"];
  expect(effectiveOrder(order, [people], new Set())).toEqual(["stunt-gen", "kenney"]);
  expect(effectiveOrder(order, [people], new Set(["people"]))).toEqual(order);
});

test("only the latest fit's reply is current", () => {
  const fits = new FitGeneration();
  const first = fits.next();
  const second = fits.next();
  expect(fits.isCurrent(first)).toBe(false);
  expect(fits.isCurrent(second)).toBe(true);
});

test("fits are settled only while the models on the page are the latest fit's", () => {
  const fits = new FitGeneration();
  const first = fits.next();
  expect(fits.settled).toBe(false);
  fits.land(first);
  expect(fits.settled).toBe(true);
  const second = fits.next();
  expect(fits.settled).toBe(false);
  fits.land(second);
  expect(fits.settled).toBe(true);
});
