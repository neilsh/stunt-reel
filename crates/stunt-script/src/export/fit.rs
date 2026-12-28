//! Few rows whose curve stays near every sample.
#![expect(
    clippy::indexing_slicing,
    reason = "rows are chosen by indices into the samples"
)]

use std::collections::BTreeSet;

use crate::curve::Curve;
use crate::time::{Time, Value};

/// One tick's value and how far the curve may be from it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sample<const N: usize> {
    /// Ticks from the scene's start.
    pub tick: i64,
    pub value: [f64; N],
    pub allow: f64,
}

/// `v` to the two decimals a script is written with.
pub(super) fn round(v: f64) -> f64 {
    (v * 100.0).round() / 100.0 + 0.0
}

#[expect(clippy::cast_precision_loss, reason = "a scene's ticks are small")]
pub(super) fn seconds(tick: i64) -> f64 {
    round(tick as f64 / 50.0)
}

fn distance<const N: usize>(a: [f64; N], b: [f64; N]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a - b) * (a - b))
        .sum::<f64>()
        .sqrt()
}

fn row<const N: usize>(s: &Sample<N>) -> (f64, [f64; N]) {
    (seconds(s.tick), s.value.map(round))
}

/// Rows as `(seconds, value)`: one when the value holds still, else the ends and then, for
/// each stretch between rows, its sample furthest past what it allows, until none is.
/// `samples` is in tick order.
pub(super) fn fit<const N: usize>(samples: &[Sample<N>]) -> Vec<(f64, [f64; N])> {
    let Some(first) = samples.first() else {
        return Vec::new();
    };
    let still = first.value.map(round);
    if samples.iter().all(|s| distance(s.value, still) <= s.allow) {
        return vec![(seconds(first.tick), still)];
    }
    let mut chosen = BTreeSet::from([0, samples.len() - 1]);
    loop {
        let rows: Vec<_> = chosen.iter().map(|&i| row(&samples[i])).collect();
        let curve = Curve::new(&rows);
        let mut added = Vec::new();
        let ends: Vec<usize> = chosen.iter().copied().collect();
        for (&from, &to) in ends.iter().zip(ends.iter().skip(1)) {
            let worst = (from + 1..to)
                .map(|i| {
                    let s = &samples[i];
                    let off = distance(curve.at(seconds(s.tick)), s.value);
                    (i, off / s.allow)
                })
                .max_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((i, excess)) = worst
                && excess > 1.0
            {
                added.push(i);
            }
        }
        if added.is_empty() {
            return rows;
        }
        chosen.extend(added);
    }
}

/// A number or rows for one value; `None` when it stays at `default`.
pub(super) fn value(samples: &[Sample<1>], default: f64) -> Option<Value> {
    if samples
        .iter()
        .all(|s| (s.value[0] - default).abs() <= s.allow)
    {
        return None;
    }
    let rows = fit(samples);
    match rows.as_slice() {
        [(_, [v])] => Some(Value::Constant(*v)),
        _ => Some(Value::Rows(
            rows.iter().map(|&(t, [v])| (Time::Seconds(t), v)).collect(),
        )),
    }
}

/// An angle's samples made continuous, the first within half a turn of zero.
pub(super) fn unwrapped(angles: impl IntoIterator<Item = f64>) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    for a in angles {
        let next = match out.last() {
            Some(&before) => before + super::states::wrap(a - before),
            None => super::states::wrap(a),
        };
        out.push(next);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Sample, fit};

    #[test]
    fn a_line_needs_its_ends_and_a_bend_one_more() {
        let samples = |f: fn(i64) -> f64| -> Vec<Sample<1>> {
            (0..=100)
                .map(|tick| Sample {
                    tick,
                    value: [f(tick)],
                    allow: 0.5,
                })
                .collect()
        };
        #[expect(clippy::cast_precision_loss, reason = "small")]
        let line = samples(|t| t as f64);
        assert_eq!(fit(&line).len(), 2);
        #[expect(clippy::cast_precision_loss, reason = "small")]
        let bend = samples(|t| 50.0 - (t - 50).abs() as f64);
        let rows = fit(&bend);
        assert!(
            rows.iter()
                .any(|&(t, [v])| (t - 1.0).abs() < 1e-9 && (v - 50.0).abs() < 1e-9),
            "{rows:?}"
        );
        assert_eq!(fit(&samples(|_| 3.0)).len(), 1);
    }
}
