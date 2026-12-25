//! Flat marks on the walls of the building pieces: windows, doors and signs laid as decals
//! rather than as solids standing off the wall.

use crate::parts::bands::{Patch, runs};
use crate::prelude::*;
use crate::solid::{dot, facing};

use super::trim::Placed;

/// How far from a mark's plane its wall may lie, in metres.
const REACH: f32 = 0.01;

/// Paints `ring`, corners in `(u, t)`, as a decal on the front face at `wall`, a share of `v`.
/// The face must be in `out` already.
pub(super) fn front_decal(
    out: &mut Model,
    p: &Placed,
    wall: f32,
    ring: &[[f32; 2]],
    colour: Colour,
) {
    upright_decal(out, p, wall, false, ring, colour);
}

/// [`front_decal`], or with `back` a decal on a face that looks to the back.
pub(super) fn upright_decal(
    out: &mut Model,
    p: &Placed,
    wall: f32,
    back: bool,
    ring: &[[f32; 2]],
    colour: Colour,
) {
    let (frame, ring) = upright(p, wall, back, ring);
    // The building's own budget counts these when the piece is added.
    out.try_decal(&mut Budget(u32::MAX), &frame, REACH, &ring, colour);
}

/// [`front_decal`], or a flat panel in the wall's plane where no wall is in `out`: a mass the
/// ground features have moved apart from the piece it backs (#2520).
pub(super) fn front_decal_or_panel(
    out: &mut Model,
    p: &Placed,
    wall: f32,
    ring: &[[f32; 2]],
    colour: Colour,
) {
    let (frame, flipped) = upright(p, wall, false, ring);
    if out.takes_decal(&frame, REACH, &flipped) {
        front_decal(out, p, wall, ring, colour);
    } else {
        let corners: Vec<[f32; 3]> = ring.iter().map(|&[u, t]| p.at(u, wall, t)).collect();
        let toward = p.toward([0.5, 1.0, 0.0], [0.5, 0.0, 0.0]);
        out.add(facing(&corners, toward), colour, Look::Flat);
    }
}

/// The frame of the upright plane at `wall`, facing the front or `back`, and `ring`'s `(u, t)`
/// corners in it.
fn upright(p: &Placed, wall: f32, back: bool, ring: &[[f32; 2]]) -> (FaceFrame, Vec<[f32; 2]>) {
    let (o, right, up) = (
        p.at(0.0, wall, 0.0),
        p.at(1.0, wall, 0.0),
        p.at(0.0, wall, 1.0),
    );
    let mut frame = FaceFrame {
        o,
        u: sub(right, o),
        v: sub(up, o),
    };
    let mut ring = ring.to_vec();
    // Seen from some sides `u` runs the other way round: the frame's normal has to point out.
    let way = if back { 1.0 } else { 0.0 };
    let out_of_face = p.toward([0.0, 1.0 - way, 0.0], [0.0, way, 0.0]);
    if dot(frame.normal(), out_of_face) < 0.0 {
        frame.o = right;
        frame.u = sub(o, right);
        for corner in &mut ring {
            corner[0] = 1.0 - corner[0];
        }
    }
    (frame, ring)
}

/// Paints the rectangle over `u` and `v` on the level ground `under`, a share of `t`.
pub(super) fn ground_rect(
    out: &mut Model,
    p: &Placed,
    under: f32,
    [u0, u1]: [f32; 2],
    [v0, v1]: [f32; 2],
    colour: Colour,
) {
    let (o, along_u, along_v) = (
        p.at(0.0, 0.0, under),
        p.at(1.0, 0.0, under),
        p.at(0.0, 1.0, under),
    );
    let mut frame = FaceFrame {
        o,
        u: sub(along_u, o),
        v: sub(along_v, o),
    };
    let mut ring = vec![[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    if frame.normal()[1] < 0.0 {
        frame.o = along_u;
        frame.u = sub(o, along_u);
        for corner in &mut ring {
            corner[0] = 1.0 - corner[0];
        }
    }
    out.try_decal(&mut Budget(u32::MAX), &frame, REACH, &ring, colour);
}

/// [`front_decal`] of the rectangle over `u` and `t`.
pub(super) fn front_rect(
    out: &mut Model,
    p: &Placed,
    wall: f32,
    [u0, u1]: [f32; 2],
    [t0, t1]: [f32; 2],
    colour: Colour,
) {
    front_decal(
        out,
        p,
        wall,
        &[[u0, t0], [u1, t0], [u1, t1], [u0, t1]],
        colour,
    );
}

/// Paints the rectangle `[s0, t0, s1, t1]`, in `face`'s fractions, on the wall in that plane.
pub(super) fn face_rect(
    out: &mut Model,
    face: &FaceFrame,
    [s0, t0, s1, t1]: [f32; 4],
    ink: Colour,
) {
    let ring = [[s0, t0], [s1, t0], [s1, t1], [s0, t1]];
    out.try_decal(&mut Budget(u32::MAX), face, REACH, &ring, ink);
}

/// Lays `face` in `base` with `patches` as decals on the wall in that plane: the base first, then
/// each run of another colour over it, so no part of the mark costs more than it did painted.
pub(super) fn face_marks(out: &mut Model, face: &FaceFrame, base: Colour, patches: &[Patch]) {
    face_rect(out, face, [0.0, 0.0, 1.0, 1.0], base);
    for (rect, ink, _) in runs(base, patches) {
        if let Some(ink) = ink.filter(|&ink| ink != base) {
            face_rect(out, face, rect, ink);
        }
    }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
