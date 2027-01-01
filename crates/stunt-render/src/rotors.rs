//! The modern look's spinning rotors and propellers: a translucent disc with the blades
//! smeared across the angle they swept over the tick before, in place of the arms the game
//! draws at film-tick rate, which strobe in a smooth clip (#2254).
//!
//! The smear is one disc whose opacity at each point is the share of the sweep the blades cover
//! there, so it has no copies of the blade to show apart (#3786).
//!
//! The spinners are found in the shape by [`find_spinners`], with no per-shape table; their
//! triangles leave the actor's opaque draw ([`leave_out`]) and are drawn blended after
//! everything opaque, with the disc, through `vs_modern_rotor`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::f32::consts::TAU;
use std::rc::Rc;

use glam::{Mat4, Vec2, Vec3};
use stunt_core::contracts::{SodModelIr, VERTEX_FLAG_LINE};
use stunt_core::scene::{
    ActorDraw, RelitShapes, SPIN_OPERAND, SPIN_PROBE, SPIN_STEPS, SpinClock, Spinner,
    axis_distance, find_spinners, pose_spinners,
};
use stunt_core::sod::{AngleBank, ROLL_OPERAND, ShadeLight};

use crate::camera::eye_relative_matrix;
use crate::particles::RotorVertex;

/// Steps a tick at which a rotor's blur starts, and the steps over which it fades in from its
/// arms; Neil's ramp, 4 to 16.
pub(crate) const ROTOR_RAMP: (f32, f32) = (4.0, 12.0);
/// The disc's opacity at full speed, before its radial profile (`rotor_disc_profile`).
pub(crate) const ROTOR_DISC: f32 = 0.3;
/// The smear's opacity at full speed where the blades cover the whole sweep. Where they cover
/// little of it, this is about as dense as the copies of both windings Neil picked in #2254.
pub(crate) const ROTOR_SMEAR: f32 = 1.0;
/// Rings and segments of a rotor's smear: 2.5 degrees a segment.
const SMEAR_RINGS: usize = 24;
const SMEAR_SEGMENTS: usize = 144;
/// The most steps a tick a rotor can be seen to turn: half a turn.
const STEPS_SEEN_MAX: u16 = 128;
/// The steps a tick a smear sweeps for more than [`STEPS_SEEN_MAX`]. A cut can jump var 10,
/// which reads as several turns a tick and would thin the blades away.
const JUMP_SWEEP_STEPS: i16 = 40;
/// The share of a spinner's radius within which a triangle is its hub, such as a nose cone:
/// it looks alike at any turn, so it stays solid in the actor's opaque draw.
const HUB_REACH: f32 = 0.2;
/// The least opacity worth drawing.
const FAINT: f32 = 0.004;
/// The most entries each cache keeps before it drops them all.
const CACHE_MAX: usize = 64;
/// Rings and segments of a rotor's disc.
const DISC_RINGS: usize = 8;
const DISC_SEGMENTS: usize = 48;

/// How far a rotor turning `step` angle steps a tick has blurred, 0 (its arms) to 1.
#[must_use]
pub(crate) fn rotor_spin(step: i16) -> f32 {
    ((f32::from(step.unsigned_abs().min(255)) - ROTOR_RAMP.0) / ROTOR_RAMP.1).clamp(0.0, 1.0)
}

/// A scene's spinners, found once per shape and pose, and a frame's blended rotor triangles.
#[derive(Debug, Default)]
pub(crate) struct Rotors {
    /// Each shape's spinners by its bank with word `0x14` and the wheel word cleared
    /// ([`find_spinners`]).
    found: HashMap<(u16, AngleBank), Rc<Vec<Spinner>>>,
    /// Each shape's spinners with their triangles in a pose, by the light and bank it is
    /// decoded in ([`pose_spinners`]).
    posed: HashMap<(u16, ShadeLight, AngleBank), Rc<Vec<Spinner>>>,
    /// The frame's blended triangles, three corners each.
    corners: Vec<RotorVertex>,
}

impl Rotors {
    /// Drops the last frame's triangles.
    pub(crate) fn clear(&mut self) {
        self.corners.clear();
    }

    /// The frame's blended triangles, three corners each.
    #[must_use]
    pub(crate) fn corners(&self) -> &[RotorVertex] {
        &self.corners
    }

    /// Shape `shape_id`'s spinners decoded from `relit` under `light` in `bank`'s pose, their
    /// triangles indexing that decode; empty for a shape that turns nothing on word `0x14`.
    pub(crate) fn posed(
        &mut self,
        relit: &RelitShapes,
        shape_id: u16,
        light: ShadeLight,
        bank: AngleBank,
    ) -> Rc<Vec<Spinner>> {
        // Neither a propeller's step nor a wheel's angle changes which triangles spin.
        let shape_key = (shape_id, bank.with(SPIN_OPERAND, 0).with(ROLL_OPERAND, 0));
        if self.found.len() >= CACHE_MAX && !self.found.contains_key(&shape_key) {
            self.found.clear();
        }
        let found = Rc::clone(self.found.entry(shape_key).or_insert_with(|| {
            let scene_light = relit.light();
            Rc::new(find_spinners(
                |b| relit.decode(shape_id, scene_light, b),
                shape_key.1,
            ))
        }));
        if found.is_empty() {
            return found;
        }
        let key = (shape_id, light, bank);
        if self.posed.len() >= CACHE_MAX && !self.posed.contains_key(&key) {
            self.posed.clear();
        }
        Rc::clone(self.posed.entry(key).or_insert_with(|| {
            let probe = bank.with(
                SPIN_OPERAND,
                bank.word(SPIN_OPERAND).wrapping_add(SPIN_PROBE),
            );
            let posed = relit
                .decode(shape_id, light, bank)
                .zip(relit.decode(shape_id, light, probe))
                .map_or_else(Vec::new, |(pose, probe)| {
                    let mut spinners = pose_spinners(&found, &pose, &probe);
                    for spinner in &mut spinners {
                        leave_hub(spinner, &pose);
                    }
                    spinners
                });
            Rc::new(posed)
        }))
    }

    /// Adds `actor`'s spinners' disc and smeared blades, seen from `eye` as `spin` turns them,
    /// to [`Self::corners`], its shape decoded from `relit`; whether it has any, so they leave
    /// its opaque draw.
    pub(crate) fn blur(
        &mut self,
        relit: &RelitShapes,
        eye: Vec3,
        spin: SpinClock,
        actor: &ActorDraw,
    ) -> bool {
        let spinners = self.posed(relit, actor.shape_id, actor.light, actor.bank);
        let Some(ir) = relit
            .decode(actor.shape_id, actor.light, actor.bank)
            .filter(|_| !spinners.is_empty())
        else {
            return false;
        };
        let matrix = Mat4::from_cols_array(&eye_relative_matrix(eye, &actor.world_matrix));
        let blur = rotor_spin(spin.step);
        let turn = smear_turn(spin.step);
        for spinner in spinners.iter() {
            push_disc(&mut self.corners, spinner, &matrix, ROTOR_DISC * blur);
            let blades = blade_triangles(&ir, spinner);
            // The blades as drawn fade out as the blur comes in.
            push_blades(&mut self.corners, &blades, &matrix, 1.0 - blur);
            let smear = ROTOR_SMEAR * blur;
            push_smear(&mut self.corners, spinner, &blades, &matrix, turn, smear);
        }
        true
    }
}

/// The angle a smear sweeps back, in radians, for a rotor turning `step` angle steps a tick.
fn smear_turn(step: i16) -> f32 {
    let swept = if step.unsigned_abs() > STEPS_SEEN_MAX {
        JUMP_SWEEP_STEPS * step.signum()
    } else {
        step
    };
    f32::from(swept) * TAU / SPIN_STEPS
}

/// Drops from `spinner` the triangles of `ir` that lie wholly in its hub ([`HUB_REACH`]).
fn leave_hub(spinner: &mut Spinner, ir: &SodModelIr) {
    let (pivot, axis) = (spinner.pivot, spinner.axis);
    let reach = HUB_REACH * spinner.radius;
    spinner.triangles.retain(|&first| {
        usize::try_from(first)
            .ok()
            .and_then(|first| ir.indices.get(first..first.checked_add(3)?))
            .is_some_and(|tri| {
                tri.iter().any(|&i| {
                    usize::try_from(i)
                        .ok()
                        .and_then(|i| ir.vertices.get(i))
                        .is_some_and(|v| axis_distance(v.position, pivot, axis) > reach)
                })
            })
    });
}

/// Makes each triangle starting at `triangles` (first indices) of `indices` degenerate, so it
/// draws nothing and the shape's layout is kept.
pub(crate) fn leave_out(indices: &mut [u32], triangles: &[u32]) {
    for &first in triangles {
        let Ok(first) = usize::try_from(first) else {
            continue;
        };
        if let Some(tri) = first
            .checked_add(3)
            .and_then(|end| indices.get_mut(first..end))
            && let Some(&keep) = tri.first()
        {
            tri.fill(keep);
        }
    }
}

/// One blade triangle in the model frame.
#[derive(Clone, Copy, Debug)]
struct Blade {
    points: [Vec3; 3],
    palette: u8,
}

/// `spinner`'s triangles of `ir`; a screen-space line's are left out, as they need the line
/// shader to widen them.
fn blade_triangles(ir: &SodModelIr, spinner: &Spinner) -> Vec<Blade> {
    spinner
        .triangles
        .iter()
        .filter_map(|&first| {
            let first = usize::try_from(first).ok()?;
            let tri = ir.indices.get(first..first.checked_add(3)?)?;
            let [a, b, c] = <[u32; 3]>::try_from(tri)
                .ok()?
                .map(|i| ir.vertices.get(usize::try_from(i).ok()?));
            let vertices = [a?, b?, c?];
            vertices
                .iter()
                .all(|v| v.flags & VERTEX_FLAG_LINE == 0)
                .then(|| Blade {
                    points: vertices.map(|v| Vec3::from_array(v.position)),
                    palette: vertices[0].palette_index,
                })
        })
        .collect()
}

/// Pushes `blades` through `matrix` at `alpha`, once for the two windings of a face the game
/// draws from both sides.
fn push_blades(corners: &mut Vec<RotorVertex>, blades: &[Blade], matrix: &Mat4, alpha: f32) {
    if alpha <= FAINT {
        return;
    }
    let mut drawn = HashSet::new();
    for blade in blades {
        let mut key = blade
            .points
            .map(|p| p.to_array().map(|c| (c + 0.0).to_bits()));
        key.sort_unstable();
        if !drawn.insert(key) {
            continue;
        }
        let [a, b, c] = blade.points.map(|p| matrix.transform_point3(p));
        let normal = (b - a).cross(c - a).normalize_or_zero();
        for p in [a, b, c] {
            corners.push(RotorVertex {
                position_alpha: [p.x, p.y, p.z, alpha],
                normal_radial: [normal.x, normal.y, normal.z, 0.0],
                info: [u32::from(blade.palette), 0, 0, 0],
            });
        }
    }
}

/// The two directions that span a spinner's disc, `v` a quarter turn on from `u` about `axis`.
fn disc_basis(axis: Vec3) -> (Vec3, Vec3) {
    let u = axis.any_orthonormal_vector();
    (u, axis.cross(u))
}

/// Whether `p` is inside the triangle `[a, b, c]`, either winding.
fn inside(p: Vec2, [a, b, c]: [Vec2; 3]) -> bool {
    let sides = [(a, b), (b, c), (c, a)].map(|(from, to)| (to - from).perp_dot(p - from));
    sides.iter().all(|&s| s >= 0.0) || sides.iter().all(|&s| s <= 0.0)
}

/// Adds to `arcs` the angles, each from and to within 0 to a turn, over which the circle of
/// `radius` about the origin runs inside `triangle`.
fn circle_arcs(triangle: [Vec2; 3], radius: f32, arcs: &mut Vec<(f32, f32)>) {
    let [a, b, c] = triangle;
    // One seen edge on covers nothing.
    if (b - a).perp_dot(c - a).abs() <= 1e-9 {
        return;
    }
    let mut cuts = Vec::with_capacity(6);
    for (from, to) in [(a, b), (b, c), (c, a)] {
        let edge = to - from;
        let (qa, qb) = (edge.length_squared(), from.dot(edge));
        let root = qb * qb - qa * (from.length_squared() - radius * radius);
        if qa <= 0.0 || root <= 0.0 {
            continue;
        }
        for t in [(-qb - root.sqrt()) / qa, (-qb + root.sqrt()) / qa] {
            if (0.0..=1.0).contains(&t) {
                let p = from + edge * t;
                cuts.push(p.y.atan2(p.x).rem_euclid(TAU));
            }
        }
    }
    cuts.sort_unstable_by(f32::total_cmp);
    let (Some(&first), Some(&last)) = (cuts.first(), cuts.last()) else {
        // The circle is wholly inside or wholly outside.
        if inside(Vec2::new(radius, 0.0), triangle) {
            arcs.push((0.0, TAU));
        }
        return;
    };
    let mut keep = |from: f32, to: f32| {
        let mid = Vec2::from_angle(f32::midpoint(from, to)) * radius;
        if to > from && inside(mid, triangle) {
            if to <= TAU {
                arcs.push((from, to));
            } else if from >= TAU {
                arcs.push((from - TAU, to - TAU));
            } else {
                arcs.extend([(from, TAU), (0.0, to - TAU)]);
            }
        }
    };
    for pair in cuts.windows(2) {
        if let &[from, to] = pair {
            keep(from, to);
        }
    }
    keep(last, first + TAU);
}

/// One ring of a smear: where the blades are on its circle, and their main colour there.
struct Ring {
    /// Disjoint arcs from 0 to a turn, in order.
    arcs: Vec<(f32, f32)>,
    /// Of the colours on at least half as much of the circle as the commonest there, the one
    /// with the least area on the blades: a marking, such as a red tip, over its base.
    palette: u8,
}

/// `arcs` joined into disjoint arcs, in order.
fn join(mut arcs: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    arcs.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut joined: Vec<(f32, f32)> = Vec::with_capacity(arcs.len());
    for (from, to) in arcs {
        match joined.last_mut() {
            Some(last) if from <= last.1 => last.1 = last.1.max(to),
            _ => joined.push((from, to)),
        }
    }
    joined
}

/// The radians of the circle `arcs` cover, each counted once.
fn covered(arcs: &[(f32, f32)]) -> f32 {
    arcs.iter().map(|(from, to)| to - from).sum()
}

/// The ring of `radius` through `blades`, each a triangle in the disc plane with its colour.
fn ring_of(blades: &[([Vec2; 3], u8)], radius: f32) -> Ring {
    let mut arcs = Vec::new();
    let mut by_colour: BTreeMap<u8, Vec<(f32, f32)>> = BTreeMap::new();
    let mut areas = [0.0f32; 256];
    for &([a, b, c], palette) in blades {
        let before = arcs.len();
        circle_arcs([a, b, c], radius, &mut arcs);
        let own = arcs.iter().skip(before);
        by_colour.entry(palette).or_default().extend(own);
        if let Some(sum) = areas.get_mut(usize::from(palette)) {
            *sum += (b - a).perp_dot(c - a).abs();
        }
    }
    let lengths: Vec<(u8, f32)> = by_colour
        .into_iter()
        .map(|(palette, own)| (palette, covered(&join(own))))
        .collect();
    let most = lengths.iter().map(|&(_, l)| l).fold(0.0, f32::max);
    let area = |i: u8| areas.get(usize::from(i)).copied().unwrap_or(0.0);
    let palette = lengths
        .iter()
        .filter(|&&(_, l)| l > 0.0 && l >= 0.5 * most)
        .map(|&(i, _)| i)
        .min_by(|&a, &b| area(a).total_cmp(&area(b)))
        .unwrap_or(0);
    Ring {
        arcs: join(arcs),
        palette,
    }
}

/// The share of the sweep from `angle` on through `turn` radians (either way, under a turn) that
/// `arcs` cover.
fn swept_cover(arcs: &[(f32, f32)], angle: f32, turn: f32) -> f32 {
    let length = turn.abs();
    let low = (angle + turn.min(0.0)).rem_euclid(TAU);
    let covered: f32 = arcs
        .iter()
        .flat_map(|&(from, to)| [(from, to), (from + TAU, to + TAU)])
        .map(|(from, to)| (to.min(low + length) - from.max(low)).max(0.0))
        .sum();
    (covered / length).min(1.0)
}

/// Pushes the smear of `spinner`'s `blades` through `matrix`: a disc in its plane whose opacity
/// at each point is `alpha` times the share of `turn` radians back that the blades cover there.
fn push_smear(
    corners: &mut Vec<RotorVertex>,
    spinner: &Spinner,
    blades: &[Blade],
    matrix: &Mat4,
    turn: f32,
    alpha: f32,
) {
    if alpha <= FAINT || turn == 0.0 {
        return;
    }
    let axis = Vec3::from_array(spinner.axis);
    let pivot = Vec3::from_array(spinner.pivot);
    let (u, v) = disc_basis(axis);
    let flat: Vec<([Vec2; 3], u8)> = blades
        .iter()
        .map(|blade| {
            let points = blade
                .points
                .map(|p| Vec2::new((p - pivot).dot(u), (p - pivot).dot(v)));
            (points, blade.palette)
        })
        .collect();
    let normal = matrix.transform_vector3(axis).normalize_or_zero();
    // The first ring just off the axis and the last just inside the tips: on them a circle
    // meets the blades at points alone.
    #[expect(clippy::cast_precision_loss, reason = "a few rings")]
    let radius_of =
        |ring: usize| spinner.radius * (ring as f32 / SMEAR_RINGS as f32).clamp(0.004, 0.996);
    let rings: Vec<Ring> = (0..=SMEAR_RINGS)
        .map(|ring| ring_of(&flat, radius_of(ring)))
        .collect();
    #[expect(clippy::cast_precision_loss, reason = "a few hundred segments")]
    let angle_of = |segment: usize| TAU * segment as f32 / SMEAR_SEGMENTS as f32;
    let point = |ring: usize, segment: usize| {
        let angle = angle_of(segment);
        let cover = rings
            .get(ring)
            .map_or(0.0, |r| swept_cover(&r.arcs, angle, turn));
        let local = pivot + (u * angle.cos() + v * angle.sin()) * radius_of(ring);
        (matrix.transform_point3(local), alpha * cover)
    };
    for (ring, (inner, outer)) in rings.iter().zip(rings.iter().skip(1)).enumerate() {
        // A ring the blades miss takes the other's colour.
        let palette = if inner.arcs.is_empty() {
            outer.palette
        } else {
            inner.palette
        };
        for segment in 0..SMEAR_SEGMENTS {
            // ring is below SMEAR_RINGS and segment below SMEAR_SEGMENTS.
            let quad = [
                point(ring, segment),
                point(ring + 1, segment),
                point(ring + 1, segment + 1),
                point(ring, segment + 1),
            ];
            if quad.iter().all(|&(_, a)| a <= FAINT) {
                continue;
            }
            #[expect(clippy::cast_precision_loss, reason = "a few rings")]
            let t = |ring: usize| ring as f32 / SMEAR_RINGS as f32;
            for i in [0, 1, 2, 0, 2, 3] {
                let Some(&(p, a)) = quad.get(i) else {
                    continue;
                };
                let radial = t(if i == 1 || i == 2 { ring + 1 } else { ring });
                corners.push(RotorVertex {
                    position_alpha: [p.x, p.y, p.z, a],
                    normal_radial: [normal.x, normal.y, normal.z, radial],
                    info: [u32::from(palette), 0, 0, 0],
                });
            }
        }
    }
}

/// Pushes `spinner`'s disc through `matrix` at `alpha`, before its radial profile: rings from
/// half its hub out to its radius, in its plane through its pivot.
fn push_disc(corners: &mut Vec<RotorVertex>, spinner: &Spinner, matrix: &Mat4, alpha: f32) {
    if alpha <= FAINT {
        return;
    }
    let axis = Vec3::from_array(spinner.axis);
    let pivot = Vec3::from_array(spinner.pivot);
    let (u, v) = disc_basis(axis);
    let normal = matrix.transform_vector3(axis).normalize_or_zero();
    let inner = (spinner.hub / spinner.radius).clamp(0.0, 0.9) * 0.5;
    #[expect(clippy::cast_precision_loss, reason = "a few rings and segments")]
    let point = |ring: usize, segment: usize| {
        let t = inner + (1.0 - inner) * ring as f32 / DISC_RINGS as f32;
        let a = TAU * segment as f32 / DISC_SEGMENTS as f32;
        let local = pivot + (u * a.cos() + v * a.sin()) * t * spinner.radius;
        (matrix.transform_point3(local), t)
    };
    for ring in 0..DISC_RINGS {
        for segment in 0..DISC_SEGMENTS {
            // ring is below DISC_RINGS and segment below DISC_SEGMENTS, so each + 1 stays in range.
            let quad = [
                point(ring, segment),
                point(ring + 1, segment),
                point(ring + 1, segment + 1),
                point(ring, segment + 1),
            ];
            for i in [0, 1, 2, 0, 2, 3] {
                let Some(&(p, t)) = quad.get(i) else {
                    continue;
                };
                corners.push(RotorVertex {
                    position_alpha: [p.x, p.y, p.z, alpha],
                    normal_radial: [normal.x, normal.y, normal.z, t],
                    info: [u32::from(spinner.palette_index), 1, 0, 0],
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use stunt_core::contracts::SodVertex;

    use super::*;

    #[test]
    fn the_blur_ramps_in_from_4_to_16_steps_a_tick_either_way() {
        assert!(rotor_spin(4).abs() < f32::EPSILON);
        assert!(rotor_spin(-3).abs() < f32::EPSILON);
        assert!((rotor_spin(10) - 0.5).abs() < 1e-6);
        assert!((rotor_spin(-16) - 1.0).abs() < f32::EPSILON);
        assert!((rotor_spin(i16::MIN) - 1.0).abs() < f32::EPSILON);
    }

    /// A blade from 1 to 6 out along +x, 2 wide at its tip, in one winding.
    fn blade(points: [[f32; 2]; 3]) -> Blade {
        Blade {
            points: points.map(|[x, y]| Vec3::new(x, y, 0.0)),
            palette: 7,
        }
    }

    const TAPERED: [[f32; 2]; 3] = [[1.0, 0.0], [6.0, -1.0], [6.0, 1.0]];

    #[test]
    fn a_face_drawn_from_both_sides_blends_once() {
        let [a, b, c] = TAPERED;
        let mut corners = Vec::new();
        let both = [blade(TAPERED), blade([a, c, b])];
        push_blades(&mut corners, &both, &Mat4::IDENTITY, 0.5);
        assert_eq!(corners.len(), 3);
        corners.clear();
        let two = [blade(TAPERED), blade([a, b, [6.0, 2.0]])];
        push_blades(&mut corners, &two, &Mat4::IDENTITY, 0.5);
        assert_eq!(corners.len(), 6);
    }

    #[test]
    fn a_circle_crosses_a_blade_over_one_arc_across_the_zero_angle() {
        let flat = TAPERED.map(Vec2::from_array);
        let ring = ring_of(&[(flat, 7), (flat, 7)], 3.5);
        // The edge y = (x - 1) / 5 meets the circle of 3.5 at this angle.
        let half = 0.141_333f32;
        assert_eq!(ring.palette, 7);
        assert_eq!(ring.arcs.len(), 2, "{:?}", ring.arcs);
        assert!((ring.arcs[0].1 - half).abs() < 1e-3, "{:?}", ring.arcs);
        assert!(
            (ring.arcs[1].0 - (TAU - half)).abs() < 1e-3,
            "{:?}",
            ring.arcs
        );
        // Inside the blade's reach it misses; a triangle round the axis covers the turn.
        assert!(ring_of(&[(flat, 7)], 0.5).arcs.is_empty());
        let round = [[-3.0, -3.0], [3.0, -3.0], [0.0, 4.0]].map(Vec2::from_array);
        assert_eq!(ring_of(&[(round, 7)], 0.5).arcs, vec![(0.0, TAU)]);
    }

    #[test]
    fn a_marking_colours_the_ring_it_shares_with_its_base() {
        let flat = TAPERED.map(Vec2::from_array);
        let tip = [[5.0, -0.8], [6.0, -1.0], [6.0, 1.0]].map(Vec2::from_array);
        let both = [(flat, 0), (tip, 23), (flat, 0)];
        assert_eq!(ring_of(&both, 5.9).palette, 23);
        assert_eq!(ring_of(&both, 3.0).palette, 0);
    }

    #[test]
    fn the_swept_cover_is_the_share_of_the_sweep_the_blades_took() {
        let arcs = [(1.0, 1.2)];
        // Turning on, the blade was back from where it is.
        assert!((swept_cover(&arcs, 0.8, 0.4) - 0.5).abs() < 1e-6);
        assert!((swept_cover(&arcs, 1.4, -0.4) - 0.5).abs() < 1e-6);
        assert!(swept_cover(&arcs, 1.4, 0.4).abs() < 1e-6);
        // A sweep that crosses the zero angle.
        assert!((swept_cover(&[(0.0, 0.1)], TAU - 0.1, 0.4) - 0.25).abs() < 1e-5);
    }

    #[test]
    fn a_hub_stays_in_the_opaque_draw_and_the_blades_leave_it() {
        let points: [[f32; 2]; 6] = [
            [0.0, 0.0],
            [0.8, 0.0],
            [0.0, 0.8],
            [1.0, 0.0],
            [6.0, -1.0],
            [6.0, 1.0],
        ];
        let mut ir = SodModelIr::new("ROTOR");
        ir.vertices = points
            .map(|[x, y]| SodVertex {
                position: [x, y, 0.0],
                normal: [0.0, 0.0, 1.0],
                palette_index: 7,
                flags: 0,
                scenery_class: 0,
                decal_tie: 0,
                list_rank: 0,
                floor_bias: 0.0,
                true_colour: [0; 4],
                smooth_normal: [0; 4],
            })
            .to_vec();
        ir.indices = (0..6).collect();
        let mut spinner = Spinner {
            pivot: [0.0; 3],
            axis: [0.0, 0.0, 1.0],
            radius: 6.1,
            hub: 0.0,
            triangles: vec![0, 3],
            palette_index: 7,
        };
        leave_hub(&mut spinner, &ir);
        assert_eq!(spinner.triangles, vec![3]);
    }

    #[test]
    fn a_fast_rotor_sweeps_its_own_step_and_a_jump_in_var_10_does_not() {
        assert!((smear_turn(-16) + TAU / 16.0).abs() < 1e-6);
        assert!((smear_turn(64) - TAU / 4.0).abs() < 1e-6);
        assert!((smear_turn(-128) + TAU / 2.0).abs() < 1e-6);
        assert!((smear_turn(1362) - smear_turn(40)).abs() < f32::EPSILON);
        assert!((smear_turn(i16::MIN) - smear_turn(-40)).abs() < f32::EPSILON);
    }

    #[test]
    fn a_ring_through_two_three_or_four_blades_has_an_arc_for_each() {
        for blades in [2u8, 3, 4] {
            // Turned off the zero angle, where an arc would be cut in two.
            let turned: Vec<([Vec2; 3], u8)> = (0..blades)
                .map(|k| {
                    let by = Vec2::from_angle(0.5 + TAU * f32::from(k) / f32::from(blades));
                    (TAPERED.map(|p| by.rotate(Vec2::from_array(p))), 7)
                })
                .collect();
            let ring = ring_of(&turned, 3.5);
            assert_eq!(ring.arcs.len(), usize::from(blades), "{:?}", ring.arcs);
        }
    }

    #[test]
    fn a_left_out_triangle_is_degenerate_and_the_rest_are_kept() {
        let mut indices = vec![0, 1, 2, 3, 4, 5, 6, 7, 8];
        leave_out(&mut indices, &[3, 99]);
        assert_eq!(indices, vec![0, 1, 2, 3, 3, 3, 6, 7, 8]);
    }
}
