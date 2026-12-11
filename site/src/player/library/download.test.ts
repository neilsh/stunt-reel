import { expect, test } from "bun:test";
import { gzipSync } from "node:zlib";
import { FilmDamaged, FilmUnavailable, downloadFilm, gunzip, objectPath, sha256Hex } from "./download";

const script = new TextEncoder().encode("a film script\x00\xff");
const respond = (status: number, body: Uint8Array = new Uint8Array()) =>
  (async () => new Response(body, { status })) as unknown as typeof fetch;

test("downloads, inflates and checks a film", async () => {
  const sum = await sha256Hex(script);
  let asked = "";
  const fetchFn = (async (url: string) => {
    asked = url;
    return new Response(gzipSync(script));
  }) as unknown as typeof fetch;
  expect(await downloadFilm("https://x/stunt-reel/", "0123456789abcdef", sum, fetchFn)).toEqual(script);
  expect(asked).toBe("https://x/stunt-reel/films/v1/0123456789abcdef.flm.gz");
  expect(objectPath("ab")).toBe("films/v1/ab.flm.gz");
});

test("takes bytes a server already inflated", async () => {
  expect(await gunzip(script)).toEqual(script);
  expect(await downloadFilm("/", "id", await sha256Hex(script), respond(200, script))).toEqual(script);
});

test("a missing film is unavailable, not an error", async () => {
  await expect(downloadFilm("/", "id", "0", respond(404))).rejects.toBeInstanceOf(FilmUnavailable);
  await expect(downloadFilm("/", "id", "0", respond(500))).rejects.toThrow("(500)");
});

test("a wrong hash or a broken stream is damage", async () => {
  await expect(downloadFilm("/", "id", "0".repeat(64), respond(200, gzipSync(script)))).rejects.toBeInstanceOf(FilmDamaged);
  const broken = gzipSync(script).slice(0, 12);
  await expect(downloadFilm("/", "id", "0".repeat(64), respond(200, broken))).rejects.toBeInstanceOf(FilmDamaged);
});
