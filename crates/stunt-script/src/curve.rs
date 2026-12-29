//! Monotone cubic curves (Fritsch–Carlson) through timed rows.
#![expect(
    clippy::indexing_slicing,
    reason = "the rows' three columns have one length, and the segment is found within it"
)]

/// `N` values that change with time, holding before the first row and after the last.
#[derive(Clone, Debug)]
pub(crate) struct Curve<const N: usize> {
    times: Vec<f64>,
    values: Vec<[f64; N]>,
    slopes: Vec<[f64; N]>,
}

impl<const N: usize> Curve<N> {
    /// Rows with strictly increasing times; with none, the curve is zero.
    pub(crate) fn new(rows: &[(f64, [f64; N])]) -> Self {
        let times: Vec<f64> = rows.iter().map(|r| r.0).collect();
        let values: Vec<[f64; N]> = rows.iter().map(|r| r.1).collect();
        let mut slopes = vec![[0.0; N]; rows.len()];
        for axis in 0..N {
            let v: Vec<f64> = values.iter().map(|r| r[axis]).collect();
            for (row, slope) in slopes.iter_mut().zip(monotone_slopes(&times, &v)) {
                row[axis] = slope;
            }
        }
        Self {
            times,
            values,
            slopes,
        }
    }

    /// The rows' times.
    pub(crate) fn times(&self) -> &[f64] {
        &self.times
    }

    /// The rows' values.
    pub(crate) fn values(&self) -> &[[f64; N]] {
        &self.values
    }

    /// The segment holding `t`: its first row, when `t` lies within the rows.
    fn segment(&self, t: f64) -> Option<usize> {
        let last = self.times.len().checked_sub(1)?;
        if last == 0 || t < self.times[0] || t > self.times[last] {
            return None;
        }
        Some(self.times.partition_point(|&at| at <= t).clamp(1, last) - 1)
    }

    /// The value at `t`.
    pub(crate) fn at(&self, t: f64) -> [f64; N] {
        let Some(k) = self.segment(t) else {
            let held = match self.times.first() {
                Some(&first) if t < first => self.values.first(),
                _ => self.values.last(),
            };
            return held.copied().unwrap_or([0.0; N]);
        };
        let h = self.times[k + 1] - self.times[k];
        let s = (t - self.times[k]) / h;
        let (s2, s3) = (s * s, s * s * s);
        std::array::from_fn(|i| {
            (2.0 * s3 - 3.0 * s2 + 1.0) * self.values[k][i]
                + (s3 - 2.0 * s2 + s) * h * self.slopes[k][i]
                + (3.0 * s2 - 2.0 * s3) * self.values[k + 1][i]
                + (s3 - s2) * h * self.slopes[k + 1][i]
        })
    }

    /// The rate of change at `t`, zero outside the rows.
    pub(crate) fn slope_at(&self, t: f64) -> [f64; N] {
        let Some(k) = self.segment(t) else {
            return [0.0; N];
        };
        let h = self.times[k + 1] - self.times[k];
        let s = (t - self.times[k]) / h;
        let s2 = s * s;
        std::array::from_fn(|i| {
            (6.0 * s2 - 6.0 * s) * (self.values[k][i] - self.values[k + 1][i]) / h
                + (3.0 * s2 - 4.0 * s + 1.0) * self.slopes[k][i]
                + (3.0 * s2 - 2.0 * s) * self.slopes[k + 1][i]
        })
    }
}

/// The slope at each row: the weighted harmonic mean of the two secants inside, and a
/// three-point estimate at the ends, limited so that no segment overshoots.
fn monotone_slopes(t: &[f64], v: &[f64]) -> Vec<f64> {
    let n = t.len();
    if n < 2 {
        return vec![0.0; n];
    }
    let h: Vec<f64> = t.windows(2).map(|w| w[1] - w[0]).collect();
    let d: Vec<f64> = (0..n - 1).map(|k| (v[k + 1] - v[k]) / h[k]).collect();
    if n == 2 {
        return vec![d[0]; 2];
    }
    let end = |h0: f64, h1: f64, d0: f64, d1: f64| {
        let m = ((2.0 * h0 + h1) * d0 - h0 * d1) / (h0 + h1);
        if m * d0 <= 0.0 {
            0.0
        } else if m.abs() > 3.0 * d0.abs() {
            3.0 * d0
        } else {
            m
        }
    };
    let mut m = vec![0.0; n];
    m[0] = end(h[0], h[1], d[0], d[1]);
    m[n - 1] = end(h[n - 2], h[n - 3], d[n - 2], d[n - 3]);
    for k in 1..n - 1 {
        if d[k - 1] * d[k] > 0.0 {
            let w1 = 2.0 * h[k] + h[k - 1];
            let w2 = h[k] + 2.0 * h[k - 1];
            m[k] = (w1 + w2) / (w1 / d[k - 1] + w2 / d[k]);
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::Curve;

    fn curve(rows: &[(f64, f64)]) -> Curve<1> {
        Curve::new(&rows.iter().map(|&(t, v)| (t, [v])).collect::<Vec<_>>())
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn it_passes_through_each_row_without_leaving_their_range() {
        let c = curve(&[(0.0, 0.0), (1.0, 10.0), (2.0, 10.0), (3.0, 0.0)]);
        for (t, v) in [(0.0, 0.0), (1.0, 10.0), (2.0, 10.0), (3.0, 0.0)] {
            assert!(close(c.at(t)[0], v), "{t}: {}", c.at(t)[0]);
        }
        for i in 0..=300 {
            let t = f64::from(i) / 100.0;
            let v = c.at(t)[0];
            assert!((-1e-9..=10.0 + 1e-9).contains(&v), "{t}: {v}");
            if (1.0..=2.0).contains(&t) {
                assert!(close(v, 10.0), "{t}: {v}");
            }
        }
        assert!(close(c.at(-1.0)[0], 0.0));
        assert!(close(c.at(4.0)[0], 0.0));
    }

    #[test]
    fn one_row_is_constant_and_two_are_a_line() {
        assert!(close(curve(&[(2.0, 7.0)]).at(0.0)[0], 7.0));
        assert!(close(curve(&[(2.0, 7.0)]).at(9.0)[0], 7.0));
        let line = curve(&[(0.0, 1.0), (4.0, 9.0)]);
        assert!(close(line.at(1.0)[0], 3.0));
        assert!(close(line.slope_at(1.0)[0], 2.0));
    }

    #[test]
    fn the_slope_is_the_derivative() {
        let c = curve(&[(0.0, 0.0), (1.0, 4.0), (3.0, 5.0), (4.0, 9.0)]);
        for t in [0.3, 1.0, 2.2, 3.7] {
            let near = (c.at(t + 1e-6)[0] - c.at(t - 1e-6)[0]) / 2e-6;
            assert!((c.slope_at(t)[0] - near).abs() < 1e-5, "{t}");
        }
    }

    proptest! {
        #[test]
        fn a_value_stays_between_its_two_rows(
            steps in prop::collection::vec((0.01f64..5.0, -100.0f64..100.0), 2..8),
            at in 0.0f64..1.0,
        ) {
            let mut t = 0.0;
            let rows: Vec<(f64, f64)> = steps
                .into_iter()
                .map(|(gap, v)| {
                    t += gap;
                    (t, v)
                })
                .collect();
            let c = curve(&rows);
            for w in rows.windows(2) {
                assert_eq!(w.len(), 2);
                let v = c.at(w[0].0 + (w[1].0 - w[0].0) * at)[0];
                let (low, high) = (w[0].1.min(w[1].1), w[0].1.max(w[1].1));
                prop_assert!(v >= low - 1e-7 && v <= high + 1e-7, "{v} outside {low}..{high}");
            }
        }
    }
}
