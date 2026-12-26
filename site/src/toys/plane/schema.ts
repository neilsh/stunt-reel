// Every PlaneSpec field (crates/stunt-core/src/world/open_model_plane/spec.rs) the editor shows:
// shares of the prop box (x across with 0.5 on the centreline, y up, z tail 0 to nose 1), with
// the canopy, wings, tail and engines placed on the fuselage or a wing (#1905). A row's `aircraft`,
// `dome`, `markings`, `rider` (a second plane on struts, #1926), `pilot` and a wing's `pattern` (#2349)
// the tail's `along`, `fin_spread` and `fin_lean`, `hulls` (#3408), and an engine's `nacelle`,
// `paint` and `spike` are not shown and are kept as read.
export const RAMPS = ["white", "grey", "black", "red", "yellow", "olive", "green", "blue", "glass"];
export const PROFILES = ["fighter", "tube", "slim"];
export const NOSES = ["cowl", "point", "round"];
export const CANOPIES = ["bubble", "windows", "none"];
export const TAILS = ["conventional", "t", "twin", "none"];
export const ENGINES = ["prop", "pusher", "jet"];
export const GEARS = ["taildragger", "tricycle", "none"];

export type Range = [number, number, number]; // min, max, step

export const SHARE: Range = [0, 1, 0.01];
export const SIGNED: Range = [-1, 1, 0.01];

export function newFuselage() {
  return { z: [0, 1], y: 0.45, half_width: 0.07, half_height: 0.12, profile: "tube", nose: "cowl", paint: "white" };
}
export function newCanopy() {
  return { kind: "bubble", along: [0.55, 0.75] };
}
export function newWing() {
  return { mount: 0, gap: 0, along: 0.6, span: 1, chord: [0.25, 0.2], sweep: 0, dihedral: 0, paint: "white" };
}
export function newTail() {
  return { kind: "conventional", fin_height: 0.5, fin_chord: 0.2, tailplane_span: 0.4, tailplane_chord: 0.15, paint: "white" };
}
export function newEngine() {
  return { kind: "prop", on: "nose", at: [0, 0, 0], mirror: false, length: 0.06, radius: 0.08 };
}

// What each `at` axis means on an engine's anchor (spec.rs `Engine::at`).
export function engineAxes(on: string | number): [0 | 1 | 2, string][] {
  if (on === "nose") return [[0, "x from centre"], [1, "y (fuselage half-heights)"], [2, "z from nose"]];
  if (on === "fuselage") return [[0, "x from centre"], [1, "y (fuselage half-heights)"], [2, "along fuselage"]];
  return [[0, "share of half-span"], [1, "y from wing"], [2, "z from leading edge"]];
}
