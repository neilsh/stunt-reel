// Every PlaneSpec field (crates/stunt-core/src/world/stand_in_plane/spec.rs) the editor shows:
// shares of the prop box (x across with 0.5 on the centreline, y up, z tail 0 to nose 1).
export const RAMPS = ["white", "grey", "black", "red", "yellow", "olive", "blue", "glass"];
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
  return { kind: "bubble", z: [0.55, 0.75] };
}
export function newWing() {
  return { y: 0.4, z: 0.6, span: 1, chord: [0.25, 0.2], sweep: 0, dihedral: 0, paint: "white" };
}
export function newTail() {
  return { kind: "conventional", fin_height: 0.5, fin_chord: 0.2, tailplane_span: 0.4, tailplane_chord: 0.15, paint: "white" };
}
export function newEngine() {
  return { kind: "prop", at: [0.5, 0.45, 1], length: 0.06, radius: 0.08 };
}
