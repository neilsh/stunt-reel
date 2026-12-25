//! Decals: flat markings laid on the faces a model already has, drawn in the decal pass.

#![expect(
    clippy::indexing_slicing,
    reason = "x, y and z of a `[f32; 3]` indexed by an axis in 0..3"
)]

use stunt_core::world::{MeshJoint, OpenModelMesh, SmoothTriangle};

use crate::colour::Colour;
use crate::model::{Joint, JointError, JointSpan, Look, Marks, Model, ShadedSolid, emit};
use crate::recipe::Budget;
use crate::solid::{Face, Solid, dot, facet, unit};
use crate::space::FaceFrame;

/// The least cosine between a face's normal and the frame's for a decal to lie on it (60°).
const FACING: f32 = 0.5;
/// The least area of a decal fragment, in square metres.
const MIN_AREA: f32 = 1e-6;
/// How far each decal stands off its face, in metres: enough that neither rounding nor a face cut
/// into other triangles sinks it in film frames
/// (`research/parity/drawing/truncated-vertices.md` § 3), too little to see.
pub(crate) const LIFT: f32 = 2e-3;
/// How far a face's corner may lie off a plane, in metres, and count as on it.
const COPLANAR: f32 = 1e-4;
/// How far rounding moves a decal's corner, as a share of its coordinates or of one metre.
const ROUNDING: f32 = 4e-6;
/// How far past `reach` a face may lie before it is left without clipping, in metres.
const EXIT_SLACK: f32 = 1e-4;

/// What a solid that is a decal remembers of the face under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Decal {
    /// The joint it turns with, as an index into [`Model::joints`].
    pub(crate) joint: Option<usize>,
    /// Whether it stays joined where it lies over a fold ([`Model::join_decal_folds`]).
    pub(crate) joins_folds: bool,
}

/// A base face a ring overlaps: where it is, what it looks like and the fragment.
struct Hit {
    normal: [f32; 3],
    offset: f32,
    look: Look,
    marks: Marks,
    joint: Option<usize>,
    /// The fragment in frame coordinates.
    poly: Vec<[f32; 2]>,
}

impl Model {
    /// Lays `ring`, a convex polygon in `frame`'s `(s, t)` coordinates, on the faces that face the
    /// way the frame does (within 60°) and lie within `reach` metres of its plane, as a flat mark
    /// of `colour` that shades as the face under it does.
    ///
    /// Coplanar neighbouring faces count as one, and earlier decals are not faces; a later decal
    /// draws over an earlier one. Lay decals after the faces they mark, and after any `warp`.
    /// The whole mark is added or, when `budget` cannot pay its triangles, none of it; `false` then,
    /// and also when the ring touches no face or lies across two parts that do not turn together, which a debug
    /// build asserts.
    pub fn try_decal(
        &mut self,
        budget: &mut Budget,
        frame: &FaceFrame,
        reach: f32,
        ring: &[[f32; 2]],
        colour: impl Into<[u8; 3]>,
    ) -> bool {
        self.lay(budget, frame, reach, ring, colour.into(), None, true)
    }

    /// [`Self::try_decal`] for a mark that turns about `joint` on faces that stay still, such as a
    /// spoke on a hubcap; `ring` must stay on those faces at every angle. Marks given an equal
    /// `joint` turn as one. `Ok(false)` also when a face under the mark already turns.
    ///
    /// # Errors
    /// [`JointError::ZeroOperand`] or [`JointError::NonPrincipalAxis`], as
    /// [`Model::add_joint`] refuses them.
    pub fn try_decal_turning(
        &mut self,
        budget: &mut Budget,
        frame: &FaceFrame,
        reach: f32,
        ring: &[[f32; 2]],
        colour: impl Into<[u8; 3]>,
        joint: Joint,
    ) -> Result<bool, JointError> {
        let joint = joint.checked()?;
        let first = self.solids.len();
        let still = self
            .hits(frame, reach, ring)
            .iter()
            .all(|h| h.joint.is_none());
        if !still || !self.lay(budget, frame, reach, ring, colour.into(), None, true) {
            return Ok(false);
        }
        // A span holding no solid: the joint exists only for the marks that name it.
        let at = self
            .joints
            .iter()
            .position(|s| s.solid_range.is_empty() && s.joint == joint)
            .unwrap_or_else(|| {
                self.joints.push(JointSpan {
                    joint,
                    solid_range: first..first,
                });
                self.joints.len() - 1
            });
        for shaded in &mut self.solids[first..] {
            if let Some(decal) = shaded.decal.as_mut() {
                decal.joint = Some(at);
            }
        }
        Ok(true)
    }

    /// [`Self::try_decal`] with `look` in place of the face's own, such as a window lit at night.
    pub fn try_decal_as(
        &mut self,
        budget: &mut Budget,
        frame: &FaceFrame,
        reach: f32,
        ring: &[[f32; 2]],
        colour: Colour,
        look: Look,
    ) -> bool {
        self.lay(budget, frame, reach, ring, colour.0, Some(look), true)
    }

    /// [`Self::try_decal`] for a recipe whose face may have been dropped for budget: a ring that
    /// touches no face asserts only when the face is `required`.
    pub(crate) fn try_decal_on_any(
        &mut self,
        budget: &mut Budget,
        frame: &FaceFrame,
        reach: f32,
        ring: &[[f32; 2]],
        colour: Colour,
        required: bool,
    ) -> bool {
        self.lay(budget, frame, reach, ring, colour.0, None, required)
    }

    /// Makes every decal laid so far stand off both faces of a fold it lies over, so it does
    /// not open a hairline there.
    pub(crate) fn join_decal_folds(&mut self) {
        for decal in self.solids.iter_mut().filter_map(|s| s.decal.as_mut()) {
            decal.joins_folds = true;
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "one decal's place, colour and whether its face must be there"
    )]
    fn lay(
        &mut self,
        budget: &mut Budget,
        frame: &FaceFrame,
        reach: f32,
        ring: &[[f32; 2]],
        rgb: [u8; 3],
        look: Option<Look>,
        required: bool,
    ) -> bool {
        let hits = self.hits(frame, reach, ring);
        let Some(joint) = hits.first().map(|h| h.joint) else {
            debug_assert!(!required, "a decal touches no face: {frame:?} {ring:?}");
            return false;
        };
        if hits.iter().any(|h| h.joint != joint) {
            debug_assert!(
                false,
                "a decal lies across two parts that do not turn together: {frame:?}"
            );
            return false;
        }
        let normal = unit(frame.normal());
        let mut pieces = Vec::new();
        for group in coplanar_groups(frame, &hits) {
            let Some(&first) = group.first() else {
                continue;
            };
            let under = &hits[first];
            let polys: Vec<&[[f32; 2]]> = group.iter().map(|&i| hits[i].poly.as_slice()).collect();
            for poly in merged(&polys) {
                // Lift each corner along the frame's normal onto the face's plane.
                let verts: Vec<[f32; 3]> = poly
                    .iter()
                    .map(|&[s, t]| {
                        let q = frame.point_at(s, t);
                        let d = (under.offset - dot(under.normal, q)) / dot(under.normal, normal);
                        [0, 1, 2].map(|a| q[a] + d * normal[a])
                    })
                    .collect();
                // A corner on its neighbours' edge leaves a fan triangle with no area, whose
                // normal is rounding noise.
                let faces: Vec<Face> = (1..verts.len().saturating_sub(1))
                    .map(|k| (k, [verts[0], verts[k], verts[k + 1]]))
                    // Nor may a sliver be one the mesh checks cannot tell from no area.
                    .filter(|&(_, t)| has_area(t) && !is_sliver(t))
                    .map(|(k, _)| Face {
                        v: [0, k, k + 1].map(|i| u32::try_from(i).unwrap_or(u32::MAX)),
                        smooth: false,
                    })
                    .collect();
                pieces.push((
                    Solid { verts, faces },
                    look.unwrap_or(under.look),
                    under.marks,
                ));
            }
        }
        let tris: usize = pieces.iter().map(|p| p.0.faces.len()).sum();
        if tris == 0 || !budget.spend(u32::try_from(tris).unwrap_or(u32::MAX)) {
            return false;
        }
        for (solid, look, marks) in pieces {
            self.solids.push(ShadedSolid {
                solid,
                rgb,
                face_paint: Vec::new(),
                look,
                marks,
                decal: Some(Decal {
                    joint,
                    joins_folds: false,
                }),
            });
        }
        true
    }

    /// Whether a face lies under `ring` within `reach` of `frame`, so a decal there would lay.
    pub(crate) fn takes_decal(&self, frame: &FaceFrame, reach: f32, ring: &[[f32; 2]]) -> bool {
        !self.hits(frame, reach, ring).is_empty()
    }

    /// The base faces `ring` overlaps within `reach` of `frame`.
    fn hits(&self, frame: &FaceFrame, reach: f32, ring: &[[f32; 2]]) -> Vec<Hit> {
        let normal = unit(frame.normal());
        let [uu, vv, uv] = [
            dot(frame.u, frame.u),
            dot(frame.v, frame.v),
            dot(frame.u, frame.v),
        ];
        let det = uu * vv - uv * uv;
        let ring = counter_clockwise(ring);
        // The area of one unit of the frame's `(s, t)` plane, in square metres.
        let unit_area = det.max(0.0).sqrt();
        // The ring's corners bound what a face must reach to overlap it.
        let [low, high] = [f32::min, f32::max]
            .map(|pick| [0, 1].map(|k| ring.iter().map(|p| p[k]).reduce(pick).unwrap_or(0.0)));
        let mut hits = Vec::new();
        for (at, shaded) in self.solids.iter().enumerate() {
            if shaded.decal.is_some() {
                continue;
            }
            let joint = self
                .joints
                .iter()
                .position(|span| span.solid_range.contains(&at));
            for (k, face) in shaded.solid.faces.iter().enumerate() {
                let corners = shaded.solid.corners(*face);
                // Most faces lie wholly beyond `reach`: leave them before any more work.
                let off = corners.map(|p| dot([0, 1, 2].map(|a| p[a] - frame.o[a]), normal));
                // The slack keeps a face lying at `reach`, which rounds to either side of it,
                // for the clip below to judge.
                let far = reach + EXIT_SLACK;
                if off.iter().all(|&d| d > far) || off.iter().all(|&d| d < -far) {
                    continue;
                }
                let n = unit(facet(corners));
                let along = dot(n, normal);
                if along <= FACING || det <= 0.0 {
                    continue;
                }
                let offset = dot(n, corners[0]);
                let flat = corners.map(|p| {
                    let d = [0, 1, 2].map(|a| p[a] - frame.o[a]);
                    let (du, dv) = (dot(d, frame.u), dot(d, frame.v));
                    [(du * vv - dv * uv) / det, (dv * uu - du * uv) / det]
                });
                if [0, 1].iter().any(|&k| {
                    flat.iter().all(|p| p[k] < low[k]) || flat.iter().all(|p| p[k] > high[k])
                }) {
                    continue;
                }
                let mut poly = clip_convex(ring.clone(), &counter_clockwise(&flat));
                // How far along the normal the face lies over a point of the frame.
                let depth = |[s, t]: [f32; 2]| (offset - dot(n, frame.point_at(s, t))) / along;
                poly = clip_by(&poly, |p| reach - depth(p));
                poly = clip_by(&poly, |p| reach + depth(p));
                if area(&poly) * unit_area <= MIN_AREA {
                    continue;
                }
                let marks = shaded.face_paint.get(k).map_or(shaded.marks, |p| p.1);
                hits.push(Hit {
                    normal: n,
                    offset,
                    look: shaded.look,
                    marks,
                    joint,
                    poly,
                });
            }
        }
        hits
    }
}

/// The hits grouped by the plane and look they share.
fn coplanar_groups(frame: &FaceFrame, hits: &[Hit]) -> Vec<Vec<usize>> {
    let normal = unit(frame.normal());
    // Whether every corner of `hit`'s fragment lies on `o`'s plane, to well under the lift: faces
    // nearly but not quite coplanar would sink part of a mark merged across them.
    let lies_on = |hit: &Hit, o: &Hit| {
        hit.poly.iter().all(|&[s, t]| {
            let q = frame.point_at(s, t);
            let d = (hit.offset - dot(hit.normal, q)) / dot(hit.normal, normal);
            let p = [0, 1, 2].map(|a| q[a] + d * normal[a]);
            (dot(o.normal, p) - o.offset).abs() < COPLANAR
        })
    };
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        let same = groups.iter_mut().find(|g| {
            g.first().map(|&j| &hits[j]).is_some_and(|o| {
                dot(o.normal, hit.normal) > 0.999_99
                    && o.look == hit.look
                    && o.marks == hit.marks
                    && lies_on(hit, o)
            })
        });
        match same {
            Some(group) => group.push(i),
            None => groups.push(vec![i]),
        }
    }
    groups
}

/// The fragments of one plane as one convex polygon when they make one, else as they are.
fn merged(polys: &[&[[f32; 2]]]) -> Vec<Vec<[f32; 2]>> {
    let points: Vec<[f32; 2]> = polys.iter().flat_map(|p| p.iter().copied()).collect();
    let whole = hull(points);
    let sum: f32 = polys.iter().map(|p| area(p)).sum();
    if polys.len() > 1 && (area(&whole) - sum).abs() <= 1e-4 * sum {
        vec![whole]
    } else {
        // Clipping can repeat a corner, so each fragment is tidied the same way.
        polys
            .iter()
            .map(|p| hull(p.to_vec()))
            .filter(|p| p.len() > 2)
            .collect()
    }
}

/// Twice the signed area over two of the polygon `p`.
fn signed_area(p: &[[f32; 2]]) -> f32 {
    p.iter()
        .zip(p.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum::<f32>()
        / 2.0
}

/// Whether the triangle is both too small for the mesh checks to tell from no area and
/// under a tenth of a millimetre tall.
fn is_sliver(t: [[f32; 3]; 3]) -> bool {
    let n = facet(t);
    let [a, b, c] = t;
    let longest = [(a, b), (b, c), (c, a)]
        .map(|(p, q)| (p[0] - q[0]).hypot(p[1] - q[1]).hypot(p[2] - q[2]))
        .into_iter()
        .fold(0.0, f32::max);
    dot(n, n) <= 1e-12 && triangle_area(t) * 2.0 <= 1e-4 * longest
}

/// Whether the triangle stands taller over its longest edge than rounding can move a corner.
fn has_area(t: [[f32; 3]; 3]) -> bool {
    let size = t.iter().flatten().fold(1.0f32, |m, v| m.max(v.abs()));
    let [a, b, c] = t;
    let longest = [(a, b), (b, c), (c, a)]
        .map(|(p, q)| [0, 1, 2].map(|i| q[i] - p[i]))
        .map(|e| dot(e, e).sqrt())
        .into_iter()
        .fold(0.0, f32::max);
    triangle_area(t) * 2.0 > ROUNDING * size * longest
}

/// The area of the triangle with these corners.
fn triangle_area([a, b, c]: [[f32; 3]; 3]) -> f32 {
    let [u, v] = [b, c].map(|p| [0, 1, 2].map(|i| p[i] - a[i]));
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    dot(n, n).sqrt() / 2.0
}

fn area(p: &[[f32; 2]]) -> f32 {
    signed_area(p).abs()
}

fn counter_clockwise(p: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut p = p.to_vec();
    if signed_area(&p) < 0.0 {
        p.reverse();
    }
    p
}

/// The part of the convex `poly` where `inside` is not negative; `inside` is affine.
fn clip_by(poly: &[[f32; 2]], inside: impl Fn([f32; 2]) -> f32) -> Vec<[f32; 2]> {
    let mut out = Vec::with_capacity(poly.len() + 1);
    for (&a, &b) in poly.iter().zip(poly.iter().cycle().skip(1)) {
        let (da, db) = (inside(a), inside(b));
        if da >= -1e-7 {
            out.push(a);
        }
        if (da > 1e-7 && db < -1e-7) || (da < -1e-7 && db > 1e-7) {
            let k = da / (da - db);
            out.push([a[0] + k * (b[0] - a[0]), a[1] + k * (b[1] - a[1])]);
        }
    }
    out
}

/// The part of `poly` inside the counter-clockwise convex `clip`.
fn clip_convex(mut poly: Vec<[f32; 2]>, clip: &[[f32; 2]]) -> Vec<[f32; 2]> {
    for (&a, &b) in clip.iter().zip(clip.iter().cycle().skip(1)) {
        let edge = [b[0] - a[0], b[1] - a[1]];
        let len = edge[0].hypot(edge[1]);
        if len <= 1e-9 {
            continue;
        }
        poly = clip_by(&poly, |p| {
            (edge[0] * (p[1] - a[1]) - edge[1] * (p[0] - a[0])) / len
        });
    }
    poly
}

/// The convex hull of `points`, counter-clockwise, without collinear or repeated corners.
fn hull(mut points: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    points.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6);
    if points.len() < 3 {
        return points;
    }
    let turn = |o: [f32; 2], a: [f32; 2], b: [f32; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let half = |points: &mut dyn Iterator<Item = [f32; 2]>| {
        let mut chain: Vec<[f32; 2]> = Vec::new();
        for p in points {
            while let &[.., o, a] = chain.as_slice() {
                // Relative to the two edges, so rounding does not keep a corner that lies on
                // a straight edge and leave the fan a sliver.
                let edges = (a[0] - o[0]).hypot(a[1] - o[1]) * (p[0] - o[0]).hypot(p[1] - o[1]);
                if turn(o, a, p) > 1e-5 * edges {
                    break;
                }
                chain.pop();
            }
            chain.push(p);
        }
        chain.pop();
        chain
    };
    let mut out = half(&mut points.iter().copied());
    out.extend(half(&mut points.iter().rev().copied()));
    out
}

/// Appends the decals of `solids`, already placed, to `mesh` after its base triangles, each
/// shaded as the base triangle under it, and fills in `mesh.decals`, `mesh.under_decals` and a
/// joint for each turning part's decals.
pub(crate) fn emit_decals(mesh: &mut OpenModelMesh, decals: &[ShadedSolid]) {
    if decals.is_empty() {
        return;
    }
    let base = mesh.triangles.len();
    let joints: Vec<MeshJoint> = mesh.joints.clone();
    let mut under = Vec::new();
    // The decal triangles that stay joined over folds, standing off together at the end.
    let mut joined = Vec::new();
    // Each base face's direction, found once for all the decals.
    let facing: Vec<[f32; 3]> = mesh.triangles.iter().map(|t| unit(facet(t.0))).collect();
    // And each one's box.
    let boxes: Vec<[[f32; 3]; 2]> = mesh.triangles.iter().map(|t| extent(t.0)).collect();
    // The decals that stay still first, then each turning part's together.
    let parts = core::iter::once(None).chain((0..joints.len()).map(Some));
    for part in parts {
        let start = mesh.triangles.len();
        for shaded in decals
            .iter()
            .filter(|s| s.decal.is_some_and(|d| d.joint == part))
        {
            let first = mesh.triangles.len();
            emit(
                &shaded.solid,
                shaded.rgb,
                &shaded.face_paint,
                shaded.look,
                shaded.marks,
                mesh,
            );
            for triangle in first..mesh.triangles.len() {
                shade_as_under(mesh, (&facing, &boxes), triangle, shaded.look, &mut under);
            }
            if shaded.decal.is_some_and(|d| d.joins_folds) {
                joined.extend(first..mesh.triangles.len());
            } else {
                for triangle in &mut mesh.triangles[first..] {
                    let normal = unit(facet(triangle.0));
                    triangle.0 = triangle
                        .0
                        .map(|c| [0, 1, 2].map(|a| c[a] + LIFT * normal[a]));
                }
            }
        }
        if let Some(joint) = part.and_then(|j| joints.get(j))
            && mesh.triangles.len() > start
        {
            mesh.joints.push(MeshJoint {
                triangles: start..mesh.triangles.len(),
                ..joint.clone()
            });
        }
    }
    // A turning decal's joint turns no base triangle.
    mesh.joints.retain(|j| !j.triangles.is_empty());
    mitre(&mut mesh.triangles, &joined);
    under.sort_unstable();
    under.dedup();
    mesh.decals = mesh.triangles.len() - base;
    mesh.under_decals = under;
}

/// Gives the decal triangle `at` the corner normals of the base triangles under it, and lists
/// those in `under`.
fn shade_as_under(
    mesh: &mut OpenModelMesh,
    (facing, boxes): (&[[f32; 3]], &[[[f32; 3]; 2]]),
    at: usize,
    look: Look,
    under: &mut Vec<usize>,
) {
    let Some(&(corners, _)) = mesh.triangles.get(at) else {
        return;
    };
    let normal = unit(facet(corners));
    let size = corners
        .iter()
        .flat_map(|c| c.iter())
        .fold(1.0f32, |m, v| m.max(v.abs()));
    let middle = [0, 1, 2].map(|a| (corners[0][a] + corners[1][a] + corners[2][a]) / 3.0);
    // Every base triangle in this plane that shares some area with the decal.
    let drop = dominant(normal);
    let flat = |t: [[f32; 3]; 3]| t.map(|p| [p[(drop + 1) % 3], p[(drop + 2) % 3]]);
    // For areas, measured from the mark's first corner: from the origin, rounding swamps a
    // small mark's area far out.
    let about = |t: [[f32; 3]; 3]| flat(t.map(|p| [0, 1, 2].map(|a| p[a] - corners[0][a])));
    let own = counter_clockwise(&about(corners));
    let [low, high] = extent(corners);
    // Wider than the coplanar and area tolerances below, so it drops no face they would keep.
    let slack = EXIT_SLACK + 1e-3 * size;
    let beneath: Vec<usize> = (0..facing.len())
        .filter(|&i| {
            // Most faces lie clear of the mark: leave them before any more work.
            if boxes.get(i).is_some_and(|[l, h]| {
                (0..3).any(|a| l[a] > high[a] + slack || h[a] < low[a] - slack)
            }) {
                return false;
            }
            let (Some(&(t, _)), Some(&n)) = (mesh.triangles.get(i), facing.get(i)) else {
                return false;
            };
            dot(n, normal) > 0.999
                && corners
                    .iter()
                    .all(|c| dot(n, [0, 1, 2].map(|a| c[a] - t[0][a])).abs() <= 1e-4 * size)
                && area(&clip_convex(own.clone(), &counter_clockwise(&about(t))))
                    > 1e-3 * area(&own)
        })
        .collect();
    debug_assert!(!beneath.is_empty(), "no face under a decal at {middle:?}");
    // Each corner takes its normal from the triangle under it that holds it best.
    let normals = corners.map(|c| {
        beneath
            .iter()
            .filter_map(|&i| {
                let t = mesh.triangles.get(i)?.0;
                let w = barycentric(flat(t), [c[(drop + 1) % 3], c[(drop + 2) % 3]]);
                let n = mesh.corner_normals.get(i)?;
                let inside = w.iter().copied().fold(f32::INFINITY, f32::min);
                let blend =
                    unit([0, 1, 2].map(|a| w[0] * n[0][a] + w[1] * n[1][a] + w[2] * n[2][a]));
                Some((inside, blend))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, n)| n)
            .filter(|n| dot(*n, *n) > 0.0)
            .unwrap_or(normal)
    });
    // A canopy's normals are its dome's at each corner, which `emit` already gave.
    if !matches!(look, Look::Canopy(_)) {
        if let Some(slot) = mesh.corner_normals.get_mut(at) {
            *slot = normals;
        }
        if look == Look::Gouraud && mesh.smooth.iter().any(|s| beneath.contains(&s.triangle)) {
            let paint = mesh.triangles.get(at).map_or(0, |t| t.1);
            mesh.smooth.retain(|s| s.triangle != at);
            mesh.smooth.push(SmoothTriangle {
                triangle: at,
                normals,
                ramp: [paint; 2],
            });
        }
    }
    under.extend(beneath);
}

/// Stands each corner of the `joined` decal triangles [`LIFT`] off every joined face that meets
/// there.
fn mitre(triangles: &mut [([[f32; 3]; 3], u8)], joined: &[usize]) {
    let flat: Vec<[[f32; 3]; 3]> = joined.iter().map(|&i| triangles[i].0).collect();
    let normals: Vec<[f32; 3]> = flat.iter().map(|&t| unit(facet(t))).collect();
    for (i, &at) in joined.iter().enumerate() {
        triangles[at].0 = flat[i].map(|corner| {
            let meets: Vec<[f32; 3]> = (0..flat.len())
                .filter(|&j| {
                    dot(normals[j], normals[i]) > FACING
                        && flat[j]
                            .iter()
                            .any(|p| (0..3).all(|a| (p[a] - corner[a]).abs() < COPLANAR))
                })
                .map(|j| normals[j])
                .collect();
            // Projects onto each face's lifted plane in turn until the corner lies on all.
            let mut offset = [0.0f32; 3];
            for _ in 0..32 {
                for n in &meets {
                    let short = LIFT - dot(offset, *n);
                    offset = [0, 1, 2].map(|a| offset[a] + short * n[a]);
                }
            }
            [0, 1, 2].map(|a| corner[a] + offset[a])
        });
    }
}

/// The least and greatest corner of the triangle's box.
fn extent(t: [[f32; 3]; 3]) -> [[f32; 3]; 2] {
    [f32::min, f32::max].map(|pick| [0, 1, 2].map(|a| pick(pick(t[0][a], t[1][a]), t[2][a])))
}

/// The axis `n` points most along.
fn dominant(n: [f32; 3]) -> usize {
    if n[0].abs() >= n[1].abs() && n[0].abs() >= n[2].abs() {
        0
    } else if n[1].abs() >= n[2].abs() {
        1
    } else {
        2
    }
}

/// The weights of `p` over the triangle `t`.
fn barycentric([a, b, c]: [[f32; 2]; 3], p: [f32; 2]) -> [f32; 3] {
    let cross = |o: [f32; 2], x: [f32; 2], y: [f32; 2]| {
        (x[0] - o[0]) * (y[1] - o[1]) - (x[1] - o[1]) * (y[0] - o[0])
    };
    let whole = cross(a, b, c);
    if whole.abs() <= f32::MIN_POSITIVE {
        return [1.0, 0.0, 0.0];
    }
    [cross(p, b, c), cross(p, c, a), cross(p, a, b)].map(|w| w / whole)
}

#[cfg(test)]
mod tests {
    use stunt_core::contracts::Sheen;

    use super::*;
    use crate::model::{FitMode, Joint, JointError, Look, Model};
    use crate::parts::wheel::{Wheel, wheel};
    use crate::profile::Profile;
    use crate::solid::{Axis, BallTier, Caps, ball};
    use crate::space::Side;

    const RED: [u8; 3] = [200, 0, 0];
    const GREY: [u8; 3] = [90, 90, 90];

    /// The `+z` face of a 2 × 2 × 2 cube on the floor, as a frame.
    fn front() -> FaceFrame {
        FaceFrame {
            o: [-1.0, 0.0, 1.0],
            u: [2.0, 0.0, 0.0],
            v: [0.0, 2.0, 0.0],
        }
    }

    fn cube() -> Model {
        let mut m = Model::new();
        m.add(Solid::cuboid(2.0, 2.0, 2.0), GREY, Look::Flat);
        m
    }

    fn square(lo: f32, hi: f32) -> [[f32; 2]; 4] {
        [[lo, lo], [hi, lo], [hi, hi], [lo, hi]]
    }

    fn finish(m: Model) -> OpenModelMesh {
        m.finish_with([2.0, 2.0, 2.0], FitMode::Exact)
    }

    fn decal_area(mesh: &OpenModelMesh) -> f32 {
        mesh.triangles[mesh.triangles.len() - mesh.decals..]
            .iter()
            .map(|(c, _)| {
                let n = facet(*c);
                dot(n, n).sqrt() / 2.0
            })
            .sum()
    }

    #[test]
    fn a_ring_inside_a_two_triangle_wall_is_added_once_flat_on_it() {
        let mut m = cube();
        let mut budget = Budget(100);
        assert!(m.try_decal(&mut budget, &front(), 0.01, &square(0.25, 0.75), RED));
        assert_eq!(budget.left(), 98);
        assert_eq!(m.tris(), 14);
        let mesh = finish(m);
        assert_eq!(mesh.decals, 2);
        assert_eq!(mesh.under_decals.len(), 2, "both halves of the wall");
        assert!((decal_area(&mesh) - 1.0).abs() < 1e-4);
        for (corners, _) in &mesh.triangles[12..] {
            for c in corners {
                assert!((c[2] - 1.0 - LIFT).abs() < 1e-6, "on the wall: {c:?}");
            }
            assert!(facet(*corners)[2] > 0.0, "faces out");
        }
        assert_eq!(mesh.corner_normals[12], [[0.0, 0.0, 1.0]; 3]);
        assert_eq!(mesh.corner_colours[12], [RED; 3]);
    }

    #[test]
    fn a_mark_over_a_fold_stays_joined_and_off_both_faces() {
        // A prism along `z` whose `+x` side folds at `y = 1`, the fold the nearer to the eye.
        let side = [[0.0, 0.0], [1.0, 0.0], [1.3, 1.0], [1.0, 2.0], [0.0, 2.0]];
        let profile = Profile::poly(&side).expect("a convex outline");
        let prism = Solid::extrude(&profile, Axis::Z, -1.0..1.0, Caps::Both).expect("a prism");
        let mut m = Model::new();
        m.add(prism, GREY, Look::Flat);
        let frame = FaceFrame {
            o: [1.3, 0.0, 1.0],
            u: [0.0, 0.0, -2.0],
            v: [0.0, 2.0, 0.0],
        };
        assert!(m.try_decal(&mut Budget(100), &frame, 0.4, &square(0.25, 0.75), RED));
        m.join_decal_folds();
        let mesh = m.finish_with([1.3, 2.0, 2.0], FitMode::Exact);
        let fold: Vec<[f32; 3]> = mesh.triangles[mesh.triangles.len() - mesh.decals..]
            .iter()
            .flat_map(|(c, _)| *c)
            .filter(|c| (c[1] - 1.0).abs() < 0.01)
            .collect();
        assert!(!fold.is_empty());
        let across = fold[0][0];
        for c in &fold {
            assert!((c[0] - across).abs() < 1e-5, "a gap at the fold: {fold:?}");
            assert!((c[1] - 1.0).abs() < 1e-5, "a gap at the fold: {fold:?}");
        }
        // Each face's normal is (1, ∓0.3) over 1.044, so their shared corner stands 1.044 lifts out.
        let edge = mesh.triangles[..mesh.triangles.len() - mesh.decals]
            .iter()
            .flat_map(|(c, _)| *c)
            .filter(|c| (c[1] - 1.0).abs() < 1e-5)
            .map(|c| c[0])
            .fold(f32::MIN, f32::max);
        assert!(
            (across - edge - LIFT * 1.044).abs() < 1e-5,
            "{across} {edge}"
        );
    }

    #[test]
    fn a_slanted_ring_over_two_triangles_keeps_no_corner_on_a_straight_edge() {
        let ring = [[0.11, 0.07], [0.83, 0.29], [0.77, 0.93], [0.13, 0.61]];
        for k in 0..40 {
            let nudge = k as f32 * 0.0013;
            let ring = ring.map(|[s, t]| [s + nudge, t + 0.7 * nudge]);
            let mut m = cube();
            assert!(m.try_decal(&mut Budget(100), &front(), 0.01, &ring, RED));
            assert_eq!(finish(m).decals, 2, "nudge {nudge}");
        }
    }

    #[test]
    fn a_ring_is_clipped_to_the_faces_it_overlaps() {
        let mut m = cube();
        let ring = [[0.75, 0.25], [1.5, 0.25], [1.5, 0.75], [0.75, 0.75]];
        assert!(m.try_decal(&mut Budget(100), &front(), 0.01, &ring, RED));
        assert!((decal_area(&finish(m)) - 0.5).abs() < 1e-4);
    }

    #[test]
    fn a_ring_given_clockwise_still_faces_out() {
        let mut m = cube();
        let mut ring = square(0.25, 0.75);
        ring.reverse();
        assert!(m.try_decal(&mut Budget(100), &front(), 0.01, &ring, RED));
        let mesh = finish(m);
        assert!(mesh.triangles[12..].iter().all(|t| facet(t.0)[2] > 0.0));
    }

    #[test]
    fn a_decal_is_all_or_nothing_within_the_budget() {
        let mut m = cube();
        let mut budget = Budget(1);
        assert!(!m.try_decal(&mut budget, &front(), 0.01, &square(0.25, 0.75), RED));
        assert_eq!((m.tris(), budget.left()), (12, 1));
    }

    #[test]
    fn a_face_at_the_reach_takes_the_mark_whichever_way_it_rounds() {
        // The cube's front lies at z = 1; 1 - 0.997 rounds above 0.003, and 1 - 1.001 below
        // -0.001.
        for (z, reach) in [(0.997, 0.003), (1.001, 0.001)] {
            let mut m = cube();
            let frame = FaceFrame {
                o: [-1.0, 0.0, z],
                ..front()
            };
            assert!(m.try_decal(&mut Budget(100), &frame, reach, &square(0.25, 0.75), RED));
            assert_eq!(finish(m).decals, 2);
        }
    }

    #[test]
    #[should_panic(expected = "touches no face")]
    fn a_ring_that_touches_no_face_fails() {
        let mut m = cube();
        m.try_decal(&mut Budget(100), &front(), 0.01, &square(2.0, 3.0), RED);
    }

    #[test]
    fn a_decal_lists_only_the_faces_under_it_among_those_in_its_plane() {
        let mut m = cube();
        m.push(cube().translate([3.0, 0.0, 0.0]));
        assert!(m.try_decal(&mut Budget(100), &front(), 0.01, &square(0.25, 0.75), RED));
        let mesh = finish(m);
        assert_eq!(mesh.under_decals.len(), 2);
        assert!(mesh.under_decals.iter().all(|&i| i < 12));
    }

    #[test]
    fn an_earlier_decal_is_not_a_face_and_a_later_one_draws_after_it() {
        let mut m = cube();
        let mut budget = Budget(100);
        assert!(m.try_decal(&mut budget, &front(), 0.01, &square(0.2, 0.8), RED));
        assert!(m.try_decal(&mut budget, &front(), 0.01, &square(0.4, 0.6), [0, 0, 0]));
        let mesh = finish(m);
        assert_eq!(mesh.decals, 4);
        assert_eq!(mesh.corner_colours[14], [[0; 3]; 3]);
        assert!(mesh.under_decals.iter().all(|&i| i < 12));
    }

    #[test]
    fn a_decal_stays_on_its_face_through_a_stretch_a_turn_and_a_mirror() {
        let mut m = cube();
        assert!(m.try_decal(&mut Budget(100), &front(), 0.01, &square(0.25, 0.75), RED));
        let mut pushed = Model::new();
        pushed.push(m.mirror(Axis::X).yaw_deg(30.0));
        let mesh = pushed.finish([4.0, 1.0, 3.0]);
        assert_eq!(mesh.decals, 2);
        assert_eq!(mesh.under_decals.len(), 2);
    }

    #[test]
    fn a_decal_on_a_smooth_body_takes_its_normals_and_marks() {
        let mut m = Model::new();
        m.add(
            ball(BallTier::Fine).fit([-1.0, 0.0, -1.0], [1.0, 2.0, 1.0]),
            GREY,
            Look::Gouraud,
        );
        m.sheen(Sheen::Paint, |_| true);
        let frame = FaceFrame {
            o: [-1.0, 0.0, 1.0],
            u: [2.0, 0.0, 0.0],
            v: [0.0, 2.0, 0.0],
        };
        let base = m.tris() as usize;
        assert!(m.try_decal(&mut Budget(1000), &frame, 0.3, &square(0.35, 0.65), RED));
        let mesh = finish(m);
        assert!(mesh.decals > 2, "clipped to several facets");
        for at in base..mesh.triangles.len() {
            let (corners, _) = mesh.triangles[at];
            for (p, n) in corners.iter().zip(mesh.corner_normals[at]) {
                // A ball's smooth normal points out from its middle.
                let out = unit([p[0], p[1] - 1.0, p[2]]);
                assert!(dot(out, n) > 0.95, "smooth normal {n:?} at {p:?}");
            }
            assert!(mesh.smooth.iter().any(|s| s.triangle == at));
            assert_ne!(mesh.material_slot(at), 0, "shines as the body does");
        }
    }

    fn hinge() -> Joint {
        Joint {
            pivot: [0.0, 1.0, 0.0],
            axis: [0.0, 1.0, 0.0],
            operand: 3,
        }
    }

    #[test]
    fn a_decal_on_a_turning_part_turns_with_it() {
        let mut m = Model::new();
        m.add(
            Solid::cuboid(1.0, 1.0, 1.0).at([0.0, 0.0, -5.0]),
            GREY,
            Look::Flat,
        );
        m.add_joint(hinge(), cube()).unwrap();
        assert!(m.try_decal(&mut Budget(100), &front(), 0.01, &square(0.25, 0.75), RED));
        let mesh = m.finish_with([2.0, 2.0, 6.0], FitMode::Exact);
        let ranges: Vec<_> = mesh.joints.iter().map(|j| j.triangles.clone()).collect();
        assert_eq!(ranges, vec![12..24, 24..26]);
        assert_eq!(mesh.joints[1].operand, 3);
    }

    #[test]
    fn a_decal_laid_in_a_child_before_it_is_jointed_turns_with_it() {
        let mut child = cube();
        assert!(child.try_decal(&mut Budget(100), &front(), 0.01, &square(0.25, 0.75), RED));
        let mut m = Model::new();
        m.add_joint(hinge(), child).unwrap();
        let mut outer = Model::new();
        outer.push(m);
        let mesh = finish(outer);
        let ranges: Vec<_> = mesh.joints.iter().map(|j| j.triangles.clone()).collect();
        assert_eq!(ranges, vec![0..12, 12..14]);
    }

    /// Five marks starting at `phase` on a twelve-sided hubcap `scale` times a car's, whose
    /// triangle fan the marks' edges cross: the decals' area over the marks' own.
    fn hubcap_marks(scale: f32, phase: f32) -> f32 {
        let w = Wheel {
            radius: 0.1007 * scale,
            width: 0.093 * scale,
            sides: 12,
            hub: 0.4,
        };
        let centre = [0.0, 0.1007, -0.426].map(|v| v * scale);
        let mut m = wheel(centre, w, Side::W, Colour(GREY), Colour(GREY));
        let hub = w.radius * w.hub;
        // The hubcap's outer face, facing `-x`.
        let frame = FaceFrame {
            o: [-w.width / 2.0 - 0.03 * w.radius, centre[1], centre[2]],
            u: [0.0, 0.0, hub],
            v: [0.0, hub, 0.0],
        };
        let body = m.tris() as usize;
        let mut budget = Budget(100);
        let mut marked = 0.0;
        for k in 0..5 {
            let mid = phase + std::f32::consts::TAU * k as f32 / 5.0;
            let at = |r: f32, a: f32| [r * (mid + a).cos(), r * (mid + a).sin()];
            let ring = [
                at(0.28, -0.42),
                at(0.80, -0.36),
                at(0.80, 0.36),
                at(0.28, 0.42),
            ];
            marked += area(&ring) * hub * hub;
            assert!(m.try_decal(&mut budget, &frame, 0.001 * scale, &ring, RED));
        }
        let mesh = finish(m);
        let decals = &mesh.triangles[body..];
        assert_eq!(decals.len(), 100 - budget.0 as usize, "paid for each one");
        decals.iter().map(|t| triangle_area(t.0)).sum::<f32>() / marked
    }

    #[test]
    fn marks_across_a_many_sided_cap_are_whole_at_every_size() {
        for scale in [1.0, 100.0, 300.0] {
            for turn in 0..24 {
                let share = hubcap_marks(scale, turn as f32 * 0.05);
                assert!((share - 1.0).abs() < 1e-3, "x{scale} turn {turn}: {share}");
            }
        }
    }

    #[test]
    fn a_mark_a_few_millimetres_across_keeps_every_triangle() {
        let mut m = cube();
        let ring: Vec<[f32; 2]> = (0..8)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / 8.0;
                // The wall's frame spans 2 m, so this is a 1.4 mm radius on its diagonal.
                [0.5 + 0.0007 * a.cos(), 0.5 + 0.0007 * a.sin()]
            })
            .collect();
        assert!(m.try_decal(&mut Budget(100), &front(), 0.01, &ring, RED));
        assert_eq!(finish(m).decals, 6);
    }

    /// Five marks on a twelve-sided hubcap, whose triangle fan the marks' edges cross.
    #[test]
    fn marks_turn_on_a_hubcap_that_stays_still() {
        let w = Wheel {
            radius: 0.1007,
            width: 0.093,
            sides: 12,
            hub: 0.4,
        };
        let centre = [0.0, 0.1007, -0.426];
        let mut m = wheel(centre, w, Side::W, Colour(GREY), Colour(GREY));
        let hub = w.radius * w.hub;
        // The hubcap's outer face, facing `-x`.
        let cap = [-w.width / 2.0 - 0.03 * w.radius, centre[1], centre[2]];
        let frame = FaceFrame {
            o: cap,
            u: [0.0, 0.0, hub],
            v: [0.0, hub, 0.0],
        };
        let joint = Joint {
            pivot: cap,
            axis: [1.0, 0.0, 0.0],
            operand: 0x1C,
        };
        let body = m.tris() as usize;
        for k in 0..5 {
            let mid = std::f32::consts::TAU * k as f32 / 5.0;
            let at = |r: f32, a: f32| [r * (mid + a).cos(), r * (mid + a).sin()];
            let ring = [
                at(0.28, -0.42),
                at(0.80, -0.36),
                at(0.80, 0.36),
                at(0.28, 0.42),
            ];
            let laid = m.try_decal_turning(&mut Budget(100), &frame, 0.001, &ring, RED, joint);
            assert_eq!(laid, Ok(true));
        }
        let mesh = m.finish_with([1.0; 3], FitMode::Exact);
        let [turning] = mesh.joints.as_slice() else {
            panic!("the marks share one joint: {:?}", mesh.joints);
        };
        assert_eq!(turning.operand, 0x1C);
        assert_eq!(turning.triangles, body..mesh.triangles.len());
        assert_eq!(mesh.decals, mesh.triangles.len() - body);
    }

    #[test]
    fn a_turning_decal_refuses_a_zero_operand_a_slanted_axis_and_a_turning_face() {
        let joint = Joint {
            pivot: [0.0, 1.0, 1.0],
            axis: [0.0, 0.0, 1.0],
            operand: 0x1C,
        };
        let mut m = cube();
        for (bad, error) in [
            (
                Joint {
                    operand: 0,
                    ..joint
                },
                JointError::ZeroOperand,
            ),
            (
                Joint {
                    axis: [0.6, 0.0, 0.8],
                    ..joint
                },
                JointError::NonPrincipalAxis,
            ),
        ] {
            let laid = m.try_decal_turning(
                &mut Budget(100),
                &front(),
                0.01,
                &square(0.25, 0.75),
                RED,
                bad,
            );
            assert_eq!(laid, Err(error));
        }
        assert_eq!(m.tris(), 12);
        let mut turning = Model::new();
        turning.add_joint(joint, cube()).unwrap();
        let laid = turning.try_decal_turning(
            &mut Budget(100),
            &front(),
            0.01,
            &square(0.25, 0.75),
            RED,
            joint,
        );
        assert_eq!(laid, Ok(false));
        assert_eq!(turning.tris(), 12);
    }

    /// Far from the origin a mark's area is lost to rounding unless measured from a corner.
    #[test]
    fn a_small_mark_far_from_the_origin_finds_the_face_under_it() {
        const FAR: f32 = 40.0;
        for k in 0..50 {
            let mut m = Model::new();
            let cube = Solid::cuboid(0.2, 0.2, 0.2).map(|p| [p[0] + FAR, p[1] + 0.1, p[2] + FAR]);
            m.add(cube, GREY, Look::Flat);
            // The top face, whose coordinates are both far out.
            let top = FaceFrame {
                o: [FAR - 0.1, 0.3, FAR + 0.1],
                u: [0.2, 0.0, 0.0],
                v: [0.0, 0.0, -0.2],
            };
            // A mark a centimetre across.
            let nudge = k as f32 * 0.011;
            let ring = square(0.3, 0.35).map(|[s, t]| [s + nudge, t + 0.7 * nudge]);
            assert!(m.try_decal(&mut Budget(100), &top, 0.01, &ring, RED));
            assert!(finish(m).decals > 0, "nudge {nudge}");
        }
    }

    #[test]
    #[should_panic(expected = "do not turn together")]
    fn a_decal_across_two_parts_is_refused() {
        let mut m = Model::new();
        let half = |x: f32| {
            let mut m = Model::new();
            m.add(
                Solid::cuboid(1.0, 2.0, 2.0).at([x, 0.0, 0.0]),
                GREY,
                Look::Flat,
            );
            m
        };
        m.push(half(-0.5));
        m.add_joint(hinge(), half(0.5)).unwrap();
        m.try_decal(&mut Budget(100), &front(), 0.01, &square(0.25, 0.75), RED);
    }
}
