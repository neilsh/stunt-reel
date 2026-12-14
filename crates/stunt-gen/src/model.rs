//! The builder a template fills: placed solids with their colour and look, settled into the
//! prop's box and turned into an [`OpenModelMesh`] with corner colours and normals.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use stunt_core::world::OpenModelMesh;

use crate::solid::{Solid, bounds, dot, facet, unit};

/// The ellipsoid a crown fills: its leaf normals lean away from its middle, so a crown of many
/// balls lights as one dome, and its colours darken low and inside, as cheap ambient occlusion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canopy {
    /// The middle, in metres.
    pub centre: [f32; 3],
    /// The half sizes along x, y and z, in metres, each above zero.
    pub radii: [f32; 3],
}

/// How a part shades: its normals and its colour across its corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Look {
    /// Facet normals and one colour, even on a smooth solid's faces.
    Flat,
    /// The solid's own smooth normals on its smooth faces, one colour.
    Smooth,
    /// Normals leaning to the canopy's, and corners darker low and inside it.
    Canopy(Canopy),
    /// Facet normals, and corners darker low and inside the canopy.
    FlatShaded(Canopy),
}

/// How much of a canopy leaf's normal is the canopy's, the rest its own.
const CANOPY_LEAN: f32 = 0.65;
/// How much darker a canopy corner is at its lowest and innermost than on top and outside.
const CANOPY_SHADOW: f32 = 0.3;

/// A part: a placed solid, its colour and look.
#[derive(Clone, Debug)]
struct Part {
    solid: Solid,
    rgb: [u8; 3],
    look: Look,
}

/// A model under construction, in metres, `y` up.
#[derive(Clone, Debug, Default)]
pub struct Model {
    parts: Vec<Part>,
    lamps: Vec<([f32; 3], u8)>,
}

impl Model {
    /// An empty model.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `solid` in `rgb` with `look`.
    pub fn add(&mut self, solid: Solid, rgb: [u8; 3], look: Look) {
        self.parts.push(Part { solid, rgb, look });
    }

    /// Adds an always-lit lamp at `at` glowing in palette `index`.
    pub fn lamp(&mut self, at: [f32; 3], index: u8) {
        self.lamps.push((at, index));
    }

    /// The triangles so far.
    #[must_use]
    pub fn tris(&self) -> u32 {
        self.parts.iter().map(|p| p.solid.tris()).sum()
    }

    /// The model stretched to touch every side of the box `size` (w, h, l in metres) about the
    /// floor's middle (`x` and `z` centred, `y` from 0), then each triangle with its corner
    /// colours (true sRGB, unsnapped) and corner normals, and palette index 0 for the caller
    /// to snap. Normals are taken after the stretch, so they stay true, and lamps move with the
    /// stretch.
    #[must_use]
    pub fn finish(self, size: [f32; 3]) -> OpenModelMesh {
        let lamps = self.lamps;
        let (lo, hi) = bounds(
            self.parts
                .iter()
                .flat_map(|p| p.solid.verts.iter().copied()),
        );
        let target_lo = [-size[0] / 2.0, 0.0, -size[2] / 2.0];
        let scale = [0, 1, 2].map(|a| {
            let span = hi[a] - lo[a];
            if span > 0.0 { size[a] / span } else { 1.0 }
        });
        let settle = |p: [f32; 3]| [0, 1, 2].map(|a| target_lo[a] + (p[a] - lo[a]) * scale[a]);
        let mut mesh = OpenModelMesh {
            keep_orientation: true,
            ..OpenModelMesh::default()
        };
        for part in self.parts {
            let solid = part.solid.map(settle);
            let look = match part.look {
                Look::Canopy(c) => Look::Canopy(settled(c, settle, scale)),
                Look::FlatShaded(c) => Look::FlatShaded(settled(c, settle, scale)),
                other => other,
            };
            emit(&solid, part.rgb, look, &mut mesh);
        }
        mesh.lamps = lamps
            .into_iter()
            .map(|(at, index)| (settle(at), index))
            .collect();
        mesh
    }
}

/// `c` moved by `settle`, its radii by `scale`.
fn settled(c: Canopy, settle: impl Fn([f32; 3]) -> [f32; 3], scale: [f32; 3]) -> Canopy {
    Canopy {
        centre: settle(c.centre),
        radii: [0, 1, 2].map(|a| (c.radii[a] * scale[a]).max(1e-6)),
    }
}

/// Appends `solid`'s triangles to `mesh` in `rgb` with `look`.
fn emit(solid: &Solid, rgb: [u8; 3], look: Look, mesh: &mut OpenModelMesh) {
    let smooth = smooth_normals(solid);
    for (face, vertex_normals) in solid.faces.iter().zip(face_normals(solid, &smooth)) {
        let corners = solid.corners(*face);
        let flat = unit(facet(corners));
        let normals = match look {
            Look::Flat | Look::FlatShaded(_) => [flat; 3],
            Look::Smooth => vertex_normals,
            Look::Canopy(c) => {
                let mut n = [[0.0; 3]; 3];
                for (k, p) in corners.iter().enumerate() {
                    let own = vertex_normals.get(k).copied().unwrap_or(flat);
                    let dome =
                        unit([0, 1, 2].map(|a| (p[a] - c.centre[a]) / (c.radii[a] * c.radii[a])));
                    let lean = unit(
                        [0, 1, 2].map(|a| own[a] * (1.0 - CANOPY_LEAN) + dome[a] * CANOPY_LEAN),
                    );
                    if let Some(slot) = n.get_mut(k) {
                        *slot = if dot(lean, lean) > 0.0 { lean } else { own };
                    }
                }
                n
            }
        };
        let colours = match look {
            Look::Canopy(c) | Look::FlatShaded(c) => corners.map(|p| shaded(rgb, p, c)),
            Look::Flat | Look::Smooth => [rgb; 3],
        };
        emit_face(mesh, corners, 0, colours, normals);
    }
}

/// Appends one triangle with its paint and both of its corner-attribute arrays, so the three
/// arrays can never drift apart.
fn emit_face(
    mesh: &mut OpenModelMesh,
    corners: [[f32; 3]; 3],
    paint: u8,
    colours: [[u8; 3]; 3],
    normals: [[f32; 3]; 3],
) {
    mesh.triangles.push((corners, paint));
    mesh.corner_colours.push(colours);
    mesh.corner_normals.push(normals);
}

/// `rgb` at `p`, darker low in the canopy and towards its middle, never lighter.
fn shaded(rgb: [u8; 3], p: [f32; 3], c: Canopy) -> [u8; 3] {
    let up = ((p[1] - c.centre[1]) / c.radii[1]).clamp(-1.0, 1.0) * 0.5 + 0.5;
    let out = [0, 2]
        .map(|a| ((p[a] - c.centre[a]) / c.radii[a]).powi(2))
        .iter()
        .sum::<f32>()
        .sqrt()
        .min(1.0);
    let light = 1.0 - CANOPY_SHADOW * (1.0 - f32::midpoint(up, out));
    rgb.map(|v| to_u8(f32::from(v) * light))
}

/// `v` rounded into a byte.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 0..=255 first"
)]
fn to_u8(v: f32) -> u8 {
    v.clamp(0.0, 255.0).round() as u8
}

/// Each vertex's normal over the smooth faces sharing it, weighted by area; zero where none do.
fn smooth_normals(solid: &Solid) -> Vec<[f32; 3]> {
    let mut normals = vec![[0.0; 3]; solid.verts.len()];
    for face in solid.faces.iter().filter(|f| f.smooth) {
        let n = facet(solid.corners(*face));
        for &i in &face.v {
            if let Some(slot) = normals.get_mut(usize::try_from(i).unwrap_or(usize::MAX)) {
                for a in 0..3 {
                    slot[a] += n[a];
                }
            }
        }
    }
    normals.into_iter().map(unit).collect()
}

/// Each face's corner normals: the vertex's smooth normal on a smooth face, else the facet's.
fn face_normals<'a>(
    solid: &'a Solid,
    smooth: &'a [[f32; 3]],
) -> impl Iterator<Item = [[f32; 3]; 3]> + 'a {
    solid.faces.iter().map(move |face| {
        let flat = unit(facet(solid.corners(*face)));
        if face.smooth {
            face.v.map(|i| {
                smooth
                    .get(usize::try_from(i).unwrap_or(usize::MAX))
                    .copied()
                    .filter(|n| dot(*n, *n) > 0.0)
                    .unwrap_or(flat)
            })
        } else {
            [flat; 3]
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{BallTier, Face, ball, facing, unit};

    #[test]
    fn finish_fills_the_box_on_the_floor_with_unit_normals() {
        let mut m = Model::new();
        m.add(
            ball(BallTier::Ico).fit([0.0; 3], [1.0, 2.0, 3.0]),
            [90, 120, 40],
            Look::Smooth,
        );
        let mesh = m.finish([4.0, 5.0, 6.0]);
        let (lo, hi) = bounds(mesh.triangles.iter().flat_map(|(t, _)| t.iter().copied()));
        assert_eq!(lo, [-2.0, 0.0, -3.0], "least corner");
        assert_eq!(hi, [2.0, 5.0, 3.0], "greatest corner");
        assert!(mesh.keep_orientation, "built in its box's orientation");
        assert_eq!(
            mesh.corner_colours.len(),
            mesh.triangles.len(),
            "colours per triangle"
        );
        for n in mesh.corner_normals.iter().flatten() {
            assert!((dot(*n, *n) - 1.0).abs() < 1e-4, "unit normal {n:?}");
        }
    }

    #[test]
    fn a_canopy_only_darkens() {
        let c = Canopy {
            centre: [0.0; 3],
            radii: [1.0; 3],
        };
        for p in [
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 1.0],
        ] {
            let s = shaded([100, 150, 50], p, c);
            assert!(s[0] <= 100 && s[1] <= 150 && s[2] <= 50, "{p:?} -> {s:?}");
        }
        assert_eq!(
            shaded([100, 150, 50], [1.0, 1.0, 0.0], c),
            [100, 150, 50],
            "top outside is the colour"
        );
    }

    /// A lamp moves with the stretch and keeps its palette index.
    #[test]
    fn a_lamp_moves_with_the_stretch() {
        let size = [4.0, 5.0, 6.0];
        let mut m = Model::new();
        m.add(
            ball(BallTier::Ico).fit([-1.0, 0.0, -1.0], [1.0, 1.0, 1.0]),
            [90, 120, 40],
            Look::Smooth,
        );
        m.lamp([0.0, 1.0, 0.0], 218);
        let mesh = m.finish(size);
        let [(at, index)] = mesh.lamps.as_slice() else {
            panic!("one lamp, got {:?}", mesh.lamps);
        };
        for (got, want) in at.iter().zip([0.0, size[1], 0.0]) {
            assert!((*got - want).abs() < 1e-5, "{at:?}");
        }
        assert_eq!(*index, 218);
    }

    /// A mixed smooth and faceted solid keeps one colour and one normal per triangle, in the
    /// triangle's corner order, even though its flat fan skipped a collinear triangle.
    #[test]
    fn emission_keeps_each_corners_colour_and_normal_with_its_triangle() {
        let mut solid = Solid {
            verts: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0],
                [2.0, 0.0, 0.0],
                [3.0, 0.0, 0.0],
                [2.0, 1.0, 0.0],
            ],
            faces: vec![
                Face {
                    v: [0, 1, 2],
                    smooth: true,
                },
                Face {
                    v: [0, 1, 3],
                    smooth: true,
                },
                Face {
                    v: [4, 5, 6],
                    smooth: false,
                },
            ],
        };
        let flat = facing(
            &[
                [0.0, 0.0, 2.0],
                [1.0, 0.0, 2.0],
                [2.0, 0.0, 2.0],
                [2.0, 0.0, 3.0],
            ],
            [0.0, 1.0, 0.0],
        );
        assert_eq!(flat.tris(), 1, "the collinear triangle is skipped");
        solid.append(flat);

        let rgb = [60, 90, 30];
        let diagonal = unit([0.0, -1.0, 1.0]);
        let want_normals = [
            [diagonal, diagonal, [0.0, 0.0, 1.0]],
            [diagonal, diagonal, [0.0, -1.0, 0.0]],
            [[0.0, 0.0, 1.0]; 3],
            [[0.0, 1.0, 0.0]; 3],
        ];
        let mut smooth = OpenModelMesh::default();
        emit(&solid, rgb, Look::Smooth, &mut smooth);
        assert_eq!(smooth.triangles.len(), solid.faces.len());
        assert_eq!(smooth.corner_normals, want_normals.to_vec());
        assert_eq!(smooth.corner_colours, vec![[rgb; 3]; solid.faces.len()]);

        let canopy = Canopy {
            centre: [0.5, 0.5, 0.5],
            radii: [1.0, 1.0, 1.0],
        };
        let mut shaded_mesh = OpenModelMesh::default();
        emit(&solid, rgb, Look::Canopy(canopy), &mut shaded_mesh);
        assert_eq!(shaded_mesh.triangles.len(), solid.faces.len());
        assert_eq!(shaded_mesh.corner_colours.len(), solid.faces.len());
        assert_eq!(shaded_mesh.corner_normals.len(), solid.faces.len());
        for (i, (corners, _)) in shaded_mesh.triangles.iter().enumerate() {
            let want = corners.map(|p| shaded(rgb, p, canopy));
            assert_eq!(shaded_mesh.corner_colours[i], want, "triangle {i}");
        }
    }
}
