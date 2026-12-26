import { expect, test } from "bun:test";
import { flightMessage, isFlightKey, stickFrom } from "./flight";

const stick = (...codes: string[]) => stickFrom(new Set(codes));
const none = { pitch: 0, roll: 0, throttle: 0 };

test("each key and its twin move one axis", () => {
  expect(stick("KeyW")).toEqual({ ...none, pitch: -1 });
  expect(stick("ArrowUp")).toEqual({ ...none, pitch: -1 });
  expect(stick("KeyS")).toEqual({ ...none, pitch: 1 });
  expect(stick("ArrowDown")).toEqual({ ...none, pitch: 1 });
  expect(stick("KeyA")).toEqual({ ...none, roll: -1 });
  expect(stick("ArrowLeft")).toEqual({ ...none, roll: -1 });
  expect(stick("KeyD")).toEqual({ ...none, roll: 1 });
  expect(stick("ArrowRight")).toEqual({ ...none, roll: 1 });
  expect(stick("KeyE")).toEqual({ ...none, throttle: 1 });
  expect(stick("KeyQ")).toEqual({ ...none, throttle: -1 });
});

test("opposite keys cancel and twins held together count once", () => {
  expect(stick("KeyW", "ArrowDown")).toEqual(none);
  expect(stick("KeyA", "KeyD", "KeyE", "KeyQ")).toEqual(none);
  expect(stick("KeyS", "ArrowDown")).toEqual({ ...none, pitch: 1 });
  expect(stick()).toEqual(none);
  expect(stick("Space", "ShiftLeft")).toEqual(none);
  expect(isFlightKey("KeyR")).toBe(false);
  expect(isFlightKey("ArrowLeft")).toBe(true);
});

test("taking over, restarting and crashing speak once", () => {
  for (const from of [0, 3, 4]) {
    for (const to of [1, 2]) expect(flightMessage(from, to)).toStartWith("You have the plane.");
  }
  for (const from of [0, 1, 2]) {
    expect(flightMessage(from, 3)).toBe("Crashed. Press R to start again or T to go back to the film.");
    expect(flightMessage(from, 4)).toStartWith("Crashed into the water.");
  }
});

test("take-off, touch-down, the end and no change say nothing here", () => {
  expect(flightMessage(1, 2)).toBeNull();
  expect(flightMessage(2, 1)).toBeNull();
  for (const from of [0, 1, 2, 3, 4]) {
    expect(flightMessage(from, 0)).toBeNull();
    expect(flightMessage(from, from)).toBeNull();
  }
});
