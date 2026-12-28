//! The view matrix `PLAYONE` projects with (image `0x1260..0x1305`).
//!
//! The camera's rotation from its slot's angle words, transposed and zoomed by the lens
//! (`research/playone-exe/lod.md` § 2.2).

use super::light::{angle_words, sin_q15};
use crate::contracts::trajectory::lens_words;

/// The rotation `Ry(-yaw) · Rx(pitch) · Rz(roll)` the builder `0x8725` forms from angle words
/// `[roll, pitch, yaw]`, row-major in `DOS` axes at 1.0 = 32767.
///
/// Each word indexes the 4096-step tables by its top 12 bits, and each Q15 product is floored
/// as `imul; shl ax, 1; rcl dx, 1` does, so an angle of zero gives 32766, not 32767.
#[must_use]
#[expect(
    clippy::arithmetic_side_effects,
    reason = "table words are within ±32767, so each product and two-product sum fits in i32"
)]
pub(super) fn rotation_matrix(words: [u16; 3]) -> [[i32; 3]; 3] {
    let [a, b, c] = words.map(|w| w >> 4);
    let sin = |i: u16| i32::from(sin_q15(i));
    let cos = |i: u16| i32::from(sin_q15(i.wrapping_add(1024)));
    // The high word of a doubled 32-bit product or sum: the Q15 product, floored.
    let q15 = |p: i32| p >> 15;
    let sin_yaw_sin_pitch = q15(sin(c) * sin(b));
    let cos_yaw_sin_pitch = q15(cos(c) * sin(b));
    [
        [
            q15(cos(a) * cos(c) - sin(a) * sin_yaw_sin_pitch),
            -q15(cos(a) * sin_yaw_sin_pitch + sin(a) * cos(c)),
            -q15(sin(c) * cos(b)),
        ],
        [q15(sin(a) * cos(b)), q15(cos(a) * cos(b)), -sin(b)],
        [
            q15(sin(a) * cos_yaw_sin_pitch + cos(a) * sin(c)),
            q15(cos(a) * cos_yaw_sin_pitch - sin(a) * sin(c)),
            q15(cos(c) * cos(b)),
        ],
    ]
}

/// `PLAYONE`'s zoomed view matrix at `work:0x80C0` for view words `[roll, pitch, yaw]`.
///
/// The words are the view slot's `+0x10`, `+0x12`, `+0x14`; `lens` is its lens word. The rows
/// are in `DOS` axes, screen right, screen down and depth, at 1.0 = 32767.
///
/// `0x0681` transposes `rotation_matrix`; `0x12DC` multiplies the two screen rows by the
/// lens mantissa `0x229C` as a Q15 factor, floored, and shifts the depth row right by the
/// lens shift `0x229E`.
/// This is the forward view (`work:0x2285 = 0`); the other view modes turn the words first
/// (`0x126F..0x12A3`), which no reference film is known to use.
#[must_use]
#[expect(
    clippy::arithmetic_side_effects,
    reason = "a mantissa below 0x8000 keeps the zoomed word in i32"
)]
pub fn view_matrix(words: [u16; 3], lens: u16) -> [[i16; 3]; 3] {
    let [[r00, r01, r02], [r10, r11, r12], [r20, r21, r22]] = rotation_matrix(words);
    let (mantissa, shift) = lens_words(lens);
    let shift = u32::from(shift);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a Q15 word times a Q15 factor below 1, or shifted right, fits in i16"
    )]
    let screen = |w: i32| ((w * i32::from(mantissa)) >> 15) as i16;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a Q15 word shifted right fits in i16"
    )]
    let depth = |w: i32| (w >> shift) as i16;
    // `0x0681` transposes `R`; `0x12DC` zooms the rows.
    [
        [r00, r10, r20].map(screen),
        [r01, r11, r21].map(screen),
        [r02, r12, r22].map(depth),
    ]
}

/// `PLAYONE`'s draw matrix `work:0x808A` for an actor turned by the `[I1]` rotation
/// `rotation_quat` under the zoomed view matrix `view` ([`view_matrix`]).
///
/// The product `V · R` that `0x060A` forms of `view` and the actor's `rotation_matrix`, each
/// sum of Q15 products shifted right by 15, so no entry reaches 32767
/// (`research/playone-exe/light.md` § 1.3). The angle words are read back from the quaternion
/// as [`ShadeLight::for_actor`](super::ShadeLight::for_actor) reads them.
#[must_use]
#[expect(
    clippy::arithmetic_side_effects,
    reason = "three products of i16-range words fit in i64"
)]
pub fn draw_matrix(view: [[i16; 3]; 3], rotation_quat: [f32; 4]) -> [[i16; 3]; 3] {
    let turn = rotation_matrix(angle_words(rotation_quat));
    let [c0, c1, c2] = [0, 1, 2].map(|col| turn.map(|row| row.get(col).copied().unwrap_or(0)));
    view.map(|row| {
        [c0, c1, c2].map(|column| {
            let sum: i64 = row
                .iter()
                .zip(column)
                .map(|(&v, r)| i64::from(v) * i64::from(r))
                .sum();
            #[expect(
                clippy::cast_possible_truncation,
                reason = "rows of two rotations, each a unit short of 1, keep the product in i16"
            )]
            let word = (sum >> 15).clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16;
            word
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A level view at the default lens is the identity a little short of 1: the builder's
    /// `cos · cos` floors to 32766, and the mantissa `0x7FFF` takes the screen rows to 32765.
    #[test]
    fn a_level_view_at_the_default_lens_is_the_identity() {
        assert_eq!(
            view_matrix([0, 0, 0], 8192),
            [[32765, 0, 0], [0, 32765, 0], [0, 0, 32766]]
        );
    }

    /// `V · R` of a level view and an actor at rest keeps each entry short of 1.0, which no
    /// 16-bit word holds.
    #[test]
    fn a_draw_matrix_is_the_floored_product_of_view_and_rotation() {
        let view = view_matrix([0, 0, 0], 8192);
        assert_eq!(
            draw_matrix(view, [0.0, 0.0, 0.0, 1.0]),
            [[32763, 0, 0], [0, 32763, 0], [0, 0, 32764]]
        );
    }

    /// `BALLOON.FLM` ticks 257 and 236: the matrices `PLAYONE` held at `work:0x80C0`
    /// (DOSBox-X, 2026-11-20, `research/formats/concepts/palette-and-shading.md`, Sky Bands),
    /// from the view words that reproduce them, recovered by search at roll 0 (the words were
    /// not logged).
    #[test]
    fn logged_balloon_matrices_are_rebuilt_from_their_words() {
        assert_eq!(
            view_matrix([0, 162 << 4, 837 << 4], 8192),
            [
                [9269, 0, 31426],
                [-7728, 31758, 2278],
                [-30461, -8059, 8985]
            ]
        );
        assert_eq!(
            view_matrix([0, 861 << 4, 386 << 4], 8192),
            [
                [27187, 0, 18286],
                [-17717, 8106, 26340],
                [-4525, -31748, 6727]
            ]
        );
    }

    /// `TRAINTNL.FLM` tick 584's view, pitch word `0xFC30`, yaw word `0xC100`, lens 24576:
    /// mantissa `0x5FFF` and shift 2, so the depth row's `y` is `-sin(pitch) >> 2`.
    #[test]
    fn the_lens_zooms_the_screen_rows_and_shifts_the_depth_row() {
        assert_eq!(lens_words(24576), (0x5FFF, 2));
        assert_eq!(sin_q15(0xFC30 >> 4), -3061);
        assert_eq!(
            view_matrix([0, 0xFC30, 0xC100], 24576),
            [[602, 0, -24567], [-2294, 24466, -57], [8153, 765, 200]]
        );
    }
}
