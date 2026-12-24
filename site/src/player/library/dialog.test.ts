import { afterAll, beforeAll, expect, test } from "bun:test";
import type { FilmCache } from "./cache";
import type { Catalogue, Film } from "./catalogue";
import { Library, withFilm } from "./dialog";

test("withFilm sets and clears ?film=, keeping the other parameters", () => {
  const set = withFilm("https://x.test/player/?debug=1", "abc");
  expect(set).toBe("https://x.test/player/?debug=1&film=abc");
  expect(withFilm(set, null)).toBe("https://x.test/player/?debug=1");
  const moment = "https://x.test/player/?film=abc&t=3&paused=1&look=modern";
  expect(withFilm(moment, "abc")).toBe(moment);
  expect(withFilm(moment, "def")).toBe("https://x.test/player/?film=def&look=modern");
});

// Just enough of the page for `choose`: `bun test` has no DOM.
const element = () => ({ addEventListener() {}, replaceChildren() {}, close() {}, open: false });
const globals = globalThis as unknown as Record<string, unknown>;
const saved = ["document", "location", "history"].map((name) => [name, globals[name]] as const);
beforeAll(() => {
  globals.document = { getElementById: element, createElement: element };
  globals.location = { href: "http://localhost/player/" };
  globals.history = { replaceState() {} };
});
afterAll(() => {
  for (const [name, value] of saved) globals[name] = value;
});

const film = (id: string) => ({ id, name: `${id}.FLM`, status: "hosted", gz: 1, sha256: "" }) as Film;

/** A library of films `a` and `b` whose scripts arrive when the test says. */
function library() {
  const arrive = new Map<string, (script: Uint8Array) => void>();
  const played: string[] = [];
  const cache = { get: (id: string) => new Promise<Uint8Array>((done) => arrive.set(id, done)) } as unknown as FilmCache;
  const subject = new Library({
    catalogue: { films: [film("a"), film("b")] } as Catalogue,
    cache,
    base: "/",
    play: (chosen) => played.push(chosen.id),
    playOwn: () => {},
    say: () => {},
  });
  const land = async (id: string, done: Promise<void>) => {
    await Bun.sleep(0);
    arrive.get(id)!(new Uint8Array());
    await done;
  };
  return { subject, played, land };
}

test("a film chosen while another is on its way replaces it", async () => {
  const { subject, played, land } = library();
  const first = subject.choose("a");
  const second = subject.choose("b");
  await land("b", second);
  await land("a", first);
  expect(played).toEqual(["b"]);
});

test("a choice made elsewhere stops a film still on its way from playing", async () => {
  const { subject, played, land } = library();
  const first = subject.choose("a");
  subject.supersede();
  await land("a", first);
  expect(played).toEqual([]);
});

test("what a download showed is called off when it fails or another film is chosen, not when it plays", async () => {
  const fetches: ((response: Response) => void)[] = [];
  const realFetch = globalThis.fetch;
  globalThis.fetch = (() => new Promise<Response>((done) => fetches.push(done))) as unknown as typeof fetch;
  try {
    const calledOff: string[] = [];
    const said: string[] = [];
    const subject = new Library({
      catalogue: { films: [film("a"), film("b")] } as Catalogue,
      cache: { get: async () => null } as unknown as FilmCache,
      base: "/",
      play: () => {},
      playOwn: () => {},
      say: (text) => said.push(text),
      // A failure's call comes once its message is up.
      fetching: (chosen) => (failed) => calledOff.push(failed ? `${chosen.id} failed: ${said.at(-1)}` : chosen.id),
    });
    const gone = () => new Response("", { status: 404 });
    const first = subject.choose("a");
    await Bun.sleep(0);
    const second = subject.choose("b");
    expect(calledOff).toEqual(["a"]);
    await Bun.sleep(0);
    fetches[0](gone());
    await first;
    expect(calledOff).toEqual(["a"]);
    fetches[1](gone());
    await second;
    const failed = "b failed: b.FLM is not available on this site.";
    expect(calledOff).toEqual(["a", failed]);
    subject.supersede();
    expect(calledOff).toEqual(["a", failed]);
  } finally {
    globalThis.fetch = realFetch;
  }
});
