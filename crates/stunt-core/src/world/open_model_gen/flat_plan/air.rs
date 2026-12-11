//! Airfield compounds (issues #2302, #2303): runways, taxiways, aprons and pads painted onto a
//! [`Canvas`] one piece after another, each later piece over those before it.

use super::{ASPHALT, Canvas, LINE, MARKING, colour, from_to};

/// The compound `flat:air:<pieces>`, its pieces joined by `:` and painted in order. Every number
/// is in 48ths of a side, `x` first; a piece is one of
///
/// - `<colour>@x0-x1,z0-z1`: a rectangle;
/// - `runway@x0-x1,z0-z1`: a grey rectangle with a dashed white line down its long middle;
/// - `<colour>@x0,z0-x1,z1~w`: a band `w` wide from one point to the other, ends square;
/// - `<colour>@o<x0>-<x1>,<z0>-<z1>`: an octagon filling that rectangle, its corners cut 0.3 of
///   its shorter side;
/// - `<colour>@v<x>,<z>,<rx>,<rz>`: a diamond reaching `rx` along `x` and `rz` along `z`;
/// - `mark@x0,z0-x1,z1`: a thin white line;
/// - `none@<shape>`: any shape above but a runway or a mark, cut back to bare ground.
pub(super) fn compound(pieces: &[&str]) -> Option<Canvas> {
    if pieces.is_empty() {
        return None;
    }
    let mut canvas = Canvas::blank();
    for piece in pieces {
        let (name, shape) = piece.split_once('@')?;
        match name {
            "mark" => {
                let (from, to) = segment(shape)?;
                canvas.strip(
                    &[from, to],
                    (-LINE, LINE),
                    (0.0, from_to(from, to)),
                    MARKING,
                );
            }
            "runway" => runway(&mut canvas, rect(shape)?),
            "none" => canvas.subtract(&outline(shape)?),
            _ => canvas.convex(&outline(shape)?, colour(name)?),
        }
    }
    Some(canvas)
}

/// The convex outline of `shape`, any form but a runway or a mark.
fn outline(shape: &str) -> Option<Vec<[f32; 2]>> {
    if let Some(args) = shape.strip_prefix('o') {
        let [[x0, z0], [x1, z1]] = rect(args)?;
        let c = 0.3 * (x1 - x0).min(z1 - z0);
        return Some(vec![
            [x0 + c, z0],
            [x1 - c, z0],
            [x1, z0 + c],
            [x1, z1 - c],
            [x1 - c, z1],
            [x0 + c, z1],
            [x0, z1 - c],
            [x0, z0 + c],
        ]);
    }
    if let Some(args) = shape.strip_prefix('v') {
        let [x, z, rx, rz] = numbers::<4>(args)?;
        return Some(vec![[x - rx, z], [x, z - rz], [x + rx, z], [x, z + rz]]);
    }
    if let Some((ends, width)) = shape.split_once('~') {
        let (from, to) = segment(ends)?;
        let half = 0.5 * fraction(width)?;
        let length = from_to(from, to);
        let (nx, nz) = (
            -(to[1] - from[1]) / length * half,
            (to[0] - from[0]) / length * half,
        );
        return Some(vec![
            [from[0] + nx, from[1] + nz],
            [to[0] + nx, to[1] + nz],
            [to[0] - nx, to[1] - nz],
            [from[0] - nx, from[1] - nz],
        ]);
    }
    let [[x0, z0], [x1, z1]] = rect(shape)?;
    Some(vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]])
}

/// A grey runway filling `low..high`, its dashed centre line down the longer side.
fn runway(canvas: &mut Canvas, [low, high]: [[f32; 2]; 2]) {
    canvas.rect(low, high, ASPHALT);
    let middle = [
        f32::midpoint(low[0], high[0]),
        f32::midpoint(low[1], high[1]),
    ];
    let line = if high[0] - low[0] >= high[1] - low[1] {
        [[low[0], middle[1]], [high[0], middle[1]]]
    } else {
        [[middle[0], low[1]], [middle[0], high[1]]]
    };
    let length = from_to(line[0], line[1]);
    let period = 0.12;
    for k in 0..16u8 {
        let s = f32::from(k) * period + 0.03;
        if s >= length {
            break;
        }
        canvas.strip(
            &line,
            (-LINE, LINE),
            (s, (s + period * 0.5).min(length)),
            MARKING,
        );
    }
}

/// `x0-x1,z0-z1` as its low and high corners.
fn rect(text: &str) -> Option<[[f32; 2]; 2]> {
    let (xs, zs) = text.split_once(',')?;
    let (x0, x1) = xs.split_once('-')?;
    let (z0, z1) = zs.split_once('-')?;
    let [x0, x1, z0, z1] = [fraction(x0)?, fraction(x1)?, fraction(z0)?, fraction(z1)?];
    (x0 < x1 && z0 < z1).then_some([[x0, z0], [x1, z1]])
}

/// `x0,z0-x1,z1` as its two ends.
fn segment(text: &str) -> Option<([f32; 2], [f32; 2])> {
    let (from, to) = text.split_once('-')?;
    let [x0, z0] = numbers::<2>(from)?;
    let [x1, z1] = numbers::<2>(to)?;
    let ends = ([x0, z0], [x1, z1]);
    (from_to(ends.0, ends.1) > 0.0).then_some(ends)
}

/// `N` comma-separated numbers in 48ths, as fractions of a side.
fn numbers<const N: usize>(text: &str) -> Option<[f32; N]> {
    let mut out = [0.0; N];
    let mut parts = text.split(',');
    for slot in &mut out {
        *slot = fraction(parts.next()?)?;
    }
    parts.next().is_none().then_some(out)
}

/// A whole number of 48ths, from 0 to 48, as a fraction of a side.
fn fraction(text: &str) -> Option<f32> {
    let value: u8 = text.parse().ok()?;
    (value <= 48).then(|| f32::from(value) / 48.0)
}

#[cfg(test)]
mod tests {
    use super::super::mesh;

    fn covered(name: &str) -> f32 {
        mesh(name)
            .unwrap_or_else(|| panic!("{name} has a mesh"))
            .triangles
            .iter()
            .map(|([a, b, c], _)| {
                let (u, v) = ([b[0] - a[0], b[2] - a[2]], [c[0] - a[0], c[2] - a[2]]);
                0.5 * (u[0] * v[1] - u[1] * v[0]).abs()
            })
            .sum()
    }

    #[test]
    fn pieces_paint_over_and_none_cuts_back() {
        let whole = covered("flat:air:grey@0-48,0-48");
        assert!((whole - 1.0).abs() < 1e-4, "{whole}");
        let cut = covered("flat:air:grey@0-48,0-48:none@0-24,0-48");
        assert!((cut - 0.5).abs() < 1e-4, "{cut}");
        let over = covered("flat:air:grey@0-48,0-48:pale@o12-36,12-36:slate@v24,24,4,4");
        assert!((over - 1.0).abs() < 1e-4, "{over}");
    }

    #[test]
    fn a_runway_carries_its_centre_line() {
        let plain = mesh("flat:air:grey@0-48,18-30").expect("taxiway");
        let runway = mesh("flat:air:runway@0-48,18-30").expect("runway");
        assert!(runway.triangles.len() > plain.triangles.len());
        assert!((covered("flat:air:runway@0-48,18-30") - 0.25).abs() < 1e-4);
    }

    #[test]
    fn bad_pieces_have_no_mesh() {
        for name in [
            "flat:air",
            "flat:air:grey@0-49,0-48",
            "flat:air:grey@10-5,0-48",
            "flat:air:teal@0-48,0-48",
            "flat:air:grey@v24,24,4",
            "flat:air:grey@0,0-0,0~4",
            "flat:air:runway@v24,24,4,4",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }
}
