//! How our own open models shade a face on a palette ramp, and the angle-bank words their moving
//! parts turn on.

/// The bank operand whose word is a propeller's phase, which every prop plane's `ROTZ` reads
/// (`stuntreel sod-census --rot`).
pub const PROPELLER_OPERAND: u16 = 0x14;

/// The bank operand whose word is film variable 12, the landing gear's angle
/// (`research/playone-exe/angle-bank.md` § 5.1).
pub const GEAR_OPERAND: u16 = 0x18;

/// The negation of [`GEAR_OPERAND`], for the gear leg mirrored across the centreline
/// (`research/playone-exe/angle-bank.md` § 5.1).
pub const GEAR_MIRROR_OPERAND: u16 = 0x1A;

/// A palette ramp a part is shaded on (`[I3]`): its first index, and the levels its faces span
/// from edge-on to facing [`LIGHT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Paint {
    pub(super) base: u8,
    pub(super) dim: u8,
    pub(super) bright: u8,
}

/// Fixed light direction our own models are shaded by: high, ahead and to the right.
pub(super) const LIGHT: [f32; 3] = [0.37, 0.84, 0.40];

/// [`shade`]'s level for a unit `normal` on `paint` as an 8.8 Gouraud value, keeping the
/// fraction between levels.
#[must_use]
pub(super) fn shade_8_8(normal: [f32; 3], paint: Paint) -> u16 {
    let lit = (normal[0] * LIGHT[0] + normal[1] * LIGHT[1] + normal[2] * LIGHT[2]).abs();
    let span = f32::from(paint.bright.saturating_sub(paint.dim));
    let level = f32::from(paint.base) + f32::from(paint.dim) + span * lit.clamp(0.0, 1.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "level is a palette index below 256, so times 256 fits u16"
    )]
    let value = (level * 256.0).round().min(f32::from(u16::MAX)) as u16;
    value
}

/// The index on `paint`'s ramp of a face with unit `normal`: its dim level edge-on to [`LIGHT`]
/// up to its bright level facing it or directly away, either side counting as the front of a
/// two-sided face.
#[must_use]
pub(super) fn shade(normal: [f32; 3], paint: Paint) -> u8 {
    let lit = (normal[0] * LIGHT[0] + normal[1] * LIGHT[1] + normal[2] * LIGHT[2]).abs();
    let span = f32::from(paint.bright.saturating_sub(paint.dim));
    let step = (span * lit.clamp(0.0, 1.0)).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "step is clamped to 0..=span, below 32"
    )]
    let step = step as u8;
    paint.base.saturating_add(paint.dim).saturating_add(step)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: Paint = Paint {
        base: 32,
        dim: 12,
        bright: 31,
    };

    #[test]
    fn a_face_toward_the_light_is_brighter_than_one_edge_on() {
        assert_eq!(shade([0.84, -0.37, 0.0], BODY), 44, "edge-on");
        assert_eq!(shade(LIGHT, BODY), 63);
        assert_eq!(
            shade(LIGHT.map(|v| -v), BODY),
            63,
            "the back of a two-sided face"
        );
        let fin = Paint {
            base: 16,
            dim: 7,
            bright: 13,
        };
        assert_eq!(shade(LIGHT, fin), 29, "the fin's brightest red");
    }
}
