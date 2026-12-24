import { expect, test } from "bun:test";
import { shapesStep } from "./shapes";

const ready = () => false;

test("a film picked while it waited for the models loads when Shapes leaves them", () => {
  // CTRY loaded; Open models chosen, then INTRO, then Its own.
  expect(shapesStep(false, ready, "kit:CTRY", "kit:INTRO")).toBe("load");
  expect(shapesStep(false, ready, "kit:INTRO", "kit:INTRO")).toBe("switch");
});

test("missing models are waited for before the posed people are asked for", () => {
  let asked = 0;
  const posed = () => ++asked > 0;
  expect(shapesStep(true, posed, "kit:CTRY", "kit:CTRY")).toBe("models");
  expect(asked).toBe(0);
  expect(shapesStep(false, posed, "kit:CTRY", "kit:CTRY")).toBe("posed");
});
