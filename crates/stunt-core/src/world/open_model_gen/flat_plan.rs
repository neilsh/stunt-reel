//! Flat ground plans (issues #2298-#2306): parametric families of ground tiles, each drawn by
//! painting areas, bands and dashes onto a [`Canvas`] in layers, read from pictures of the shapes.
//!
//! A later layer cuts its outline out of the layers under it, so the mesh is tiled: no two of its
//! faces share a point of the plane, and nothing fights for depth.

use super::{OpenModelMesh, Paint, tri};

#[cfg(test)]
/// Every name of this module's families that a prop row draws, or a test pins.
pub(super) const FLAT: &[&str] = &[
    "flat:fill:beige",
    "flat:fill:sage",
    "flat:fill:dirt",
    "flat:fill:moss",
    "flat:cut:field:0:45x70:0:100",
    "flat:cut:navy:100:0:33x40:0",
    "flat:cut:earth:0:60x100:0:65x100",
    "flat:cut:earth:65x100:0:60x100:0",
    "flat:cut:khaki:0:0:0:100",
    "flat:cut:dark:0:100x50:50:0",
    "flat:cut:khaki:0:0:0:55x100",
    "flat:cut:khaki:0:0:0:63x80",
    "flat:disc:moss",
    "flat:corner:khaki:sand:45x45",
    "flat:patch:dark:13",
    "flat:patch:dark:20",
    "flat:patch:khaki:10",
    "flat:patch:khaki:11",
    "flat:patch:khaki:12",
    "flat:patch:khaki:21",
    "flat:highway:taper:30",
    "flat:highway:taper:40",
    "flat:highway:taper:70",
    "flat:highway:taper:80:point",
    "flat:highway:taper:85:point",
    "flat:highway:taper:70:verge",
    "flat:highway:taper:55:fork",
    "flat:highway:taper:60:fork:verge",
    "flat:highway:shoulders",
    "flat:road:taper:55:50",
    "flat:road:pair:70",
];

/// One palette index on every face (`[I3]`): ground pieces are unshaded.
const fn flat_paint(index: u8) -> Paint {
    Paint {
        base: index,
        dim: 0,
        bright: 0,
    }
}

const ASPHALT: Paint = flat_paint(38);
const MARKING: Paint = flat_paint(63);
const LAWN: Paint = flat_paint(196);

/// The named ground colours of this module's families, in the island palette (`[I3]`).
const COLOURS: &[(&str, Paint)] = &[
    ("grey", ASPHALT),
    ("sand", flat_paint(88)),
    ("lawn", LAWN),
    ("field", flat_paint(194)),
    ("water", flat_paint(208)),
    ("olive", flat_paint(178)),
    ("dark", flat_paint(193)),
    // Pinkish beige, a dusty grey-green, light and dark brown earth, brown-olive, yellow-olive and
    // navy water, picked from pictures of the shapes.
    ("beige", flat_paint(151)),
    ("sage", flat_paint(121)),
    ("dirt", flat_paint(72)),
    ("earth", flat_paint(105)),
    ("moss", flat_paint(114)),
    ("khaki", flat_paint(177)),
    ("navy", flat_paint(205)),
];

/// The paint of colour `name`, if it is one of [`COLOURS`].
fn colour(name: &str) -> Option<Paint> {
    COLOURS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|&(_, paint)| paint)
}

/// The mesh of generator `name` from this module, if it is one.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let parts: Vec<&str> = name.strip_prefix("flat:")?.split(':').collect();
    let canvas = match parts.as_slice() {
        ["fill", c] => Canvas::filled(colour(c)?),
        ["cut", c, corners @ ..] => cut(colour(c)?, corners)?,
        ["disc", c] => disc(colour(c)?),
        ["corner", base, c, size] => corner(colour(base)?, colour(c)?, size)?,
        ["patch", c, seed] => patch(colour(c)?, seed.parse().ok()?),
        ["highway", "taper", narrow, options @ ..] => highway_taper(percent(narrow)?, options)?,
        ["highway", "shoulders"] => highway_shoulders(),
        ["road", "taper", narrow, end] => road_taper(percent(narrow)?, percent(end)?),
        ["road", "pair", narrow] => road_pair(percent(narrow)?),
        _ => return None,
    };
    Some(canvas.into_mesh())
}

/// `text` as a fraction, read as a whole percent from 0 to 100.
fn percent(text: &str) -> Option<f32> {
    let value: u8 = text.parse().ok()?;
    (value <= 100).then(|| f32::from(value) / 100.0)
}

/// A corner's cut, `N` (`N` percent along both edges) or `NxM` (along `x`, then along `z`).
fn cut_size(text: &str) -> Option<[f32; 2]> {
    match text.split_once('x') {
        Some((x, z)) => Some([percent(x)?, percent(z)?]),
        None => percent(text).map(|both| [both, both]),
    }
}

/// The square with each corner cut off straight: `corners` gives the cuts of `(0, 0)`, `(1, 0)`,
/// `(1, 1)` and `(0, 1)` in turn, so one full cut leaves a triangle and two leave a strip.
fn cut(paint: Paint, corners: &[&str]) -> Option<Canvas> {
    let [a, b, c, d] = corners else {
        return None;
    };
    let cuts = [cut_size(a)?, cut_size(b)?, cut_size(c)?, cut_size(d)?];
    let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let mut outline = Vec::new();
    for (i, (&[x, z], &[cx, cz])) in square.iter().zip(&cuts).enumerate() {
        if cx == 0.0 || cz == 0.0 {
            outline.push([x, z]);
            continue;
        }
        // The cut's ends on the corner's two edges, toward the square's inside.
        let on_x = [if x == 0.0 { cx } else { 1.0 - cx }, z];
        let on_z = [x, if z == 0.0 { cz } else { 1.0 - cz }];
        // The outline meets corners 0 and 2 along an edge of constant x, 1 and 3 along one of z.
        if i % 2 == 0 {
            outline.extend([on_z, on_x]);
        } else {
            outline.extend([on_x, on_z]);
        }
    }
    let mut canvas = Canvas::blank();
    canvas.polygon(&outline, paint);
    Some(canvas)
}

/// A round patch filling the square.
fn disc(paint: Paint) -> Canvas {
    let ring: Vec<[f32; 2]> = (0..32u8)
        .map(|i| {
            let angle = core::f32::consts::TAU * f32::from(i) / 32.0;
            let (sin, cos) = angle.sin_cos();
            [0.5 + 0.5 * cos, 0.5 + 0.5 * sin]
        })
        .collect();
    let mut canvas = Canvas::blank();
    canvas.polygon(&ring, paint);
    canvas
}

/// A square of `base` with a `size` (`WxH` percent) rectangle of `paint` in its `(0, 0)` corner.
fn corner(base: Paint, paint: Paint, size: &str) -> Option<Canvas> {
    let [w, h] = cut_size(size)?;
    let mut canvas = Canvas::filled(base);
    canvas.rect([0.0, 0.0], [w, h], paint);
    Some(canvas)
}

/// A seeded generator of fractions in `0..1`, hashed as `town_block` hashes its seed.
struct Seeded(u32);

impl Seeded {
    fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(2_654_435_761).wrapping_add(1))
    }

    /// The next 16 random bits.
    fn bits(&mut self) -> u16 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        u16::try_from(self.0 >> 16).unwrap_or(u16::MAX)
    }

    /// A fraction in `0..1`.
    fn next(&mut self) -> f32 {
        f32::from(self.bits()) / 65_536.0
    }

    /// A whole number below `n`.
    fn below(&mut self, n: u32) -> u32 {
        u32::from(self.bits()).wrapping_mul(n) >> 16
    }
}

/// An angular patch of ground on a four by four grid, as the game's olive patches are drawn:
/// cells eaten in from the outside by `seed`, bare corners cut at 45 degrees and some notches
/// half filled. Each row and column keeps a cell, so the patch spans the square.
fn patch(paint: Paint, seed: u32) -> Canvas {
    const N: i32 = 4;
    const STEP: f32 = 0.25;
    let mut random = Seeded::new(seed);
    let mut kept = [true; 16];
    let index = |i: i32, j: i32| -> Option<usize> {
        ((0..N).contains(&i) && (0..N).contains(&j))
            .then(|| usize::try_from(i.wrapping_mul(N).wrapping_add(j)).ok())
            .flatten()
    };
    let at = |kept: &[bool; 16], i: i32, j: i32| -> bool {
        index(i, j)
            .and_then(|k| kept.get(k))
            .copied()
            .unwrap_or(false)
    };
    let count = |cells: &mut dyn Iterator<Item = bool>| cells.filter(|&k| k).count();
    let drops = 4u32.saturating_add(random.below(4));
    let mut dropped = 0u32;
    for _ in 0..64 {
        if dropped == drops {
            break;
        }
        let i = i32::try_from(random.below(4)).unwrap_or(0);
        let j = i32::try_from(random.below(4)).unwrap_or(0);
        let border = i == 0 || j == 0 || i == N - 1 || j == N - 1;
        let open = [(-1, 0), (1, 0), (0, -1), (0, 1)]
            .iter()
            .any(|&(di, dj)| !at(&kept, i.wrapping_add(di), j.wrapping_add(dj)));
        let row_left = count(&mut (0..N).map(|jj| at(&kept, i, jj))) > 1;
        let column_left = count(&mut (0..N).map(|ii| at(&kept, ii, j))) > 1;
        // Only cells reached from outside go, so the patch has no holes.
        if let Some(cell) = index(i, j).and_then(|k| kept.get_mut(k))
            && *cell
            && (border || open)
            && row_left
            && column_left
        {
            *cell = false;
            dropped = dropped.saturating_add(1);
        }
    }
    let place = |n: i32| f32::from(i16::try_from(n).unwrap_or(0)) * STEP;
    let mut canvas = Canvas::blank();
    for i in 0..N {
        for j in 0..N {
            let (x0, z0) = (place(j), place(i));
            let (x1, z1) = (x0 + STEP, z0 + STEP);
            let beside = |di: i32, dj: i32| at(&kept, i.wrapping_add(di), j.wrapping_add(dj));
            // Corners in outline order: each corner, whether it is the low one along x and
            // along z, and whether a cell is kept beside it along x and along z.
            let corners = [
                ([x0, z0], (true, true), beside(0, -1), beside(-1, 0)),
                ([x1, z0], (false, true), beside(0, 1), beside(-1, 0)),
                ([x1, z1], (false, false), beside(0, 1), beside(1, 0)),
                ([x0, z1], (true, false), beside(0, -1), beside(1, 0)),
            ];
            if at(&kept, i, j) {
                let mut outline = Vec::new();
                for (k, &([x, z], (low_x, low_z), side, end)) in corners.iter().enumerate() {
                    if !side && !end && random.next() < 0.5 {
                        let dx = if low_x { STEP * 0.5 } else { -STEP * 0.5 };
                        let dz = if low_z { STEP * 0.5 } else { -STEP * 0.5 };
                        if k.is_multiple_of(2) {
                            outline.extend([[x, z + dz], [x + dx, z]]);
                        } else {
                            outline.extend([[x + dx, z], [x, z + dz]]);
                        }
                    } else {
                        outline.push([x, z]);
                    }
                }
                canvas.polygon(&outline, paint);
            } else if let Some(&([x, z], (low_x, low_z), _, _)) = corners
                .iter()
                .find(|&&(_, _, side, end)| side && end && random.next() < 0.4)
            {
                // A notch between kept cells is half filled, along its diagonal.
                let far_x = if low_x { x1 } else { x0 };
                let far_z = if low_z { z1 } else { z0 };
                canvas.polygon(&[[x, z], [far_x, z], [x, far_z]], paint);
            }
        }
    }
    canvas
}

/// A dual carriageway along `x` narrowing to `narrow` of its width at `x = 0`: its median
/// tapers with it, to a point with `point`; with `fork` the carriageways part over bare ground
/// from mid length to the narrow end; with `verge` brown-olive verges fill the box beside it.
fn highway_taper(narrow: f32, options: &[&str]) -> Option<Canvas> {
    let (mut point, mut fork, mut verge) = (false, false, false);
    for option in options {
        match *option {
            "point" => point = true,
            "fork" => fork = true,
            "verge" => verge = true,
            _ => return None,
        }
    }
    let mut canvas = if verge {
        Canvas::filled(colour("moss")?)
    } else {
        Canvas::blank()
    };
    // Half widths about z = 0.5: the roadway's, the median's and the fork's gap.
    let half = |x: f32| narrow.midpoint((1.0 - narrow) * x);
    let median = |x: f32| {
        if point {
            0.07 * half(x) * x
        } else {
            0.07 * half(x)
        }
    };
    let gap = |x: f32| {
        if fork {
            0.6 * half(0.0) * (1.0 - x / 0.55).max(0.0)
        } else {
            0.0
        }
    };
    canvas.polygon(
        &[
            [0.0, 0.5 - half(0.0)],
            [1.0, 0.0],
            [1.0, 1.0],
            [0.0, 0.5 + half(0.0)],
        ],
        ASPHALT,
    );
    let start = if fork { 0.55 } else { 0.0 };
    let mut middle = vec![[1.0, 0.5 - median(1.0)], [1.0, 0.5 + median(1.0)]];
    if median(start) > 0.0 {
        middle.extend([[start, 0.5 + median(start)], [start, 0.5 - median(start)]]);
    } else {
        middle.push([start, 0.5]);
    }
    canvas.polygon(&middle, colour("olive")?);
    if fork {
        canvas.cut(&[[0.55, 0.5], [0.0, 0.5 - gap(0.0)], [0.0, 0.5 + gap(0.0)]]);
    }
    // A dashed lane line down the middle of each carriageway.
    for side in [-1.0f32, 1.0] {
        let lane = |x: f32| [x, 0.5 + side * (half(x) + median(x).max(gap(x))) * 0.5];
        canvas.dashes(lane(0.0), lane(1.0), 0.02, 7, MARKING);
    }
    Some(canvas)
}

/// A wide road along `x` between olive shoulders, its edges lined.
fn highway_shoulders() -> Canvas {
    let mut canvas = Canvas::filled(ASPHALT);
    let moss = flat_paint(114);
    canvas.rect([0.0, 0.0], [1.0, 0.1], moss);
    canvas.rect([0.0, 0.9], [1.0, 1.0], moss);
    for z in [0.13, 0.86] {
        canvas.rect([0.0, z], [1.0, z + 0.012], MARKING);
    }
    canvas.dashes([0.0, 0.5], [1.0, 0.5], 0.02, 8, MARKING);
    canvas
}

/// A road along `x` narrowing toward `x = 0` to `narrow` of its width, its asphalt ending at
/// `end` with its two lane lines running on as dashes to `x = 0`.
fn road_taper(narrow: f32, end: f32) -> Canvas {
    let mut canvas = Canvas::blank();
    let half_at = |x: f32| narrow.midpoint((1.0 - narrow) * x);
    let edge = |x: f32, side: f32| [x, 0.5 + side * half_at(x)];
    canvas.polygon(
        &[
            edge(end, -1.0),
            edge(1.0, -1.0),
            edge(1.0, 1.0),
            edge(end, 1.0),
        ],
        ASPHALT,
    );
    let line = |x: f32, side: f32| [x, 0.5 + side * half_at(x) * 0.45];
    for side in [-1.0, 1.0] {
        canvas.dashes(line(0.0, side), line(1.0, side), 0.02, 9, MARKING);
    }
    canvas
}

/// Two roads along `x` either side of a strip of bare ground, filling the box at `x = 0` and
/// narrowing toward `x = 1` to `narrow` of their width, each with a dashed centre line.
fn road_pair(narrow: f32) -> Canvas {
    let mut canvas = Canvas::blank();
    let inner = 0.08;
    let width = |x: f32| (0.5 - inner) * (1.0 - (1.0 - narrow) * x);
    for side in [-1.0f32, 1.0] {
        let edge = |x: f32, w: f32| [x, 0.5 + side * (inner + w)];
        canvas.polygon(
            &[
                edge(0.0, 0.0),
                edge(1.0, 0.0),
                edge(1.0, width(1.0)),
                edge(0.0, width(0.0)),
            ],
            ASPHALT,
        );
        canvas.dashes(
            edge(0.0, width(0.0) * 0.5),
            edge(1.0, width(1.0) * 0.5),
            0.02,
            7,
            MARKING,
        );
    }
    canvas
}

/// Flat ground being painted: convex pieces in the unit square on `y = 0`, none overlapping.
struct Canvas {
    pieces: Vec<(Vec<[f32; 2]>, Paint)>,
}

/// Pieces and outlines smaller than this area are dropped as slivers.
const SLIVER: f32 = 1e-7;

impl Canvas {
    /// Bare ground: nothing drawn.
    fn blank() -> Self {
        Self { pieces: Vec::new() }
    }

    /// The whole square in `paint`.
    fn filled(paint: Paint) -> Self {
        let mut canvas = Self::blank();
        canvas.rect([0.0, 0.0], [1.0, 1.0], paint);
        canvas
    }

    /// Paints the rectangle from `low` to `high`.
    fn rect(&mut self, [x0, z0]: [f32; 2], [x1, z1]: [f32; 2], paint: Paint) {
        self.polygon(&[[x0, z0], [x1, z0], [x1, z1], [x0, z1]], paint);
    }

    /// Paints `outline`, a simple polygon star-shaped about its corners' mean, over what lies
    /// under it, clipped to the square.
    fn polygon(&mut self, outline: &[[f32; 2]], paint: Paint) {
        for piece in star_pieces(outline) {
            self.convex(&piece, paint);
        }
    }

    /// Cuts `outline` (star-shaped, as for [`Self::polygon`]) out of what is drawn, leaving bare
    /// ground.
    fn cut(&mut self, outline: &[[f32; 2]]) {
        for piece in star_pieces(outline) {
            self.subtract(&piece);
        }
    }

    /// Paints the convex polygon `outline` over what lies under it, clipped to the square.
    fn convex(&mut self, outline: &[[f32; 2]], paint: Paint) {
        let mut piece = counter_clockwise(outline);
        for (a, b) in [
            ([0.0, 0.0], [1.0, 0.0]),
            ([1.0, 0.0], [1.0, 1.0]),
            ([1.0, 1.0], [0.0, 1.0]),
            ([0.0, 1.0], [0.0, 0.0]),
        ] {
            piece = split(&piece, a, b).0;
        }
        if area(&piece) < SLIVER {
            return;
        }
        self.subtract(&piece);
        self.pieces.push((piece, paint));
    }

    /// Removes the convex `hole` from every piece.
    fn subtract(&mut self, hole: &[[f32; 2]]) {
        let hole = counter_clockwise(hole);
        let mut kept = Vec::with_capacity(self.pieces.len());
        for (piece, paint) in self.pieces.drain(..) {
            let mut rest = piece;
            for (&a, &b) in hole.iter().zip(hole.iter().cycle().skip(1)) {
                let (inside, outside) = split(&rest, a, b);
                if area(&outside) >= SLIVER {
                    kept.push((outside, paint));
                }
                rest = inside;
                if area(&rest) < SLIVER {
                    break;
                }
            }
        }
        self.pieces = kept;
    }

    /// Paints a band of `width` along the polyline `line`, one quad per segment, the joints
    /// filled.
    fn band(&mut self, line: &[[f32; 2]], width: f32, paint: Paint) {
        let half = width * 0.5;
        for pair in line.windows(2) {
            let &[a, b] = pair else { continue };
            let [dx, dz] = [b[0] - a[0], b[1] - a[1]];
            let len = dx.hypot(dz);
            if len <= 0.0 {
                continue;
            }
            let [nx, nz] = [-dz / len * half, dx / len * half];
            self.convex(
                &[
                    [a[0] + nx, a[1] + nz],
                    [b[0] + nx, b[1] + nz],
                    [b[0] - nx, b[1] - nz],
                    [a[0] - nx, a[1] - nz],
                ],
                paint,
            );
        }
        // A joint's outer wedge: a square turned to the bend's halfway direction.
        for &[x, z] in line.iter().skip(1).take(line.len().saturating_sub(2)) {
            let ring: Vec<[f32; 2]> = (0..8u8)
                .map(|i| {
                    let angle = core::f32::consts::TAU * f32::from(i) / 8.0;
                    let (sin, cos) = angle.sin_cos();
                    [x + half * cos, z + half * sin]
                })
                .collect();
            self.convex(&ring, paint);
        }
    }

    /// Paints `count` dashes of `width` from `from` toward `to`, the first at `from`, each half
    /// its share of the length.
    fn dashes(&mut self, from: [f32; 2], to: [f32; 2], width: f32, count: u8, paint: Paint) {
        let at = |t: f32| {
            [
                from[0] + (to[0] - from[0]) * t,
                from[1] + (to[1] - from[1]) * t,
            ]
        };
        let step = 1.0 / f32::from(count);
        for i in 0..count {
            let t = step * f32::from(i);
            self.band(&[at(t), at(t + step * 0.5)], width, paint);
        }
    }

    /// The pieces as upward triangles on `y = 0`.
    fn into_mesh(self) -> OpenModelMesh {
        let mut mesh = OpenModelMesh::default();
        for (piece, paint) in self.pieces {
            let Some((&first, rest)) = piece.split_first() else {
                continue;
            };
            for pair in rest.windows(2) {
                let &[b, c] = pair else { continue };
                let cross =
                    (b[0] - first[0]) * (c[1] - first[1]) - (b[1] - first[1]) * (c[0] - first[0]);
                if cross.abs() < SLIVER {
                    continue;
                }
                let lift = |[x, z]: [f32; 2]| [x.clamp(0.0, 1.0), 0.0, z.clamp(0.0, 1.0)];
                // Upward runs from +x toward +z seen from above: a negative cross.
                if cross < 0.0 {
                    tri(&mut mesh, lift(first), lift(b), lift(c), paint);
                } else {
                    tri(&mut mesh, lift(first), lift(c), lift(b), paint);
                }
            }
        }
        mesh
    }
}

/// `outline` cut into convex triangles fanned about its corners' mean.
fn star_pieces(outline: &[[f32; 2]]) -> Vec<Vec<[f32; 2]>> {
    if outline.len() < 3 {
        return Vec::new();
    }
    #[expect(clippy::cast_precision_loss, reason = "an outline has few corners")]
    let count = outline.len() as f32;
    let centre = outline
        .iter()
        .fold([0.0, 0.0], |[x, z], p| [x + p[0] / count, z + p[1] / count]);
    if is_convex(outline) {
        return vec![outline.to_vec()];
    }
    outline
        .iter()
        .zip(outline.iter().cycle().skip(1))
        .map(|(&a, &b)| vec![centre, a, b])
        .collect()
}

/// Whether `outline` turns the same way at every corner.
fn is_convex(outline: &[[f32; 2]]) -> bool {
    let mut turn: Option<bool> = None;
    let next = outline.iter().cycle().skip(1);
    let after = outline.iter().cycle().skip(2);
    for ((a, b), c) in outline.iter().zip(next).zip(after) {
        let cross = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
        if cross.abs() < 1e-9 {
            continue;
        }
        let left = cross > 0.0;
        if *turn.get_or_insert(left) != left {
            return false;
        }
    }
    true
}

/// Twice the signed area of `polygon`, positive when it runs counter-clockwise in `(x, z)`.
fn signed_area2(polygon: &[[f32; 2]]) -> f32 {
    polygon
        .iter()
        .zip(polygon.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum()
}

/// The area of `polygon`.
fn area(polygon: &[[f32; 2]]) -> f32 {
    if polygon.len() < 3 {
        return 0.0;
    }
    signed_area2(polygon).abs() * 0.5
}

/// `polygon` running counter-clockwise in `(x, z)`.
fn counter_clockwise(polygon: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut out = polygon.to_vec();
    if signed_area2(polygon) < 0.0 {
        out.reverse();
    }
    out
}

/// The parts of the convex `polygon` left of the line from `a` to `b` and right of it.
fn split(polygon: &[[f32; 2]], a: [f32; 2], b: [f32; 2]) -> (Vec<[f32; 2]>, Vec<[f32; 2]>) {
    let side = |p: [f32; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for (&p, &q) in polygon.iter().zip(polygon.iter().cycle().skip(1)) {
        let (sp, sq) = (side(p), side(q));
        if sp >= 0.0 {
            left.push(p);
        }
        if sp <= 0.0 {
            right.push(p);
        }
        if (sp > 0.0 && sq < 0.0) || (sp < 0.0 && sq > 0.0) {
            let t = sp / (sp - sq);
            let cross = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
            left.push(cross);
            right.push(cross);
        }
    }
    (dedup(left), dedup(right))
}

/// `polygon` without corners that repeat the one before.
fn dedup(polygon: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = Vec::with_capacity(polygon.len());
    for p in polygon {
        if out
            .last()
            .is_none_or(|q| (q[0] - p[0]).abs() > 1e-6 || (q[1] - p[1]).abs() > 1e-6)
        {
            out.push(p);
        }
    }
    if out.len() > 1
        && out
            .first()
            .zip(out.last())
            .is_some_and(|(a, b)| (a[0] - b[0]).abs() <= 1e-6 && (a[1] - b[1]).abs() <= 1e-6)
    {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covered(mesh: &OpenModelMesh) -> f32 {
        mesh.triangles
            .iter()
            .map(|([a, b, c], _)| {
                let (u, v) = ([b[0] - a[0], b[2] - a[2]], [c[0] - a[0], c[2] - a[2]]);
                0.5 * (u[0] * v[1] - u[1] * v[0]).abs()
            })
            .sum()
    }

    #[test]
    fn every_name_lies_flat_faces_up_and_spans_the_square() {
        for &name in FLAT {
            let mesh = mesh(name).unwrap_or_else(|| panic!("{name} has a mesh"));
            assert!(!mesh.triangles.is_empty(), "{name}");
            let (mut low, mut high) = ([1.0f32; 2], [0.0f32; 2]);
            for ([a, b, c], _) in &mesh.triangles {
                assert!(
                    [a, b, c].iter().all(|p| p[1] == 0.0),
                    "{name} lies on y = 0"
                );
                let (u, v) = ([b[0] - a[0], b[2] - a[2]], [c[0] - a[0], c[2] - a[2]]);
                assert!(
                    u[1] * v[0] - u[0] * v[1] > 0.0,
                    "{name}: {a:?} {b:?} {c:?} faces up"
                );
                for p in [a, b, c] {
                    low = [low[0].min(p[0]), low[1].min(p[2])];
                    high = [high[0].max(p[0]), high[1].max(p[2])];
                }
            }
            for axis in 0..2 {
                assert!(
                    low[axis] < 1e-4 && high[axis] > 1.0 - 1e-4,
                    "{name} spans 0..1: {low:?} {high:?}"
                );
            }
        }
    }

    #[test]
    fn layers_tile_the_square_without_overlap() {
        // A filled square with layers over it covers the square exactly once.
        for name in [
            "flat:corner:khaki:sand:45x45",
            "flat:highway:taper:70:verge",
            "flat:highway:shoulders",
        ] {
            let area = covered(&mesh(name).expect(name));
            assert!((area - 1.0).abs() < 1e-3, "{name} covers {area}");
        }
    }

    #[test]
    fn two_seeds_of_a_patch_differ() {
        let one = mesh("flat:patch:khaki:10").expect("seed 10");
        let two = mesh("flat:patch:khaki:11").expect("seed 11");
        assert_ne!(one.triangles, two.triangles);
    }

    #[test]
    fn a_full_corner_cut_leaves_a_triangle() {
        let area = covered(&mesh("flat:cut:khaki:0:0:0:100").expect("triangle"));
        assert!((area - 0.5).abs() < 1e-4, "covers {area}");
    }

    /// A fingerprint of `mesh`: its triangle count and a position-weighted sum of its corners and
    /// paints.
    fn fingerprint(mesh: &OpenModelMesh) -> (usize, f64) {
        let mut sum = 0.0f64;
        for (i, (corners, paint)) in mesh.triangles.iter().enumerate() {
            let weight = f64::from(u32::try_from(i).unwrap_or(0)) + 1.0;
            for (k, corner) in corners.iter().enumerate() {
                for (axis, value) in corner.iter().enumerate() {
                    let place = f64::from(u8::try_from(k).unwrap_or(0)) * 3.0
                        + f64::from(u8::try_from(axis).unwrap_or(0))
                        + 1.0;
                    sum += weight * place * f64::from(*value);
                }
            }
            sum += weight * f64::from(*paint);
        }
        (mesh.triangles.len(), sum)
    }

    #[test]
    fn the_older_ground_pieces_are_unchanged() {
        // Pinned before this module landed (#2306): its families leave the older pieces alone.
        for (name, want) in [
            ("flat:road", PINNED_ROAD),
            ("flat:runways", PINNED_RUNWAYS),
            ("flat:highway", PINNED_HIGHWAY),
            ("flat:coast", PINNED_COAST),
        ] {
            let got = fingerprint(&super::super::generator_mesh(name).expect(name));
            assert_eq!(got.0, want.0, "{name} triangle count");
            assert!((got.1 - want.1).abs() < 1e-3, "{name}: {got:?} is {want:?}");
        }
    }

    const PINNED_ROAD: (usize, f64) = (36, 44_353.619_797);
    const PINNED_RUNWAYS: (usize, f64) = (90, 273_475.393_191);
    const PINNED_HIGHWAY: (usize, f64) = (58, 133_071.639_236);
    const PINNED_COAST: (usize, f64) = (6, 3_821.400_002);

    #[test]
    fn unknown_parameters_have_no_mesh() {
        for name in [
            "flat:fill:mauve",
            "flat:cut:lawn:0:0:0",
            "flat:highway:taper:30:wiggle",
            "flat:highway:taper:130",
            "flat:patch:khaki:x",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }
}
