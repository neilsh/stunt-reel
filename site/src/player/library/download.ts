// Downloading a hosted film script (#2415, ADR 0070): fetch `films/v1/<id>.flm.gz` from the
// site, inflate it with the browser's DecompressionStream and check its sha256 against the
// catalogue. No DOM and no WebGPU, so `bun test` covers it.

/** The object a hosted film is served as, relative to the site's base. */
export const objectPath = (id: string) => `films/v1/${id}.flm.gz`;

/** The site has no such film: a deploy without the scripts, or one taken down. */
export class FilmUnavailable extends Error {
  constructor(id: string, status: number) {
    super(`film ${id} is not available (${status})`);
    this.name = "FilmUnavailable";
  }
}

/** The bytes that arrived are not the film the catalogue names. */
export class FilmDamaged extends Error {
  constructor(id: string, sum: string) {
    super(`film ${id} arrived damaged: its sha256 is ${sum}`);
    this.name = "FilmDamaged";
  }
}

export async function sha256Hex(bytes: Uint8Array): Promise<string> {
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return [...new Uint8Array(digest)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

/**
 * *bytes* inflated when they start with gzip's magic number, else as they are: a server that
 * sends `Content-Encoding: gzip` has already inflated them, and the hash check catches the rest.
 */
export async function gunzip(bytes: Uint8Array): Promise<Uint8Array> {
  if (bytes.length < 2 || bytes[0] !== 0x1f || bytes[1] !== 0x8b) return bytes;
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

/**
 * Downloads film *id* from the site at *base* (ending in `/`), inflated and checked against
 * *sha256*. Throws FilmUnavailable on a 404 or 410, FilmDamaged on a bad gzip stream or a
 * hash that differs, and a plain Error for any other failed response or a dropped connection.
 */
export async function downloadFilm(
  base: string,
  id: string,
  sha256: string,
  fetchFn: typeof fetch = fetch,
): Promise<Uint8Array> {
  const response = await fetchFn(base + objectPath(id));
  if (response.status === 404 || response.status === 410) throw new FilmUnavailable(id, response.status);
  if (!response.ok) throw new Error(`could not download film ${id} (${response.status})`);
  const body = new Uint8Array(await response.arrayBuffer());
  let bytes: Uint8Array;
  try {
    bytes = await gunzip(body);
  } catch {
    throw new FilmDamaged(id, "unknown: it did not inflate");
  }
  const sum = await sha256Hex(bytes);
  if (sum !== sha256) throw new FilmDamaged(id, sum);
  return bytes;
}
