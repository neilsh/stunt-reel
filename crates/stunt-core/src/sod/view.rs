//! The view matrix `PLAYONE` projects with (image `0x1260..0x1305`).
//!
//! The camera's rotation from its slot's angle words, transposed and zoomed by the lens
//! (`research/playone-exe/lod.md` § 2.2).

use super::light::sin_q15;

/// `PLAYONE`'s zoomed view matrix at `work:0x80C0` for view words `[roll, pitch, yaw]`.
///
/// The words are the view slot's `+0x10`, `+0x12`, `+0x14`; `lens` is its lens word. The rows
/// are in `DOS` axes, screen right, screen down and depth, at 1.0 = 32767.
///
/// The builder `0x8725` forms `Ry(-yaw) · Rx(pitch) · Rz(roll)` from the 4096-step tables,
/// each Q15 product floored as `imul; shl ax, 1; rcl dx, 1` does; `0x0681` transposes it;
/// `0x12DC` multiplies the two screen rows by the lens mantissa `0x229C` as a Q15 factor,
/// floored, and shifts the depth row right by the lens shift `0x229E`.
/// This is the forward view (`work:0x2285 = 0`); the other view modes turn the words first
/// (`0x126F..0x12A3`), which no reference film is known to use.
#[must_use]
#[expect(
    clippy::arithmetic_side_effects,
    reason = "table words are within ±32767, so each product and two-product sum fits in i32, and a mantissa below 0x8000 keeps the zoomed word in i32"
)]
pub fn view_matrix(words: [u16; 3], lens: u16) -> [[i16; 3]; 3] {
    let [a, b, c] = words.map(|w| w >> 4);
    let sin = |i: u16| i32::from(sin_q15(i));
    let cos = |i: u16| i32::from(sin_q15(i.wrapping_add(1024)));
    // The high word of a doubled 32-bit product or sum: the Q15 product, floored.
    let q15 = |p: i32| p >> 15;
    let sin_yaw_sin_pitch = q15(sin(c) * sin(b));
    let cos_yaw_sin_pitch = q15(cos(c) * sin(b));
    // `0x8725`'s nine words, rows of the rotation `R`.
    let [[r00, r01, r02], [r10, r11, r12], [r20, r21, r22]] = [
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
    ];
    let (mantissa, shift) = lens_words(lens);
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

/// The lens mantissa `0x229C` and shift `0x229E` for lens word `lens` (`0x11FC`):
/// `lens · 0x7FFF` shifted left until bit 30 is set, at most three times; the mantissa is its
/// high word and the shift the shifts left over.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "`lens` is a u16, so `lens * 0x7FFF` is below 2^31, and `shifts_left` is only decremented while above 0"
)]
fn lens_words(lens: u16) -> (u16, u32) {
    let mut product = u32::from(lens) * 0x7FFF;
    let mut shifts_left = 3;
    while product & 0x4000_0000 == 0 && shifts_left > 0 {
        product <<= 1;
        shifts_left -= 1;
    }
    (
        u16::try_from(product >> 16).unwrap_or(u16::MAX),
        shifts_left,
    )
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
