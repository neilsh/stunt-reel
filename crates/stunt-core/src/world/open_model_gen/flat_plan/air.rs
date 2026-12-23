//! Airfield compounds (issues #2302, #2303): runways, taxiways, aprons and pads painted onto a
//! [`Canvas`] one piece after another, each later piece over those before it.

use super::runway_glyphs::GLYPHS;
use super::{
    ASPHALT, Canvas, DASH, LINE, MARKING, YELLOW, arc_length, colour, ear_pieces, from_to,
    is_convex, offset,
};

/// A runway edge lamp's palette entry: the warm white of the always-lit lamps (`LAMP_ENTRIES`).
const EDGE_LAMP: u8 = 219;

/// A threshold lamp's palette entry: the yellow of the always-lit lamps (`LAMP_ENTRIES`).
const THRESHOLD_LAMP: u8 = 218;

/// The spacing of a runway's edge lamps along it, as a fraction of a side (8/48, about 11 m on
/// a 64 m tile); they sit on a grid fixed to the tile, so a runway crossing tiles keeps its rows.
const EDGE_LAMP_STEP: f32 = 8.0 / 48.0;

/// The spacing of the lamps across a threshold, as a fraction of a side (2/48, about 3 m).
const THRESHOLD_LAMP_STEP: f32 = 2.0 / 48.0;

/// A glyph's cap height and the gap between stacked lines, in font units.
const CAP: f32 = 900.0;
const LINE_GAP: f32 = 450.0;

/// The plan `flat:air:<pieces>` or `flat:plan:<pieces>` (the same family: `air` names airfield
/// compounds, `plan` any other lot, junction or scene), its pieces joined by `:` and painted in
/// order. Every number is in 48ths of a side, `x` first, and a point is `x,z`; a piece is one of
///
/// - `<colour>@x0-x1,z0-z1[*n+dx]`: a rectangle, or `n` of them each `dx` along `x` from the last;
/// - `runway@x0-x1,z0-z1`: a grey rectangle with a dashed white line down its long middle and a
///   row of white edge lamps down each long side;
/// - `keys@x0-x1,z0-z1`: threshold bars, white bars across that rectangle's short side, with a
///   row of yellow lamps along each of its long sides;
/// - `<colour>@<point>-<point>[-<point>...]~w`: a band `w` wide along the points, ends square;
/// - `<colour>@p<point>/<point>/<point>[/<point>...]`: a polygon, its sides not crossing;
/// - `<colour>@o<x0>-<x1>,<z0>-<z1>`: an octagon filling that rectangle, its corners cut 0.3 of
///   its shorter side;
/// - `<colour>@v<x>,<z>,<rx>,<rz>`: a diamond reaching `rx` along `x` and `rz` along `z`;
/// - `<colour>@t<lines>/<turn>/x0-x1,z0-z1`: runway designator text, lines of digits, `C`, `L`
///   or `R` joined by `.`, top first, each centred, in Open Runway Numbers glyphs stretched to
///   fill that rectangle, their up `-z` turned `turn` (0 to 3) quarter turns toward `+x`;
/// - `mark@`, `dash@` or `edge@<point>-<point>[-<point>...]`: a thin solid white, dashed white or
///   solid yellow line along the points;
/// - `none@<shape>`: any shape above but a runway or a line, cut back to bare ground.
pub(super) fn compound(pieces: &[&str]) -> Option<Canvas> {
    if pieces.is_empty() {
        return None;
    }
    let mut canvas = Canvas::blank();
    for piece in pieces {
        let (name, shape) = piece.split_once('@')?;
        match name {
            "mark" | "dash" | "edge" => {
                let line = points(shape, '-')?;
                let length = arc_length(&line);
                let paint = match name {
                    "edge" => YELLOW,
                    "dash" => DASH,
                    _ => MARKING,
                };
                if name == "dash" {
                    let period = 0.12;
                    for k in 0..64u8 {
                        let s = f32::from(k) * period;
                        if s >= length {
                            break;
                        }
                        let end = (s + period * 0.5).min(length);
                        canvas.strip(&line, (-LINE, LINE), (s, end), paint);
                    }
                } else {
                    canvas.strip(&line, (-LINE, LINE), (0.0, length), paint);
                }
            }
            "runway" => runway(&mut canvas, rect(shape)?),
            "keys" => keys(&mut canvas, rect(shape)?),
            "none" => {
                for piece in parts(shape)? {
                    canvas.subtract(&piece);
                }
            }
            _ => {
                let paint = colour(name)?;
                for piece in parts(shape)? {
                    canvas.convex(&piece, paint);
                }
            }
        }
    }
    Some(canvas)
}

/// The convex pieces of `shape`, any form but a runway or a line.
fn parts(shape: &str) -> Option<Vec<Vec<[f32; 2]>>> {
    if let Some(args) = shape.strip_prefix('o') {
        let [[x0, z0], [x1, z1]] = rect(args)?;
        let c = 0.3 * (x1 - x0).min(z1 - z0);
        return Some(vec![vec![
            [x0 + c, z0],
            [x1 - c, z0],
            [x1, z0 + c],
            [x1, z1 - c],
            [x1 - c, z1],
            [x0 + c, z1],
            [x0, z1 - c],
            [x0, z0 + c],
        ]]);
    }
    if let Some(args) = shape.strip_prefix('t') {
        return text(args);
    }
    if let Some(args) = shape.strip_prefix('v') {
        let [x, z, rx, rz] = numbers::<4>(args)?;
        return Some(vec![vec![
            [x - rx, z],
            [x, z - rz],
            [x + rx, z],
            [x, z + rz],
        ]]);
    }
    if let Some(args) = shape.strip_prefix('p') {
        let corners = points(args, '/')?;
        return (corners.len() >= 3).then(|| {
            if is_convex(&corners) {
                vec![corners]
            } else {
                ear_pieces(&corners)
            }
        });
    }
    if let Some((line, width)) = shape.split_once('~') {
        let line = points(line, '-')?;
        let half = 0.5 * fraction(width)?;
        if half <= 0.0 {
            return None;
        }
        let (left, right) = (offset(&line, half), offset(&line, -half));
        return Some(
            left.windows(2)
                .zip(right.windows(2))
                .filter_map(|(l, r)| match (l, r) {
                    ([l0, l1], [r0, r1]) => Some(vec![*l0, *l1, *r1, *r0]),
                    _ => None,
                })
                .collect(),
        );
    }
    let (shape, count, step) = match shape.split_once('*') {
        Some((shape, repeat)) => {
            let (count, step) = repeat.split_once('+')?;
            (shape, count.parse::<u8>().ok()?, fraction(step)?)
        }
        None => (shape, 1, 0.0),
    };
    let [[x0, z0], [x1, z1]] = rect(shape)?;
    (count > 0).then(|| {
        (0..count)
            .map(|k| {
                let dx = f32::from(k) * step;
                vec![[x0 + dx, z0], [x1 + dx, z0], [x1 + dx, z1], [x0 + dx, z1]]
            })
            .collect()
    })
}

/// Two or more points `x,z` joined by `separator`, no two in a row the same.
fn points(text: &str, separator: char) -> Option<Vec<[f32; 2]>> {
    let line = text
        .split(separator)
        .map(numbers::<2>)
        .collect::<Option<Vec<_>>>()?;
    let distinct = line.windows(2).all(|pair| match pair {
        [a, b] => from_to(*a, *b) > 0.0,
        _ => false,
    });
    (line.len() >= 2 && distinct).then_some(line)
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
    let along = usize::from(high[0] - low[0] < high[1] - low[1]);
    let (start, end) = (
        low.get(along).copied().unwrap_or(0.0),
        high.get(along).copied().unwrap_or(0.0),
    );
    for k in 0..8u8 {
        let s = (f32::from(k) + 0.5) * EDGE_LAMP_STEP;
        if s < start || s > end {
            continue;
        }
        for side in [low, high] {
            let mut at = side;
            if let Some(slot) = at.get_mut(along) {
                *slot = s;
            }
            canvas.lamp(at, EDGE_LAMP);
        }
    }
}

/// Threshold bars filling `low..high`: white bars across its shorter side, side by side along
/// the longer, about one per 3/48 of it and at least two, each half its share wide.
fn keys(canvas: &mut Canvas, [low, high]: [[f32; 2]; 2]) {
    let size = [high[0] - low[0], high[1] - low[1]];
    let along = usize::from(size[0] < size[1]);
    let long = size.get(along).copied().unwrap_or(0.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a side is at most one tile, so at most 16 bars"
    )]
    let count = ((long * 16.0).round() as u8).max(2);
    let share = long / f32::from(count);
    for k in 0..count {
        let from = f32::from(k).mul_add(share, 0.25 * share);
        let to = from + 0.5 * share;
        let (a, b) = if along == 0 {
            ([low[0] + from, low[1]], [low[0] + to, high[1]])
        } else {
            ([low[0], low[1] + from], [high[0], low[1] + to])
        };
        canvas.rect(a, b, MARKING);
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a side is at most one tile, so at most 24 lamps"
    )]
    let lamps = ((long / THRESHOLD_LAMP_STEP).round() as u8).max(2);
    let step = long / f32::from(lamps);
    for k in 0..lamps {
        let s = (f32::from(k) + 0.5).mul_add(step, low.get(along).copied().unwrap_or(0.0));
        for side in [low, high] {
            let mut at = side;
            if let Some(slot) = at.get_mut(along) {
                *slot = s;
            }
            canvas.lamp(at, THRESHOLD_LAMP);
        }
    }
}

/// The convex pieces of `t<lines>/<turn>/<rect>` text (see [`compound`]).
fn text(args: &str) -> Option<Vec<Vec<[f32; 2]>>> {
    let (lines, rest) = args.split_once('/')?;
    let (turn, area) = rest.split_once('/')?;
    let turn = ["0", "1", "2", "3"].iter().position(|t| *t == turn)?;
    let [low, high] = rect(area)?;
    let mut pieces: Vec<Vec<[f32; 2]>> = Vec::new();
    let mut baseline = 0.0;
    for line in lines.split('.') {
        let first = pieces.len();
        let mut pen = 0.0;
        for c in line.chars() {
            let (_, advance, glyph) = GLYPHS.iter().find(|g| g.0 == c)?;
            pieces.extend(
                glyph
                    .iter()
                    .map(|piece| piece.iter().map(|[x, y]| [pen + x, baseline + y]).collect()),
            );
            pen += advance;
        }
        let set = pieces.get_mut(first..)?;
        let (left, right) = extent(set.iter().flatten().map(|p| p[0]))?;
        let shift = -f32::midpoint(left, right);
        for point in set.iter_mut().flatten() {
            point[0] += shift;
        }
        baseline -= CAP + LINE_GAP;
    }
    let (u0, u1) = extent(pieces.iter().flatten().map(|p| p[0]))?;
    let (v0, v1) = extent(pieces.iter().flatten().map(|p| p[1]))?;
    let [w, h] = [high[0] - low[0], high[1] - low[1]];
    let place = |[x, y]: [f32; 2]| {
        let (u, v) = ((x - u0) / (u1 - u0), (y - v0) / (v1 - v0));
        match turn {
            0 => [u.mul_add(w, low[0]), (-v).mul_add(h, high[1])],
            1 => [v.mul_add(w, low[0]), u.mul_add(h, low[1])],
            2 => [(-u).mul_add(w, high[0]), v.mul_add(h, low[1])],
            _ => [(-v).mul_add(w, high[0]), (-u).mul_add(h, high[1])],
        }
    };
    Some(
        pieces
            .into_iter()
            .map(|piece| piece.into_iter().map(place).collect())
            .collect(),
    )
}

/// The least and greatest of `values`, if they differ.
fn extent(values: impl Iterator<Item = f32>) -> Option<(f32, f32)> {
    let (low, high) = values.fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| {
        (lo.min(v), hi.max(v))
    });
    (low < high).then_some((low, high))
}

/// `x0-x1,z0-z1` as its low and high corners.
fn rect(text: &str) -> Option<[[f32; 2]; 2]> {
    let (xs, zs) = text.split_once(',')?;
    let (x0, x1) = xs.split_once('-')?;
    let (z0, z1) = zs.split_once('-')?;
    let [x0, x1, z0, z1] = [fraction(x0)?, fraction(x1)?, fraction(z0)?, fraction(z1)?];
    (x0 < x1 && z0 < z1).then_some([[x0, z0], [x1, z1]])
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
    fn a_runway_has_edge_lamps_on_the_tile_grid() {
        let runway = mesh("flat:air:runway@0-48,18-30").expect("runway");
        // Six stations along x (4/48, 12/48, ... 44/48), one lamp on each long side.
        assert_eq!(runway.lamps.len(), 12, "{:?}", runway.lamps);
        for &([x, y, z], index) in &runway.lamps {
            assert_eq!(index, super::EDGE_LAMP);
            assert!((y - super::super::LAMP_HEIGHT).abs() < 1e-6, "{y}");
            assert!(
                (z - 18.0 / 48.0).abs() < 1e-6 || (z - 30.0 / 48.0).abs() < 1e-6,
                "{z}"
            );
            let station = x * 48.0 / 8.0 - 0.5;
            assert!((station - station.round()).abs() < 1e-4, "{x}");
        }
        // A runway part ending inside the tile stops its rows there.
        let short = mesh("flat:air:runway@8-19,0-16").expect("short runway");
        assert!(short.lamps.iter().all(|(at, _)| at[2] <= 16.0 / 48.0));
        assert_eq!(short.lamps.len(), 4, "{:?}", short.lamps);
        // A taxiway has none.
        assert!(
            mesh("flat:air:grey@0-48,18-30")
                .expect("taxiway")
                .lamps
                .is_empty()
        );
    }

    #[test]
    fn keys_carry_a_row_of_threshold_lamps_each_side() {
        let keys = mesh("flat:air:keys@8-19,25-30").expect("keys");
        let (near, far): (Vec<&([f32; 3], u8)>, Vec<_>) = keys
            .lamps
            .iter()
            .partition(|(at, _)| (at[2] - 25.0 / 48.0).abs() < 1e-6);
        assert!(
            near.len() >= 2 && near.len() == far.len(),
            "{:?}",
            keys.lamps
        );
        assert!(keys.lamps.iter().all(|&(at, index)| {
            index == super::THRESHOLD_LAMP && (8.0 / 48.0..=19.0 / 48.0).contains(&at[0])
        }));
    }

    #[test]
    fn polygons_bands_and_repeats_cover_their_area() {
        // An L, not star-shaped about its corners' mean, so it must be ear-clipped.
        let ell = covered("flat:plan:grey@p0,0/24,0/24,24/48,24/48,48/0,48");
        assert!((ell - 0.75).abs() < 1e-4, "{ell}");
        let band = covered("flat:plan:grey@0,24-48,24~12");
        assert!((band - 0.25).abs() < 1e-4, "{band}");
        let ties = covered("flat:plan:grey@0-6,0-48*4+12");
        assert!((ties - 0.5).abs() < 1e-4, "{ties}");
        let lined = mesh("flat:plan:grey@0-48,0-48:dash@24,0-24,48:edge@4,0-4,48").expect("lined");
        let plain = mesh("flat:plan:grey@0-48,0-48").expect("plain");
        assert!(lined.triangles.len() > plain.triangles.len());
    }

    #[test]
    fn text_fills_its_rectangle_and_refuses_unknown_glyphs() {
        // The text is stretched to its rectangle: half as wide, half the paint.
        for name in [
            "flat:air:paint@t26/2/0-48,0-48",
            "flat:air:paint@t8.L/3/0-48,0-48",
        ] {
            assert!(covered(name) > 0.2, "{name}");
        }
        let half = covered("flat:air:paint@t1/0/0-24,0-48");
        let whole = covered("flat:air:paint@t1/0/0-48,0-48");
        assert!((2.0 * half - whole).abs() < 1e-4, "{half} {whole}");
        for name in [
            "flat:air:paint@tA/0/0-48,0-48",
            "flat:air:paint@t8/4/0-48,0-48",
            "flat:air:paint@t8/0",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }

    #[test]
    fn keys_paint_half_their_rectangle_in_bars() {
        let bars = covered("flat:air:grey@0-48,0-48:keys@0-12,12-24");
        assert!((bars - 1.0).abs() < 1e-4, "{bars}");
        let lone = covered("flat:air:keys@0-12,12-24");
        assert!((lone - 0.5 * 0.0625).abs() < 1e-4, "{lone}");
        let wide = mesh("flat:air:keys@0-24,0-6").expect("bars");
        let zs = wide
            .triangles
            .iter()
            .flat_map(|(t, _)| t.iter().map(|v| v[2]));
        let (lo, hi) = zs.fold((f32::MAX, f32::MIN), |(a, b), z| (a.min(z), b.max(z)));
        assert!(
            (hi - lo - 0.125).abs() < 1e-4,
            "bars cross the short side: {lo}..{hi}"
        );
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
            "flat:plan:grey@p0,0/4,4",
            "flat:plan:grey@0,0-8,8~0",
            "flat:plan:mark@4,4",
            "flat:air:runway@v24,24,4,4",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }
}
