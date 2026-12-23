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

const paths = (files: OwnFile[]) => files.map((f) => f.path);

test("keeps the stock sound files by name, case ignored, and no other setting's copies", () => {
  const own = sortOwnFiles([
    file("SI/RES/SCENERY1.RES"),
    file("SI/RES/music1.xma"),
    file("SI/RES/MUSIC1.XMP"),
    file("SI/RES/MUSIC1.ESS"),
    file("SI/RES/COMMNSND.SMP"),
    file("SI/RES/COMMNSND.ZCR"),
    file("SI/RES/SNDFX1.SMP"),
    file("SI/RES/SNDFX2.SMP"),
    file("SI/RES/MUSIC2.XMA"),
  ]);
  expect(paths(own.res)).toEqual(["SI/RES/SCENERY1.RES"]);
  expect(paths(own.sounds).map((p) => p.toUpperCase()).sort()).toEqual([
    "SI/RES/COMMNSND.SMP",
    "SI/RES/MUSIC1.XMA",
    "SI/RES/MUSIC2.XMA",
    "SI/RES/SNDFX1.SMP",
    "SI/RES/SNDFX2.SMP",
  ]);
});

test("takes the sound files from the folder that gives the RES files, never another copy's", () => {
  const other = [file("COPY/RES/MUSIC1.XMA"), file("COPY/RES/SNDFX1.SMP"), file("COPY/RES/SPRITES.RES")];
  const game = [file("SI/RES/ACTORS.RES"), file("SI/RES/SCENERY1.RES"), file("si/res/SNDFX2.SMP")];
  expect(paths(sortOwnFiles([...other, ...game]).sounds)).toEqual(["si/res/SNDFX2.SMP"]);
  // The chosen folder has none: the other copy's are not taken.
  expect(sortOwnFiles([...other, ...game.slice(0, 2)]).sounds).toEqual([]);
});

test("takes a drop of sound files alone from the folder holding the most", () => {
  const own = sortOwnFiles([
    file("A/SNDFX1.SMP"),
    file("B/SNDFX1.SMP"),
    file("B/MUSIC1.XMA"),
  ]);
  expect(own.films).toEqual([]);
  expect(own.res).toEqual([]);
  expect(paths(own.sounds)).toEqual(["B/MUSIC1.XMA", "B/SNDFX1.SMP"]);
  // A file given by itself has no folder.
  expect(paths(sortOwnFiles([file("COMMNSND.SMP")]).sounds)).toEqual(["COMMNSND.SMP"]);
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

test("never moves an entry already held, so own:<i> keeps naming its film", async () => {
  const held: Held[] = [];
  const bare = (name: string): OwnFilm => ({ name, flm: file(name), all: null });
  const first = bare("ONE.FLM");
  const second = bare("TWO.FLM");
  await holdFilm(held, "1", first);
  await holdFilm(held, "2", second);
  await holdFilm(held, "1", { ...bare("ONE.FLM"), all: file("ONE.ALL", "archive") });
  await holdFilm(held, "3", bare("THREE.FLM"));
  expect(held.slice(0, 2).map((h) => h.film)).toEqual([first, second]);
});
