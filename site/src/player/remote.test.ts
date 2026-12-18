import { expect, test } from "bun:test";
import { libraryBase } from "./remote";

test("an empty or missing remote base keeps the page base", () => {
  expect(libraryBase(undefined, "https://example.test/stunt-reel/")).toBe("https://example.test/stunt-reel/");
  expect(libraryBase("", "https://example.test/stunt-reel/")).toBe("https://example.test/stunt-reel/");
});

test("a remote base is used as the library base, with a trailing slash ensured", () => {
  expect(libraryBase("https://neilsh.github.io/stunt-reel/", "https://example.test/copy/")).toBe("https://neilsh.github.io/stunt-reel/");
  expect(libraryBase("https://neilsh.github.io/stunt-reel", "https://example.test/copy/")).toBe("https://neilsh.github.io/stunt-reel/");
});
