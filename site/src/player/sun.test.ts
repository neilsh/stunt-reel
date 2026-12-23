import { describe, expect, test } from "bun:test";
import { sunLabel } from "./sun";

describe("sunLabel", () => {
  test("names the film's own sun", () => expect(sunLabel("film")).toBe("Film's own"));
  test("capitalises a preset, one the page has never seen too", () => {
    expect(sunLabel("dusk")).toBe("Dusk");
    expect(sunLabel("golden-hour")).toBe("Golden-hour");
  });
});
