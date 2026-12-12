//! Shades of a row's colour: a roof, trim or door drawn darker or lighter than the wall, so a
//! row need not give every colour.

/// `rgb` times `f`, clamped.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 0..=255 first"
)]
pub fn scale(rgb: [u8; 3], f: f32) -> [u8; 3] {
    rgb.map(|c| (f32::from(c) * f).clamp(0.0, 255.0).round() as u8)
}

/// `rgb` darker by `share` (0 keeps it, 1 is black).
#[must_use]
pub fn darker(rgb: [u8; 3], share: f32) -> [u8; 3] {
    scale(rgb, 1.0 - share.clamp(0.0, 1.0))
}

/// `rgb` lighter by `share` of the way to white.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "between the byte and 255"
)]
pub fn lighter(rgb: [u8; 3], share: f32) -> [u8; 3] {
    let s = share.clamp(0.0, 1.0);
    rgb.map(|c| (f32::from(c) + (255.0 - f32::from(c)) * s).round() as u8)
}

/// Whether `rgb` reads as light: its luma is above the middle.
#[must_use]
pub fn is_light(rgb: [u8; 3]) -> bool {
    let [r, g, b] = rgb.map(f32::from);
    0.299 * r + 0.587 * g + 0.114 * b > 127.5
}

/// A colour that reads on `rgb`: a dark shade of a light colour, a light shade of a dark one.
#[must_use]
pub fn contrast(rgb: [u8; 3]) -> [u8; 3] {
    if is_light(rgb) {
        darker(rgb, 0.7)
    } else {
        lighter(rgb, 0.75)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shades_move_the_right_way() {
        let c = [100, 150, 50];
        assert_eq!(darker(c, 0.0), c);
        assert_eq!(darker(c, 1.0), [0, 0, 0]);
        assert_eq!(lighter(c, 1.0), [255, 255, 255]);
        assert!(darker(c, 0.3).iter().zip(c).all(|(d, o)| *d <= o));
        assert!(lighter(c, 0.3).iter().zip(c).all(|(l, o)| *l >= o));
        assert!(!is_light(contrast([240, 240, 230])));
        assert!(is_light(contrast([30, 30, 40])));
    }
}
