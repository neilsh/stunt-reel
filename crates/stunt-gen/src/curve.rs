//! Bezier curves: a smooth run of points from a few control points.
//!
//! [`Path`](crate::space::Path) spaces points by distance, and takes these as its input.

/// One point of a curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurvePoint<const N: usize> {
    /// Where the point is.
    pub position: [f32; N],
    /// The curve's derivative there divided by its degree, not normalised.
    pub slope: [f32; N],
}

/// `pieces + 1` points of the quadratic Bezier of `control`, at even steps of its parameter, the
/// first and last exactly on the end control points; `pieces` of 0 counts as 1.
#[must_use]
pub fn quadratic<const N: usize>(control: [[f32; N]; 3], pieces: u8) -> Vec<CurvePoint<N>> {
    let [a, b, c] = control;
    let steps = [difference(a, b), difference(b, c)];
    sample(pieces, |t, u| CurvePoint {
        position: blend([u * u, 2.0 * u * t, t * t], control),
        slope: blend([u, t], steps),
    })
}

/// As [`quadratic`], for the cubic Bezier of `control`.
#[must_use]
pub fn cubic<const N: usize>(control: [[f32; N]; 4], pieces: u8) -> Vec<CurvePoint<N>> {
    let [a, b, c, d] = control;
    let steps = [difference(a, b), difference(b, c), difference(c, d)];
    sample(pieces, |t, u| CurvePoint {
        position: blend(
            [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t],
            control,
        ),
        slope: blend([u * u, 2.0 * u * t, t * t], steps),
    })
}

/// `point(t, 1 - t)` at each of the `pieces + 1` even steps of `t` from 0 to 1.
fn sample<T>(pieces: u8, point: impl Fn(f32, f32) -> T) -> Vec<T> {
    let pieces = pieces.max(1);
    (0..=pieces)
        .map(|i| {
            let t = f32::from(i) / f32::from(pieces);
            point(t, 1.0 - t)
        })
        .collect()
}

fn difference<const N: usize>(from: [f32; N], to: [f32; N]) -> [f32; N] {
    let mut step = to;
    for (s, f) in step.iter_mut().zip(from) {
        *s -= f;
    }
    step
}

/// The sum of `points`, each times its weight.
fn blend<const N: usize, const K: usize>(weights: [f32; K], points: [[f32; N]; K]) -> [f32; N] {
    let mut sum = [0.0; N];
    for (w, p) in weights.into_iter().zip(points) {
        for (s, v) in sum.iter_mut().zip(p) {
            *s += w * v;
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::{CurvePoint, cubic, quadratic};

    const QUADRATIC: [[f32; 2]; 3] = [[0.0, 0.0], [2.0, 4.0], [4.0, 0.0]];
    const CUBIC: [[f32; 2]; 4] = [[0.0, 0.0], [0.0, 4.0], [4.0, 4.0], [4.0, 0.0]];

    #[test]
    fn a_curve_has_one_point_more_than_its_pieces() {
        for pieces in [1, 6, u8::MAX] {
            let count = usize::from(pieces) + 1;
            assert_eq!(quadratic(QUADRATIC, pieces).len(), count);
            assert_eq!(cubic(CUBIC, pieces).len(), count);
        }
    }

    #[test]
    fn no_pieces_counts_as_one() {
        assert_eq!(cubic(CUBIC, 0).len(), 2);
        assert_eq!(quadratic(QUADRATIC, 0), quadratic(QUADRATIC, 1));
        assert_eq!(cubic(CUBIC, 0), cubic(CUBIC, 1));
    }

    #[test]
    fn end_points_are_exactly_the_end_control_points() {
        let control = [[0.1, 0.7, -3.3], [5.2, 1.9, 0.3], [-2.6, 8.4, 1.1]];
        let extra = [9.7, -0.2, 4.9];
        for pieces in [1, 7] {
            let run = quadratic(control, pieces);
            assert_eq!(run.first().map(|p| p.position), Some(control[0]));
            assert_eq!(run.last().map(|p| p.position), Some(control[2]));
            let run = cubic([control[0], control[1], control[2], extra], pieces);
            assert_eq!(run.first().map(|p| p.position), Some(control[0]));
            assert_eq!(run.last().map(|p| p.position), Some(extra));
        }
    }

    #[test]
    fn a_quadratic_passes_its_known_midpoint_and_slope() {
        let middle = CurvePoint {
            position: [2.0, 2.0],
            slope: [2.0, 0.0],
        };
        assert_eq!(quadratic(QUADRATIC, 2).get(1), Some(&middle));
    }

    #[test]
    fn a_cubic_passes_its_known_midpoint_and_slope() {
        let middle = CurvePoint {
            position: [2.0, 3.0],
            slope: [2.0, 0.0],
        };
        assert_eq!(cubic(CUBIC, 2).get(1), Some(&middle));
    }

    #[test]
    fn control_points_on_a_line_give_points_on_that_line() {
        let at = |x: f32| [x, 2.0 * x, 1.0 - x];
        let runs = [
            quadratic([at(0.0), at(1.0), at(5.0)], 7),
            cubic([at(0.0), at(3.0), at(4.0), at(5.0)], 7),
        ];
        for point in runs.iter().flatten() {
            let want = at(point.position[0]);
            for (got, want) in point.position.iter().zip(want) {
                assert!((got - want).abs() < 1e-5, "{point:?}");
            }
        }
        assert_eq!(runs.iter().flatten().count(), 16);
    }

    #[test]
    fn coincident_control_points_give_no_slope_and_no_nan() {
        let p = [1.3, -0.7];
        let runs = [quadratic([p; 3], 5), cubic([p; 4], 5)];
        for point in runs.iter().flatten() {
            assert_eq!(point.slope, [0.0, 0.0]);
            for (got, want) in point.position.iter().zip(p) {
                assert!((got - want).abs() < 1e-6, "{point:?}");
            }
        }
        assert_eq!(runs.iter().flatten().count(), 12);
    }
}
