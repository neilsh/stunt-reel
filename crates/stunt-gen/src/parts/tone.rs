//! Shades of a row's colour: a roof, trim or door drawn darker or lighter than the wall, so a
//! row need not give every colour.
//!
//! These free functions are compatibility shims over [`Colour`]'s inherent methods until the
//! remaining template callers migrate.

use crate::colour::Colour;

/// `rgb` times `f`, clamped.
#[must_use]
pub fn scale(rgb: [u8; 3], f: f32) -> [u8; 3] {
    Colour(rgb).scale(f).into()
}

/// `rgb` darker by `share` (0 keeps it, 1 is black).
#[must_use]
pub fn darker(rgb: [u8; 3], share: f32) -> [u8; 3] {
    Colour(rgb).darker(share).into()
}

/// `rgb` lighter by `share` of the way to white.
#[must_use]
pub fn lighter(rgb: [u8; 3], share: f32) -> [u8; 3] {
    Colour(rgb).lighter(share).into()
}

/// Whether `rgb` reads as light: its luma is above the middle.
#[must_use]
pub fn is_light(rgb: [u8; 3]) -> bool {
    Colour(rgb).is_light()
}

/// A colour that reads on `rgb`: a dark shade of a light colour, a light shade of a dark one.
#[must_use]
pub fn contrast(rgb: [u8; 3]) -> [u8; 3] {
    Colour(rgb).contrast().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shades_move_the_right_way() {
        let c = [100, 150, 50];
        let colour = Colour(c);
        assert_eq!(scale(c, 0.5), colour.scale(0.5).0);
        assert_eq!(darker(c, 0.0), c);
        assert_eq!(darker(c, 1.0), [0, 0, 0]);
        assert_eq!(lighter(c, 1.0), [255, 255, 255]);
        assert!(darker(c, 0.3).iter().zip(c).all(|(d, o)| *d <= o));
        assert!(lighter(c, 0.3).iter().zip(c).all(|(l, o)| *l >= o));
        assert_eq!(is_light(c), colour.is_light());
        assert!(!is_light(contrast([240, 240, 230])));
        assert!(is_light(contrast([30, 30, 40])));
        let light = Colour([240, 240, 230]);
        assert_eq!(contrast([240, 240, 230]), light.contrast().0);
        assert_eq!(contrast(c), colour.contrast().0);
    }
}
