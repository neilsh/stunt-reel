//! What a shop or hall shows on its front.
//!
//! A door, a sign, an emblem (a disc, cross or diamond, such as a clock face or a red cross) and
//! an awning. Doors, signs and emblems are
//! paint on the wall's face ([`Patch`]); an awning is a thin slope out from it, which the caller
//! makes room for inside the box.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use serde::Deserialize;

use crate::parts::bands::{Face, Patch, paint};
use crate::solid::{Solid, facing, unit};

/// The door a wall `size` metres across and up gets.
///
/// `at` is `[s0, s1, t1]` of the face, from the ground up to `t1`; with none, a door about 1.6
/// metres wide (at most a third of the face) and 2.6 tall (at most 0.6 of the wall), centred.
#[must_use]
pub fn door(size: [f32; 2], at: Option<[f32; 3]>, ink: [u8; 3]) -> Patch {
    const WIDE: f32 = 1.6;
    const TALL: f32 = 2.6;
    let [s0, s1, t1] = at.unwrap_or_else(|| {
        let half = (WIDE / size[0].max(1e-6)).min(1.0 / 3.0) / 2.0;
        [0.5 - half, 0.5 + half, (TALL / size[1].max(1e-6)).min(0.6)]
    });
    Patch::new([s0, 0.0, s1, t1], ink)
}

/// The default sign: a band across the top of the face.
pub const SIGN: [f32; 4] = [0.15, 0.74, 0.85, 0.94];

/// An emblem's shape.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    /// A round panel (an octagon): a clock face.
    Disc,
    /// An upright cross of equal arms.
    Cross,
    /// A square stood on its corner.
    Diamond,
}

/// An emblem of `shape` in `ink` on `face`, painted `base` behind it.
///
/// It is centred at `(s, t)` and `side` metres square. Returns the patches to lay on the face (a
/// hole the emblem fills, or the cross's arms) and the emblem's own solids with their colours.
#[must_use]
pub fn emblem(
    face: &Face,
    shape: Shape,
    ink: [u8; 3],
    base: [u8; 3],
    [s, t]: [f32; 2],
    side: f32,
) -> (Vec<Patch>, Vec<(Solid, [u8; 3])>) {
    let size = face.size();
    let (hs, ht) = (
        side / 2.0 / size[0].max(1e-6),
        side / 2.0 / size[1].max(1e-6),
    );
    let square = [s - hs, t - ht, s + hs, t + ht];
    if shape == Shape::Cross {
        let (as_, at_) = (hs / 3.0, ht / 3.0);
        return (
            vec![
                Patch::new([s - as_, t - ht, s + as_, t + ht], ink),
                Patch::new([s - hs, t - at_, s + hs, t + at_], ink),
            ],
            Vec::new(),
        );
    }
    let hole = Patch {
        rect: square,
        ink: None,
    };
    let out = face.normal();
    let at = |ds: f32, dt: f32| face.at(s + ds * hs, t + dt * ht);
    // The shape's ring, then the corners of the square outside it, each with its two ring points.
    let r = core::f32::consts::FRAC_1_SQRT_2;
    let (ring, fill): (Vec<[f32; 3]>, Vec<[[f32; 3]; 3]>) = match shape {
        Shape::Diamond => (
            vec![at(1.0, 0.0), at(0.0, 1.0), at(-1.0, 0.0), at(0.0, -1.0)],
            vec![
                [at(1.0, 1.0), at(0.0, 1.0), at(1.0, 0.0)],
                [at(-1.0, 1.0), at(-1.0, 0.0), at(0.0, 1.0)],
                [at(-1.0, -1.0), at(0.0, -1.0), at(-1.0, 0.0)],
                [at(1.0, -1.0), at(1.0, 0.0), at(0.0, -1.0)],
            ],
        ),
        Shape::Disc | Shape::Cross => {
            let ring: Vec<[f32; 3]> = [
                (1.0, 0.0),
                (r, r),
                (0.0, 1.0),
                (-r, r),
                (-1.0, 0.0),
                (-r, -r),
                (0.0, -1.0),
                (r, -r),
            ]
            .iter()
            .map(|&(a, b)| at(a, b))
            .collect();
            let mut fill = Vec::new();
            for (k, (cs, ct)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
                .into_iter()
                .enumerate()
            {
                let corner = at(cs, ct);
                let (a, m, b) = (ring[(2 * k) % 8], ring[2 * k + 1], ring[(2 * k + 2) % 8]);
                fill.push([corner, a, m]);
                fill.push([corner, m, b]);
            }
            (ring, fill)
        }
    };
    let mut back = Solid::default();
    for tri in fill {
        back.append(facing(&tri, out));
    }
    (vec![hole], vec![(facing(&ring, out), ink), (back, base)])
}

/// An awning out from `face` (a front wall) over `s0..s1` of it: hung at `t` of the wall's
/// height, reaching `depth` metres out and dropping `drop` metres; painted both sides in `inks`
/// stripes (one colour is plain).
#[must_use]
pub fn awning(
    face: &Face,
    [s0, s1]: [f32; 2],
    t: f32,
    depth: f32,
    drop: f32,
    inks: &[[u8; 3]],
    stripes: u8,
) -> Vec<(Solid, [u8; 3])> {
    let out = unit(face.normal());
    let hang = face.at(s0, t);
    let top = Face {
        o: hang,
        u: face.u.map(|c| c * (s1 - s0)),
        v: [out[0] * depth, -drop, out[2] * depth],
    };
    // Seen from above, the slope's u x v faces up when the wall's does out.
    let up = top.normal()[1] >= 0.0;
    let (over, under) = if up {
        (top, flip(&top))
    } else {
        (flip(&top), top)
    };
    let n = if inks.len() > 1 { stripes.max(1) } else { 1 };
    let patches = crate::parts::bands::stripes(inks, n, false);
    let base = inks.first().copied().unwrap_or([128; 3]);
    let mut parts = paint(&over, base, &patches);
    parts.extend(paint(&under, base, &patches));
    parts
}

/// `f` seen from its other side, covering the same points.
fn flip(f: &Face) -> Face {
    Face {
        o: [0, 1, 2].map(|a| f.o[a] + f.u[a]),
        u: f.u.map(|c| -c),
        v: f.v,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{dot, facet};

    fn wall() -> Face {
        Face {
            o: [0.0, 0.0, 0.0],
            u: [8.0, 0.0, 0.0],
            v: [0.0, 4.0, 0.0],
        }
    }

    #[test]
    fn a_door_stands_on_the_ground_in_the_middle() {
        let d = door([8.0, 4.0], None, [0; 3]);
        assert_eq!(d.rect[1], 0.0);
        assert!((d.rect[0] + d.rect[2] - 1.0).abs() < 1e-6);
        assert!(d.rect[3] <= 0.6 + 1e-6);
    }

    #[test]
    fn emblems_fill_their_square_facing_out() {
        let f = wall();
        for shape in [Shape::Disc, Shape::Diamond] {
            let (patches, solids) = emblem(&f, shape, [255, 0, 0], [200; 3], [0.5, 0.6], 2.0);
            assert_eq!(patches.len(), 1, "one hole");
            let area: f32 = solids
                .iter()
                .flat_map(|(s, _)| s.faces.iter().map(|t| facet(s.corners(*t))))
                .map(|n| {
                    assert!(dot(n, f.normal()) > 0.0, "{shape:?} faces out");
                    dot(n, n).sqrt() / 2.0
                })
                .sum();
            assert!(
                (area - 4.0).abs() < 1e-3,
                "{shape:?} fills its square: {area}"
            );
        }
        let (arms, none) = emblem(&f, Shape::Cross, [255, 0, 0], [200; 3], [0.5, 0.5], 2.0);
        assert_eq!((arms.len(), none.len()), (2, 0));
    }

    #[test]
    fn an_awning_reaches_out_and_down_both_sides() {
        let parts = awning(
            &wall(),
            [0.1, 0.9],
            0.7,
            1.5,
            0.5,
            &[[200, 0, 0], [255; 3]],
            4,
        );
        let tris: u32 = parts.iter().map(|(s, _)| s.tris()).sum();
        assert_eq!(tris, 2 * 2 * 4, "four stripes a side");
        let lo = parts
            .iter()
            .map(|(s, _)| s.bounds().0)
            .fold([f32::MAX; 3], |a, b| [0, 1, 2].map(|k| a[k].min(b[k])));
        assert!((lo[1] - (2.8 - 0.5)).abs() < 1e-4, "drops from the hang");
    }
}
