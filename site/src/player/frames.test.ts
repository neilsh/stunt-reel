import { expect, test } from "bun:test";
import { runFrames } from "./frames";

/** The loop over a queue of asked-for frames, run by hand. */
function setUp(frame: (now: number) => void, lost: () => boolean = () => false) {
  const asked: ((now: number) => void)[] = [];
  const reports: unknown[][] = [];
  runFrames(frame, lost, (...args) => reports.push(args), (step) => asked.push(step));
  const next = (now = 0) => asked.shift()?.(now);
  return { asked, reports, next };
}

test("each frame asks for the next", () => {
  const seen: number[] = [];
  const { next, asked, reports } = setUp((now) => seen.push(now));
  next(1);
  next(2);
  expect(seen).toEqual([1, 2]);
  expect(asked).toHaveLength(1);
  expect(reports).toEqual([]);
});

test("a throwing frame is reported once and asks for no further frame", () => {
  const error = new Error("unreachable");
  const { next, asked, reports } = setUp(() => {
    throw error;
  });
  next();
  next();
  expect(reports).toEqual([[error]]);
  expect(asked).toHaveLength(0);
});

test("a lost device stops the loop before the frame runs", () => {
  let frames = 0;
  let lost = false;
  const { next, asked, reports } = setUp(
    () => frames++,
    () => lost,
  );
  next();
  lost = true;
  next();
  expect(frames).toBe(1);
  expect(reports).toEqual([[]]);
  expect(asked).toHaveLength(0);
});

test("a report that throws is not made a second time", () => {
  let reports = 0;
  const asked: ((now: number) => void)[] = [];
  runFrames(
    () => {},
    () => true,
    () => {
      reports++;
      throw new Error("the report failed");
    },
    (step) => asked.push(step),
  );
  expect(() => asked.shift()!(0)).toThrow("the report failed");
  expect(reports).toBe(1);
  expect(asked).toHaveLength(0);
});
