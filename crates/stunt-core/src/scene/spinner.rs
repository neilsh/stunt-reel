//! Spinning rotors and propellers found in a decoded shape (#2254 prototype).
//!
//! A shape turns its rotor or propeller with a `ROT*` on bank operand `0x14`, the low byte
//! of film var 10 (`research/playone-exe/angle-bank.md` section 5). Decoding one pose twice,
//! with word `0x14` a quarter turn apart, moves exactly the spinning vertices; their motion
//! gives each spinner's axis, pivot and radius with no per-shape table.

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
    /// turn.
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
    /// Its blades: the runs of directions about the axis its outer vertices take, at least 1.
    pub blades: u32,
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

/// The spinners of a shape, from `decode`, which decodes it in a pose: the shape is decoded
/// in `bank` with word [`SPIN_OPERAND`] at a few values and a little on or back from each,
/// until a pair lays the shape out alike. Their triangles index that pair's layout; a decode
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
    for (first, tri) in (0u32..).step_by(3).zip(a.indices.chunks_exact(3)) {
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

/// `spinners`, found by [`find_spinners`], with their triangles taken from `pose`, a decode
/// of the shape, by `probe`, the same decode with word [`SPIN_OPERAND`] [`SPIN_PROBE`] on: a
/// triangle with a corner `probe` holds nowhere has turned, and goes to the spinner whose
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
    for (first, tri) in (0u32..).step_by(3).zip(pose.indices.chunks_exact(3)) {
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
        let chord = sub(*q, *p);
        let mid = scale(add(*p, *q), 0.5);
        let chord = if angle < 0.0 {
            scale(chord, -1.0)
        } else {
            chord
        };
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
    let mut points = Vec::new();
    for m in members {
        for k in 0..3 {
            let index = ir
                .indices
                .get(usize::try_from(m.first + k).ok()?)
                .copied()?;
            let v = ir.vertices.get(usize::try_from(index).ok()?)?;
            let r = axis_distance(v.position, pivot, axis);
            radius = radius.max(r);
            hub = hub.min(r);
            points.push(v.position);
            if let Some(c) = counts.get_mut(usize::from(v.palette_index)) {
                *c += 1;
            }
        }
    }
    let palette_index = (0..=255u8)
        .max_by_key(|&i| counts.get(usize::from(i)).copied().unwrap_or(0))
        .unwrap_or(0);
    let blades = blade_count(&points, pivot, axis, radius);
    (radius > 0.05).then(|| Spinner {
        pivot,
        axis,
        radius,
        hub,
        triangles: members.iter().map(|m| m.first).collect(),
        palette_index,
        blades,
    })
}

/// The runs of 5-degree directions about `axis` that `points` farther than 0.6 `radius` from it
/// take, at least 1.
fn blade_count(points: &[V3], pivot: V3, axis: V3, radius: f32) -> u32 {
    const BINS: usize = 72;
    let helper = if axis[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let Some(u) = normalize(cross(axis, helper)) else {
        return 1;
    };
    let v = cross(axis, u);
    let mut taken = [false; BINS];
    for &p in points {
        if axis_distance(p, pivot, axis) < 0.6 * radius {
            continue;
        }
        let r = sub(p, pivot);
        let angle = dot(r, v).atan2(dot(r, u)).rem_euclid(std::f32::consts::TAU);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "an angle in 0..TAU over 5 degrees"
        )]
        let bin = (angle / std::f32::consts::TAU * BINS as f32) as usize % BINS;
        if let Some(t) = taken.get_mut(bin) {
            *t = true;
        }
    }
    let runs = (0..BINS)
        .filter(|&i| taken.get(i) == Some(&true) && taken.get((i + BINS - 1) % BINS) != Some(&true))
        .count();
    u32::try_from(runs.max(1)).unwrap_or(1)
}
