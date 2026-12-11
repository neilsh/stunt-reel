import { expect, test } from "bun:test";
import { filmId, holdFilm, ownLabel, sortOwnFiles, type Held, type OwnFile, type OwnFilm } from "./files";

const file = (path: string, text = path): OwnFile => ({
  path,
  size: text.length,
  bytes: async () => new TextEncoder().encode(text),
});

test("pairs each film with the archive beside it, case ignored", () => {
  const own = sortOwnFiles([
    file("SI/VAULT/BALLOON.FLM"),
    file("SI/VAULT/balloon.all"),
    file("SI/VAULT/LAND.FLM"),
    file("SI/OTHER/LAND.ALL"),
    file("SI/README.TXT"),
  ]);
  expect(own.films.map((f) => [f.flm.path, f.all?.path ?? null])).toEqual([
    ["SI/VAULT/BALLOON.FLM", "SI/VAULT/balloon.all"],
    ["SI/VAULT/LAND.FLM", null],
  ]);
  expect(own.res).toEqual([]);
});

test("keeps the RES files of the folder holding the most", () => {
  const own = sortOwnFiles([
    file("COPY/RES/SPRITES.RES"),
    file("SI/RES/SCENERY1.RES"),
    file("SI/RES/ACTORS.RES"),
    file("SI/RES/MUSIC1.XMI"),
  ]);
  expect(own.res.map((f) => f.path)).toEqual(["SI/RES/ACTORS.RES", "SI/RES/SCENERY1.RES"]);
});

test("ids a script as the catalogue does", async () => {
  // sha256("abc") starts ba7816bf8f01cfea.
  expect(await filmId(new TextEncoder().encode("abc"))).toBe("ba7816bf8f01cfea");
});

test("labels a film by its path only when its name is not unique", () => {
  const { films } = sortOwnFiles([file("A/X.FLM"), file("A/X.ALL"), file("B/X.FLM"), file("B/Y.FLM")]);
  expect(films.map((f) => ownLabel(f, films))).toEqual(["A/X.FLM (yours)", "B/X.FLM (yours, no .ALL)", "Y.FLM (yours, no .ALL)"]);
});

test("holds one entry per script and archive", async () => {
  const held: Held[] = [];
  const film = (flm: string, all: string | null, text = "x"): OwnFilm => ({ name: flm, flm: file(flm), all: all ? file(all, text) : null });
  const bare = film("A/HIGHWAY.FLM", null);
  expect(await holdFilm(held, "h", bare)).toEqual({ entry: bare, changed: true });
  // The same script with an archive gives the bare entry its archive.
  const withAll = film("B/HIGHWAYD.FLM", "B/HIGHWAYD.ALL", "archive 1");
  expect(await holdFilm(held, "h", withAll)).toEqual({ entry: bare, changed: true });
  expect(bare.all?.path).toBe("B/HIGHWAYD.ALL");
  // The same script and archive again, or the script alone, adds nothing.
  expect((await holdFilm(held, "h", film("C/HIGHWAY.FLM", "C/HIGHWAY.ALL", "archive 1"))).changed).toBe(false);
  expect((await holdFilm(held, "h", film("C/HIGHWAY.FLM", null))).entry).toBe(bare);
  // The same script with another archive is another film.
  const other = film("V/SIDEM1S.FLM", "V/SIDEM1S.ALL", "archive 2");
  expect(await holdFilm(held, "h", other)).toEqual({ entry: other, changed: true });
  expect(held.map((h) => h.film)).toEqual([bare, other]);
});
