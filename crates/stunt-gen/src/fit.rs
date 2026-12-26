//! How far a built model may differ from its prop's box.

use stunt_core::world::OpenModelMesh;

/// The share of a box's side a model may be bigger or smaller by, or reach past it, undeclared.
pub const FREE: f32 = 0.05;
/// How far a model's lowest point may lie from the box's floor, and a flat tile's edges from the
/// box's sides, in metres.
pub const SLOP: f32 = 1e-3;

/// The least and greatest share of a box's side a model may measure.
pub type Share = [f32; 2];

/// What a row is held to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SizeRule {
    /// The declared shares along the model's `x`, `y` and `z`; an undeclared axis is held to
    /// [`FREE`].
    pub off: [Option<Share>; 3],
    /// Whether the model is a ground tile: its edges lie on the box's sides to [`SLOP`], and it
    /// is either flat, whatever its box's height, or as high as its box to [`FREE`].
    pub flat: bool,
}

/// One way a model misses its box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SizeFault {
    /// The model has no triangles.
    Empty,
    /// A corner is not finite.
    NonFinite,
    /// The model measures `share` of the box's side along `axis`.
    Size {
        /// 0, 1 or 2 for the model's `x`, `y` or `z`.
        axis: usize,
        /// The model's side over the box's.
        share: f32,
    },
    /// The model reaches `past` metres outside the box along `axis`.
    Reach {
        /// 0, 1 or 2 for the model's `x`, `y` or `z`.
        axis: usize,
        /// Metres past the box's side.
        past: f32,
    },
    /// The model's middle is `off` metres from the box's along `axis`.
    Centre {
        /// 0 or 2 for the model's `x` or `z`.
        axis: usize,
        /// Metres between the two middles.
        off: f32,
    },
    /// The model's lowest point is this many metres above the box's floor.
    Floor(f32),
    /// A ground tile is this many metres high, neither flat nor its box's height.
    Height(f32),
}

impl std::fmt::Display for SizeFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = |axis: usize| ["x", "y", "z"].get(axis).copied().unwrap_or("?");
        match *self {
            Self::Empty => f.write_str("no triangles"),
            Self::NonFinite => f.write_str("a corner is not finite"),
            Self::Size { axis, share } => write!(f, "{} is {share:.2} of the box", name(axis)),
            Self::Reach { axis, past } => {
                write!(f, "reaches {past:.3} m past the box in {}", name(axis))
            }
            Self::Centre { axis, off } => write!(f, "middle {off:.3} m off in {}", name(axis)),
            Self::Floor(y) => {
                let side = if y < 0.0 { "below" } else { "above" };
                write!(f, "lowest point {:.3} m {side} the floor", y.abs())
            }
            Self::Height(h) => write!(f, "flat tile {h:.3} m high"),
        }
    }
}

/// The least and greatest corner of `mesh`'s faces, its decals left out, as [`size_faults`]
/// measures it; infinite and inverted when it has none.
#[must_use]
pub fn face_bounds(mesh: &OpenModelMesh) -> ([f32; 3], [f32; 3]) {
    let faces = mesh.triangles.len().saturating_sub(mesh.decals);
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for (corners, _) in mesh.triangles.iter().take(faces) {
        for corner in corners {
            for ((lo, hi), &v) in lo.iter_mut().zip(&mut hi).zip(corner) {
                *lo = lo.min(v);
                *hi = hi.max(v);
            }
        }
    }
    (lo, hi)
}

/// How `mesh`, floor-centred as a recipe builds it, misses a prop box of `size` under `rule`.
/// Its decals stand off their faces, so they are not measured.
#[must_use]
pub fn size_faults(mesh: &OpenModelMesh, size: [f32; 3], rule: &SizeRule) -> Vec<SizeFault> {
    let corners = || mesh.triangles.iter().flat_map(|(t, _)| t.iter());
    let faces = mesh.triangles.len().saturating_sub(mesh.decals);
    if faces == 0 {
        return vec![SizeFault::Empty];
    }
    if corners().flatten().any(|v| !v.is_finite()) {
        return vec![SizeFault::NonFinite];
    }
    let [width, height, length] = size;
    // An odd yaw swaps the mesh's own sides in the box.
    let size = if mesh.yaw_quarters % 2 == 1 {
        [length, height, width]
    } else {
        size
    };
    let mut faults = Vec::new();
    let (least_corner, greatest_corner) = face_bounds(mesh);
    let bounds = least_corner.into_iter().zip(greatest_corner);
    for (axis, ((&side, &off), (lo, hi))) in size.iter().zip(&rule.off).zip(bounds).enumerate() {
        if axis == 1 {
            if lo.abs() > SLOP {
                faults.push(SizeFault::Floor(lo));
            }
            if rule.flat {
                if hi - lo > SLOP && (hi - lo - side).abs() > FREE.mul_add(side, SLOP) {
                    faults.push(SizeFault::Height(hi - lo));
                }
                continue;
            }
        }
        let (box_lo, box_hi) = if axis == 1 {
            (0.0, side)
        } else {
            (-side / 2.0, side / 2.0)
        };
        let past = (box_lo - lo).max(hi - box_hi);
        if rule.flat {
            let short = (lo - box_lo).max(box_hi - hi);
            if past.max(short) > SLOP {
                faults.push(SizeFault::Size {
                    axis,
                    share: (hi - lo) / side,
                });
            }
            continue;
        }
        let [least, most] = off.unwrap_or([1.0 - FREE, 1.0 + FREE]);
        if hi - lo < least.mul_add(side, -SLOP) || hi - lo > most.mul_add(side, SLOP) {
            faults.push(SizeFault::Size {
                axis,
                share: (hi - lo) / side,
            });
        }
        if past > (most - 1.0).max(FREE).mul_add(side, SLOP) {
            faults.push(SizeFault::Reach { axis, past });
        }
        let off = lo.midpoint(hi).abs();
        if axis != 1 && off > FREE.mul_add(side, SLOP) {
            faults.push(SizeFault::Centre { axis, off });
        }
    }
    faults
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One triangle spanning the box from `lo` to `hi`.
    fn spanning(lo: [f32; 3], hi: [f32; 3]) -> OpenModelMesh {
        OpenModelMesh {
            triangles: vec![([lo, hi, [lo[0], hi[1], hi[2]]], 0)],
            ..OpenModelMesh::default()
        }
    }

    const BOX: [f32; 3] = [4.0, 2.0, 10.0];

    #[test]
    fn five_per_cent_either_way_is_free() {
        let rule = SizeRule::default();
        for s in [0.951, 1.0, 1.049] {
            let mesh = spanning([-2.0 * s, 0.0, -5.0 * s], [2.0 * s, 2.0 * s, 5.0 * s]);
            assert!(size_faults(&mesh, BOX, &rule).is_empty(), "{s}");
        }
        for s in [0.94, 1.06] {
            let mesh = spanning([-2.0 * s, 0.0, -5.0 * s], [2.0 * s, 2.0 * s, 5.0 * s]);
            let sizes = size_faults(&mesh, BOX, &rule);
            assert_eq!(
                sizes
                    .iter()
                    .filter(|f| matches!(f, SizeFault::Size { .. }))
                    .count(),
                3,
                "{s}: {sizes:?}"
            );
        }
    }

    #[test]
    fn an_off_centre_model_reaches_out() {
        let mesh = spanning([-1.7, 0.0, -5.0], [2.3, 2.0, 5.0]);
        assert!(matches!(
            size_faults(&mesh, BOX, &SizeRule::default())[..],
            [
                SizeFault::Reach { axis: 0, .. },
                SizeFault::Centre { axis: 0, .. }
            ]
        ));
    }

    #[test]
    fn a_small_model_stands_in_the_middle_even_when_its_size_is_declared() {
        let rule = SizeRule {
            off: [Some([0.25, 0.55]), None, None],
            flat: false,
        };
        let middle = spanning([-0.6, 0.0, -5.0], [0.6, 2.0, 5.0]);
        assert!(size_faults(&middle, BOX, &rule).is_empty());
        let aside = spanning([0.7, 0.0, -5.0], [1.9, 2.0, 5.0]);
        assert!(matches!(
            size_faults(&aside, BOX, &rule)[..],
            [SizeFault::Centre { axis: 0, .. }]
        ));
    }

    #[test]
    fn a_decal_is_not_measured() {
        let mut mesh = spanning([-2.0, 0.0, -5.0], [2.0, 2.0, 5.0]);
        let decal = spanning([-3.0, -1.0, -6.0], [3.0, 3.0, 6.0]);
        mesh.triangles.extend(decal.triangles);
        mesh.decals = 1;
        assert!(size_faults(&mesh, BOX, &SizeRule::default()).is_empty());
    }

    #[test]
    fn a_floor_fault_says_which_side_of_the_floor() {
        assert_eq!(
            SizeFault::Floor(-0.05).to_string(),
            "lowest point 0.050 m below the floor"
        );
        assert_eq!(
            SizeFault::Floor(0.05).to_string(),
            "lowest point 0.050 m above the floor"
        );
    }

    #[test]
    fn a_model_with_no_triangles_is_a_fault() {
        let faults = size_faults(&OpenModelMesh::default(), BOX, &SizeRule::default());
        assert_eq!(faults, [SizeFault::Empty]);
    }

    #[test]
    fn the_floor_is_absolute_even_when_height_is_declared() {
        let rule = SizeRule {
            off: [None, Some([0.1, 1.0]), None],
            flat: false,
        };
        for y in [-0.05, 0.05] {
            let mesh = spanning([-2.0, y, -5.0], [2.0, 1.9, 5.0]);
            assert_eq!(size_faults(&mesh, BOX, &rule), [SizeFault::Floor(y)]);
        }
    }

    #[test]
    fn a_raised_ground_tile_fills_its_boxs_height() {
        let rule = SizeRule {
            off: [None; 3],
            flat: true,
        };
        let raised = |y| spanning([-2.0, 0.0, -5.0], [2.0, y, 5.0]);
        assert!(size_faults(&raised(BOX[1]), BOX, &rule).is_empty());
        assert_eq!(
            size_faults(&raised(BOX[1] / 2.0), BOX, &rule),
            [SizeFault::Height(BOX[1] / 2.0)]
        );
    }

    #[test]
    fn a_flat_tile_is_strict_sideways_and_free_of_its_boxs_height() {
        let rule = SizeRule {
            off: [None; 3],
            flat: true,
        };
        assert!(size_faults(&spanning([-2.0, 0.0, -5.0], [2.0, 0.0, 5.0]), BOX, &rule).is_empty());
        for x in [1.99, 2.01] {
            let mesh = spanning([-2.0, 0.0, -5.0], [x, 0.0, 5.0]);
            assert_eq!(size_faults(&mesh, BOX, &rule).len(), 1, "{x}");
        }
    }

    #[test]
    fn an_odd_yaw_swaps_the_boxs_sides() {
        let mut mesh = spanning([-5.0, 0.0, -2.0], [5.0, 2.0, 2.0]);
        assert!(!size_faults(&mesh, BOX, &SizeRule::default()).is_empty());
        mesh.yaw_quarters = 1;
        assert!(size_faults(&mesh, BOX, &SizeRule::default()).is_empty());
    }
}
