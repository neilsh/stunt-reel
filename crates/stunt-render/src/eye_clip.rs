//! The CPU cut at the eye: the parity look cuts what reaches behind it before it snaps
//! vertices to `PLAYONE`'s pixels (`research/parity/drawing/truncated-vertices.md` section 2,
//! `docs/adr/0063-the-ground-is-cut-at-the-eye-plane-before-it-is-snapped.md`). The world's
//! lists are cut as they stream (`crate::world_stream`), an actor's shape by [`cut_actor`].

use std::collections::HashMap;

use glam::{DMat3, DVec3, Mat4, Vec3};

use stunt_core::contracts::{NodeKind, SodVertex, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE, arena_index};

use crate::back_face;
use crate::camera::MIN_CLOSE_NEAR_CLIP;
use crate::gouraud::Walked;

/// The planes the parity look cuts the world's lists and close actors at on the CPU before the
/// shader snaps their vertices to their pixels: the GPU's own near plane, `w = near` in clip
/// space, and `PLAYONE`'s four side planes.
///
/// The GPU would clip a snapped vertex's edge to a vertex behind the eye: a far vertex's
/// sub-pixel snap is metres sideways, which turns the near part of the edge by many rows
/// (`research/parity/drawing/truncated-vertices.md` section 2). Cut first, the snap moves only vertices
/// in front of the eye, by under a pixel. The side planes keep most crossings off the eye:
/// crossings on the near plane, a tenth of a metre ahead, drew a ragged edge on `intro` 2432
/// (`research/parity/drawing/truncated-vertices.md` section 2; the mechanism is inferred), and one on a
/// side plane lies off the view, where `PLAYONE`'s own do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct EyeClip {
    /// The eye, in the coordinates of the points tested.
    pub eye: [f64; 3],
    /// The projection's `w` row over eye-relative coordinates (`rotation_proj`'s fourth row).
    pub w_row: [f64; 4],
    /// The near plane's `w` (`CameraController::near_clip`).
    pub near: f64,
    /// The projection's `x` row over eye-relative coordinates (`rotation_proj`'s first row).
    pub x_row: [f64; 4],
    /// The projection's `y` row over eye-relative coordinates (`rotation_proj`'s second row).
    pub y_row: [f64; 4],
    /// Where the side planes lie, as `x / w` and `y / w` ([`SIDE_PIXELS`] from the centre).
    pub side: [f64; 2],
}

/// How far `PLAYONE`'s side planes, `x' = ±z'` and `y' = ±z'`, lie from the projection
/// centre in pixels: its projector draws a view point at `x' · 256 / z'`
/// (`research/playone-exe/sod-vm-spans.md#the-clip-volume-has-no-near-plane`).
pub(crate) const SIDE_PIXELS: f64 = 256.0;

/// How many planes [`EyeClip::sides`] gives.
pub(crate) const PLANES: usize = 5;

impl EyeClip {
    /// The planes of a camera whose `rotation_proj` takes eye-relative coordinates to clip
    /// space, testing points relative to `eye`, with its near plane at `near` and half a page
    /// pixel `line_half_ndc` in NDC.
    pub(crate) fn new(
        eye: [f64; 3],
        rotation_proj: &Mat4,
        near: f32,
        line_half_ndc: [f32; 2],
    ) -> Self {
        let row = |at| rotation_proj.row(at).to_array().map(f64::from);
        Self {
            eye,
            w_row: row(3),
            near: f64::from(near),
            x_row: row(0),
            y_row: row(1),
            side: line_half_ndc.map(|half| f64::from(half) * 2.0 * SIDE_PIXELS),
        }
    }

    /// The clip coordinate `row` gives world point `position`.
    fn row(&self, row: [f64; 4], position: [f32; 3]) -> f64 {
        let [a, b, c, d] = row;
        let [x, y, z] = position.map(f64::from);
        a * (x - self.eye[0]) + b * (y - self.eye[1]) + c * (z - self.eye[2]) + d
    }

    /// Where world point `position` lies against each plane the cut takes, inside at 0 or
    /// above: first the eye plane, `w = near`, then `PLAYONE`'s four side planes (`side`).
    pub(crate) fn sides(&self, position: [f32; 3]) -> [f64; PLANES] {
        let w = self.row(self.w_row, position);
        let x = self.row(self.x_row, position);
        let y = self.row(self.y_row, position);
        let [gx, gy] = self.side;
        [
            w - self.near,
            gx * w - x,
            gx * w + x,
            gy * w - y,
            gy * w + y,
        ]
    }

    /// Whether world point `position` lies inside every plane [`Self::sides`] gives.
    pub(crate) fn inside(&self, position: [f32; 3]) -> bool {
        self.sides(position).iter().all(|&d| d >= 0.0)
    }

    /// Whether a triangle or edge with vertex `v` may be cut: not a screen-space line corner
    /// or disc, whose vertices place one another.
    #[must_use]
    pub(crate) fn cuts(v: &SodVertex) -> bool {
        v.flags & (VERTEX_FLAG_LINE | VERTEX_FLAG_DISC) == 0
    }
}

/// Vertices a triangle can be cut over.
pub(crate) trait Cutting {
    /// Which side of `clip`'s plane `plane` ([`EyeClip::sides`]) vertex `at` lies on: inside at
    /// 0 or above.
    fn side(&self, clip: &EyeClip, plane: usize, at: u32) -> f64;

    /// The vertex where the segment between `a` and `b` (each a vertex and its
    /// [`EyeClip::sides`] value for `plane`), one on each side of that plane, crosses it.
    fn crossing(&mut self, plane: usize, a: (u32, f64), b: (u32, f64)) -> u32;
}

/// The polygon of the triangle `corners` inside every one of `clip`'s planes (Sutherland-Hodgman
/// against each in turn): each corner inside and each crossing, in winding order, so a fan from
/// the first keeps the winding.
pub(crate) fn cut_triangle(
    cutting: &mut impl Cutting,
    clip: &EyeClip,
    corners: [u32; 3],
) -> Vec<u32> {
    let mut polygon = corners.to_vec();
    for plane in 0..PLANES {
        let mut next = Vec::with_capacity(polygon.len().saturating_add(1));
        for (at, &p) in polygon.iter().enumerate() {
            // at < polygon.len(), so at + 1 is at most the length.
            let q = polygon
                .get(at + 1)
                .or_else(|| polygon.first())
                .copied()
                .unwrap_or(p);
            let (dp, dq) = (cutting.side(clip, plane, p), cutting.side(clip, plane, q));
            if dp >= 0.0 {
                next.push(p);
            }
            if (dp >= 0.0) != (dq >= 0.0) {
                next.push(cutting.crossing(plane, (p, dp), (q, dq)));
            }
        }
        polygon = next;
    }
    polygon
}

/// The point `s` of the way from `front` to `behind`.
pub(crate) fn between(front: [f32; 3], behind: [f32; 3], s: f64) -> [f32; 3] {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a world or model position is an f32"
    )]
    let lerp = |p: f32, q: f32| (f64::from(p) + s * (f64::from(q) - f64::from(p))) as f32;
    let ([px, py, pz], [qx, qy, qz]) = (front, behind);
    [lerp(px, qx), lerp(py, qy), lerp(pz, qz)]
}

/// One actor's walked shape being cut; `matrix` takes its vertices to `clip`'s coordinates.
struct ActorCut<'a> {
    walked: &'a mut Walked,
    matrix: Mat4,
    /// The planes each vertex was cut on, one bit each.
    on: Vec<u8>,
    crossings: HashMap<(u32, u32, usize), u32>,
}

impl ActorCut<'_> {
    /// The vertex `at`'s position in `clip`'s coordinates.
    fn placed(&self, at: u32) -> Option<[f32; 3]> {
        let v = self.walked.ir.vertices.get(at as usize)?;
        Some(
            self.matrix
                .transform_point3(Vec3::from_array(v.position))
                .to_array(),
        )
    }

    /// Whether the triangle `corners` is flat-coloured, with no line corner, disc or Gouraud
    /// corner (which the GPU clips).
    fn flat(&self, corners: [u32; 3]) -> bool {
        let [Some(a), Some(b), Some(c)] =
            corners.map(|at| self.walked.ir.vertices.get(at as usize))
        else {
            return false;
        };
        let unwalked = |at: u32| self.walked.word.get(at as usize).is_none_or(|&w| w == 0);
        [a, b, c].into_iter().all(EyeClip::cuts)
            && corners.into_iter().all(unwalked)
            && a.palette_index == b.palette_index
            && a.palette_index == c.palette_index
    }

    /// Whether the triangle `corners` is cut: flat, with a corner outside a plane.
    fn cuts(&self, clip: &EyeClip, corners: [u32; 3]) -> bool {
        self.flat(corners)
            && !corners
                .into_iter()
                .all(|at| self.placed(at).is_some_and(|p| clip.inside(p)))
    }

    /// The triangles `PLAYONE` fills beside its cut of the polygon `triangles` where that faces
    /// away (`crate::back_face::back_fill`), facing the eye, on new vertices marked as lying on a cut;
    /// empty for any other polygon, and for one that is not a flat fan.
    fn back_face(&mut self, clip: &EyeClip, triangles: &[[u32; 3]]) -> Vec<u32> {
        if !triangles.iter().all(|&t| self.flat(t))
            || !triangles.iter().any(|&t| self.cuts(clip, t))
        {
            return Vec::new();
        }
        let Some(ring) = ring(triangles) else {
            return Vec::new();
        };
        // The view as `back_face` has it: the side planes at `|x|, |y| = depth`, y down.
        let [across, down] = clip.side;
        let view: Option<Vec<[f64; 3]>> = ring
            .iter()
            .map(|&at| {
                let p = self.placed(at)?;
                Some([
                    clip.row(clip.x_row, p) / across,
                    -clip.row(clip.y_row, p) / down,
                    clip.row(clip.w_row, p),
                ])
            })
            .collect();
        let Some(fill) = view.and_then(|ring| back_face::back_fill(&ring, -1.0 / down)) else {
            return Vec::new();
        };
        let rows = [clip.x_row, clip.y_row, clip.w_row];
        let [r0, r1, r2] = rows.map(|[a, b, c, _]| DVec3::new(a, b, c));
        let linear = DMat3::from_cols(r0, r1, r2).transpose().inverse();
        let offset = DVec3::from_array(rows.map(|[.., d]| d));
        let to_model = self.matrix.inverse();
        let Some(&like) = ring
            .first()
            .and_then(|&at| self.walked.ir.vertices.get(at as usize))
        else {
            return Vec::new();
        };
        let mut made = Vec::with_capacity(fill.quads.len() * 6);
        for quad in fill.quads {
            let at = quad.map(|[x, y]| {
                let target = DVec3::new(x * across, -y * down, 1.0) * fill.depth;
                let p = linear * (target - offset) + DVec3::from_array(clip.eye);
                let vertices = &mut self.walked.ir.vertices;
                let at = arena_index(vertices.len());
                vertices.push(SodVertex {
                    position: to_model.transform_point3(p.as_vec3()).to_array(),
                    ..like
                });
                self.on.resize(at as usize, 0);
                self.on.push(u8::MAX);
                at
            });
            let [a, b, c, d] = at;
            made.extend([a, b, c, a, c, d]);
        }
        made
    }
}

/// Whether the triangle `next` carries on the fan `last` is of.
fn fans(last: [u32; 3], next: [u32; 3]) -> bool {
    next[0] == last[0] && next[1] == last[2]
}

/// The corners of the polygon `triangles` fan from, in order; `None` when they are not one fan.
fn ring(triangles: &[[u32; 3]]) -> Option<Vec<u32>> {
    let (&first, rest) = triangles.split_first()?;
    let mut ring = first.to_vec();
    let mut last = first;
    for &next in rest {
        if !fans(last, next) {
            return None;
        }
        ring.push(next[2]);
        last = next;
    }
    Some(ring)
}

impl Cutting for ActorCut<'_> {
    fn side(&self, clip: &EyeClip, plane: usize, at: u32) -> f64 {
        self.placed(at)
            .and_then(|p| clip.sides(p).get(plane).copied())
            .unwrap_or(0.0)
    }

    /// Appended the first time its segment is asked for, from either end: a copy of the end
    /// inside the plane but for its position, shared by every triangle that cuts that segment.
    fn crossing(&mut self, plane: usize, a: (u32, f64), b: (u32, f64)) -> u32 {
        let ((inside, d_in), (outside, d_out)) = if a.1 >= 0.0 { (a, b) } else { (b, a) };
        if let Some(&at) = self.crossings.get(&(inside, outside, plane)) {
            return at;
        }
        let vertices = &mut self.walked.ir.vertices;
        let (Some(&front), Some(&behind)) = (
            vertices.get(inside as usize),
            vertices.get(outside as usize),
        ) else {
            return inside;
        };
        let at = arena_index(vertices.len());
        let position = between(front.position, behind.position, d_in / (d_in - d_out));
        vertices.push(SodVertex { position, ..front });
        let on = |v: u32| self.on.get(v as usize).copied().unwrap_or(0);
        let planes = (on(inside) & on(outside)) | (1 << plane);
        self.on.resize(at as usize, 0);
        self.on.push(planes);
        self.crossings.insert((inside, outside, plane), at);
        at
    }
}

/// Cuts `walked`, an actor's walked shape that `matrix` takes to `clip`'s coordinates, at
/// `clip`'s planes, once any of its vertices lies behind the eye plane; `None`, leaving it as
/// it was, when none does.
///
/// Each flat triangle with a corner outside a plane is cut as the world's are, in its place in
/// the paint order and its mesh node; one wholly outside is left as one degenerate triangle, so
/// that no node or place of the order empties. Gouraud polygons, lines and discs are left to
/// the GPU. A crossing on a list-ranked vertex keeps its rank sphere.
///
/// A back face that leaves the view by one side and returns by another also gets the triangles
/// `PLAYONE` fills of it, at its own place (`crate::back_face`).
///
/// Returns the planes each vertex was cut on, one bit each: an edge whose ends share a bit is
/// the cut's own, which no outline follows. A back face's added vertices have every bit set.
pub(crate) fn cut_actor(walked: &mut Walked, clip: &EyeClip, matrix: Mat4) -> Option<Vec<u8>> {
    let mut cut = ActorCut {
        walked,
        matrix,
        on: Vec::new(),
        crossings: HashMap::new(),
    };
    let before = arena_index(cut.walked.ir.vertices.len());
    // The first plane is the eye's.
    if (0..before).all(|at| cut.side(clip, 0, at) >= 0.0) {
        return None;
    }
    let old = std::mem::take(&mut cut.walked.ir.indices);
    let old_places = cut.walked.ir.paint.as_ref().map(|p| p.places.clone());
    let mut indices = Vec::with_capacity(old.len());
    let mut places = Vec::new();
    // Where each old triangle's replacement starts, then where the last one ends.
    let mut starts = Vec::with_capacity(old.len() / 3 + 1);
    let triangles = old.as_chunks::<3>().0;
    // A polygon is the triangles of one list place, or without places one run of a fan.
    let ends_at = |t: usize| {
        let Some((&this, &next)) = triangles.get(t).zip(triangles.get(t + 1)) else {
            return true;
        };
        match &old_places {
            Some(places) => places.get(t) != places.get(t + 1),
            None => !fans(this, next),
        }
    };
    let mut first = 0;
    for (t, &corners) in triangles.iter().enumerate() {
        starts.push(arena_index(indices.len()));
        let from = indices.len();
        if cut.cuts(clip, corners) {
            let polygon = cut_triangle(&mut cut, clip, corners);
            if let [first, rest @ ..] = polygon.as_slice() {
                for pair in rest.windows(2) {
                    if let &[b, c] = pair {
                        indices.extend([*first, b, c]);
                    }
                }
            }
            if indices.len() == from {
                indices.extend([corners[0]; 3]);
            }
        } else {
            indices.extend(corners);
        }
        if ends_at(t) {
            let polygon = triangles.get(first..=t).unwrap_or_default();
            indices.extend(cut.back_face(clip, polygon));
            first = t + 1;
        }
        if let Some(&place) = old_places.as_ref().and_then(|p| p.get(t)) {
            places.extend(std::iter::repeat_n(place, (indices.len() - from) / 3));
        }
    }
    starts.push(arena_index(indices.len()));
    let moved = |index: u32| starts.get(index as usize / 3).copied().unwrap_or(index);
    let ir = &mut cut.walked.ir;
    ir.indices = indices;
    for node in &mut ir.nodes {
        if let NodeKind::Mesh {
            index_offset,
            index_count,
            ..
        } = &mut node.kind
        {
            let end = moved(index_offset.saturating_add(*index_count));
            *index_offset = moved(*index_offset);
            *index_count = end.saturating_sub(*index_offset);
        }
    }
    if let Some(paint) = &mut ir.paint {
        paint.places = places;
    }
    // A ranked shape's one sphere covers all its vertices, the crossings now among them.
    let after = arena_index(ir.vertices.len());
    for sphere in &mut ir.rank_spheres {
        if sphere.vertices.end == before {
            sphere.vertices.end = after;
        }
    }
    cut.on.resize(after as usize, 0);
    Some(cut.on)
}

/// Share of a close vertex's depth kept as the frame's near plane, so the plane sits just in
/// front of the vertex rather than touching it.
const CLOSE_NEAR_MARGIN: f64 = 0.9;

/// The smallest `w` in `(0, clip.near)` over the parts of the triangles of `vertices` and
/// `indices` that lie inside `clip`'s four side planes, once `matrix` takes them to `clip`'s
/// coordinates; `None` when no part is that close. A triangle may cover the view with every
/// corner outside it, so each is cut at the side planes first.
pub(crate) fn closest_inside_near(
    clip: &EyeClip,
    matrix: Mat4,
    vertices: &[SodVertex],
    indices: &[u32],
) -> Option<f64> {
    let sides = |at: u32| {
        let v = vertices.get(at as usize)?;
        let p = matrix.transform_point3(Vec3::from_array(v.position));
        Some(clip.sides(p.to_array()))
    };
    let mut best: Option<f64> = None;
    for &corners in indices.as_chunks::<3>().0 {
        let [Some(a), Some(b), Some(c)] = corners.map(sides) else {
            continue;
        };
        // Only a triangle with a corner nearer than the plane has a part nearer than it.
        if [a, b, c].iter().all(|s| s[0] >= 0.0) {
            continue;
        }
        let mut polygon = vec![a, b, c];
        for plane in 1..PLANES {
            polygon = inside_of(&polygon, plane);
        }
        for s in polygon {
            let w = s[0] + clip.near;
            if w > 0.0 && w < clip.near {
                best = Some(best.map_or(w, |b| b.min(w)));
            }
        }
    }
    best
}

/// The part of `polygon`, its corners as [`EyeClip::sides`] gives them, inside plane `plane`.
fn inside_of(polygon: &[[f64; PLANES]], plane: usize) -> Vec<[f64; PLANES]> {
    let mut kept = Vec::with_capacity(polygon.len() + 1);
    let next = polygon.iter().cycle().skip(1);
    for (a, b) in polygon.iter().zip(next) {
        let d_a = a.get(plane).copied().unwrap_or(0.0);
        let d_b = b.get(plane).copied().unwrap_or(0.0);
        if d_a >= 0.0 {
            kept.push(*a);
        }
        if (d_a >= 0.0) != (d_b >= 0.0) {
            // Every side is linear over the segment.
            let t = d_a / (d_a - d_b);
            let mut crossing = *a;
            for (at, to) in crossing.iter_mut().zip(b) {
                *at += (to - *at) * t;
            }
            kept.push(crossing);
        }
    }
    kept
}

/// The near plane for a frame whose closest actor part in view is at `closest_w`:
/// `base_near` when there is none, else `closest_w` with margin, clamped to
/// `[MIN_CLOSE_NEAR_CLIP, base_near]`.
#[must_use]
pub(crate) fn close_near(base_near: f32, closest_w: Option<f64>) -> f32 {
    let Some(w) = closest_w else {
        return base_near;
    };
    let ceiling = f64::from(base_near);
    let floor = f64::from(MIN_CLOSE_NEAR_CLIP).min(ceiling);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "clamped between MIN_CLOSE_NEAR_CLIP and base_near"
    )]
    {
        (w * CLOSE_NEAR_MARGIN).clamp(floor, ceiling) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stunt_core::contracts::{ListPaint, RankSphere, SodModelIr, VisibilityCondition};

    /// The planes of an eye at the origin looking along `+z`, `w = z`, near 1, with side planes
    /// far off the triangles used here.
    const AHEAD_Z: EyeClip = EyeClip {
        eye: [0.0; 3],
        w_row: [0.0, 0.0, 1.0, 0.0],
        near: 1.0,
        x_row: [1.0, 0.0, 0.0, 0.0],
        y_row: [0.0, 1.0, 0.0, 0.0],
        side: [1000.0; 2],
    };

    /// A ranked shape of one triangle per entry of `triangles`, each with its own vertices, node
    /// and paint place.
    fn walked_of(triangles: &[[[f32; 3]; 3]]) -> Walked {
        let mut ir = SodModelIr::new("CUT");
        for (t, corners) in (0u32..).zip(triangles) {
            for &position in corners {
                ir.vertices.push(SodVertex {
                    position,
                    normal: [0.0, 0.0, 1.0],
                    palette_index: 7,
                    flags: 0,
                    scenery_class: 0,
                    decal_tie: 0,
                    list_rank: 1,
                    floor_bias: 0.0,
                    true_colour: [0; 4],
                    smooth_normal: [0; 4],
                });
            }
            ir.indices.extend([3 * t, 3 * t + 1, 3 * t + 2]);
            let node = ir.allocate_node(
                "FACE",
                None,
                Mat4::IDENTITY.to_cols_array(),
                VisibilityCondition::Always,
                NodeKind::Mesh {
                    vertex_offset: 3 * t,
                    vertex_count: 3,
                    index_offset: 3 * t,
                    index_count: 3,
                    is_decal: false,
                },
            );
            ir.root_nodes.push(node);
        }
        ir.rank_spheres.push(RankSphere {
            centre: [0.0; 3],
            radius: 9.0,
            vertices: 0..arena_index(ir.vertices.len()),
        });
        ir.paint = Some(ListPaint {
            places: (0..arena_index(triangles.len())).collect(),
            sorts: Vec::new(),
        });
        Walked {
            ir,
            word: Vec::new(),
            corners: Vec::new(),
        }
    }

    fn mesh_ranges(walked: &Walked) -> Vec<(u32, u32)> {
        walked
            .ir
            .nodes
            .iter()
            .filter_map(|n| match n.kind {
                NodeKind::Mesh {
                    index_offset,
                    index_count,
                    ..
                } => Some((index_offset, index_count)),
                _ => None,
            })
            .collect()
    }

    const AHEAD: [[f32; 3]; 3] = [[0.0, 0.0, 5.0], [1.0, 0.0, 5.0], [0.0, 1.0, 5.0]];
    const BEHIND: [[f32; 3]; 3] = [[0.0, 0.0, -5.0], [1.0, 0.0, -5.0], [0.0, 1.0, -5.0]];
    /// One corner behind the eye.
    const ACROSS: [[f32; 3]; 3] = [[0.0, 0.0, -1.0], [1.0, 0.0, 3.0], [0.0, 1.0, 3.0]];

    #[test]
    fn a_shape_wholly_ahead_of_the_eye_is_left_as_it_was() {
        let mut walked = walked_of(&[AHEAD]);
        let before = walked.ir.clone();
        assert_eq!(cut_actor(&mut walked, &AHEAD_Z, Mat4::IDENTITY), None);
        assert_eq!(walked.ir, before);
    }

    #[test]
    fn a_cut_keeps_every_node_and_paint_place_and_the_rank_sphere() {
        let mut walked = walked_of(&[ACROSS, BEHIND, AHEAD]);
        let on = cut_actor(&mut walked, &AHEAD_Z, Mat4::IDENTITY).expect("a corner is behind");
        // The crossing triangle becomes two, the hidden one one degenerate triangle.
        assert_eq!(mesh_ranges(&walked), [(0, 6), (6, 3), (9, 3)]);
        let paint = walked.ir.paint.as_ref().expect("painted");
        assert_eq!(paint.places, [0, 0, 1, 2]);
        let hidden = walked.ir.indices.get(6..9).expect("the second node");
        assert!(hidden.iter().all(|&i| i == 3), "{hidden:?} is degenerate");
        // Two crossings, on the eye plane, inside the rank sphere and marked as the cut's.
        let crossings = walked.ir.vertices.get(9..).expect("appended");
        assert_eq!(crossings.len(), 2);
        assert!(crossings.iter().all(|v| (v.position[2] - 1.0).abs() < 1e-6));
        assert_eq!(on.get(9..), Some([1, 1].as_slice()));
        assert_eq!(
            walked.ir.rank_spheres.first().map(|s| s.vertices.end),
            Some(11)
        );
    }

    #[test]
    fn a_gouraud_triangle_is_left_to_the_gpu() {
        let mut walked = walked_of(&[ACROSS]);
        walked.word = vec![1, 2, 3];
        cut_actor(&mut walked, &AHEAD_Z, Mat4::IDENTITY).expect("a corner is behind");
        assert_eq!(walked.ir.indices, [0, 1, 2]);
    }

    #[test]
    fn close_near_ignores_behind_and_outside_vertices_and_clamps_inside_ones() {
        let clip = EyeClip {
            eye: [0.0; 3],
            w_row: [0.0, 0.0, 1.0, 0.0],
            near: 0.1,
            x_row: [1.0, 0.0, 0.0, 0.0],
            y_row: [0.0, 1.0, 0.0, 0.0],
            side: [1.0; 2],
        };
        let v = |position: [f32; 3]| SodVertex {
            position,
            normal: [0.0, 0.0, 1.0],
            palette_index: 1,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        // Behind the eye (w <= 0), wholly outside the side planes (x > w) or far: ignored.
        let ignored = [
            v([0.0, 0.0, -0.05]),
            v([0.01, 0.0, -0.05]),
            v([0.0, 0.01, -0.05]),
            v([0.2, 0.0, 0.05]),
            v([0.3, 0.0, 0.05]),
            v([0.2, 0.1, 0.05]),
            v([0.0, 0.0, 0.2]),
            v([0.1, 0.0, 0.2]),
            v([0.0, 0.1, 0.2]),
        ];
        assert_eq!(
            closest_inside_near(
                &clip,
                Mat4::IDENTITY,
                &ignored,
                &[0, 1, 2, 3, 4, 5, 6, 7, 8]
            ),
            None
        );
        assert_eq!(close_near(0.1, None), 0.1);

        // Inside the side planes and closer than 0.1 m: lowered with margin.
        let cap = [v([0.0, 0.0, 0.04]), v([0.0, 0.0, 0.2]), v([0.01, 0.0, 0.2])];
        let w = closest_inside_near(&clip, Mat4::IDENTITY, &cap, &[0, 1, 2]);
        assert_eq!(w, Some(f64::from(0.04f32)));
        assert!((close_near(0.1, w) - 0.036).abs() < 1e-6);

        // Every corner outside the side planes, the middle covering the view.
        let cover = [
            v([-1.0, -1.0, 0.05]),
            v([3.0, -1.0, 0.05]),
            v([-1.0, 3.0, 0.05]),
        ];
        let w = closest_inside_near(&clip, Mat4::IDENTITY, &cover, &[0, 1, 2]);
        assert!(w.is_some_and(|w| (w - f64::from(0.05f32)).abs() < 1e-9));

        // Closer than MIN_CLOSE_NEAR_CLIP: clamped to the floor.
        assert_eq!(
            close_near(0.1, Some(0.005)).to_bits(),
            MIN_CLOSE_NEAR_CLIP.to_bits()
        );
    }

    /// The planes of `PLAYONE`'s view for an eye at the origin looking along `+z`, `+y` up:
    /// `x = ±z` and `y = ±z`.
    const VIEW: EyeClip = EyeClip {
        side: [1.0; 2],
        ..AHEAD_Z
    };

    /// Squares as fans of two triangles each, a mesh node and paint place per square.
    fn squares_of(squares: &[[[f32; 3]; 4]]) -> Walked {
        let halves: Vec<[[f32; 3]; 3]> = squares
            .iter()
            .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]])
            .collect();
        let mut walked = walked_of(&halves);
        for (t, corners) in (0u32..).zip(walked.ir.indices.as_chunks_mut::<3>().0) {
            let first = 6 * (t / 2);
            let fan = if t % 2 == 0 { [0, 1, 2] } else { [0, 2, 5] };
            corners.copy_from_slice(&fan.map(|at| first + at));
        }
        if let Some(paint) = &mut walked.ir.paint {
            paint.places = (0..arena_index(halves.len())).map(|t| t / 2).collect();
        }
        walked
    }

    /// Whether the page pixel (`col`, `row`) of `PLAYONE`'s 320-column view, its centre at
    /// (160, 92), lies in a triangle of `walked` that faces the eye under [`VIEW`]: one wound
    /// clockwise on the page, which the GPU draws.
    fn filled(walked: &Walked, col: f64, row: f64) -> bool {
        let at = [(col - 160.0) / 256.0, (row - 92.0) / 256.0];
        walked.ir.indices.as_chunks::<3>().0.iter().any(|t| {
            let page = t.map(|i| {
                let p = walked
                    .ir
                    .vertices
                    .get(i as usize)
                    .expect("a vertex")
                    .position;
                let [x, y, z] = p.map(f64::from);
                (z >= 0.999).then(|| [x / z, -y / z])
            });
            let [Some(a), Some(b), Some(c)] = page else {
                return false;
            };
            [(a, b), (b, c), (c, a)]
                .into_iter()
                .all(|(p, q)| (q[0] - p[0]) * (at[1] - p[1]) - (q[1] - p[1]) * (at[0] - p[0]) > 0.0)
        })
    }

    /// A square turned about the view axis, through the eye's height, seen all but edge-on:
    /// its front face is the lower left of the page and reaches behind the eye.
    const ROLLED: [[f32; 3]; 4] = [
        [-10000.0, 2400.0, 10000.0],
        [10000.0, -2600.0, 10000.0],
        [10000.0, -2600.0, -10000.0],
        [-10000.0, 2400.0, -10000.0],
    ];

    fn reversed([a, b, c, d]: [[f32; 3]; 4]) -> [[f32; 3]; 4] {
        [d, c, b, a]
    }

    /// Each sample (col, row) and whether `walked` fills it.
    fn assert_fills(walked: &Walked, samples: &[(f64, f64, bool)]) {
        for &(col, row, expected) in samples {
            assert_eq!(filled(walked, col, row), expected, "col {col}, row {row}");
        }
    }

    // The rows below are `PLAYONE`'s, from `work/2026-11/1278_nonplanar-quads/span_model.py`
    // on ROLLED's corners as view integers: the front face's rows 31 to 184 run from column
    // -96 to -94, 59, 216, 369, 416; the back face's rows 0 to 158 run from -96, -66, 95, 256,
    // 414 to column 416.

    #[test]
    fn a_front_face_cut_at_the_eye_fills_its_own_side() {
        let mut walked = squares_of(&[ROLLED]);
        cut_actor(&mut walked, &VIEW, Mat4::IDENTITY).expect("corners are behind");
        assert_fills(
            &walked,
            &[
                (30.0, 69.0, true),
                (90.0, 69.0, false),
                (200.0, 108.0, true),
                (240.0, 108.0, false),
                (10.0, 10.0, false),
            ],
        );
    }

    #[test]
    fn a_back_face_left_and_entered_by_two_sides_fills_the_other_side() {
        let mut walked = squares_of(&[reversed(ROLLED)]);
        cut_actor(&mut walked, &VIEW, Mat4::IDENTITY).expect("corners are behind");
        assert_fills(
            &walked,
            &[
                (10.0, 10.0, true),
                (310.0, 10.0, true),
                (-90.0, 39.0, false),
                (-40.0, 39.0, true),
                (150.0, 108.0, false),
                (260.0, 108.0, true),
                (310.0, 170.0, false),
            ],
        );
    }

    #[test]
    fn a_two_sided_square_seen_edge_on_fills_the_view() {
        for painted in [true, false] {
            let mut walked = squares_of(&[ROLLED, reversed(ROLLED)]);
            if !painted {
                walked.ir.paint = None;
            }
            cut_actor(&mut walked, &VIEW, Mat4::IDENTITY).expect("corners are behind");
            for row in [1.0, 40.0, 92.0, 140.0, 183.0] {
                for col in [1.0, 80.0, 161.0, 240.0, 318.0] {
                    assert!(filled(&walked, col, row), "col {col}, row {row}");
                }
            }
        }
    }

    #[test]
    fn a_back_face_left_and_entered_by_one_side_is_not_filled() {
        // A floor under the eye, narrow enough to leave the view by its bottom side alone.
        let floor = [
            [-10.0, -100.0, 300.0],
            [10.0, -100.0, 300.0],
            [10.0, -100.0, -50.0],
            [-10.0, -100.0, -50.0],
        ];
        let mut walked = squares_of(&[reversed(floor)]);
        cut_actor(&mut walked, &VIEW, Mat4::IDENTITY).expect("corners are behind");
        assert!(
            walked
                .ir
                .vertices
                .iter()
                .all(|v| (v.position[1] + 100.0).abs() < 1e-3),
            "no corner off the floor is added"
        );
        assert_fills(&walked, &[(160.0, 150.0, false), (160.0, 40.0, false)]);
    }

    #[test]
    fn only_the_added_strips_lie_on_the_cut() {
        let mut walked = squares_of(&[reversed(ROLLED)]);
        let on = cut_actor(&mut walked, &VIEW, Mat4::IDENTITY).expect("corners are behind");
        // The square's own corners keep their outlines.
        assert!(on.iter().take(6).all(|&planes| planes == 0), "{on:?}");
        assert_eq!(on.len(), walked.ir.vertices.len());
        assert!(on.contains(&0xff));
        // The strips are the square's own place's.
        let places = &walked.ir.paint.as_ref().expect("painted").places;
        assert!(places.iter().all(|&place| place == 0));
        assert_eq!(places.len() * 3, walked.ir.indices.len());
    }
}
