//! A generator mesh's building masses, so that each can draw a model of its own (#2164).

use std::collections::BTreeMap;

use super::open_model::OpenModelMesh;

/// How far above the mesh's floor a mass may start and still stand on the ground, in metres.
const GROUND_SLACK: f32 = 0.3;

/// Grid that corners are snapped to when joining triangles, in metres.
const WELD: f32 = 1e-3;

/// A welded piece: its triangle indices and its bounds.
struct Piece {
    tris: Vec<usize>,
    lo: [f32; 3],
    hi: [f32; 3],
}

/// A mesh split into the triangles it keeps and the building masses a model replaces.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Masses {
    /// Indices of the triangles that stay: ground pieces and anything not on a mass.
    pub keep: Vec<usize>,
    /// Each mass's `(min, max)` box, in the mesh's space.
    pub masses: Vec<([f32; 3], [f32; 3])>,
}

/// Splits `mesh` (in metres, `+y` up) into its building masses and the triangles that stay.
///
/// Triangles sharing a corner join one piece. A piece at least `min_height` tall that stands on
/// the mesh's floor, or on the top of a mass under its footprint centre (a tower on a podium), is
/// a mass; any other raised piece whose footprint centre lies over a mass (a roof cap or a detail
/// on it) is dropped, that mass growing to its top; every other piece (ground, lone details) stays.
/// Masses come lowest first.
#[must_use]
pub fn building_masses(mesh: &OpenModelMesh, min_height: f32) -> Masses {
    let n = mesh.triangles.len();
    let mut parent: Vec<usize> = (0..n).collect();
    let find = |parent: &mut Vec<usize>, mut i: usize| {
        while let Some(&p) = parent.get(i) {
            if p == i {
                break;
            }
            let grand = parent.get(p).copied().unwrap_or(p);
            if let Some(slot) = parent.get_mut(i) {
                *slot = grand;
            }
            i = grand;
        }
        i
    };
    let mut first: BTreeMap<[i64; 3], usize> = BTreeMap::new();
    for (index, (tri, _)) in mesh.triangles.iter().enumerate() {
        for corner in tri {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "island coordinates in metres over WELD stay far inside i64"
            )]
            let key = corner.map(|v| (v / WELD).round() as i64);
            let other = *first.entry(key).or_insert(index);
            let (a, b) = (find(&mut parent, index), find(&mut parent, other));
            if a != b
                && let Some(slot) = parent.get_mut(a)
            {
                *slot = b;
            }
        }
    }
    let mut pieces: BTreeMap<usize, Piece> = BTreeMap::new();
    for (index, (tri, _)) in mesh.triangles.iter().enumerate() {
        let root = find(&mut parent, index);
        let piece = pieces.entry(root).or_insert_with(|| Piece {
            tris: Vec::new(),
            lo: [f32::INFINITY; 3],
            hi: [f32::NEG_INFINITY; 3],
        });
        piece.tris.push(index);
        for corner in tri {
            for ((lo, hi), v) in piece.lo.iter_mut().zip(piece.hi.iter_mut()).zip(corner) {
                *lo = lo.min(*v);
                *hi = hi.max(*v);
            }
        }
    }
    let floor = pieces
        .values()
        .map(|piece| piece.lo[1])
        .fold(f32::INFINITY, f32::min);
    // The topmost mass under the centre of `lo`..`hi` whose top is at or below its bottom: what
    // a piece there stands on.
    let under = |masses: &[([f32; 3], [f32; 3])], lo: [f32; 3], hi: [f32; 3]| {
        let centre = [lo[0].midpoint(hi[0]), lo[2].midpoint(hi[2])];
        masses
            .iter()
            .enumerate()
            .filter(|(_, (mlo, mhi))| {
                centre[0] >= mlo[0]
                    && centre[0] <= mhi[0]
                    && centre[1] >= mlo[2]
                    && centre[1] <= mhi[2]
                    && mhi[1] <= lo[1] + GROUND_SLACK
            })
            .max_by(|(_, (_, a)), (_, (_, b))| a[1].total_cmp(&b[1]))
            .map(|(index, _)| index)
    };
    let mut pieces: Vec<_> = pieces.into_values().collect();
    pieces.sort_by(|a, b| a.lo[1].total_cmp(&b.lo[1]));
    let mut masses: Vec<([f32; 3], [f32; 3])> = Vec::new();
    let mut rest = Vec::new();
    for piece in pieces {
        let Piece { lo, hi, .. } = piece;
        let tall = hi[1] - lo[1] >= min_height;
        let grounded = lo[1] <= floor + GROUND_SLACK;
        let stacked = under(&masses, lo, hi)
            .and_then(|index| masses.get(index))
            .is_some_and(|(_, mhi)| lo[1] - mhi[1] <= GROUND_SLACK);
        if tall && (grounded || stacked) {
            masses.push((lo, hi));
        } else {
            rest.push(piece);
        }
    }
    let mut keep = Vec::new();
    for Piece { tris, lo, hi } in rest {
        let base = (lo[1] > floor + GROUND_SLACK)
            .then(|| under(&masses, lo, hi))
            .flatten();
        match base.and_then(|index| masses.get_mut(index)) {
            // A cap on a mass: the mass grows to its top, so the model replacing both does.
            Some(mass) => mass.1[1] = mass.1[1].max(hi[1]),
            None => keep.extend(tris),
        }
    }
    keep.sort_unstable();
    Masses { keep, masses }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two triangles forming one axis-aligned quad from `a` to `b` at height `y`.
    fn quad(a: [f32; 2], b: [f32; 2], y: f32) -> Vec<([[f32; 3]; 3], u8)> {
        vec![
            ([[a[0], y, a[1]], [b[0], y, a[1]], [b[0], y, b[1]]], 1),
            ([[a[0], y, a[1]], [b[0], y, b[1]], [a[0], y, b[1]]], 1),
        ]
    }

    /// A box's four walls from `lo` to `hi` as eight triangles.
    fn walls(lo: [f32; 3], hi: [f32; 3]) -> Vec<([[f32; 3]; 3], u8)> {
        let c = [
            [lo[0], lo[2]],
            [hi[0], lo[2]],
            [hi[0], hi[2]],
            [lo[0], hi[2]],
        ];
        c.into_iter()
            .zip(c.into_iter().cycle().skip(1))
            .flat_map(|(a, b)| {
                let p = |q: [f32; 2], y: f32| [q[0], y, q[1]];
                [
                    ([p(a, lo[1]), p(b, lo[1]), p(b, hi[1])], 2),
                    ([p(a, lo[1]), p(b, hi[1]), p(a, hi[1])], 2),
                ]
            })
            .collect()
    }

    #[test]
    fn a_lawn_stays_two_houses_are_masses_and_a_roof_on_one_goes_with_it() {
        let mut triangles = quad([0.0, 0.0], [20.0, 10.0], 0.0);
        triangles.extend(walls([1.0, 0.0, 1.0], [5.0, 3.0, 5.0]));
        triangles.extend(walls([10.0, 0.0, 2.0], [16.0, 4.0, 8.0]));
        // A roof slab floating over the first house, joined to nothing.
        triangles.extend(quad([1.5, 1.5], [4.5, 4.5], 3.5));
        let mesh = OpenModelMesh {
            triangles,
            ..OpenModelMesh::default()
        };
        let split = building_masses(&mesh, 1.0);
        assert_eq!(split.keep, vec![0, 1], "only the lawn stays");
        // The first mass grows to the roof slab's top.
        assert_eq!(
            split.masses,
            vec![
                ([1.0, 0.0, 1.0], [5.0, 3.5, 5.0]),
                ([10.0, 0.0, 2.0], [16.0, 4.0, 8.0])
            ]
        );
    }

    #[test]
    fn a_tower_on_a_podium_is_a_second_mass() {
        let mut triangles = walls([0.0, 0.0, 0.0], [30.0, 5.0, 30.0]);
        triangles.extend(walls([10.0, 5.0, 10.0], [20.0, 50.0, 20.0]));
        let mesh = OpenModelMesh {
            triangles,
            ..OpenModelMesh::default()
        };
        let split = building_masses(&mesh, 1.0);
        assert!(split.keep.is_empty());
        assert_eq!(
            split.masses,
            vec![
                ([0.0, 0.0, 0.0], [30.0, 5.0, 30.0]),
                ([10.0, 5.0, 10.0], [20.0, 50.0, 20.0])
            ]
        );
    }

    #[test]
    fn a_cap_on_a_tower_on_a_podium_grows_the_tower() {
        let mut triangles = walls([0.0, 0.0, 0.0], [30.0, 5.0, 30.0]);
        triangles.extend(walls([10.0, 5.0, 10.0], [20.0, 50.0, 20.0]));
        triangles.extend(walls([12.0, 50.0, 12.0], [18.0, 50.5, 18.0]));
        let mesh = OpenModelMesh {
            triangles,
            ..OpenModelMesh::default()
        };
        let split = building_masses(&mesh, 1.0);
        assert!(split.keep.is_empty());
        assert_eq!(
            split.masses,
            vec![
                ([0.0, 0.0, 0.0], [30.0, 5.0, 30.0]),
                ([10.0, 5.0, 10.0], [20.0, 50.5, 20.0])
            ]
        );
    }

    #[test]
    fn three_tiers_are_three_masses() {
        let mut triangles = walls([0.0, 0.0, 0.0], [30.0, 5.0, 30.0]);
        triangles.extend(walls([5.0, 5.0, 5.0], [25.0, 20.0, 25.0]));
        triangles.extend(walls([10.0, 20.0, 10.0], [20.0, 50.0, 20.0]));
        let mesh = OpenModelMesh {
            triangles,
            ..OpenModelMesh::default()
        };
        let split = building_masses(&mesh, 1.0);
        assert!(split.keep.is_empty());
        assert_eq!(
            split.masses,
            vec![
                ([0.0, 0.0, 0.0], [30.0, 5.0, 30.0]),
                ([5.0, 5.0, 5.0], [25.0, 20.0, 25.0]),
                ([10.0, 20.0, 10.0], [20.0, 50.0, 20.0])
            ]
        );
    }
}
