//! Stadium seating: equal slices of a rectangle rising in steps from the low end.

use crate::solid::{Solid, taper_box};

/// `steps` tiers over `rect` (`[x0, z0, x1, z1]`), each a box from the ground to one step higher
/// than the last from the low end at `x0` (or `z0`) to the high end at `x1` (or `z1`).
#[must_use]
pub fn tiers(
    rect: [f32; 4],
    rise_west_to_east: bool,
    steps: u8,
    step_h: f32,
    colour: [u8; 3],
) -> Vec<(Solid, [u8; 3])> {
    let [x0, z0, x1, z1] = rect;
    let n = steps.clamp(2, 12);
    let mut out = Vec::with_capacity(usize::from(n));
    for k in 0..n {
        let t0 = f32::from(k) / f32::from(n);
        let t1 = f32::from(k + 1) / f32::from(n);
        let height = f32::from(k + 1) * step_h;
        let (lo, hi) = if rise_west_to_east {
            (
                [x0 + (x1 - x0) * t0, 0.0, z0],
                [x0 + (x1 - x0) * t1, height, z1],
            )
        } else {
            (
                [x0, 0.0, z0 + (z1 - z0) * t0],
                [x1, height, z0 + (z1 - z0) * t1],
            )
        };
        out.push((taper_box([0.0; 4], true).fit(lo, hi), colour));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_count_and_climb_toward_the_high_end() {
        let rect = [0.0, 1.0, 8.0, 5.0];
        let parts = tiers(rect, true, 4, 0.5, [180, 170, 150]);
        assert_eq!(parts.len(), 4);
        let mut last = 0.0;
        for (k, (solid, _)) in parts.iter().enumerate() {
            let (lo, hi) = solid.bounds();
            assert!(lo[1].abs() < 1e-5, "tier {k} stands on the ground");
            assert!(hi[1] >= last - 1e-5, "tier {k} climbs");
            last = hi[1];
        }
        let (_, top) = parts[3].0.bounds();
        assert!((top[0] - rect[2]).abs() < 1e-5, "the highest tier is east");
    }

    #[test]
    fn a_north_south_rise_climbs_along_z() {
        let rect = [0.0, 0.0, 6.0, 8.0];
        let parts = tiers(rect, false, 3, 1.0, [180; 3]);
        assert_eq!(parts.len(), 3);
        let (_, top) = parts[2].0.bounds();
        assert!((top[2] - rect[3]).abs() < 1e-5, "the highest tier is north");
    }
}
