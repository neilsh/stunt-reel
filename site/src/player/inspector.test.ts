import { expect, test } from "bun:test";
import type { Inspection, OpenModelRow } from "./inspector";
import { inspectorPanel, swapButton } from "./inspector";

const sha = "0123456789abcdef0123456789abcdef01234567";
const blob = `https://github.com/neilsh/stunt-reel/blob/${sha}/data/open`;

const row: OpenModelRow = { pack: "picks", draws: "kit/a.glb", file: "packs/picks.toml", line: 12, viaFile: null, viaLine: null };

function picked(over: Partial<Inspection> = {}): Inspection {
  return { shape: "0x02A7", archive: "SCENERY1 #166", role: "scenery", placements: 3, models: true, films: 202, openModel: row, shows: "game", swapped: false, swapReason: "", rect: [0, 0, 1, 1], ...over };
}

test("a counted shape says how many films create it, and zero is a count", () => {
  const panel = inspectorPanel(picked(), false, sha);
  expect(panel.films).toBe("202 of the catalogued films");
  expect(panel.filmsTitle).toContain("data/films/catalogue.csv");
  expect(inspectorPanel(picked({ films: 0 }), false, sha).films).toBe("0 of the catalogued films");
});

test("an unknown count never reads as zero", () => {
  const panel = inspectorPanel(picked({ films: null }), false, sha);
  expect([panel.films, panel.filmsTitle]).toEqual(["unknown", ""]);
});

test("without open models every row says why", () => {
  const absent = picked({ models: false, films: null, openModel: null });
  for (const [failed, text] of [[false, "open models still loading; pick again"], [true, "open models did not load"]] as const) {
    expect(inspectorPanel(absent, failed, sha)).toEqual({ films: text, filmsTitle: "", model: text, row: { text, href: "" }, via: null });
  }
});

test("the model names its pack when it has one", () => {
  expect(inspectorPanel(picked(), false, sha).model).toBe("kit/a.glb (pack picks)");
  const box = { ...row, pack: "", draws: "wireframe box" };
  expect(inspectorPanel(picked({ openModel: box }), false, sha).model).toBe("wireframe box");
});

test("a shape nothing covers has no row", () => {
  const panel = inspectorPanel(picked({ openModel: null }), false, sha);
  expect([panel.model, panel.row, panel.via]).toEqual(["none covers this shape", { text: "-", href: "" }, null]);
});

test("a row and what it leads to link to their lines at the build's commit", () => {
  const open = { ...row, file: "packs/stunt-gen/tree.toml", viaFile: "packs/picks.toml", viaLine: 3 };
  const panel = inspectorPanel(picked({ openModel: open }), false, sha);
  expect(panel.row).toEqual({ text: "data/open/packs/stunt-gen/tree.toml:12", href: `${blob}/packs/stunt-gen/tree.toml#L12` });
  expect(panel.via).toEqual({ text: "data/open/packs/picks.toml:3", href: `${blob}/packs/picks.toml#L3` });
});

test("an unknown line links to the file alone", () => {
  const open = { ...row, line: null };
  expect(inspectorPanel(picked({ openModel: open }), false, sha).row).toEqual({
    text: "data/open/packs/picks.toml",
    href: `${blob}/packs/picks.toml`,
  });
});

test("a bad revision or path gives the label and no link", () => {
  const plain = { text: "data/open/packs/picks.toml:12", href: "" };
  for (const revision of ["", "main", sha.slice(0, 7), `${sha}0`, sha.toUpperCase()]) {
    expect(inspectorPanel(picked(), false, revision).row).toEqual(plain);
  }
  for (const file of ["../secrets.toml", "a b.toml", "packs/picks.json", "javascript:x.toml", ""]) {
    expect(inspectorPanel(picked({ openModel: { ...row, file } }), false, sha).row.href).toBe("");
  }
});

test("the swap button offers the version the film does not draw", () => {
  expect(swapButton(picked())).toEqual({ label: "Show open model", disabled: false, note: "" });
  expect(swapButton(picked({ shows: "open" }))).toEqual({ label: "Show game shape", disabled: false, note: "" });
});

test("a shape that cannot be swapped says why", () => {
  const swapReason = "Needs the film's .ALL or your game folder.";
  expect(swapButton(picked({ shows: "open", swapReason }))).toEqual({ label: "Show game shape", disabled: true, note: swapReason });
});

test("a swapped object can be reverted, whatever became of its other version", () => {
  for (const shows of ["game", "open"] as const) {
    expect(swapButton(picked({ shows, swapped: true, swapReason: "gone" }))).toEqual({ label: "Revert", disabled: false, note: "" });
  }
});
