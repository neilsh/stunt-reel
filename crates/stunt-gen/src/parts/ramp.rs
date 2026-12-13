//! Ramps: a sloped slab rising from a ground point to a top point.

use crate::solid::{Solid, facing, strip};

/// The slab's thickness, in metres.
const THICK: f32 = 0.1;

/// A ramp `width` across from the ground point `from`, its underside, up to the top point `to`,
/// its top, `THICK` thick.
#[must_use]
pub fn ramp(from: [f32; 3], to: [f32; 3], width: f32, colour: [u8; 3]) -> Vec<(Solid, [u8; 3])> {
    let [fx, _, fz] = from;
    let [tx, _, tz] = to;
    let (dx, dz) = (tx - fx, tz - fz);
    let run = dx.hypot(dz);
    let (ux, uz) = if run > 1e-6 {
        (dx / run, dz / run)
    } else {
        (1.0, 0.0)
    };
    let half = width / 2.0;
    let (hx, hz) = (-uz * half, ux * half);
    let rail = |[x, y, z]: [f32; 3], s: f32| [x + hx * s, y, z + hz * s];
    let end = |[x, y, z]: [f32; 3], drop: f32, s: f32| rail([x, y - drop, z], s);
    // The underside starts at `from` and the top ends at `to`; both rise side by side.
    let under_left = [rail(from, 1.0), end(to, THICK, 1.0)];
    let under_right = [rail(from, -1.0), end(to, THICK, -1.0)];
    let over_left = [end(from, -THICK, 1.0), rail(to, 1.0)];
    let over_right = [end(from, -THICK, -1.0), rail(to, -1.0)];
    let mut slab = strip(&under_left, &under_right);
    slab.append(strip(&over_left, &over_right));
    slab.append(facing(
        &[over_left[0], over_left[1], under_left[1], under_left[0]],
        [hx, 0.0, hz],
    ));
    slab.append(facing(
        &[over_right[0], over_right[1], under_right[1], under_right[0]],
        [-hx, 0.0, -hz],
    ));
    slab.append(facing(
        &[under_left[0], under_right[0], over_right[0], over_left[0]],
        [-ux, 0.0, -uz],
    ));
    slab.append(facing(
        &[under_left[1], under_right[1], over_right[1], over_left[1]],
        [ux, 0.0, uz],
    ));
    vec![(slab, colour)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ramp_spans_from_its_ground_point_to_its_top() {
        let from = [1.0, 0.0, 2.0];
        let to = [7.0, 3.0, 5.0];
        let parts = ramp(from, to, 2.0, [140, 130, 120]);
        assert_eq!(parts.len(), 1);
        let (lo, hi) = parts[0].0.bounds();
        assert!((lo[1] - from[1]).abs() < 1e-5, "the foot is {lo:?}");
        assert!((hi[1] - to[1]).abs() < 1e-5, "the top is {hi:?}");
    }
}
