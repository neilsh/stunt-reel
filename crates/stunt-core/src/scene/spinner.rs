//! Spinning rotors and propellers found in a decoded shape.
//!
//! A shape turns its rotor or propeller with a `ROT*` on bank operand `0x14`, the low byte
//! of film var 10 (`research/playone-exe/angle-bank.md` section 5). Decoding a pose twice,
//! with word `0x14` a few steps apart, moves exactly the spinning vertices; their motion gives
//! each spinner's axis, pivot and radius with no per-shape table
//! (`work/2026-12/2254_rotor-blur/journal.md`).

use crate::contracts::SodModelIr;
use crate::sod::AngleBank;

/// The bank operand a rotor or propeller turns on: var 10's low byte, shifted left 8.
pub const SPIN_OPERAND: u16 = 0x14;

/// Angle-bank steps in one turn of word [`SPIN_OPERAND`] (its high byte).
pub const SPIN_STEPS: f32 = 256.0;

/// The film variables a frame's spinners turn by.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpinClock {
    /// Var 10 at the frame: its low byte is word [`SPIN_OPERAND`]'s high byte.
    pub var10: u16,
    /// Var 10's change a tick, averaged over the 16 ticks before the frame, in steps of 1/256
    /// turn; before tick 16 the change since tick 0 over 16, so it reads low there.
    pub step: i16,
}

/// One rigid set of a shape's triangles that word [`SPIN_OPERAND`] turns.
#[derive(Debug, Clone, PartialEq)]
pub struct Spinner {
    /// A point on the axis, at the mean height of the spinner's vertices along it, in the
    /// model frame.
    pub pivot: [f32; 3],
    /// Unit axis: a rise of word [`SPIN_OPERAND`] turns the spinner anticlockwise about it.
    pub axis: [f32; 3],
    /// The farthest vertex's distance from the axis.
    pub radius: f32,
    /// The nearest vertex's distance from the axis.
    pub hub: f32,
    /// Each turned triangle's first index into [`SodModelIr::indices`].
    pub triangles: Vec<u32>,
    /// The palette index most of its vertices carry.
    pub palette_index: u8,
}

type V3 = [f32; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn length(a: V3) -> f32 {
    dot(a, a).sqrt()
}
fn normalize(a: V3) -> Option<V3> {
    let l = length(a);
    (l > 1e-9).then(|| scale(a, 1.0 / l))
}

/// The distance of `p` from the line through `pivot` along unit `axis`.
#[must_use]
pub fn axis_distance(p: V3, pivot: V3, axis: V3) -> f32 {
    let r = sub(p, pivot);
    length(sub(r, scale(axis, dot(r, axis))))
}

/// `p` turned by `angle` radians anticlockwise about the line through `pivot` along unit
/// `axis` (Rodrigues).
#[must_use]
pub fn turn_about(p: V3, pivot: V3, axis: V3, angle: f32) -> V3 {
    let r = sub(p, pivot);
    let (s, c) = angle.sin_cos();
    let turned = add(
        add(scale(r, c), scale(cross(axis, r), s)),
        scale(axis, dot(axis, r) * (1.0 - c)),
    );
    add(pivot, turned)
}

/// A triangle's spin estimate: its signed axis and a pivot on it.
#[derive(Debug, Clone, Copy)]
struct TriangleSpin {
    first: u32,
    axis: V3,
    pivot: V3,
}

/// Word [`SPIN_OPERAND`] values tried for a pose whose small turn lays the shape out alike.
const POSES: [u16; 8] = [
    0x2000, 0x5000, 0x9000, 0xC000, 0x3800, 0x6800, 0xA800, 0xE800,
];
/// Word [`SPIN_OPERAND`] offsets tried from each pose, nearest first.
const PARTNERS: [i16; 6] = [0x0200, -0x0200, 0x0400, -0x0400, 0x0100, -0x0100];
/// The turn [`pose_spinners`]' second decode takes: no rotor's symmetry repeats at it.
pub const SPIN_PROBE: u16 = 0x0B00;

/// The spinners of a shape, from `decode`, which decodes it in a pose.
///
/// The shape is decoded in `bank` with word [`SPIN_OPERAND`] at a few values and a little on
/// or back from each, until a pair lays the shape out alike. Their triangles index that pair's layout; a decode
/// in another pose takes its own from [`pose_spinners`]. Empty when no pair lays it out alike
/// or nothing moves.
///
/// A facing `OP_SORT` emits its branches in another order as the parts turn, and a turn can
/// weld or part vertices, so two decodes in different poses need not lay out alike.
#[must_use]
pub fn find_spinners(
    decode: impl Fn(AngleBank) -> Option<SodModelIr>,
    bank: AngleBank,
) -> Vec<Spinner> {
    for word in POSES {
        let Some(a) = decode(bank.with(SPIN_OPERAND, word)) else {
            return Vec::new();
        };
        let found = PARTNERS.iter().find_map(|&offset| {
            let b = decode(bank.with(SPIN_OPERAND, word.wrapping_add_signed(offset)))?;
            (a.vertices.len() == b.vertices.len() && a.indices == b.indices).then_some((offset, b))
        });
        if let Some((offset, b)) = found {
            return spinners_between(&a, &b, offset);
        }
    }
    Vec::new()
}

/// The spinners of `a`, laid out alike to `b`, which is `a` with word [`SPIN_OPERAND`]
/// `offset` on.
fn spinners_between(a: &SodModelIr, b: &SodModelIr, offset: i16) -> Vec<Spinner> {
    let angle = f32::from(offset >> 8) * std::f32::consts::TAU / SPIN_STEPS;
    let moved: Vec<bool> = a
        .vertices
        .iter()
        .zip(&b.vertices)
        .map(|(p, q)| length(sub(q.position, p.position)) > 1e-5)
        .collect();
    let at = |i: u32| -> Option<(V3, V3)> {
        let i = usize::try_from(i).ok()?;
        Some((a.vertices.get(i)?.position, b.vertices.get(i)?.position))
    };
    let mut spins = Vec::new();
    for (first, tri) in (0u32..).step_by(3).zip(a.indices.as_chunks::<3>().0) {
        if !tri
            .iter()
            .any(|&i| usize::try_from(i).ok().and_then(|i| moved.get(i)) == Some(&true))
        {
            continue;
        }
        let Some(points): Option<Vec<(V3, V3)>> = tri.iter().map(|&i| at(i)).collect() else {
            continue;
        };
        if let Some(spin) = triangle_spin(first, &points, angle) {
            spins.push(spin);
        }
    }
    cluster(a, spins)
}

/// `spinners`, found by [`find_spinners`], with their triangles taken from `pose`.
///
/// `pose` is a decode of the shape and `probe` the same decode with word [`SPIN_OPERAND`]
/// [`SPIN_PROBE`] on: a triangle with a corner `probe` holds nowhere has turned, and goes to the spinner whose
/// axis its corners lie nearest within its radius.
#[must_use]
pub fn pose_spinners(spinners: &[Spinner], pose: &SodModelIr, probe: &SodModelIr) -> Vec<Spinner> {
    let key = |p: V3| p.map(f32::to_bits);
    let still: std::collections::HashSet<[u32; 3]> =
        probe.vertices.iter().map(|v| key(v.position)).collect();
    let mut out: Vec<Spinner> = spinners
        .iter()
        .map(|s| Spinner {
            triangles: Vec::new(),
            ..s.clone()
        })
        .collect();
    for (first, tri) in (0u32..).step_by(3).zip(pose.indices.as_chunks::<3>().0) {
        let Some(corners): Option<Vec<V3>> = tri
            .iter()
            .map(|&i| Some(pose.vertices.get(usize::try_from(i).ok()?)?.position))
            .collect()
        else {
            continue;
        };
        if corners.iter().all(|&p| still.contains(&key(p))) {
            continue;
        }
        let nearest = out
            .iter_mut()
            .filter_map(|s| {
                let far = corners
                    .iter()
                    .map(|&p| {
                        let r = sub(p, s.pivot);
                        let along = dot(r, s.axis).abs();
                        axis_distance(p, s.pivot, s.axis).max(along)
                    })
                    .fold(0.0f32, f32::max);
                (far <= s.radius * 1.05 + 0.02).then_some((far / s.radius, s))
            })
            .min_by(|x, y| x.0.total_cmp(&y.0));
        if let Some((_, s)) = nearest {
            s.triangles.push(first);
        }
    }
    out
}

/// The axis and pivot a triangle's three vertices, before and after a turn of `angle` radians
/// (anticlockwise for a positive angle, under half a turn either way), give.
///
/// Each edge turns by the angle about the axis, so their crosses before and after sum along it,
/// signed by the turn's sense; a vertex on the axis stays put and is its own pivot.
fn triangle_spin(first: u32, points: &[(V3, V3)], angle: f32) -> Option<TriangleSpin> {
    let pairs = [(0, 1), (1, 2), (2, 0)];
    let sum = pairs
        .iter()
        .filter_map(|&(i, j)| {
            let (pi, qi) = points.get(i)?;
            let (pj, qj) = points.get(j)?;
            Some(cross(sub(*pi, *pj), sub(*qi, *qj)))
        })
        .fold([0.0; 3], add);
    let mut axis = normalize(sum)?;
    if angle < 0.0 {
        axis = scale(axis, -1.0);
    }
    // For a turn by `angle` anticlockwise about `axis`, the centre is the chord's midpoint plus
    // the chord turned a quarter, over twice the tangent of half the turn.
    let reach = 0.5 / (0.5 * angle.abs()).tan();
    let mut pivot = [0.0; 3];
    for (p, q) in points {
        let mid = scale(add(*p, *q), 0.5);
        let chord = scale(sub(*q, *p), angle.signum());
        pivot = add(pivot, add(mid, scale(cross(axis, chord), reach)));
    }
    #[expect(clippy::cast_precision_loss, reason = "three corners")]
    let n = points.len() as f32;
    Some(TriangleSpin {
        first,
        axis,
        pivot: scale(pivot, 1.0 / n),
    })
}

/// The triangles' spins grouped by a shared axis line.
fn cluster(ir: &SodModelIr, spins: Vec<TriangleSpin>) -> Vec<Spinner> {
    let mut groups: Vec<(V3, V3, Vec<TriangleSpin>)> = Vec::new();
    for spin in spins {
        let found = groups.iter_mut().find(|(axis, pivot, _)| {
            dot(*axis, spin.axis) > 0.98 && axis_distance(spin.pivot, *pivot, *axis) < 0.1
        });
        match found {
            Some((_, _, members)) => members.push(spin),
            None => groups.push((spin.axis, spin.pivot, vec![spin])),
        }
    }
    let mut found: Vec<Spinner> = groups
        .into_iter()
        .filter_map(|(_, _, members)| spinner(ir, &members))
        .collect();
    // A hub's sloped faces give tilted axes of their own: they join the spinner whose hub
    // holds them.
    found.sort_by(|a, b| b.radius.total_cmp(&a.radius));
    let mut kept: Vec<Spinner> = Vec::new();
    for small in found {
        let hub = kept.iter_mut().find(|big| {
            length(sub(small.pivot, big.pivot)) < 0.1 * big.radius + small.radius
                && small.radius < 0.4 * big.radius
        });
        match hub {
            Some(big) => big.triangles.extend(small.triangles),
            None => kept.push(small),
        }
    }
    kept
}

/// The spinner `members` make in `ir`: their mean axis and pivot, the reach of their corners
/// from the axis, and their commonest colour; `None` for one under 5 cm across.
fn spinner(ir: &SodModelIr, members: &[TriangleSpin]) -> Option<Spinner> {
    #[expect(clippy::cast_precision_loss, reason = "a few hundred triangles")]
    let n = members.len() as f32;
    let axis = normalize(members.iter().fold([0.0; 3], |s, m| add(s, m.axis)))?;
    let pivot = scale(
        members.iter().fold([0.0; 3], |s, m| add(s, m.pivot)),
        1.0 / n,
    );
    let mut radius = 0.0f32;
    let mut hub = f32::MAX;
    let mut counts = [0u32; 256];
    for m in members {
        for k in 0..3 {
            let index = ir
                .indices
                .get(usize::try_from(m.first.checked_add(k)?).ok()?)
                .copied()?;
            let v = ir.vertices.get(usize::try_from(index).ok()?)?;
            let r = axis_distance(v.position, pivot, axis);
            radius = radius.max(r);
            hub = hub.min(r);
            if let Some(c) = counts.get_mut(usize::from(v.palette_index)) {
                *c = c.saturating_add(1);
            }
        }
    }
    let palette_index = (0..=255u8)
        .max_by_key(|&i| counts.get(usize::from(i)).copied().unwrap_or(0))
        .unwrap_or(0);
    (radius > 0.05).then(|| Spinner {
        pivot,
        axis,
        radius,
        hub,
        triangles: members.iter().map(|m| m.first).collect(),
        palette_index,
    })
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{PI, TAU};

    use super::*;
    use crate::contracts::SodVertex;

    /// The rotor's axis passes through it; its blades sit at its height.
    const PIVOT: V3 = [1.0, 2.0, 0.0];
    /// The operand the test shape's wheel turns on.
    const WHEEL_OPERAND: u16 = 0x18;

    fn vertex(position: V3, palette_index: u8) -> SodVertex {
        SodVertex {
            position,
            normal: [0.0, 1.0, 0.0],
            palette_index,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        }
    }

    fn push(ir: &mut SodModelIr, corners: [V3; 3], palette_index: u8) {
        for p in corners {
            let index = u32::try_from(ir.vertices.len()).expect("a small shape");
            ir.vertices.push(vertex(p, palette_index));
            ir.indices.push(index);
        }
    }

    /// A test shape in `bank`: a still body triangle (first index 0), two blades turning about
    /// +y through [`PIVOT`] on word [`SPIN_OPERAND`] (3 and 6), and a wheel triangle turning
    /// about +x on word [`WHEEL_OPERAND`] (9).
    fn shape(bank: AngleBank) -> SodModelIr {
        let angle = |operand: u16| f32::from(bank.word(operand) >> 8) * TAU / SPIN_STEPS;
        let (rotor, wheel) = (angle(SPIN_OPERAND), angle(WHEEL_OPERAND));
        let mut ir = SodModelIr::new("ROTOR");
        push(&mut ir, [[0.0; 3], [2.0, 0.0, 0.0], [0.0, 0.0, 2.0]], 5);
        let at = |r: f32, a: f32| [PIVOT[0] + r * a.cos(), PIVOT[1], PIVOT[2] - r * a.sin()];
        for blade in [0.0, PI] {
            let a = rotor + blade;
            push(&mut ir, [at(0.2, a - 0.3), at(3.0, a), at(0.2, a + 0.3)], 7);
        }
        let spoke = |a: f32| [0.0, 0.5 + 0.5 * a.cos(), 2.0 + 0.5 * a.sin()];
        push(
            &mut ir,
            [[0.0, 0.5, 2.0], spoke(wheel), spoke(wheel + 1.0)],
            9,
        );
        ir
    }

    #[test]
    fn a_rotor_on_word_0x14_is_found_with_its_axis_pivot_and_radius() {
        let bank = AngleBank::REST.with(WHEEL_OPERAND, 0x4000);
        let found = find_spinners(|b| Some(shape(b)), bank);
        let [rotor] = found.as_slice() else {
            panic!("one spinner, got {found:?}");
        };
        assert_eq!(rotor.triangles, vec![3, 6]);
        assert_eq!(rotor.palette_index, 7);
        assert!(rotor.axis[1].abs() > 0.999, "axis {:?}", rotor.axis);
        assert!(
            axis_distance(PIVOT, rotor.pivot, rotor.axis) < 1e-3,
            "pivot {:?}",
            rotor.pivot
        );
        assert!((rotor.radius - 3.0).abs() < 1e-3, "radius {}", rotor.radius);
        assert!((rotor.hub - 0.2).abs() < 1e-3, "hub {}", rotor.hub);
    }

    #[test]
    fn a_pose_takes_the_triangles_its_probe_has_turned() {
        let found = find_spinners(|b| Some(shape(b)), AngleBank::REST);
        let bank = AngleBank::REST.with(SPIN_OPERAND, 0x3700);
        let pose = shape(bank);
        let probe = shape(bank.with(SPIN_OPERAND, 0x3700 + SPIN_PROBE));
        let posed = pose_spinners(&found, &pose, &probe);
        let [rotor] = posed.as_slice() else {
            panic!("one spinner, got {posed:?}");
        };
        assert_eq!(rotor.triangles, vec![3, 6]);
    }

    /// The test shape at rest, authored as an open model is: its blades and wheel turn by
    /// [`JointTurn`]s that [`crate::sod::pose_joints`] applies.
    fn authored() -> SodModelIr {
        use crate::contracts::{JointTurn, NodeKind, VisibilityCondition};
        let mut ir = shape(AngleBank::REST);
        let joints = [
            (SPIN_OPERAND, PIVOT, [0.0, 1.0, 0.0], 3, 6),
            (WHEEL_OPERAND, [0.0, 0.5, 2.0], [1.0, 0.0, 0.0], 9, 3),
        ];
        for (operand, pivot, axis, vertex_offset, vertex_count) in joints {
            ir.allocate_node(
                "PART",
                None,
                [0.0; 16],
                VisibilityCondition::Always,
                NodeKind::ArticulatedJoint {
                    joint_tag: String::new(),
                    rest_matrix: [0.0; 16],
                    turn: Some(JointTurn {
                        operand,
                        pivot,
                        axis,
                        vertex_offset,
                        vertex_count,
                    }),
                },
            );
        }
        ir
    }

    #[test]
    fn an_open_models_joint_turn_on_word_0x14_gives_the_same_rotor() {
        let ir = authored();
        let bank = AngleBank::REST.with(WHEEL_OPERAND, 0x4000);
        let posed = find_spinners(|b| crate::sod::pose_joints(&ir, b), bank);
        let decoded = find_spinners(|b| Some(shape(b)), bank);
        let ([open], [game]) = (posed.as_slice(), decoded.as_slice()) else {
            panic!("one spinner each, got {posed:?} and {decoded:?}");
        };
        assert_eq!(open.triangles, game.triangles);
        assert_eq!(open.palette_index, game.palette_index);
        assert!(open.axis[1].abs() > 0.999, "axis {:?}", open.axis);
        assert!((open.radius - game.radius).abs() < 1e-3);
        assert!(axis_distance(PIVOT, open.pivot, open.axis) < 1e-3);
    }

    #[test]
    fn a_shape_that_turns_nothing_on_word_0x14_has_no_spinners() {
        let still = |bank: AngleBank| Some(shape(bank.with(SPIN_OPERAND, 0)));
        assert!(find_spinners(still, AngleBank::REST).is_empty());
    }

    #[test]
    fn a_point_is_turned_about_an_axis_through_a_pivot() {
        let p = turn_about([2.0, 5.0, 0.0], PIVOT, [0.0, 1.0, 0.0], PI / 2.0);
        assert!(
            (p[0] - 1.0).abs() < 1e-5 && (p[1] - 5.0).abs() < 1e-5 && (p[2] + 1.0).abs() < 1e-5,
            "{p:?}"
        );
    }
}
