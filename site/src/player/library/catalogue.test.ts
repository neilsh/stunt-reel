import { describe, expect, test } from "bun:test";
import {
  ALL, CACHED, DEMO, RECENT, START, SCHEMA, YOURS, alsoIn, buildCatalogue, collectionNames, filmsInView,
  formatBytes, formatLength, formatProps, heldIds, parseCsv, readCatalogue, unplayable, type Catalogue, type SortKey,
} from "./catalogue";

const HEADER = "id,sha256,flm_bytes,gz_bytes,collection,source,hosting,names,alls,ticks,cuts,explosions,titles,props,shapes,custom,wrong_kind,title,author,year";
const row = (id: string, source: string, hosting: string, names: string, title = "", ticks = 500, gz = 1000, collection = names.split("/")[0], props = "") =>
  `${id},${id}${"0".repeat(48)},${gz * 4},${gz},${collection},${source},${hosting},${names},,${ticks},0,0,0,${props},0x3B2A,0,,${title},A.B.,1993`;

const CSV = [
  HEADER,
  row("aaaaaaaaaaaaaaaa", "community", "hosted", "FLMOnly/ZED.FLM", '"Dogfight, the film"', 3000, 500, "FLMOnly", "1200"),
  row("bbbbbbbbbbbbbbbb", "community", "hosted", "NewPLAY/Vault/ALPHA.FLM;OldPLAY/Vault/ALPHA.FLM", "Alpha", 100, 9000, "NewPLAY;OldPLAY", "35"),
  row("cccccccccccccccc", "kit", "held:kit", "NewPLAY/Vault/CTRY.FLM"),
  row("dddddddddddddddd", "disney", "held:disney", "NewPLAY/Vault/DINTRO.FLM"),
  row("eeeeeeeeeeeeeeee", "community", "held:custom-shapes", "MultiFLM/TWars2/E.FLM"),
  row("ffffffffffffffff", "community", "held:load-fails", "FLMOnly/BROKEN.FLM"),
  row("1111111111111111", "community", "held:no-actors", "FLMOnly/POST.FLM"),
  row("2222222222222222", "community", "hosted", "FLMOnly/TAKEN.FLM"),
].join("\n") + "\n";
const LOADS = "id,commit,status,seconds,peak_mib,detail\nffffffffffffffff,abc,fails,1,1,no such shape 0x9999\n";
const HELD = '# [[film]]\n# id = "aaaaaaaaaaaaaaaa"\n[[film]]\nid = "2222222222222222"\nwhy = "asked"\n';
const START_CSV = "id,name,title\naaaaaaaaaaaaaaaa,FLMOnly/ZED.FLM,x\n2222222222222222,FLMOnly/TAKEN.FLM,y\n";

describe("parseCsv", () => {
  test("reads quoted fields with commas, doubled quotes and CRLF", () => {
    expect(parseCsv('a,b\r\n"x, y","say ""hi"""\r\n\r\n1,\n')).toEqual([
      { a: "x, y", b: 'say "hi"' },
      { a: "1", b: "" },
    ]);
  });
});

test("heldIds skips commented rows", () => {
  expect([...heldIds(HELD)]).toEqual(["2222222222222222"]);
});

describe("buildCatalogue", () => {
  const catalogue = buildCatalogue(CSV, HELD, LOADS, START_CSV);
  const byId = new Map(catalogue.films.map((f) => [f.id, f]));

  test("lists kit, hosted, custom-shape, failing and Disney's films, never empty or held ones", () => {
    expect(catalogue.films.map((f) => f.name)).toEqual(["ALPHA.FLM", "BROKEN.FLM", "CTRY.FLM", "DINTRO.FLM", "E.FLM", "ZED.FLM"]);
    expect(byId.get("dddddddddddddddd")!.status).toBe("yours");
    expect(byId.get("cccccccccccccccc")!.status).toBe("kit");
    expect(byId.get("cccccccccccccccc")!.collections).toEqual([DEMO]);
    expect(byId.get("eeeeeeeeeeeeeeee")!.status).toBe("archive");
    expect(byId.get("ffffffffffffffff")).toMatchObject({ status: "fails", reason: "no such shape 0x9999" });
  });

  test("keeps titles, initials, other names and sizes", () => {
    expect(byId.get("aaaaaaaaaaaaaaaa")).toMatchObject({ title: "Dogfight, the film", author: "A.B.", year: "1993", gz: 500, bytes: 2000 });
    expect(byId.get("aaaaaaaaaaaaaaaa")!.props).toBe(1200);
    expect(byId.get("cccccccccccccccc")!.props).toBeUndefined();
    expect("props" in byId.get("cccccccccccccccc")!).toBe(false);
    expect(byId.get("bbbbbbbbbbbbbbbb")).toMatchObject({ collections: ["NewPLAY", "OldPLAY"], also: ["OldPLAY/Vault/ALPHA.FLM"] });
  });

  test("Start here drops a held film and refuses one not hosted", () => {
    expect(catalogue.start).toEqual(["aaaaaaaaaaaaaaaa"]);
    expect(() => buildCatalogue(CSV, HELD, LOADS, "id\neeeeeeeeeeeeeeee\n")).toThrow("not a hosted film");
  });

  test("round-trips through JSON and refuses another schema", () => {
    expect(readCatalogue(JSON.parse(JSON.stringify(catalogue)))).toEqual(catalogue);
    expect(() => readCatalogue({ schema: SCHEMA + 1, films: [] })).toThrow("schema");
  });

  test("names the curated collections first, then the folders", () => {
    expect(collectionNames(catalogue)).toEqual([START, RECENT, CACHED, ALL, YOURS, DEMO, "FLMOnly", "MultiFLM", "NewPLAY", "OldPLAY"]);
  });

  test("filters by collection and every query word, and sorts", () => {
    const names = (collection: string, query = "", sort: SortKey = "by", recent: string[] = []) =>
      filmsInView(catalogue, { collection, query, sort }, recent, new Set(["bbbbbbbbbbbbbbbb"])).map((f) => f.name);
    expect(names("OldPLAY")).toEqual(["ALPHA.FLM"]);
    expect(names(ALL, "dogfight 1993")).toEqual(["ZED.FLM"]);
    expect(names(ALL, "dogfight 1994")).toEqual([]);
    expect(names(ALL, "oldplay")).toEqual(["ALPHA.FLM"]);
    expect(names(ALL, "", "length")[0]).toBe("ALPHA.FLM");
    expect(names(ALL, "", "props").slice(0, 2)).toEqual(["ALPHA.FLM", "ZED.FLM"]);
    expect(names(ALL, "", "size").at(-1)).toBe("ALPHA.FLM");
    expect(names(CACHED)).toEqual(["ALPHA.FLM"]);
    expect(names(RECENT, "", "by", ["eeeeeeeeeeeeeeee", "gone", "aaaaaaaaaaaaaaaa"])).toEqual(["E.FLM", "ZED.FLM"]);
    expect(names(START)).toEqual(["ZED.FLM"]);
    expect(names(YOURS)).toEqual([]);
  });

  test("lists Disney's films only once the visitor's own files hold them", () => {
    const view = (collection: string, own: string[]) =>
      filmsInView(catalogue, { collection, query: "", sort: "by" }, [], new Set(), new Set(own)).map((f) => f.name);
    expect(view(ALL, [])).not.toContain("DINTRO.FLM");
    expect(view("NewPLAY", [])).toEqual(["ALPHA.FLM"]);
    expect(view("NewPLAY", ["dddddddddddddddd"])).toEqual(["ALPHA.FLM", "DINTRO.FLM"]);
    expect(view(ALL, ["dddddddddddddddd"])).toContain("DINTRO.FLM");
    expect(view(YOURS, ["dddddddddddddddd", "eeeeeeeeeeeeeeee"])).toEqual(["DINTRO.FLM", "E.FLM"]);
  });

  test("labels", () => {
    expect(alsoIn(byId.get("bbbbbbbbbbbbbbbb")!)).toBe("also in OldPLAY");
    expect(unplayable(byId.get("eeeeeeeeeeeeeeee")!)).toBe("Needs its archive, coming later");
    expect(unplayable(byId.get("aaaaaaaaaaaaaaaa")!)).toBeNull();
    expect(unplayable(byId.get("dddddddddddddddd")!)).toBe("Needs your own copy");
    // The visitor's own copy plays, with its .ALL or on their game's shapes.
    expect(unplayable(byId.get("dddddddddddddddd")!, new Set(["dddddddddddddddd"]))).toBeNull();
    expect(unplayable(byId.get("eeeeeeeeeeeeeeee")!, new Set(["eeeeeeeeeeeeeeee"]))).toBeNull();
  });
});

test("formats lengths and sizes", () => {
  expect(formatLength(3000)).toBe("1:00");
  expect(formatLength(1342)).toBe("0:27");
  expect(formatBytes(31_000)).toBe("31 kB");
  expect(formatBytes(16_400_000)).toBe("16.4 MB");
  expect(formatProps(47783)).toBe("47,783");
  expect(formatProps(0)).toBe("0");
  expect(formatProps(undefined)).toBe("–");
});

describe("the default order: By, then year, then file, blanks last", () => {
  const dated = (id: string, names: string, author: string, year: string) =>
    `${id},${id}${"0".repeat(48)},4000,1000,FLMOnly,community,hosted,${names},,500,0,0,0,,0x3B2A,0,,Title,${author},${year}`;
  const ROWS = [
    dated("3000000000000001", "FLMOnly/C.FLM", "B.B.", "1995"),
    dated("3000000000000002", "FLMOnly/A.FLM", "A.A.", "1999"),
    dated("3000000000000003", "FLMOnly/B.FLM", "A.A.", "1993"),
    dated("3000000000000004", "FLMOnly/D.FLM", "", "1994"),
    dated("3000000000000005", "FLMOnly/E.FLM", "B.B.", ""),
    // Initials differ only in case: a tie on creator and year, so the file name decides.
    dated("3000000000000006", "FLMOnly/A2.FLM", "a.a.", "1993"),
    dated("3000000000000007", "FLMOnly/F.FLM", "", ""),
  ];
  const EXPECTED = ["A2.FLM", "B.FLM", "A.FLM", "C.FLM", "E.FLM", "D.FLM", "F.FLM"];
  const listed = (catalogue: Catalogue, collection: string, recent: string[] = []) =>
    filmsInView(catalogue, { collection, query: "", sort: "by" }, recent, new Set()).map((f) => f.name);

  test("orders the catalogue and every list the same way", () => {
    const sorted = buildCatalogue([HEADER, ...ROWS].join("\n") + "\n", "", "", "");
    expect(sorted.films.map((f) => f.name)).toEqual(EXPECTED);
    expect(listed(sorted, ALL)).toEqual(EXPECTED);
    expect(listed(sorted, "FLMOnly")).toEqual(EXPECTED);
    const picked = (collection: string, cached: string[] = [], own: string[] = []) =>
      filmsInView(sorted, { collection, query: "", sort: "by" }, [], new Set(cached), new Set(own)).map((f) => f.name);
    expect(picked(CACHED, ["3000000000000007", "3000000000000003"])).toEqual(["B.FLM", "F.FLM"]);
    expect(picked(YOURS, [], ["3000000000000005", "3000000000000001"])).toEqual(["C.FLM", "E.FLM"]);
  });

  test("keeps Start here and Recent in their own order", () => {
    const curated = buildCatalogue(
      [HEADER, ...ROWS].join("\n") + "\n",
      "",
      "",
      "id\n3000000000000005\n3000000000000001\n",
    );
    expect(listed(curated, START)).toEqual(["E.FLM", "C.FLM"]);
    expect(listed(curated, RECENT, ["3000000000000004", "3000000000000001"])).toEqual(["D.FLM", "C.FLM"]);
  });
});
