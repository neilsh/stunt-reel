//! The modern look's spinning rotors and propellers: a translucent disc with the blades
//! smeared across the angle they swept over the tick before, in place of the arms the game
//! draws at film-tick rate, which strobe in a smooth clip (#2254).
//!
//! The spinners are found in the shape by [`find_spinners`], with no per-shape table; their
//! triangles leave the actor's opaque draw ([`leave_out`]) and are drawn blended after
//! everything opaque, with the disc, through `vs_modern_rotor`.

use std::collections::HashMap;
use std::rc::Rc;

use glam::{Mat4, Vec3};
use stunt_core::contracts::{SodModelIr, VERTEX_FLAG_LINE};
use stunt_core::scene::{
    ActorDraw, RelitShapes, SPIN_OPERAND, SPIN_PROBE, SPIN_STEPS, SpinClock, Spinner,
    find_spinners, pose_spinners, turn_about,
};
use stunt_core::sod::{AngleBank, ROLL_OPERAND, ShadeLight};

use crate::camera::eye_relative_matrix;
use crate::particles::RotorVertex;

/// Steps a tick at which a rotor's blur starts, and the steps over which it fades in from its
/// arms; Neil's ramp, 4 to 16.
pub(crate) const ROTOR_RAMP: (f32, f32) = (4.0, 12.0);
/// The disc's opacity at full speed, before its radial profile (`rotor_disc_profile`).
pub(crate) const ROTOR_DISC: f32 = 0.3;
/// The smear's opacity at full speed, shared among its copies (Neil's pick, 0.5).
pub(crate) const ROTOR_SMEAR: f32 = 0.5;
/// The fewest copies of the blades a smear draws.
const SMEAR_COPIES: u32 = 8;
/// The most copies of the blades a smear draws.
const SMEAR_COPIES_MAX: u32 = 64;
/// The sweep between a smear's copies, in radians (3 degrees).
const SMEAR_STEP: f32 = std::f32::consts::PI / 60.0;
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
                    pose_spinners(&found, &pose, &probe)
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
        let turn = f32::from(spin.step) * std::f32::consts::TAU / SPIN_STEPS;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a few dozen copies"
        )]
        let count = ((turn.abs() / SMEAR_STEP).ceil() as u32).clamp(SMEAR_COPIES, SMEAR_COPIES_MAX);
        #[expect(clippy::cast_precision_loss, reason = "a few dozen copies")]
        let copies = count as f32;
        for spinner in spinners.iter() {
            push_disc(&mut self.corners, spinner, &matrix, ROTOR_DISC * blur);
            // The blades as drawn fade from solid to one copy's share as the blur comes in.
            let front = 1.0 + (ROTOR_SMEAR / copies - 1.0) * blur;
            push_blades(&mut self.corners, &ir, spinner, &matrix, 0.0, front);
            for k in 1..count {
                #[expect(clippy::cast_precision_loss, reason = "a few dozen copies")]
                let back = -turn * k as f32 / copies;
                let alpha = ROTOR_SMEAR * blur / copies;
                push_blades(&mut self.corners, &ir, spinner, &matrix, back, alpha);
            }
        }
        true
    }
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

/// Pushes `spinner`'s triangles of `ir`, turned `angle` radians on, through `matrix` at
/// `alpha`; a screen-space line's are left out, as they need the line shader to widen them.
fn push_blades(
    corners: &mut Vec<RotorVertex>,
    ir: &SodModelIr,
    spinner: &Spinner,
    matrix: &Mat4,
    angle: f32,
    alpha: f32,
) {
    if alpha <= 0.004 {
        return;
    }
    for &first in &spinner.triangles {
        let Some(tri) = usize::try_from(first).ok().and_then(|f| {
            let end = f.checked_add(3)?;
            <[u32; 3]>::try_from(ir.indices.get(f..end)?).ok()
        }) else {
            continue;
        };
        let [Some(a), Some(b), Some(c)] = tri.map(|i| {
            let i = usize::try_from(i).ok()?;
            ir.vertices.get(i)
        }) else {
            continue;
        };
        let vertices = [a, b, c];
        if vertices.iter().any(|v| v.flags & VERTEX_FLAG_LINE != 0) {
            continue;
        }
        let points = vertices.map(|v| {
            let p = turn_about(v.position, spinner.pivot, spinner.axis, angle);
            matrix.transform_point3(Vec3::from_array(p))
        });
        let [a, b, c] = points;
        let normal = (b - a).cross(c - a).normalize_or_zero();
        for (p, v) in points.iter().zip(vertices) {
            corners.push(RotorVertex {
                position_alpha: [p.x, p.y, p.z, alpha],
                normal_radial: [normal.x, normal.y, normal.z, 0.0],
                info: [u32::from(v.palette_index), 0, 0, 0],
            });
        }
    }
}

/// Pushes `spinner`'s disc through `matrix` at `alpha`, before its radial profile: rings from
/// half its hub out to its radius, in its plane through its pivot.
fn push_disc(corners: &mut Vec<RotorVertex>, spinner: &Spinner, matrix: &Mat4, alpha: f32) {
    if alpha <= 0.004 {
        return;
    }
    let axis = Vec3::from_array(spinner.axis);
    let pivot = Vec3::from_array(spinner.pivot);
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let normal = matrix.transform_vector3(axis).normalize_or_zero();
    let inner = (spinner.hub / spinner.radius).clamp(0.0, 0.9) * 0.5;
    #[expect(clippy::cast_precision_loss, reason = "a few rings and segments")]
    let point = |ring: usize, segment: usize| {
        let t = inner + (1.0 - inner) * ring as f32 / DISC_RINGS as f32;
        let a = std::f32::consts::TAU * segment as f32 / DISC_SEGMENTS as f32;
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
    use super::*;

    #[test]
    fn the_blur_ramps_in_from_4_to_16_steps_a_tick_either_way() {
        assert!(rotor_spin(4).abs() < f32::EPSILON);
        assert!(rotor_spin(-3).abs() < f32::EPSILON);
        assert!((rotor_spin(10) - 0.5).abs() < 1e-6);
        assert!((rotor_spin(-16) - 1.0).abs() < f32::EPSILON);
        assert!((rotor_spin(i16::MIN) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn a_left_out_triangle_is_degenerate_and_the_rest_are_kept() {
        let mut indices = vec![0, 1, 2, 3, 4, 5, 6, 7, 8];
        leave_out(&mut indices, &[3, 99]);
        assert_eq!(indices, vec![0, 1, 2, 3, 3, 3, 6, 7, 8]);
    }
}
