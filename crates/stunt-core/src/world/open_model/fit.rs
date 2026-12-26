//! Open-model meshes, and how they are fitted into a box and emitted.

use std::collections::HashMap;

use crate::contracts::shape::GouraudPolygon;
use crate::contracts::{
    EmissiveMaterial, JointTurn, MaterialTable, SodModelIr, VERTEX_FLAG_NO_OUTLINE, arena_index,
};
use crate::sod::snorm8;

use super::super::mesh::UP;
use super::super::open_model_paint::{Paint, shade_8_8};
use super::shape::{PropOpenModel, is_night_face, push_lamp, push_vertex};

/// A triangle mesh a prop draws as, in its own model space (`y` up), with one palette index per
/// triangle (`[I3]`); [`open_model_shape`](super::open_model_shape) turns and stretches it into the
/// prop's box.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OpenModelMesh {
    /// Triangles as three corners and a palette index.
    pub triangles: Vec<([[f32; 3]; 3], u8)>,
    /// Quarter turns about `+y` applied before fitting, on top of the turn that lines the
    /// mesh's longer horizontal axis up with the box's (none when it keeps its orientation).
    pub yaw_quarters: u8,
    /// Whether the mesh is built in its box's orientation, as a pack declaring
    /// `keep_orientation` builds its models, so fitting turns it by [`Self::yaw_quarters`]
    /// alone and never to line up its longer horizontal axis (ADR 0069).
    pub keep_orientation: bool,
    /// Runs of [`Self::triangles`] that turn with the angle bank, such as a rotor.
    pub joints: Vec<MeshJoint>,
    /// Triangles that also shade smoothly across their corners, as a lofted body does.
    pub smooth: Vec<SmoothTriangle>,
    /// Each triangle's corners in their own sRGB colour, in [`Self::triangles`]' order and corner
    /// order, for the modern look
    /// ([`SodVertex::true_colour`](crate::contracts::SodVertex::true_colour)); empty for none.
    pub corner_colours: Vec<[[u8; 3]; 3]>,
    /// Each triangle's corner normals in the mesh's space, in [`Self::triangles`]' order and
    /// corner order, that the modern look lights a corner colour by; empty to light by the facet.
    pub corner_normals: Vec<[[f32; 3]; 3]>,
    /// Always-lit lamps, each a point in the mesh's space and the palette index it glows in
    /// (usually one of [`LAMP_ENTRIES`](super::LAMP_ENTRIES)); each draws as an `OP_DOT` does.
    #[cfg_attr(feature = "serde", serde(default))]
    pub lamps: Vec<([f32; 3], u8)>,
    /// Whether this mesh is built in exact box metres around the local floor centre `[0, 0, 0]`,
    /// so placement turns it by `yaw_quarters` around `(0, 0)` and translates to the box's floor
    /// centre without stretching extents or auto-rotating by longest axis. An odd `yaw_quarters`
    /// swaps its local `x` and `z` extents.
    #[cfg_attr(feature = "serde", serde(default))]
    pub exact_bounds: bool,
    /// The materials [`Self::material_of`] names.
    #[cfg_attr(feature = "serde", serde(default))]
    pub materials: MaterialTable,
    /// Each triangle's slot in [`Self::materials`], in [`Self::triangles`]' order; a triangle past
    /// its end has none.
    #[cfg_attr(feature = "serde", serde(default))]
    pub material_of: Vec<u8>,
    /// How many triangles at the end of [`Self::triangles`] are decals: flat markings, each lying
    /// on a triangle before them, drawn in the ordered decal pass (`[I5]`). A joint may not hold
    /// both decals and the triangles before them.
    #[cfg_attr(feature = "serde", serde(default))]
    pub decals: usize,
    /// The triangles before the decals that a decal lies on, as indices into
    /// [`Self::triangles`], in ascending order; the classic look keeps a decal on these alone.
    #[cfg_attr(feature = "serde", serde(default))]
    pub under_decals: Vec<usize>,
}

/// A [`OpenModelMesh`] triangle drawn as a Gouraud polygon too, its corners lit by their own
/// normals on a palette ramp (`[I3]`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SmoothTriangle {
    /// The triangle, as an index into [`OpenModelMesh::triangles`].
    pub triangle: usize,
    /// Each corner's unit normal in the mesh's space, in the triangle's corner order.
    pub normals: [[f32; 3]; 3],
    /// The palette indices the ramp runs from, edge-on to the light, to facing it.
    pub ramp: [u8; 2],
}

/// A run of a [`OpenModelMesh`]'s triangles that turns about a pivot by an angle-bank word, as a
/// game shape's `ROT*` turns a joint ([`JointTurn`]).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MeshJoint {
    /// The joint's triangles, as a range of [`OpenModelMesh::triangles`].
    pub triangles: core::ops::Range<usize>,
    /// The point it turns about, in the mesh's space.
    pub pivot: [f32; 3],
    /// The unit axis it turns about in the mesh's space, which must be `±x`, `±y` or `±z`;
    /// right-handed as [`JointTurn::axis`] is.
    pub axis: [f32; 3],
    /// The bank operand whose word turns it.
    pub operand: u16,
}

/// What appending a mesh added: one [`JointTurn`] per moving part, and where its decals, which
/// follow the rest, start.
pub(super) struct Built {
    pub(super) turns: Vec<JointTurn>,
    /// The first vertex and the first index of the decals: the ends of `ir`'s lists when it
    /// has none.
    pub(super) decals: (u32, u32),
}

/// Turns `[x, y, z]` a quarter about `+y`, `+x` toward `-z`.
const fn quarter_turn([x, y, z]: [f32; 3]) -> [f32; 3] {
    [z, y, -x]
}

/// Bounds `(min, max)` of `points`.
pub(super) fn bounds(points: impl Iterator<Item = [f32; 3]>) -> ([f32; 3], [f32; 3]) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for q in points {
        for ((l, h), v) in lo.iter_mut().zip(hi.iter_mut()).zip(q) {
            *l = l.min(v);
            *h = h.max(v);
        }
    }
    (lo, hi)
}

/// Appends `mesh` turned so its longer horizontal axis runs along the box's unless it keeps its
/// orientation (then `yaw_quarters` more) and stretched on each axis to fill `p`'s box, so it keeps the measured
/// footprint. A glTF triangle's counter-clockwise front is reversed into the open-model shapes'
/// clockwise one, and its normal points out of that front.
pub(super) fn push_fitted_mesh(
    ir: &mut SodModelIr,
    p: &PropOpenModel,
    mesh: &OpenModelMesh,
    scenery_class: u8,
) -> Built {
    push_framed_mesh(ir, p, mesh, mesh, scenery_class)
}

/// Whether `frame`'s triangles before its decals are flat in `y` (a ground tile): a fit has no
/// height to stretch them by, so lamps and decals keep their height in metres above the box's
/// floor.
fn flat_in_y(frame: &OpenModelMesh) -> bool {
    let base = frame.triangles.len().saturating_sub(frame.decals);
    let ys = || {
        frame
            .triangles
            .iter()
            .take(base)
            .flat_map(|(t, _)| t.iter().map(|v| v[1]))
    };
    ys().fold(f32::NEG_INFINITY, f32::max) - ys().fold(f32::INFINITY, f32::min) <= 1e-6
}

/// How `frame` fits a box from `min` to `max`: the quarter turns applied, the offset `lo` such
/// that `(q - lo)` is the turned point relative to the box's floor corner, and the stretch on each
/// axis that fills the box. An `exact_bounds` frame keeps scale one and turns by `yaw_quarters`
/// alone about its local floor centre `[0, 0, 0]`, translating that centre to the box's floor
/// centre; an odd yaw swaps its horizontal extents in the box.
fn box_fit(frame: &OpenModelMesh, min: [f32; 3], max: [f32; 3]) -> (u8, [f32; 3], [f32; 3]) {
    if frame.exact_bounds {
        let turns = frame.yaw_quarters % 4;
        let centre = [min[0].midpoint(max[0]), min[1], min[2].midpoint(max[2])];
        let lo = [min[0] - centre[0], min[1] - centre[1], min[2] - centre[2]];
        return (turns, lo, [1.0; 3]);
    }
    let frame_corners = || frame.triangles.iter().flat_map(|(t, _)| t.iter().copied());
    let (lo, hi) = bounds(frame_corners());
    let mesh_long_x = hi[0] - lo[0] >= hi[2] - lo[2];
    let box_long_x = max[0] - min[0] >= max[2] - min[2];
    let auto_turn = !frame.keep_orientation && mesh_long_x != box_long_x;
    let turns = frame.yaw_quarters.wrapping_add(u8::from(auto_turn)) % 4;
    let turn = |mut q: [f32; 3]| {
        for _ in 0..turns {
            q = quarter_turn(q);
        }
        q
    };
    let (lo, hi) = bounds(frame_corners().map(turn));
    let scale = [0, 1, 2].map(|i| {
        let along = |v: [f32; 3]| v.get(i).copied().unwrap_or(0.0);
        (along(max) - along(min)) / (along(hi) - along(lo)).max(1e-6)
    });
    (turns, lo, scale)
}

/// `n` turned `turns` quarter turns about `+y` and stretched by the inverse of `scale`. A zero
/// `scale[1]` (a collapsed axis) leaves `y` unscaled so the result stays finite; a positive
/// scale, including on a flat prop, divides every axis.
fn scale_normal(n: [f32; 3], turns: u8, scale: [f32; 3]) -> [f32; 3] {
    let mut n = n;
    for _ in 0..turns % 4 {
        n = quarter_turn(n);
    }
    let [x, y, z] = n;
    let [sx, sy, sz] = scale;
    let y = if sy == 0.0 { y } else { y / sy };
    [x / sx, y, z / sz]
}

/// `n` scaled by [`scale_normal`] and normalised with the fused-multiply-add length that
/// [`OpenModelMesh::fitted`] has always used, so fitted compound and split outputs keep their
/// rounding.
fn fitted_normal(n: [f32; 3], turns: u8, scale: [f32; 3]) -> [f32; 3] {
    let n = scale_normal(n, turns, scale);
    let [x, y, z] = n;
    let length = z.mul_add(z, x.mul_add(x, y * y)).sqrt().max(1e-12);
    n.map(|v| v / length)
}

/// `n` scaled by [`scale_normal`] and normalised with the separate multiply-add length that
/// direct mesh emission has always used, so existing props keep their exact output.
fn emitted_normal(n: [f32; 3], turns: u8, scale: [f32; 3]) -> [f32; 3] {
    let n = scale_normal(n, turns, scale);
    let [x, y, z] = n;
    let length = (x * x + y * y + z * z).sqrt().max(1e-12);
    n.map(|v| v / length)
}

impl OpenModelMesh {
    /// The slot of triangle `index` in [`Self::materials`], 0 for none.
    #[must_use]
    pub fn material_slot(&self, index: usize) -> u8 {
        self.material_of.get(index).copied().unwrap_or(0)
    }

    /// Gives triangle `index` `material`; returns false, leaving it with none, when
    /// [`Self::materials`] is full.
    pub fn set_material(&mut self, index: usize, material: EmissiveMaterial) -> bool {
        let slot = self.materials.intern(material);
        if self.material_of.len() <= index {
            self.material_of.resize(index.saturating_add(1), 0);
        }
        if let Some(of) = self.material_of.get_mut(index) {
            *of = slot.unwrap_or(0);
        }
        slot.is_some()
    }

    /// The quarter turns [`Self::fitted`] applies to this mesh in the box from `min` to `max`.
    #[must_use]
    pub fn fit_turns(&self, min: [f32; 3], max: [f32; 3]) -> u8 {
        box_fit(self, min, max).0
    }

    /// This mesh placed in the box from `min` to `max` as a prop of that box draws it: turned so
    /// its longer horizontal axis lies along the box's unless it keeps its orientation (plus
    /// `yaw_quarters`), then stretched to fill it. An `exact_bounds` mesh is instead turned by
    /// `yaw_quarters` and translated from its local floor centre to the box's floor centre,
    /// without stretching extents. The result is a static snapshot in the box's world metres
    /// with `yaw_quarters` 0, `exact_bounds` false and no turning `joints`; a prop whose mesh
    /// fills that box draws it unchanged.
    #[must_use]
    pub fn fitted(&self, min: [f32; 3], max: [f32; 3]) -> Self {
        let (turns, lo, scale) = box_fit(self, min, max);
        let flat = flat_in_y(self);
        let turn = |mut q: [f32; 3]| {
            for _ in 0..turns {
                q = quarter_turn(q);
            }
            q
        };
        let place = |q: [f32; 3]| {
            let [tx, ty, tz] = turn(q);
            let ([lx, ly, lz], [sx, sy, sz], [mx, my, mz]) = (lo, scale, min);
            [
                (tx - lx).mul_add(sx, mx),
                (ty - ly).mul_add(sy, my),
                (tz - lz).mul_add(sz, mz),
            ]
        };
        // What a flat mesh stands off its floor keeps its height in metres.
        let kept = |q: [f32; 3]| {
            let [x, y, z] = place(q);
            let y = if flat { q[1] - lo[1] + min[1] } else { y };
            [x, y, z]
        };
        let first_decal = self.triangles.len().saturating_sub(self.decals);
        Self {
            triangles: self
                .triangles
                .iter()
                .enumerate()
                .map(|(i, (t, c))| {
                    let t = if i < first_decal {
                        t.map(place)
                    } else {
                        t.map(kept)
                    };
                    (t, *c)
                })
                .collect(),
            yaw_quarters: 0,
            keep_orientation: false,
            joints: Vec::new(),
            smooth: self
                .smooth
                .iter()
                .map(|s| SmoothTriangle {
                    normals: s.normals.map(|n| fitted_normal(n, turns, scale)),
                    ..*s
                })
                .collect(),
            corner_colours: self.corner_colours.clone(),
            corner_normals: self
                .corner_normals
                .iter()
                .map(|n| n.map(|n| fitted_normal(n, turns, scale)))
                .collect(),
            lamps: self
                .lamps
                .iter()
                .map(|&(at, index)| (kept(at), index))
                .collect(),
            exact_bounds: false,
            materials: self.materials.clone(),
            material_of: self.material_of.clone(),
            decals: self.decals,
            under_decals: self.under_decals.clone(),
        }
    }
}

/// [`push_fitted_mesh`] for `mesh` placed as `frame` is: `frame`'s bounds and yaw fit it into
/// `p`'s box, so `mesh` may reach past them.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "arena indices are u32 offsets into one model's vertex and index lists, far below u32::MAX"
)]
pub(super) fn push_framed_mesh(
    ir: &mut SodModelIr,
    p: &PropOpenModel,
    mesh: &OpenModelMesh,
    frame: &OpenModelMesh,
    scenery_class: u8,
) -> Built {
    let base = arena_index(ir.vertices.len());
    let (turns, lo, [sx, sy, sz]) = box_fit(frame, p.min, p.max);
    let flat = flat_in_y(frame);
    let turn = |mut q: [f32; 3]| {
        for _ in 0..turns {
            q = quarter_turn(q);
        }
        q
    };
    let place = |q: [f32; 3]| {
        let [x, y, z] = turn(q);
        [
            (x - lo[0]).mul_add(sx, p.min[0]),
            (y - lo[1]).mul_add(sy, p.min[1]),
            (z - lo[2]).mul_add(sz, p.min[2]),
        ]
    };
    // What a flat frame stands off its floor keeps its height in metres.
    let kept = |q: [f32; 3]| {
        let [x, y, z] = place(q);
        let y = if flat { q[1] - lo[1] + p.min[1] } else { y };
        [x, y, z]
    };
    let slots = ir.materials.absorb(&mesh.materials);
    let mut smooth = mesh.smooth.iter().peekable();
    let first_decal = mesh.triangles.len().saturating_sub(mesh.decals);
    let push_lamps = |ir: &mut SodModelIr| {
        for &(at, index) in &mesh.lamps {
            push_lamp(ir, kept(at), index, scenery_class);
        }
    };
    // Lamps go before the decals, so that they stay in the body's pass.
    let mut decals = None;
    let mut lamp_vertices = 0;
    for (index, (tri, colour)) in mesh.triangles.iter().enumerate() {
        if index == first_decal {
            let before = arena_index(ir.vertices.len());
            push_lamps(ir);
            lamp_vertices = arena_index(ir.vertices.len()) - before;
            decals = Some((
                arena_index(ir.vertices.len()),
                arena_index(ir.indices.len()),
            ));
        }
        let tie = u8::from(index >= first_decal || mesh.under_decals.binary_search(&index).is_ok());
        let [a, c, b] = if index < first_decal {
            tri.map(place)
        } else {
            tri.map(kept)
        };
        let normal = triangle_normal(a, c, b);
        let start = arena_index(ir.vertices.len());
        let slot = usize::from(mesh.material_slot(index));
        let flags = match mesh.materials.slots().nth(slot) {
            Some(material) if material.crisp => VERTEX_FLAG_NO_OUTLINE,
            _ => 0,
        };
        for position in [a, b, c] {
            push_vertex(ir, position, normal, *colour, flags, scenery_class);
        }
        // The corners went in reversed, as `[0, 2, 1]`.
        let pushed = ir.vertices.len().saturating_sub(3)..;
        if let Some(pushed) = ir.vertices.get_mut(pushed) {
            if let Some(&[r0, r1, r2]) = mesh.corner_colours.get(index)
                && !is_night_face(*colour)
            {
                for (v, [r, g, b]) in pushed.iter_mut().zip([r0, r2, r1]) {
                    v.true_colour = [r, g, b, 255];
                }
            }
            if let Some(&[n0, n1, n2]) = mesh.corner_normals.get(index) {
                for (v, n) in pushed.iter_mut().zip([n0, n2, n1]) {
                    let [x, y, z] = emitted_normal(n, turns, [sx, sy, sz]).map(snorm8);
                    v.smooth_normal = [x, y, z, 0];
                }
            }
            for v in pushed {
                v.decal_tie = tie;
                v.set_surface(slots.slot(mesh.material_slot(index)));
            }
        }
        let fan = arena_index(ir.indices.len());
        ir.indices.extend_from_slice(&[start, start + 1, start + 2]);
        let Some(s) = smooth.next_if(|s| s.triangle == index) else {
            continue;
        };
        let [na, nc, nb] = s.normals.map(|n| emitted_normal(n, turns, [sx, sy, sz]));
        let normals = vec![na, nb, nc];
        let paint = Paint {
            base: s.ramp[0],
            dim: 0,
            bright: s.ramp[1].saturating_sub(s.ramp[0]),
        };
        ir.gouraud.push(GouraudPolygon {
            corners: (start..start + 3).collect(),
            values: normals.iter().map(|&n| shade_8_8(n, paint)).collect(),
            normals,
            flat: None,
            indices: fan..fan + 3,
        });
    }
    let decals = decals.unwrap_or_else(|| {
        push_lamps(ir);
        (
            arena_index(ir.vertices.len()),
            arena_index(ir.indices.len()),
        )
    });
    // The stretch is positive on each axis, so an axis-aligned turn axis keeps its direction.
    let turns = mesh
        .joints
        .iter()
        .map(|joint| {
            // The lamps' vertices lie between the base triangles' and the decals'.
            let past_lamps = if joint.triangles.start >= first_decal {
                lamp_vertices
            } else {
                0
            };
            JointTurn {
                operand: joint.operand,
                pivot: place(joint.pivot),
                axis: turn(joint.axis),
                vertex_offset: base + 3 * arena_index(joint.triangles.start) + past_lamps,
                vertex_count: 3 * arena_index(joint.triangles.len()),
            }
        })
        .collect();
    Built { turns, decals }
}

/// The outward unit normal of the first three corners of `face`.
pub(super) fn face_normal(face: [[f32; 3]; 4]) -> [f32; 3] {
    triangle_normal(face[0], face[1], face[2])
}

/// The unit normal of triangle `a`-`b`-`c`, or `UP` when it has no area.
pub(super) fn triangle_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len > 0.0 {
        [n[0] / len, n[1] / len, n[2] / len]
    } else {
        UP
    }
}

/// What [`crease_normals`] knows of one triangle.
struct TriInfo {
    /// Each corner's weld id.
    ids: [usize; 3],
    /// The face's unit normal; `None` for a face with no area.
    facing: Option<[f32; 3]>,
    /// The angle at each corner; `None` where an edge there has no length.
    angles: [Option<f32>; 3],
}

/// Each triangle's corner normals in `mesh`'s space, for [`OpenModelMesh::corner_normals`]: the
/// angle-weighted mean of the faces meeting at that corner's position that lie within `crease_deg`
/// of this triangle's face, so an edge sharper than the crease stays hard. A triangle in
/// [`OpenModelMesh::smooth`] keeps its authored normals; one in a turning [`MeshJoint`] gets zero
/// normals, which light by the facet, as its corner normals would not turn with it.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::as_conversions,
    reason = "positions are a unit-box mesh's, far inside i64 once scaled by 1e4"
)]
pub(in crate::world) fn crease_normals(
    mesh: &OpenModelMesh,
    crease_deg: f32,
) -> Vec<[[f32; 3]; 3]> {
    let unit = |n: [f32; 3]| {
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        (len > 0.0).then(|| n.map(|v| v / len))
    };
    let count = mesh.triangles.len();
    let mut turning = vec![false; count];
    for joint in &mesh.joints {
        let end = joint.triangles.end.min(count);
        for t in turning
            .get_mut(joint.triangles.start..end)
            .into_iter()
            .flatten()
        {
            *t = true;
        }
    }
    let mut smooth: Vec<Option<[[f32; 3]; 3]>> = vec![None; count];
    for s in &mesh.smooth {
        if let Some(slot @ None) = smooth.get_mut(s.triangle) {
            *slot = Some(s.normals);
        }
    }
    // Corners weld by position rounded to 0.1 mm: each corner's weld id, and each weld's
    // triangles once each, in index order, which fixes the order the sums below add in.
    let mut welds: HashMap<[i64; 3], usize> = HashMap::with_capacity(count.saturating_mul(3));
    let mut at: Vec<Vec<usize>> = Vec::new();
    let mut infos: Vec<TriInfo> = Vec::with_capacity(count);
    for (index, (t, _)) in mesh.triangles.iter().enumerate() {
        let corner_ids = t.map(|q| {
            let next = at.len();
            let id = *welds
                .entry(q.map(|v| (v * 1e4).round() as i64))
                .or_insert(next);
            if id == next {
                at.push(Vec::new());
            }
            if let Some(list) = at.get_mut(id)
                && list.last() != Some(&index)
            {
                list.push(index);
            }
            id
        });
        let [a, b, c] = *t;
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let facing = unit([
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]);
        // Each corner's angle, so a face split into triangles counts the same at each of its
        // corners.
        let angles = [0, 1, 2].map(|k| {
            let [p, a, b] = match k {
                0 => [t[0], t[1], t[2]],
                1 => [t[1], t[2], t[0]],
                _ => [t[2], t[0], t[1]],
            };
            let u = unit([a[0] - p[0], a[1] - p[1], a[2] - p[2]])?;
            let v = unit([b[0] - p[0], b[1] - p[1], b[2] - p[2]])?;
            Some(
                (u[0] * v[0] + u[1] * v[1] + u[2] * v[2])
                    .clamp(-1.0, 1.0)
                    .acos(),
            )
        });
        infos.push(TriInfo {
            ids: corner_ids,
            facing,
            angles,
        });
    }
    let cos_crease = crease_deg.to_radians().cos();
    (0..count)
        .map(|index| {
            if let Some(Some(normals)) = smooth.get(index) {
                return *normals;
            }
            let Some(info) = infos.get(index) else {
                return [[0.0; 3]; 3];
            };
            let turns = turning.get(index).copied().unwrap_or(false);
            let Some(own) = info.facing.filter(|_| !turns) else {
                return [[0.0; 3]; 3];
            };
            info.ids.map(|weld| {
                let mut sum = [0.0f32; 3];
                for &other in at.get(weld).into_iter().flatten() {
                    if turning.get(other).copied().unwrap_or(true) {
                        continue;
                    }
                    let Some(near) = infos.get(other) else {
                        continue;
                    };
                    let Some(n) = near.facing else { continue };
                    if n[0] * own[0] + n[1] * own[1] + n[2] * own[2] < cos_crease {
                        continue;
                    }
                    // The angle at `other`'s first corner on this weld.
                    let angle = near
                        .ids
                        .iter()
                        .position(|&w| w == weld)
                        .and_then(|k| near.angles.get(k).copied().flatten());
                    let Some(angle) = angle else { continue };
                    for (s, v) in sum.iter_mut().zip(n) {
                        *s = v.mul_add(angle, *s);
                    }
                }
                unit(sum).unwrap_or(own)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::shape::{PropClass, open_model_shape};
    use super::super::test_helpers::*;
    use super::*;
    use crate::contracts::SodVertex;

    /// A mesh twice as long in `z` as in `x`, kept in its orientation or not.
    fn z_long(keep_orientation: bool) -> OpenModelMesh {
        OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 2.0]], 7)],
            keep_orientation,
            ..OpenModelMesh::default()
        }
    }

    /// `fit_turns` is the turns `fitted` applies: a `z`-long mesh turns a quarter in an `x`-long
    /// box, plus its `yaw_quarters`, and nothing when it keeps its orientation (#2511).
    #[test]
    fn fit_turns_matches_the_turns_fitted_applies() {
        let (min, max) = ([0.0; 3], [4.0, 1.0, 1.0]);
        assert_eq!(z_long(false).fit_turns(min, max), 1);
        assert_eq!(z_long(true).fit_turns(min, max), 0);
        let yawed = OpenModelMesh {
            yaw_quarters: 3,
            ..z_long(false)
        };
        assert_eq!(yawed.fit_turns(min, max), 0);
    }

    /// A square box turns a `z`-long mesh a quarter unless it keeps its orientation (D1, #2406).
    #[test]
    fn a_kept_orientation_mesh_is_not_turned_in_a_square_box() {
        let (min, max) = ([0.0; 3], [2.0, 1.0, 2.0]);
        assert_eq!(box_fit(&z_long(false), min, max).0, 1);
        assert_eq!(box_fit(&z_long(true), min, max).0, 0);
    }

    /// An `x`-long box turns a `z`-long mesh a quarter unless it keeps its orientation, which
    /// then stretches to fill it; only its own `yaw_quarters` turn it.
    #[test]
    fn a_kept_orientation_mesh_is_not_turned_in_a_crosswise_box() {
        let (min, max) = ([0.0; 3], [4.0, 1.0, 1.0]);
        assert_eq!(box_fit(&z_long(false), min, max).0, 1);
        let (turns, _, scale) = box_fit(&z_long(true), min, max);
        assert_eq!(turns, 0);
        assert!(
            (scale[0] - 4.0).abs() < 1e-6 && (scale[2] - 0.5).abs() < 1e-6,
            "{scale:?}"
        );
        let half = OpenModelMesh {
            yaw_quarters: 2,
            ..z_long(true)
        };
        assert_eq!(box_fit(&half, min, max).0, 2);
    }

    fn quad(mesh: &mut OpenModelMesh, q: [[f32; 3]; 4]) {
        mesh.triangles.push(([q[0], q[1], q[2]], 1));
        mesh.triangles.push(([q[0], q[2], q[3]], 1));
    }

    /// A cube's corners keep their own face's normal: its edges are sharper than the crease.
    #[test]
    fn crease_normals_keep_a_cube_hard() {
        let mut mesh = OpenModelMesh::default();
        let c = |x: f32, y: f32, z: f32| [x, y, z];
        quad(
            &mut mesh,
            [c(0., 1., 0.), c(0., 1., 1.), c(1., 1., 1.), c(1., 1., 0.)],
        );
        quad(
            &mut mesh,
            [c(0., 0., 0.), c(1., 0., 0.), c(1., 0., 1.), c(0., 0., 1.)],
        );
        quad(
            &mut mesh,
            [c(0., 0., 0.), c(0., 1., 0.), c(1., 1., 0.), c(1., 0., 0.)],
        );
        quad(
            &mut mesh,
            [c(0., 0., 1.), c(1., 0., 1.), c(1., 1., 1.), c(0., 1., 1.)],
        );
        quad(
            &mut mesh,
            [c(0., 0., 0.), c(0., 0., 1.), c(0., 1., 1.), c(0., 1., 0.)],
        );
        quad(
            &mut mesh,
            [c(1., 0., 0.), c(1., 1., 0.), c(1., 1., 1.), c(1., 0., 1.)],
        );
        let normals = crease_normals(&mesh, 40.0);
        assert_eq!(normals.len(), mesh.triangles.len());
        for ((t, _), corners) in mesh.triangles.iter().zip(&normals) {
            let face = triangle_normal(t[0], t[1], t[2]);
            for n in corners {
                for k in 0..3 {
                    assert!((n[k] - face[k]).abs() < 1e-5, "{n:?} vs {face:?}");
                }
            }
        }
    }

    /// A 12-sided cylinder's side corners lean radially, averaged with their neighbours.
    #[test]
    fn crease_normals_round_a_cylinder() {
        let mut mesh = OpenModelMesh::default();
        let at = |i: usize, y: f32| {
            let a = core::f32::consts::TAU * (i % 12) as f32 / 12.0;
            [a.cos(), y, a.sin()]
        };
        for i in 0..12 {
            quad(
                &mut mesh,
                [at(i, 0.0), at(i, 1.0), at(i + 1, 1.0), at(i + 1, 0.0)],
            );
        }
        for ((t, _), corners) in mesh.triangles.iter().zip(crease_normals(&mesh, 40.0)) {
            for (q, n) in t.iter().zip(corners) {
                let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                assert!((length - 1.0).abs() < 1e-4);
                assert!(n[1].abs() < 1e-4, "{n:?}");
                let radial = (n[0] * q[0] + n[2] * q[2]).abs();
                assert!(radial > 0.999, "{n:?} at {q:?}");
            }
        }
    }

    /// A lamp moves with the box the mesh is fitted into, and keeps its palette index.
    #[test]
    fn fitted_moves_a_lamp_with_the_box() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 1.0, 1.0]], 40)],
            keep_orientation: true,
            lamps: vec![([1.0, 1.0, 0.5], 218)],
            ..OpenModelMesh::default()
        };
        let fitted = mesh.fitted([10.0, 0.0, 10.0], [14.0, 2.0, 12.0]);
        let [(at, index)] = fitted.lamps.as_slice() else {
            panic!("one lamp, got {:?}", fitted.lamps);
        };
        for (got, want) in at.iter().zip([12.0, 2.0, 11.0]) {
            assert!((*got - want).abs() < 1e-5, "{at:?}");
        }
        assert_eq!(*index, 218);
    }

    /// A lamp on a mesh flat in `y` (a ground tile) keeps its height in metres when fitted, so it
    /// stands above the ground plane instead of being flattened onto it.
    #[test]
    fn a_flat_mesh_keeps_its_lamps_height_in_metres() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 1.0], [1.0, 0.0, 0.0]], 40)],
            keep_orientation: true,
            lamps: vec![([0.5, 0.3, 0.5], 219)],
            ..OpenModelMesh::default()
        };
        let fitted = mesh.fitted([0.0, 2.0, 0.0], [64.0, 2.0, 84.0]);
        let [([x, y, z], _)] = fitted.lamps.as_slice() else {
            panic!("one lamp, got {:?}", fitted.lamps);
        };
        assert!((y - 2.3).abs() < 1e-5, "{y}");
        assert!(
            (x - 32.0).abs() < 1e-4 && (z - 42.0).abs() < 1e-4,
            "{x} {z}"
        );
        let ir = open_model_shape(&PropOpenModel {
            mesh: Some(mesh),
            colour: None,
            id: 1,
            min: [0.0, 0.0, 0.0],
            max: [64.0, 0.0, 84.0],
            class: PropClass::Building,
            solid: false,
            pass_through: false,
            hide_inside: None,
            flat: true,
            sprite: false,
            dressing: None,
            scatter: None,
        });
        let top = ir
            .vertices
            .iter()
            .map(|v| v.position[1])
            .fold(f32::MIN, f32::max);
        assert!((top - 0.3).abs() < 1e-5, "{top}");
    }

    /// A decal on a flat mesh stands off it by the same metres when fitted, and leaves it flat,
    /// so its lamps keep their height.
    #[test]
    fn a_flat_mesh_keeps_its_decals_height_in_metres() {
        let floor = [[0.0, 0.0, 0.0], [1.0, 0.0, 1.0], [1.0, 0.0, 0.0]];
        let mesh = OpenModelMesh {
            triangles: vec![(floor, 40), (floor.map(|[x, _, z]| [x, 0.001, z]), 41)],
            decals: 1,
            under_decals: vec![0],
            keep_orientation: true,
            lamps: vec![([0.5, 0.3, 0.5], 219)],
            ..OpenModelMesh::default()
        };
        let (min, max) = ([0.0, 2.0, 0.0], [64.0, 2.0, 84.0]);
        let drawn = open_model_shape(&prop_with(mesh.clone(), min, max, true));
        let fitted = mesh.fitted(min, max);
        for (index, lift) in [(40, 0.0), (41, 0.001), (219, 0.3)] {
            let y = drawn
                .vertices
                .iter()
                .find(|v| v.palette_index == index)
                .map(|v| v.position[1])
                .expect("drawn");
            assert!((y - 2.0 - lift).abs() < 1e-5, "{index}: {y}");
        }
        assert!((fitted.triangles[1].0[0][1] - 2.001).abs() < 1e-5);
        assert!((fitted.lamps[0].0[1] - 2.3).abs() < 1e-5);
    }

    /// An asymmetric partial exact-bounds mesh keeps its local shape, translates its floor
    /// centre to a non-centred box's floor centre, and lands the same through both placement
    /// paths.
    #[test]
    fn exact_bounds_keeps_its_local_shape_at_the_box_floor_centre() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.2, 0.1, -0.4], [1.2, 0.1, -0.4], [0.2, 0.9, 0.6]], 40)],
            smooth: vec![SmoothTriangle {
                triangle: 0,
                normals: [[0.0, 1.0, 0.0]; 3],
                ramp: [1, 2],
            }],
            corner_colours: vec![[[10, 20, 30]; 3]],
            corner_normals: vec![[[0.0, 1.0, 0.0]; 3]],
            exact_bounds: true,
            ..OpenModelMesh::default()
        };
        let (min, max) = ([10.0, 4.0, -3.0], [14.0, 8.0, 1.0]);
        let expected = [[12.2, 4.1, -1.4], [13.2, 4.1, -1.4], [12.2, 4.9, -0.4]];
        let fitted = mesh.fitted(min, max);
        assert!(!fitted.exact_bounds);
        assert!(fitted.joints.is_empty());
        for (corner, want) in fitted.triangles[0].0.iter().zip(expected) {
            assert!(close3(*corner, want), "{corner:?} != {want:?}");
        }
        let shape = open_model_shape(&prop_with(mesh, min, max, false));
        for want in expected {
            assert!(
                shape.vertices.iter().any(|v| close3(v.position, want)),
                "missing {want:?} in {:?}",
                shape
                    .vertices
                    .iter()
                    .map(|v| v.position)
                    .collect::<Vec<_>>()
            );
        }
    }

    /// An odd exact-bounds yaw swaps the mesh's horizontal extents around its floor centre.
    #[test]
    fn exact_bounds_odd_yaw_swaps_horizontal_extents() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 2.0]], 7)],
            yaw_quarters: 1,
            exact_bounds: true,
            ..OpenModelMesh::default()
        };
        let fitted = mesh.fitted([-2.0, 1.0, -1.0], [2.0, 3.0, 1.0]);
        let expected = [[0.0, 1.0, 0.0], [0.0, 1.0, -1.0], [2.0, 2.0, 0.0]];
        for (corner, want) in fitted.triangles[0].0.iter().zip(expected) {
            assert!(close3(*corner, want), "{corner:?} != {want:?}");
        }
        let (lo, hi) = bounds(fitted.triangles.iter().flat_map(|(t, _)| t.iter().copied()));
        // Local width 1 and depth 2 became world width 2 and depth 1.
        assert!((hi[0] - lo[0] - 2.0).abs() < 1e-5, "{lo:?}..{hi:?}");
        assert!((hi[2] - lo[2] - 1.0).abs() < 1e-5, "{lo:?}..{hi:?}");
    }

    /// Both normalisers stay finite on a collapsed flat `y`, divide every axis on a positive `y`
    /// scale, and do not erase a valid small positive `x`/`z` scale.
    #[test]
    fn normalisers_handle_collapsed_y_and_small_positive_scales() {
        for use_fitted in [true, false] {
            let normalise = |n: [f32; 3], turns: u8, scale: [f32; 3]| {
                if use_fitted {
                    fitted_normal(n, turns, scale)
                } else {
                    emitted_normal(n, turns, scale)
                }
            };
            assert_eq!(
                normalise([0.0, 1.0, 0.0], 0, [1.0, 0.0, 1.0]),
                [0.0, 1.0, 0.0]
            );
            let tilted = normalise([0.0, 1.0, 1.0], 0, [1.0, 0.0, 1.0]);
            assert!(tilted.iter().all(|v| v.is_finite()), "{tilted:?}");
            assert!(
                (tilted[1] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6,
                "{tilted:?}"
            );
            let scaled = normalise([1.0, 1.0, 0.0], 0, [1.0, 0.5, 1.0]);
            let want = [1.0 / 5.0f32.sqrt(), 2.0 / 5.0f32.sqrt(), 0.0];
            assert!(close3(scaled, want), "{scaled:?}");
            let small = normalise([1.0, 1.0, 0.0], 0, [1e-8, 1.0, 1.0]);
            assert!(small.iter().all(|v| v.is_finite()), "{small:?}");
            assert!(small[0] > 0.999 && small[1].abs() < 1e-3, "{small:?}");
        }
    }

    /// `.fitted()` keeps its fused-multiply-add normal rounding and direct emission keeps its
    /// separate multiply-add rounding, on a vector where the two differ by one bit.
    #[test]
    fn normal_rounding_stays_with_its_caller() {
        let normal = [1.214_589_8, 0.941_142_6, 1.060_991_4];
        let fused = [0.650_464_4, 0.504_021_8, 0.568_205_95];
        let plain = [0.650_464_5, 0.504_021_9, 0.568_205_95];
        assert_eq!(fitted_normal(normal, 0, [1.0; 3]), fused);
        assert_eq!(emitted_normal(normal, 0, [1.0; 3]), plain);
        assert_ne!(fused, plain, "the fixture separates the two roundings");

        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]], 40)],
            corner_normals: vec![[normal; 3]],
            smooth: vec![SmoothTriangle {
                triangle: 0,
                normals: [normal; 3],
                ramp: [1, 2],
            }],
            keep_orientation: true,
            ..OpenModelMesh::default()
        };
        let (min, max) = ([0.0; 3], [1.0; 3]);
        let fitted = mesh.fitted(min, max);
        assert_eq!(fitted.corner_normals[0], [fused; 3]);
        assert_eq!(fitted.smooth[0].normals, [fused; 3]);
        let shape = open_model_shape(&prop_with(mesh, min, max, false));
        let gouraud = shape.gouraud.first().expect("a smooth polygon");
        assert_eq!(gouraud.normals, [plain; 3]);
    }

    /// A positive-height flat prop scales a tilted corner normal by the inverse of its Y scale
    /// through both `.fitted()` and `open_model_shape`, not only the first.
    #[test]
    fn a_flat_prop_stretches_tilted_normals_the_same_through_both_paths() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 2.0, 1.0]], 40)],
            corner_normals: vec![[[1.0, 1.0, 0.0]; 3]],
            smooth: vec![SmoothTriangle {
                triangle: 0,
                normals: [[1.0, 1.0, 0.0]; 3],
                ramp: [1, 2],
            }],
            ..OpenModelMesh::default()
        };
        let (min, max) = ([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
        let want = emitted_normal([1.0, 1.0, 0.0], 0, [1.0, 0.5, 1.0]);
        let fitted = mesh.fitted(min, max);
        let corner = fitted.corner_normals[0][0];
        assert!(close3(corner, want), "{corner:?} != {want:?}");
        let smooth = fitted.smooth[0].normals[0];
        assert!(close3(smooth, want), "{smooth:?} != {want:?}");
        let shape = open_model_shape(&prop_with(mesh, min, max, true));
        let v = shape.vertices.first().expect("a vertex");
        let packed = want.map(snorm8);
        assert_eq!(v.smooth_normal, [packed[0], packed[1], packed[2], 0]);
        let gouraud = shape.gouraud.first().expect("a smooth polygon");
        assert!(
            gouraud.normals.iter().all(|&n| close3(n, want)),
            "{:?} != {want:?}",
            gouraud.normals
        );
    }

    /// Flat meshes with authored corner normals stay finite when fitted or shaped, even when
    /// the box has no height to scale.
    #[test]
    fn flat_meshes_keep_finite_corner_normals() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 1.0], [1.0, 0.0, 0.0]], 40)],
            corner_normals: vec![[[0.0, 1.0, 0.0]; 3]],
            ..OpenModelMesh::default()
        };
        let fitted = mesh.fitted([0.0, 0.0, 0.0], [4.0, 0.0, 3.0]);
        for n in fitted.corner_normals.iter().flatten() {
            assert!(n.iter().all(|v| v.is_finite()), "{n:?}");
            assert!((n[1] - 1.0).abs() < 1e-4, "{n:?}");
        }
        let shape = open_model_shape(&prop_with(mesh, [0.0, 0.0, 0.0], [4.0, 0.0, 3.0], true));
        for v in &shape.vertices {
            assert_ne!(v.smooth_normal, [0; 4], "{:?}", v.position);
            let n = v.smooth_normal.map(|c| f32::from(c) / 127.0);
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((len - 1.0).abs() < 0.02, "{n:?}");
        }
    }

    /// A jointed exact-bounds mesh places rigidly and a jointed mesh in a uniformly scaled box
    /// scales uniformly; posing turns the joint about its placed pivot and rotates both normals.
    #[test]
    fn jointed_meshes_place_rigidly_and_at_uniform_scale() {
        let mesh = |exact_bounds: bool| OpenModelMesh {
            triangles: vec![
                ([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], 40),
                ([[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0]], 40),
                ([[0.5, 0.5, 0.0], [1.0, 0.5, 0.0], [0.5, 1.0, 0.0]], 40),
            ],
            joints: vec![MeshJoint {
                triangles: 2..3,
                pivot: [0.5, 0.5, 0.0],
                axis: [0.0, 0.0, 1.0],
                operand: 0x14,
            }],
            corner_normals: vec![[[1.0, 0.0, 0.0]; 3]; 3],
            exact_bounds,
            keep_orientation: true,
            ..OpenModelMesh::default()
        };
        let check = |p: PropOpenModel, want_pivot: [f32; 3], want_radius: f32| {
            let ir = open_model_shape(&p);
            let turns: Vec<_> = ir.joint_turns().copied().collect();
            let [turn] = turns.as_slice() else {
                panic!("one turn, got {turns:?}");
            };
            assert!(close3(turn.pivot, want_pivot), "{:?}", turn.pivot);
            let start = turn.vertex_offset as usize;
            let end = start + turn.vertex_count as usize;
            let before: Vec<_> = ir
                .vertices
                .get(start..end)
                .expect("joint vertices")
                .to_vec();
            let radius = |v: &SodVertex| {
                let d = [0, 1, 2].map(|i| v.position[i] - turn.pivot[i]);
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
            };
            assert!(
                before
                    .iter()
                    .any(|v| (radius(v) - want_radius).abs() < 1e-4),
                "joint radius {:?}",
                before.iter().map(radius).collect::<Vec<_>>()
            );
            let posed =
                crate::sod::pose_joints(&ir, crate::sod::AngleBank::REST.with(0x14, 0x4000))
                    .expect("posed");
            for (a, b) in before.iter().zip(&posed.vertices[start..end]) {
                assert!((radius(a) - radius(b)).abs() < 1e-4, "rigid radius");
                let n = a.smooth_normal.map(|c| f32::from(c) / 127.0);
                let m = b.smooth_normal.map(|c| f32::from(c) / 127.0);
                assert!(n[0] > 0.99 && m[1] > 0.99, "{n:?} -> {m:?}");
            }
            assert!(
                before
                    .iter()
                    .zip(&posed.vertices[start..end])
                    .any(|(a, b)| !close3(a.position, b.position)),
                "the joint turned"
            );
        };
        check(
            prop_with(mesh(true), [10.0, 4.0, -3.0], [14.0, 8.0, 1.0], false),
            [12.5, 4.5, -1.0],
            0.5,
        );
        check(
            prop_with(mesh(false), [10.0, 4.0, -3.0], [12.0, 6.0, -1.0], false),
            [11.0, 5.0, -3.0],
            1.0,
        );
    }

    /// A mesh's materials survive JSON, and a mesh saved before they existed loads with none.
    #[cfg(feature = "serde")]
    #[test]
    fn materials_roundtrip_and_default_to_none() {
        let mesh = half_lit(
            7,
            EmissiveMaterial {
                activation: crate::contracts::Activation::Always,
                window: crate::contracts::WindowMode::Glass,
                ..EmissiveMaterial::night([1, 2, 3])
            },
        );
        let json = serde_json::to_string(&mesh).expect("serialize");
        let back: OpenModelMesh = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, mesh);
        let mut value = serde_json::to_value(&mesh).expect("to value");
        let fields = value.as_object_mut().expect("object");
        fields.remove("materials").expect("written");
        fields.remove("material_of").expect("written");
        let legacy: OpenModelMesh = serde_json::from_value(value).expect("legacy loads");
        assert!(legacy.materials.is_empty());
        assert_eq!([0, 1].map(|i| legacy.material_slot(i)), [0, 0]);
    }

    /// A mesh's lamps survive JSON, and a mesh saved before they existed loads with none.
    #[cfg(feature = "serde")]
    #[test]
    fn lamps_roundtrip_and_default_to_none() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]], 7)],
            lamps: vec![([1.0, 2.0, 3.0], 218)],
            ..OpenModelMesh::default()
        };
        let json = serde_json::to_string(&mesh).expect("serialize");
        let back: OpenModelMesh = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, mesh);
        let mut value = serde_json::to_value(&mesh).expect("to value");
        value.as_object_mut().expect("object").remove("lamps");
        let legacy: OpenModelMesh = serde_json::from_value(value).expect("legacy loads");
        assert!(legacy.lamps.is_empty(), "no lamps key, no lamps");
    }

    /// `exact_bounds` round-trips through JSON, and a mesh saved before the field existed loads
    /// with it false.
    #[cfg(feature = "serde")]
    #[test]
    fn exact_bounds_roundtrips_and_defaults_to_false() {
        let mesh = OpenModelMesh {
            triangles: vec![([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]], 7)],
            exact_bounds: true,
            ..OpenModelMesh::default()
        };
        let json = serde_json::to_string(&mesh).expect("serialize");
        let back: OpenModelMesh = serde_json::from_str(&json).expect("deserialize");
        assert!(back.exact_bounds);
        assert_eq!(back, mesh);
        let mut value = serde_json::to_value(&mesh).expect("to value");
        value
            .as_object_mut()
            .expect("object")
            .remove("exact_bounds");
        let legacy: OpenModelMesh = serde_json::from_value(value).expect("legacy loads");
        assert!(!legacy.exact_bounds);
    }

    /// Fitting a mesh into a box keeps which of its triangles are decals and what lies under
    /// them.
    #[test]
    fn fitted_keeps_a_meshs_decals() {
        let fitted = decalled_mesh().fitted([0.0; 3], [6.0, 2.0, 2.0]);
        assert_eq!(fitted.decals, 4);
        assert_eq!(fitted.under_decals, [0, 1, 2, 3]);
    }
}
