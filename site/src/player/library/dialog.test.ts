import { expect, test } from "bun:test";
import { withFilm } from "./dialog";

test("withFilm sets and clears ?film=, keeping the other parameters", () => {
  const set = withFilm("https://x.test/player/?debug=1", "abc");
  expect(set).toBe("https://x.test/player/?debug=1&film=abc");
  expect(withFilm(set, null)).toBe("https://x.test/player/?debug=1");
});
