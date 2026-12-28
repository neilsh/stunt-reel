//! `PLAYONE`'s fill of a back face cut at the view's sides
//! (`research/playone-exe/sod-vm-facing.md#back-faces-the-span-test`). Its clipper `0xC50E` adds
//! view corners clockwise only, so such a face, which goes round the other way, takes the
//! corners of the far side and can fill the part of the view its own cut leaves open, as for a
//! square seen edge-on.
//!
//! Points here are in view space, `[x, y down, depth]`, with the view at `|x|, |y| <= depth`.

/// The view's corners in the order `0xC65A` adds them: top left, top right, bottom right,
/// bottom left. Side `n` (left, top, right, bottom) is followed by corner `n`.
const CORNERS: [[f64; 3]; 4] = [
    [-1.0, -1.0, 1.0],
    [1.0, -1.0, 1.0],
    [1.0, 1.0, 1.0],
    [-1.0, 1.0, 1.0],
];

/// The least depth the fill is placed at, in metres, well past any near plane.
const MIN_DEPTH: f64 = 1.0;

/// What a back face fills.
pub(super) struct Fill {
    /// Trapezoids on the page, `[x, y down]` each in `[-1, 1]`, their corners clockwise.
    pub(super) quads: Vec<[[f64; 2]; 4]>,
    /// The view depth to place them at.
    pub(super) depth: f64,
}

/// The fill of the polygon `ring` when it faces away from the eye and leaves the view by one
/// side and returns by another; `None` for any other polygon. `top` is the page's top row, as
/// `y / depth`.
pub(super) fn back_fill(ring: &[[f64; 3]], top: f64) -> Option<Fill> {
    if !faces_away(ring) {
        return None;
    }
    let (polygon, depth) = clipped(ring)?;
    let quads = rows(&polygon, top);
    (!quads.is_empty()).then_some(Fill { quads, depth })
}

/// Whether `ring` runs anticlockwise seen from the eye: its Newell normal points away from it.
fn faces_away(ring: &[[f64; 3]]) -> bool {
    let mut normal = [0.0f64; 3];
    for (&[ax, ay, az], &[bx, by, bz]) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        normal[0] += (ay - by) * (az + bz);
        normal[1] += (az - bz) * (ax + bx);
        normal[2] += (ax - bx) * (ay + by);
    }
    ring.first()
        .is_some_and(|p| normal.iter().zip(p).map(|(n, v)| n * v).sum::<f64>() < 0.0)
}

/// How far inside each side `p` lies, in the order of [`CORNERS`]' sides.
fn sides([x, y, depth]: [f64; 3]) -> [f64; 4] {
    [depth + x, depth + y, depth - x, depth - y]
}

/// The part of the segment from `a` to `b` in view: where it starts and ends, each with the
/// side it crosses there; `None` when none of it is.
fn segment(a: [f64; 3], b: [f64; 3]) -> Option<[([f64; 3], Option<usize>); 2]> {
    let (mut enter, mut leave) = ((0.0f64, None), (1.0f64, None));
    for (side, (from, to)) in sides(a).into_iter().zip(sides(b)).enumerate() {
        if from < 0.0 && to < 0.0 {
            return None;
        }
        if (from < 0.0) != (to < 0.0) {
            let t = from / (from - to);
            if from < 0.0 && t > enter.0 {
                enter = (t, Some(side));
            } else if to < 0.0 && t < leave.0 {
                leave = (t, Some(side));
            }
        }
    }
    let at = |(t, side): (f64, Option<usize>)| {
        let [ax, ay, az] = a;
        let [bx, by, bz] = b;
        let [mut x, mut y, depth] = [ax + t * (bx - ax), ay + t * (by - ay), az + t * (bz - az)];
        // Exactly on the side it crosses, so that it ties with a view corner there.
        match side {
            Some(0) => x = -depth,
            Some(1) => y = -depth,
            Some(2) => x = depth,
            Some(_) => y = depth,
            None => {}
        }
        ([x, y, depth], side)
    };
    (enter.0 <= leave.0).then(|| [at(enter), at(leave)])
}

/// The corners `0xC65A` adds from side `exit` round to side `entry`, clockwise.
fn corners(exit: usize, entry: usize) -> impl Iterator<Item = [f64; 3]> {
    let count = (entry + 4 - exit) % 4;
    CORNERS.into_iter().cycle().skip(exit).take(count)
}

/// `ring` cut at the view's sides as `0xC50E` cuts it, on the page, and the farthest depth of
/// its own points in view; `None` when no view corner is added.
fn clipped(ring: &[[f64; 3]]) -> Option<(Vec<[f64; 2]>, f64)> {
    let mut polygon = Vec::new();
    let (mut exit, mut first_entry) = (None, None);
    let mut added = false;
    let mut depth = MIN_DEPTH;
    let mut add = |polygon: &mut Vec<[f64; 3]>, from, to| {
        let before = polygon.len();
        polygon.extend(corners(from, to));
        added |= polygon.len() > before;
    };
    let from = ring.iter().cycle().skip(ring.len().saturating_sub(1));
    for (&a, &b) in from.zip(ring) {
        let Some([(start, entry), (end, leave)]) = segment(a, b) else {
            continue;
        };
        if let Some(entry) = entry {
            match exit {
                Some(exit) => add(&mut polygon, exit, entry),
                None => first_entry = Some(entry),
            }
            depth = depth.max(start[2]);
            polygon.push(start);
        }
        depth = depth.max(end[2]);
        if leave.is_some() {
            exit = leave;
        }
        // `end` is `b` itself unless the segment leaves the view.
        polygon.push(end);
    }
    if let (Some(exit), Some(entry)) = (exit, first_entry) {
        add(&mut polygon, exit, entry);
    }
    if !added {
        return None;
    }
    let page = polygon
        .into_iter()
        .map(|[x, y, w]| (w > 0.0).then(|| [x / w, y / w]))
        .collect::<Option<_>>()?;
    Some((page, depth))
}

/// The trapezoids the row filler fills of `polygon` (`0xCA5D`, `0x7571`): from the topmost
/// point one walk goes each way round, and a row is filled where the walk against the vertex
/// order is left of the walk along it. `top` is the page's top row.
fn rows(polygon: &[[f64; 2]], top: f64) -> Vec<[[f64; 2]; 4]> {
    let bottom = polygon.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
    let Some(first) = (0..polygon.len()).min_by(|&i, &j| {
        let y = |i: usize| polygon.get(i).map_or(f64::MAX, |p| p[1]);
        y(i).total_cmp(&y(j))
    }) else {
        return Vec::new();
    };
    let (before, from_first) = polygon.split_at(first);
    let along: Vec<[f64; 2]> = from_first.iter().chain(before).copied().collect();
    let right = walk(&along, top, bottom);
    let mut against = along;
    if let Some(rest) = against.get_mut(1..) {
        rest.reverse();
    }
    let left = walk(&against, top, bottom);

    let mut ys: Vec<f64> = left.iter().chain(&right).map(|p| p[1]).collect();
    ys.sort_by(f64::total_cmp);
    ys.dedup();
    let mut quads = Vec::new();
    for band in ys.windows(2) {
        let &[y0, y1] = band else { continue };
        let (Some(l), Some(r)) = (across(&left, y0, y1), across(&right, y0, y1)) else {
            continue;
        };
        let width = [r[0] - l[0], r[1] - l[1]];
        if width[0] <= 0.0 && width[1] <= 0.0 {
            continue;
        }
        // Trim the band where the walks cross.
        let cross = width[0] / (width[0] - width[1]);
        let t = [
            if width[0] < 0.0 { cross } else { 0.0 },
            if width[1] < 0.0 { cross } else { 1.0 },
        ];
        let lerp = |[p, q]: [f64; 2], t: f64| p + t * (q - p);
        let [ya, yb] = t.map(|t| lerp([y0, y1], t));
        quads.push([
            [lerp(l, t[0]), ya],
            [lerp(r, t[0]), ya],
            [lerp(r, t[1]), yb],
            [lerp(l, t[1]), yb],
        ]);
    }
    quads
}

/// One walk of `points`, the topmost first: it skips any vertex that goes up. Where it starts
/// above the page, it instead runs straight to the first vertex on the page and enters the top
/// row on that vertex's own edge (`0xCC53..0xCC82`). Above the page that column is kept, so
/// that no vertex lies on the top row for the snap to move off it.
#[expect(
    clippy::float_cmp,
    reason = "a level edge is one on the same row exactly"
)]
fn walk(points: &[[f64; 2]], top: f64, bottom: f64) -> Vec<[f64; 2]> {
    let Some(on_page) = points.iter().position(|p| p[1] >= top) else {
        return Vec::new();
    };
    let mut chain: Vec<[f64; 2]> = Vec::new();
    if let Some(&[[px, py], [qx, qy]]) = points.get(on_page.saturating_sub(1)..=on_page)
        && let Some(&[_, highest]) = points.first()
    {
        let x = if qy > top {
            px + (qx - px) * (top - py) / (qy - py)
        } else {
            qx
        };
        chain.extend([[x, highest], [x, top]]);
    }
    for &next in points.iter().skip(on_page) {
        match chain.last_mut() {
            Some(here) if next[1] == here[1] && here[1] < bottom => *here = next,
            Some(here) if next[1] <= here[1] => {}
            _ => chain.push(next),
        }
    }
    chain
}

/// The columns of `chain`'s edge over the rows `y0` to `y1`, at each.
fn across(chain: &[[f64; 2]], y0: f64, y1: f64) -> Option<[f64; 2]> {
    let middle = f64::midpoint(y0, y1);
    chain.windows(2).find_map(|edge| {
        let &[[px, py], [qx, qy]] = edge else {
            return None;
        };
        (py <= middle && middle <= qy)
            .then(|| [y0, y1].map(|y| px + (qx - px) * (y - py) / (qy - py)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `fill` covers the pixel (`col`, `row`) of `PLAYONE`'s view, centred on (160, 92).
    fn covers(fill: &Fill, col: f64, row: f64) -> bool {
        let [x, y] = [(col - 160.0) / 256.0, (row - 92.0) / 256.0];
        fill.quads
            .iter()
            .any(|&[[l0, y0], [r0, _], [r1, y1], [l1, _]]| {
                let t = (y - y0) / (y1 - y0);
                (0.0..=1.0).contains(&t) && l0 + t * (l1 - l0) <= x && x <= r0 + t * (r1 - r0)
            })
    }

    /// Two polygons with a corner far above the page, one with a crossing that rounds to beside
    /// a view corner. `span_model.py` (`work/2026-11/1278_nonplanar-quads`) fills each of their
    /// rows 0 to 184 from column -96 to 416.
    #[test]
    fn a_fill_that_starts_above_the_page_covers_it() {
        let rings = [
            [
                [-3548.0, -1939.0, 2213.0],
                [3253.0, -1596.0, 4178.0],
                [4611.0, -7532.0, 508.0],
                [-2190.0, -7874.0, -1457.0],
            ],
            [
                [-3222.0, -2696.0, -1233.0],
                [4416.0, 5858.0, 3654.0],
                [5471.0, 3327.0, 6435.0],
                [-2167.0, -5226.0, 1548.0],
            ],
        ];
        for ring in rings {
            let fill = back_fill(&ring, -92.0 / 256.0).expect("a back face with view corners");
            for row in [1.0, 40.0, 92.0, 140.0, 183.0] {
                for col in [1.0, 80.0, 161.0, 240.0, 318.0] {
                    assert!(covers(&fill, col, row), "col {col}, row {row} of {ring:?}");
                }
            }
        }
    }
}
