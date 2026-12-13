//! Sawtooth roofs: parallel pitched bays, each a long slope and a vertical north-light glazed
//! face on its tall side.

use crate::solid::{Solid, facing};

/// A roof of `bays` (2 to 8) over `rect` (`[x0, z0, x1, z1]`), its ridges along `x` when
/// `ridge_along_x`, each bay a long slope in `roof` to a vertical glazed face in `glass`.
#[must_use]
pub fn sawtooth_roof(
    rect: [f32; 4],
    bays: u8,
    ridge_along_x: bool,
    glass: [u8; 3],
    roof: [u8; 3],
) -> Vec<(Solid, [u8; 3])> {
    let [x0, z0, x1, z1] = rect;
    let n = bays.clamp(2, 8);
    let (a0, a1, b0, b1) = if ridge_along_x {
        (z0, z1, x0, x1)
    } else {
        (x0, x1, z0, z1)
    };
    let put = |a: f32, y: f32, b: f32| if ridge_along_x { [b, y, a] } else { [a, y, b] };
    let pitch = (a1 - a0) / f32::from(n);
    let mut out = Vec::with_capacity(2 * usize::from(n));
    for k in 0..n {
        let low = a0 + pitch * f32::from(k);
        let high = low + pitch;
        let ridge = pitch;
        let slope = [
            put(low, 0.0, b0),
            put(low, 0.0, b1),
            put(high, ridge, b1),
            put(high, ridge, b0),
        ];
        out.push((facing(&slope, [0.0, 1.0, 0.0]), roof));
        let glazed = [
            put(high, 0.0, b0),
            put(high, 0.0, b1),
            put(high, ridge, b1),
            put(high, ridge, b0),
        ];
        out.push((facing(&glazed, put(1.0, 0.0, 0.0)), glass));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bays_pair_a_slope_with_its_glazing_within_the_roof() {
        let rect = [1.0, 2.0, 5.0, 6.0];
        for ridge_along_x in [true, false] {
            let parts = sawtooth_roof(rect, 4, ridge_along_x, [120, 160, 200], [90, 80, 70]);
            assert_eq!(parts.len(), 8, "two faces a bay");
            let max = if ridge_along_x {
                (rect[3] - rect[1]) / 4.0
            } else {
                (rect[2] - rect[0]) / 4.0
            };
            for (solid, _) in &parts {
                let (lo, hi) = solid.bounds();
                assert!(lo[1] >= -1e-5, "above the ground: {lo:?}");
                assert!(hi[1] <= max + 1e-5, "below the tallest ridge: {hi:?}");
            }
            assert!(parts.iter().any(|(_, ink)| *ink == [120, 160, 200]));
            assert!(parts.iter().any(|(_, ink)| *ink == [90, 80, 70]));
        }
    }
}
