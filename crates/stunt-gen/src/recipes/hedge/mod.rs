//! The hedge recipe: a lightly lumpy clipped hedge rather than a green block.

mod diagonal;
mod maze;

use serde::Deserialize;

use crate::prelude::*;
use crate::recipes::tree::Run;
use crate::solid::Face;

/// The hedge recipe.
#[derive(Clone, Copy, Debug)]
pub struct Hedge;

/// Which hedge a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// An L along the `+x` and `-z` edges of its box.
    Corner,
    /// A straight run along the longer side of its box.
    Line,
    /// A thin run from corner to corner, with a bush beside it when the row names a side.
    Diagonal,
    /// A square maze with a way in.
    Maze,
}

/// What a hedge row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which hedge it is.
    pub kind: Kind,
    /// Which diagonal a `diagonal` hedge runs along; `-x -z` to `+x +z` when absent.
    #[serde(default)]
    pub run: Option<Run>,
    /// The side of the box a `diagonal` hedge's bush stands by; no bush when absent.
    #[serde(default)]
    pub bush: Option<Side>,
}

/// A corner arm's thickness, as a share of the box.
const THICK: f32 = 0.12;

/// The length, in metres, one ring-to-ring segment aims at.
const SEGMENT_M: f32 = 0.57;

/// The clipped outline of an arm, as (across, height) shares of its box.
const OUTLINE: [[f32; 2]; 7] = [
    [0.08, 0.0],
    [0.0, 0.42],
    [0.14, 0.84],
    [0.5, 1.0],
    [0.86, 0.84],
    [1.0, 0.42],
    [0.92, 0.0],
];

/// Triangles one segment of an arm costs.
const SEGMENT_TRIS: u32 = 12;

/// Triangles an arm's two ends cost.
const END_TRIS: u32 = 10;

/// An arm's box in shares of the hedge's, and whether it runs along `z`.
type Arm = ([f32; 3], [f32; 3], bool);

impl Recipe for Hedge {
    const NAME: &'static str = "hedge";
    const FIT: FitMode = FitMode::Exact;
    /// Two one-segment arms.
    const FLOOR: u32 = 2 * (SEGMENT_TRIS + END_TRIS);
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        match p.kind {
            Kind::Diagonal => {
                let run = p.run.unwrap_or(Run::Diagonal);
                diagonal::build(m, &mut site.budget(), bounds, run, p.bush, site);
                return;
            }
            Kind::Maze => {
                maze::build(m, &mut site.budget(), bounds, site);
                return;
            }
            Kind::Corner | Kind::Line => {}
        }
        let size = bounds.size();
        let corner: [Arm; 2] = [
            ([1.0 - THICK, 0.0, 0.0], [1.0, 1.0, 1.0], true),
            ([0.0, 0.0, 0.0], [1.0 - 0.2 * THICK, 1.0, THICK], false),
        ];
        let line: [Arm; 1] = [([0.0; 3], [1.0; 3], size[2] > size[0])];
        let arms: &[Arm] = match p.kind {
            Kind::Corner => &corner,
            _ => &line,
        };
        let at = |f: [f32; 3]| {
            [
                (f[0] - 0.5) * size[0],
                bounds.min()[1] + f[1] * size[1],
                (f[2] - 0.5) * size[2],
            ]
        };
        let mut budget = site.budget();
        let share = budget.left() / if arms.len() == 2 { 2 } else { 1 };
        let most = share.saturating_sub(END_TRIS) / SEGMENT_TRIS;
        let mut rng = site.rng("leaves");
        for &(lo, hi, along_z) in arms {
            let (a, b) = (at(lo), at(hi));
            let length = if along_z { b[2] - a[2] } else { b[0] - a[0] };
            // A segment per `SEGMENT_M` of the arm, no more than its share of the budget buys.
            let segments = (1..most)
                .find(|&n| (n as f32 + 0.5) * SEGMENT_M > length.abs())
                .unwrap_or(most);
            if segments > 0 {
                m.try_add(&mut budget, arm(a, b, along_z, segments, &mut rng));
            }
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.kind != Kind::Diagonal && (p.run.is_some() || p.bush.is_some()) {
            return Err(RecipeError::invalid("run and bush are only for a diagonal"));
        }
        Ok(())
    }
}

/// One length of hedge from corner `a` to corner `b`: its outline nudged in and out from ring to
/// ring, mostly one green with a few darker facets.
fn arm(a: [f32; 3], b: [f32; 3], along_z: bool, segments: u32, rng: &mut Rng) -> Model {
    let (verts, faces) = arm_parts(a, b, along_z, segments, rng);
    parts_model(&verts, faces, rng)
}

/// The vertices and outward faces of [`arm`], before its two tones are split.
fn arm_parts(
    a: [f32; 3],
    b: [f32; 3],
    along_z: bool,
    segments: u32,
    rng: &mut Rng,
) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    let mix = |from: f32, to: f32, share: f32| from + (to - from) * share;
    let mut verts = Vec::new();
    for ring in 0..=segments {
        let inner = ring > 0 && ring < segments;
        let shift = if inner { rng.range(-0.08, 0.08) } else { 0.0 };
        let along = (ring as f32 + shift) / segments as f32;
        // Alternate rings stand out and draw in, by a random share.
        let deep = if ring % 2 == 0 { 0.01 } else { 0.05 };
        for [u, v] in OUTLINE {
            let u = 0.5 + (u - 0.5) * (1.0 - rng.range(0.0, deep));
            let v = v * (1.0 - rng.range(0.0, deep * 0.8));
            let [x, y, z] = if along_z {
                [u, v, along]
            } else {
                [along, v, u]
            };
            verts.push([mix(a[0], b[0], x), mix(a[1], b[1], y), mix(a[2], b[2], z)]);
        }
    }
    let width = u32::try_from(OUTLINE.len()).unwrap_or(u32::MAX);
    let strips = width - 1;
    let mut faces = Vec::new();
    for ring in 0..segments {
        for k in 0..strips {
            let (p, q) = (ring * width + k, (ring + 1) * width + k);
            faces.extend([[p, p + 1, q + 1], [p, q + 1, q]]);
        }
    }
    for k in 1..strips {
        faces.push([0, k + 1, k]);
        let end = segments * width;
        faces.push([end, end + k, end + k + 1]);
    }
    // The outline runs one way round `long`, which winds an arm along `z` inside out.
    if along_z {
        for f in &mut faces {
            f.swap(1, 2);
        }
    }
    (verts, faces)
}

/// `verts` and `faces` as a hedge model: mostly one green with a few darker facets.
fn parts_model(verts: &[[f32; 3]], faces: Vec<[u32; 3]>, rng: &mut Rng) -> Model {
    let (dark, mid): (Vec<Face>, Vec<Face>) = faces
        .into_iter()
        .map(|v| Face { v, smooth: false })
        .partition(|_| rng.unit() < 0.2);
    let mut model = Model::new();
    for (faces, tone) in [(mid, swatch::FOLIAGE), (dark, swatch::FOLIAGE_DARK)] {
        let solid = Solid {
            verts: verts.to_vec(),
            faces,
        };
        model.add(solid, tone, Look::Flat);
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, assert_authored_fills, check_recipe, recipe_case, row_mesh};
    use stunt_core::world::OpenModelMesh;

    const CORNER: &str = r#"{ kind = "corner" }"#;
    const LINE: &str = r#"{ kind = "line" }"#;
    const DIAGONAL: &str = r#"{ kind = "diagonal", bush = "w" }"#;
    const ANTIDIAGONAL: &str = r#"{ kind = "diagonal", run = "antidiagonal", bush = "n" }"#;
    const MAZE: &str = r#"{ kind = "maze" }"#;

    fn mesh(row: &str, size: [f32; 3], budget: u32) -> OpenModelMesh {
        row_mesh::<Hedge>(row, size, 0, budget)
    }

    #[test]
    fn rows_keep_their_boxes_and_budgets() {
        check_recipe::<Hedge>(
            &[
                recipe_case("corner", CORNER),
                recipe_case("line", LINE),
                recipe_case("diagonal", DIAGONAL),
                recipe_case("antidiagonal", ANTIDIAGONAL),
                recipe_case("maze", MAZE),
            ],
            &[(18, 0), (10, 4), (10, 28), (12, 40), (71, 1)],
            CheckOpts {
                fit: Hedge::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn lines_diagonals_and_the_maze_are_drawn_at_the_size_of_their_boxes() {
        assert_authored_fills::<Hedge>(LINE, [0.1, 2.0, 10.0]);
        assert_authored_fills::<Hedge>(LINE, [128.0, 2.0, 0.1]);
        assert_authored_fills::<Hedge>(DIAGONAL, [32.0, 5.0, 32.0]);
        assert_authored_fills::<Hedge>(ANTIDIAGONAL, [128.0, 2.0, 128.0]);
        assert_authored_fills::<Hedge>(MAZE, [7.0, 1.0, 7.0]);
    }

    /// Neighbouring runs meet on their ends, so a line is exact along its run.
    #[test]
    fn a_line_reaches_both_ends_of_its_run_to_a_millimetre() {
        for size in [
            [40.0, 2.0, 0.8],
            [0.1, 2.0, 10.0],
            [9.8, 2.0, 0.8],
            [0.1, 1.18, 32.0],
            [32.0, 4.0, 0.1],
            [128.0, 2.0, 0.1],
            [0.1, 2.0, 128.0],
            [0.46, 0.46, 5.72],
        ] {
            let along = if size[2] > size[0] { 2 } else { 0 };
            let built = mesh(LINE, size, budget(10, 4));
            let ends = built
                .triangles
                .iter()
                .flat_map(|(corners, _)| corners)
                .fold([f32::MAX, f32::MIN], |[lo, hi], c| {
                    [lo.min(c[along]), hi.max(c[along])]
                });
            let half = 0.5 * size[along];
            assert!(
                (ends[0] + half).abs() < 1e-3 && (ends[1] - half).abs() < 1e-3,
                "{size:?}: {ends:?}"
            );
        }
    }

    #[test]
    fn the_corner_stands_on_the_plus_x_and_minus_z_sides() {
        let mesh = mesh(CORNER, [4.0, 0.8, 4.0], budget(18, 0));
        for (corners, _) in &mesh.triangles {
            for [x, _, z] in corners {
                assert!(*x > 1.4 || *z < -1.4, "a corner at x {x}, z {z}");
            }
        }
    }

    #[test]
    fn every_face_looks_out() {
        for size in [[0.8, 2.0, 9.8], [9.8, 2.0, 0.8]] {
            let along = if size[2] > size[0] { 2 } else { 0 };
            let half = 0.5 * size[along] - 0.1;
            for (corners, _) in &mesh(LINE, size, budget(10, 4)).triangles {
                let centroid = [0, 1, 2].map(|i| corners.iter().map(|c| c[i]).sum::<f32>() / 3.0);
                let mut spine = [0.0, 0.45 * size[1], 0.0];
                spine[along] = centroid[along].clamp(-half, half);
                let out = [0, 1, 2].map(|i| centroid[i] - spine[i]);
                let normal = crate::solid::facet(*corners);
                assert!(
                    crate::solid::dot(normal, out) > 0.0,
                    "a face at {centroid:?} of {size:?} looks in"
                );
            }
        }
    }

    #[test]
    fn the_new_kinds_faces_look_out() {
        // Group triangles into the solids they came from by shared corners, then ask each
        // face to look away from its own solid's centroid.
        fn assert_outward(mesh: &OpenModelMesh, what: &str) {
            use std::collections::HashMap;
            fn root(parent: &mut [usize], mut i: usize) -> usize {
                while parent[i] != i {
                    let next = parent[i];
                    parent[i] = parent[next];
                    i = next;
                }
                i
            }
            let key = |p: [f32; 3]| {
                p.map(|v| {
                    if v == 0.0 {
                        0.0f32.to_bits()
                    } else {
                        v.to_bits()
                    }
                })
            };
            let mut first: HashMap<[u32; 3], usize> = HashMap::new();
            let mut parent: Vec<usize> = (0..mesh.triangles.len()).collect();
            for (index, (tri, _)) in mesh.triangles.iter().enumerate() {
                for corner in tri {
                    if let Some(&other) = first.get(&key(*corner)) {
                        let (a, b) = (root(&mut parent, index), root(&mut parent, other));
                        if a != b {
                            parent[a] = b;
                        }
                    } else {
                        first.insert(key(*corner), index);
                    }
                }
            }
            let mut sums: HashMap<usize, ([f32; 3], usize)> = HashMap::new();
            for (index, (tri, _)) in mesh.triangles.iter().enumerate() {
                let r = root(&mut parent, index);
                let centroid = [0, 1, 2].map(|a| (tri[0][a] + tri[1][a] + tri[2][a]) / 3.0);
                let entry = sums.entry(r).or_default();
                for a in 0..3 {
                    entry.0[a] += centroid[a];
                }
                entry.1 += 1;
            }
            for (index, (tri, _)) in mesh.triangles.iter().enumerate() {
                let r = root(&mut parent, index);
                let (sum, count) = sums[&r];
                let n = count as f32;
                let centre = [sum[0] / n, sum[1] / n, sum[2] / n];
                let centroid = [0, 1, 2].map(|a| (tri[0][a] + tri[1][a] + tri[2][a]) / 3.0);
                let out = [0, 1, 2].map(|a| centroid[a] - centre[a]);
                let normal = crate::solid::facet(*tri);
                assert!(
                    crate::solid::dot(normal, out) > 0.0,
                    "{what}: a face at {centroid:?} looks in"
                );
            }
        }
        assert_outward(
            &mesh(DIAGONAL, [32.0, 4.0, 32.0], budget(12, 40)),
            "diagonal",
        );
        assert_outward(
            &mesh(ANTIDIAGONAL, [32.0, 4.0, 32.0], budget(12, 40)),
            "antidiagonal",
        );
        assert_outward(&mesh(MAZE, [7.0, 1.0, 7.0], budget(71, 1)), "maze");
    }

    #[test]
    fn a_longer_run_has_more_segments() {
        let budget = budget(10, 4);
        let short = mesh(LINE, [0.46, 0.46, 2.0], budget).triangles.len();
        let long = mesh(LINE, [0.46, 0.46, 5.72], budget).triangles.len();
        assert!(short < long, "{short} triangles short, {long} long");
    }
}
