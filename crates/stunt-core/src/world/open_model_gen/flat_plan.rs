//! Flat ground plans (issues #2298-#2306): families of ground tiles, each drawn by painting areas
//! and markings onto a [`Canvas`] in layers. A tile's edge crossings, where its colours meet each
//! side, sit where the original's do, so tiles laid side by side line up.
//!
//! A later layer cuts its outline out of the layers under it, so the mesh is tiled: no two of its
//! faces share a point of the plane, and nothing fights for depth.

use super::{OpenModelMesh, Paint, cuboid, gable_roof, tri};

#[cfg(test)]
/// Every name of this module's families that a prop row draws, or a test pins.
pub(super) const FLAT: &[&str] = &[
    "flat:fill:beige",
    "flat:fill:sage",
    "flat:fill:dirt",
    "flat:fill:moss",
    "flat:cut:water:33x100:0:100x33:0",
    "flat:cut:field:0:50x50:0:100",
    "flat:cut:dark:0:100x50:50:0",
    "flat:cut:navy:100:0:33x50:0",
    "flat:cut:earth:0:50x100:0:50x100",
    "flat:cut:earth:50x100:0:50x100:0",
    "flat:cut:khaki:0:0:0:50x100",
    "flat:cut:khaki:0:0:0:62x88",
    "flat:cut:khaki:0:0:0:100",
    "flat:disc:moss",
    "flat:plot:water:0,0_100,0_100,100_0,100:field:0,0_0,50_50,25_100,75_100,0:sand:0,50_50,25_100,75_100,25_50,0_0,25",
    "flat:plot:water:0,0_100,0_100,100_0,100:field:50,0_38,50_100,100_100,0:olive:50,0_25,50_100,100_38,50",
    "flat:plot:water:0,0_100,0_100,100_0,100:field:100,0_50,0_100,100:olive:50,0_25,0_75,50",
    "flat:plot:water:0,0_100,0_100,100_0,100:field:50,0_50,25_100,50_100,0:olive:50,0_25,25_100,50_50,25",
    "flat:plot:sand:0,0_100,0_100,100_0,100:beige:50,50_50,75_100,75_100,50:khaki:0,100_50,100_50,50_100,50_100,0_0,0",
    "flat:plot:dark:0,25_0,50_37,50_50,75_25,75_25,100_50,100_75,87_100,50_100,25_87,0_38,0_50,25",
    "flat:plot:dark:0,0_25,25_0,25_0,50_25,50_13,75_37,100_50,75_63,100_100,100_100,75_87,50_50,50_50,25_75,0",
    "flat:plot:water:0,0_100,0_100,100_0,100:field:0,50_16,75_19,75_19,87_25,100_37,100_25,75_25,50_50,25_100,0_50,0_35,6_25,0_18,3_20,13_16,25_12,25",
    "flat:plot:water:0,0_100,0_100,100_0,100:field:19,50_13,25_0,25_13,50:50,0_13,0_0,25_13,25:50,25_63,0_50,0:100,50_100,0_63,0:50,88_75,100_100,100_81,75:100,100_100,50_63,50_81,75",
    "flat:plot:grey:0,50_0,83_60,83_90,100_100,67_20,0_10,33_20,50",
    "flat:plot:grey:75,0_17,50_0,50_0,75_32,75_25,87_42,100_100,0",
    "flat:plot:grey:100,100_100,92_50,92_50,100:100,8_100,0_50,0_50,8:0,44_0,48_37,48_37,44:0,52_0,56_37,56_37,52:50,100_50,92_44,83_38,83:50,0_38,17_44,17_50,8:37,56_38,83_44,83_44,17_38,17_37,44",
    "flat:plot:grey:0,0_0,67_34,67_34,100_100,100_100,0",
    "flat:plot:grey:0,0_0,100_53,100_53,67_100,67_100,0",
    "flat:plot:moss:0,0_0,9_50,18:0,91_0,100_50,82:grey:0,9_0,91_50,82_100,68_100,32_50,18:olive:0,45_0,55_50,55_100,50_50,45",
    "flat:plot:grey:0,57_0,100_100,89_100,54:0,43_100,46_100,11_0,0:olive:0,57_100,54_100,46_0,43",
    "flat:plot:grey:0,0_0,45_100,50_100,14:0,100_100,86_100,50_0,55:olive:0,45_0,55_100,50",
    "flat:plot:grey:100,50_0,57_0,100_100,79:0,0_0,43_100,50_100,21:olive:0,43_0,57_100,50",
    "flat:plot:grey:100,50_100,28_50,11_50,44:0,0_0,44_50,44_50,11:50,89_100,72_50,56_0,56_0,100:100,72_100,50_50,56:olive:0,44_0,56_50,56_100,50_50,44",
    "flat:plot:grey:0,0_0,100_100,75_100,25",
    "flat:plot:moss:100,91_50,82_100,100:50,18_100,9_100,0:grey:0,41_50,45_100,45_100,9_50,18_0,23:0,59_0,77_50,82_100,91_100,55_50,55:olive:50,45_50,55_100,55_100,45",
    "flat:plot:grey:0,82_100,91_100,55_0,55:0,45_100,45_100,9_0,18:olive:0,45_0,55_100,55_100,45:moss:0,18_100,9_100,0:0,82_100,100_100,91",
    "flat:plot:grey:0,93_50,100_100,100_100,57_0,64:0,7_0,36_100,43_100,0",
    "flat:plot:grey:0,39_50,44_100,44_100,0_50,11_0,17:0,61_0,83_50,89_100,100_100,56_50,56:olive:50,44_50,56_100,56_100,44",
    "flat:plot:grey:0,25_0,75_100,100_100,0",
    "flat:plot:dark:48,54_27,100_100,100:0,50_25,50_25,100_47,53_7,19_0,19:grey:0,19_7,19_100,100_100,94_0,6:0,50_0,100_25,100_25,50:sage:25,100_27,100_48,54_47,53:field:0,0_0,6_100,94_100,87",
    "flat:plot:dark:0,6_0,56_25,56_25,100_100,100_100,94:field:0,0_0,6_100,94_100,87:grey:0,56_0,100_25,100_25,56",
    "flat:plot:lawn:0,0_100,0_100,100_0,100:cyan:0,50_25,87_50,100_62,100_100,81_100,69_94,25_62,0_38,0_9,13:grey:0,12_9,12_9,0_0,0",
    "flat:plot:lawn:0,0_100,0_100,100_0,100:cyan:0,69_0,81_25,88_38,100_62,100_75,75_62,56_50,50_37,50_9,56:grey:0,81_0,100_9,100",
    "flat:plot:khaki:0,75_0,100_100,100_75,75_75,25_50,0_25,0_0,25_25,50_25,75",
    "flat:plot:khaki:25,0_0,0_0,100_25,67_50,67_75,100_100,67_75,33_50,33",
    "flat:plot:khaki:50,25_50,50_75,75_75,100_100,100_100,0_75,0:0,25_0,100_25,100_50,75",
    "flat:plot:khaki:0,100_100,100_100,0_75,0_75,50_50,50_0,0",
    "flat:plot:grey:0,0_100,0_100,100_0,100:moss:0,9_100,9_100,0_0,0:0,91_0,100_100,100_100,91",
    "flat:shore:0-12-25-25-25:25-25-25-38-50:sand",
    "flat:shore:0-12-25-38-50:50-38-25-25-25:sand",
    "flat:shore:50-50-50-38-25:25:sand",
    "flat:shore:25-12-0-38-75:25:sand",
    "flat:shore:50-54-58-62-67-71-75-71-67-62-58-54-50:25-21-17-12-8-4-20-4-8-12-17-21-25:sand:r",
    "flat:shore:25-38-50-62-50-62-50-62-75:2:olive",
    "flat:shore:25-25-25-50-25-34-44-53-62:2:olive",
    "flat:shore:38-25-44-62-62:2:olive",
    "flat:shore:13-21-29-38-31-25-50-50-50:2:olive",
    "flat:shore:100-50-38-25-0:2:olive:j3",
    "flat:shore:100-88-75-25-30-35-33-25-0:2:olive:j2",
    "flat:shore:100-62-75-62-50-33-17-0-0:2:olive",
    "flat:link:centre:275-350:50-125:w69,69_31,31",
    "flat:link:edges:275-350:50-125:w69,69_31,31",
    "flat:link:plain:275-350:50-125:w69,69_31,31",
    "flat:link:lanes:275-350:50-125:w69,69_31,31",
    "flat:link:centre:375-450:150-225:w31,69_69,31",
    "flat:link:edges:375-450:150-225:w31,69_69,31",
    "flat:link:dashed:375-450:150-225:w31,69_69,31",
    "flat:link:centre:75-150:250-325:w69,69_31,31",
    "flat:link:edges:250-325:75-150:w69,69_31,31",
    "flat:link:lanes:250-325:75-150:w69,69_31,31",
    "flat:link:centre:175-250:350-426:w31,69_69,31",
    "flat:link:plain:175-250:350-426:w31,69_69,31",
    "flat:link:lanes:175-250:350-426:w31,69_69,31",
    "flat:link:dashed:167-225:350-400:w87,67_75,100:w50,50_38,83:w13,17_0,50",
    "flat:shore:0-55:6:grey:wnone:ldark:p25x30",
    "flat:shore:85-80-70-20-100-100:2:olive",
    "flat:shore:85-80-70-20-100-100:2:olive:j1",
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
    ("cyan", flat_paint(224)),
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
    if let Some(rest) = name.strip_prefix("ground:") {
        return ground_solid(rest);
    }
    let parts: Vec<&str> = name.strip_prefix("flat:")?.split(':').collect();
    let canvas = match parts.as_slice() {
        ["fill", c] => Canvas::filled(colour(c)?),
        ["cut", c, corners @ ..] => cut(colour(c)?, corners)?,
        ["disc", c] => disc(colour(c)?),
        ["plot", parts @ ..] => plot(parts)?,
        ["shore", stations, band, band_colour, options @ ..] => {
            shore(stations, band, colour(band_colour)?, options)?
        }
        ["link", style, mouths @ ..] => link(RoadStyle::parse(style)?, mouths)?,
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

/// Areas painted in turn, each later one over those before: `parts` are colour names and
/// outlines, each outline a simple polygon of `x,z` percent corners joined by `_` painted in the
/// colour named last, so a tile's edge crossings sit where its neighbours' do.
fn plot(parts: &[&str]) -> Option<Canvas> {
    let mut canvas = Canvas::blank();
    let mut paint = None;
    let mut painted = false;
    for part in parts {
        if let Some(named) = colour(part) {
            paint = Some(named);
            continue;
        }
        let corners = part
            .split('_')
            .map(|corner| {
                let (x, z) = corner.split_once(',')?;
                Some([percent(x)?, percent(z)?])
            })
            .collect::<Option<Vec<[f32; 2]>>>()?;
        if corners.len() < 3 {
            return None;
        }
        for piece in ear_pieces(&corners) {
            canvas.convex(&piece, paint?);
        }
        painted = true;
    }
    painted.then_some(canvas)
}

/// The options a shore or pond takes after its own parameters: `l<colour>` its land,
/// `w<colour>` its water (`wnone` bare ground), `j<seed>` a jagged shoreline, `p<W>x<H>` an
/// asphalt pad in the `(1, 0)` corner, `r` a grey rock at a fixed spot (`x` 0.42 to 0.58,
/// `z` 0.25 to 0.5), in the water only where the shoreline's `z` there
/// exceeds 0.5 (always inside a pond).
struct ShoreOptions {
    land: Paint,
    water: Option<Paint>,
    jag: Option<u32>,
    pad: Option<[f32; 2]>,
    rock: bool,
}

impl ShoreOptions {
    fn parse(options: &[&str], water: Paint) -> Option<Self> {
        let mut parsed = Self {
            land: colour("field")?,
            water: Some(water),
            jag: None,
            pad: None,
            rock: false,
        };
        for option in options {
            match option.split_at_checked(1)? {
                ("l", name) => parsed.land = colour(name)?,
                ("w", "none") => parsed.water = None,
                ("w", name) => parsed.water = Some(colour(name)?),
                ("j", seed) => parsed.jag = Some(seed.parse().ok()?),
                ("p", size) => parsed.pad = Some(cut_size(size)?),
                ("r", "") => parsed.rock = true,
                _ => return None,
            }
        }
        Some(parsed)
    }

    /// Paints the pad and the rock, over what is drawn.
    fn finish(&self, canvas: &mut Canvas) {
        if let Some([w, h]) = self.pad {
            canvas.rect([1.0 - w, 0.0], [1.0, h], ASPHALT);
        }
        if self.rock {
            canvas.polygon(&[[0.42, 0.25], [0.58, 0.25], [0.5, 0.5]], STONE);
        }
    }
}

/// The rock's flat paint.
const STONE: Paint = flat_paint(42);

/// A shoreline across the square: water on the low-`z` side of the line through `stations`
/// (`z` percents at evenly spaced `x`, joined by `-`), then a band in `band_colour`, then land.
/// `band` is the band's depth in percent, one for every station or one per station.
fn shore(stations: &str, band: &str, band_colour: Paint, options: &[&str]) -> Option<Canvas> {
    let options = ShoreOptions::parse(options, colour("water")?)?;
    let heights = stations
        .split('-')
        .map(percent)
        .collect::<Option<Vec<f32>>>()?;
    let mut depths = band.split('-').map(percent).collect::<Option<Vec<f32>>>()?;
    if let [depth] = depths.as_slice() {
        depths = vec![*depth; heights.len()];
    }
    if depths.len() != heights.len() {
        return None;
    }
    let last = heights.len().checked_sub(1).filter(|&n| n > 0)?;
    let spacing = 1.0 / f32::from(u8::try_from(last).ok()?);
    let mut line: Vec<[f32; 3]> = heights
        .iter()
        .zip(&depths)
        .zip(0u8..)
        .map(|((&z, &depth), i)| [f32::from(i) * spacing, z, depth])
        .collect();
    if let Some(seed) = options.jag {
        line = jagged(&line, seed);
    }
    let mut canvas = Canvas::filled(options.land);
    // Each segment's column, from the shore's far edge up to z = 0, then the water over it.
    for pair in line.windows(2) {
        let &[[xa, za, da], [xb, zb, db]] = pair else {
            continue;
        };
        canvas.convex(
            &[[xa, 0.0], [xb, 0.0], [xb, zb + db], [xa, za + da]],
            band_colour,
        );
        let column = [[xa, 0.0], [xb, 0.0], [xb, zb], [xa, za]];
        match options.water {
            Some(water) => canvas.convex(&column, water),
            None => canvas.subtract(&column),
        }
    }
    options.finish(&mut canvas);
    Some(canvas)
}

/// `line` with a seeded zigzag point between each pair of its points, pushed off the line by up
/// to a third of the segment's length.
fn jagged(line: &[[f32; 3]], seed: u32) -> Vec<[f32; 3]> {
    let mut random = Seeded::new(seed);
    let mut out = Vec::with_capacity(line.len().saturating_mul(3));
    for pair in line.windows(2) {
        let &[[xa, za, da], [xb, zb, db]] = pair else {
            continue;
        };
        out.push([xa, za, da]);
        for t in [0.33f32, 0.66] {
            let push = (random.next() - 0.5) * 0.66 * (xb - xa).hypot(zb - za);
            out.push([
                xa + (xb - xa) * t,
                (za + (zb - za) * t + push).clamp(0.0, 1.0),
                da + (db - da) * t,
            ]);
        }
    }
    if let Some(&end) = line.last() {
        out.push(end);
    }
    out
}

/// The solid ground pieces `slab:<colour>` (a block filling the box) and `ridge:<colour>` (a
/// gabled ridge along `x` on a low plinth), shaded.
fn ground_solid(name: &str) -> Option<OpenModelMesh> {
    let (form, paint) = name.split_once(':')?;
    let paint = match paint {
        "olive" => Paint {
            base: 112,
            dim: 0,
            bright: 4,
        },
        "stone" => Paint {
            base: 32,
            dim: 10,
            bright: 16,
        },
        _ => return None,
    };
    let mut mesh = OpenModelMesh::default();
    match form {
        "slab" => cuboid(&mut mesh, [0.0; 3], [1.0; 3], paint),
        "ridge" => {
            cuboid(&mut mesh, [0.0; 3], [1.0, 0.06, 1.0], paint);
            gable_roof(&mut mesh, [0.0, 0.06, 0.0], [1.0; 3], paint);
        }
        _ => return None,
    }
    Some(mesh)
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
}

/// A road's markings: `centre` a yellow centre line and dashed white lanes, `edges` a yellow
/// centre line and white edge lines, `lanes` yellow edge lines and white lane lines, `dashed`
/// yellow edge lines and a dashed white centre, `plain` none.
#[derive(Clone, Copy)]
enum RoadStyle {
    Centre,
    Edges,
    Lanes,
    Dashed,
    Plain,
}

/// Road-line yellow.
const YELLOW: Paint = flat_paint(84);

/// A marking line's half width.
const LINE: f32 = 0.008;

impl RoadStyle {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "centre" => Self::Centre,
            "edges" => Self::Edges,
            "lanes" => Self::Lanes,
            "dashed" => Self::Dashed,
            "plain" => Self::Plain,
            _ => return None,
        })
    }
}

/// A road joining two openings in the square's edge, each a span `a-b` of the perimeter in
/// percent of one side (`0` at `(0, 0)`, `100` at `(1, 0)`, `200` at `(1, 1)`, `300` at
/// `(0, 1)`, past `400` wrapping round), so each opening sits where a neighbour's road meets
/// it, marked in `style` down its middle. Parts after them, each `w<x,z>_<x,z>` (percent
/// corners), are waists the road passes through in turn; it is the hull of each opening or
/// waist and the next.
fn link(style: RoadStyle, parts: &[&str]) -> Option<Canvas> {
    let [first, last, waists @ ..] = parts else {
        return None;
    };
    let mut chords = vec![span(first)?];
    for waist in waists {
        let (p, q) = waist.strip_prefix('w')?.split_once('_')?;
        let corner = |text: &str| -> Option<[f32; 2]> {
            let (x, z) = text.split_once(',')?;
            Some([percent(x)?, percent(z)?])
        };
        chords.push(vec![corner(p)?, corner(q)?]);
    }
    chords.push(span(last)?);
    let mut canvas = Canvas::blank();
    let mut line = Vec::with_capacity(chords.len());
    for chord in &chords {
        line.push(chord_middle(chord)?);
    }
    let mut half = f32::INFINITY;
    for (pair, ends) in chords.windows(2).zip(line.windows(2)) {
        let ([a, b], &[from, to]) = (pair, ends) else {
            continue;
        };
        let mut corners = a.clone();
        corners.extend_from_slice(b);
        canvas.convex(&hull(corners), ASPHALT);
        half = half.min(across(a, from, to)?).min(across(b, from, to)?);
    }
    canvas.markings(&reach_out(&line), 0.85 * half, style);
    Some(canvas)
}

/// An opening `a-b` round the perimeter, in percent of a side.
fn span(text: &str) -> Option<Vec<[f32; 2]>> {
    let (a, b) = text.split_once('-')?;
    let (a, b): (u16, u16) = (a.parse().ok()?, b.parse().ok()?);
    (a < b && b <= 800).then(|| mouth(f32::from(a) / 100.0, f32::from(b) / 100.0))
}

/// `line` lengthened by 0.05 past each end along its end segments, so its markings reach the
/// square's edge.
fn reach_out(line: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let push = |end: [f32; 2], before: [f32; 2]| {
        let (dx, dz) = (end[0] - before[0], end[1] - before[1]);
        let length = dx.hypot(dz).max(1e-6);
        [end[0] + dx * 0.05 / length, end[1] + dz * 0.05 / length]
    };
    let mut out = line.to_vec();
    if let (Some(&first), Some(&second), Some(head)) = (line.first(), line.get(1), out.first_mut())
    {
        *head = push(first, second);
    }
    if let ([.., before, last], Some(tail)) = (line, out.last_mut()) {
        *tail = push(*last, *before);
    }
    out
}

/// The point `p` of the way round the square's perimeter, one unit a side from `(0, 0)`.
fn perimeter(p: f32) -> [f32; 2] {
    let p = p.rem_euclid(4.0);
    if p <= 1.0 {
        [p, 0.0]
    } else if p <= 2.0 {
        [1.0, p - 1.0]
    } else if p <= 3.0 {
        [3.0 - p, 1.0]
    } else {
        [0.0, 4.0 - p]
    }
}

/// An opening from `a` to `b` round the perimeter: its ends and the square's corners between.
fn mouth(a: f32, b: f32) -> Vec<[f32; 2]> {
    let mut points = vec![perimeter(a)];
    for corner in 1..8u8 {
        let at = f32::from(corner);
        if at > a && at < b {
            points.push(perimeter(at));
        }
    }
    points.push(perimeter(b));
    points
}

/// The middle of an opening's chord, from its first point to its last.
fn chord_middle(mouth: &[[f32; 2]]) -> Option<[f32; 2]> {
    let (first, last) = (mouth.first()?, mouth.last()?);
    Some([
        f32::midpoint(first[0], last[0]),
        f32::midpoint(first[1], last[1]),
    ])
}

/// Half the opening's width across the line from `from` to `to`.
fn across(mouth: &[[f32; 2]], from: [f32; 2], to: [f32; 2]) -> Option<f32> {
    let (first, last) = (mouth.first()?, mouth.last()?);
    let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
    let length = dx.hypot(dz).max(1e-6);
    let (nx, nz) = (-dz / length, dx / length);
    Some(0.5 * ((last[0] - first[0]) * nx + (last[1] - first[1]) * nz).abs())
}

/// The convex hull of `points`, counter-clockwise.
fn hull(mut points: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    points.sort_by(|p, q| p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1])));
    let turn = |o: [f32; 2], a: [f32; 2], b: [f32; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let chain = |points: &mut dyn Iterator<Item = [f32; 2]>| {
        let mut side: Vec<[f32; 2]> = Vec::new();
        for p in points {
            while let [.., a, b] = side.as_slice() {
                if turn(*a, *b, p) > 1e-9 {
                    break;
                }
                side.pop();
            }
            side.push(p);
        }
        side.pop();
        side
    };
    let mut lower = chain(&mut points.iter().copied());
    let upper = chain(&mut points.iter().rev().copied());
    lower.extend(upper);
    lower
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
        let hole = counter_clockwise(&dedup(hole.to_vec()));
        if area(&hole) < SLIVER {
            return;
        }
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

    /// Paints `style`'s lines along `line` for a road `half` wide each side, over what is drawn.
    fn markings(&mut self, line: &[[f32; 2]], half: f32, style: RoadStyle) {
        let length = arc_length(line);
        let solid = |canvas: &mut Self, at: f32, paint: Paint| {
            canvas.strip(line, (at - LINE, at + LINE), (0.0, length), paint);
        };
        let dashed = |canvas: &mut Self, at: f32| {
            let period = 0.12;
            for k in 0..64u8 {
                let s = f32::from(k) * period;
                if s >= length {
                    break;
                }
                canvas.strip(line, (at - LINE, at + LINE), (s, s + period * 0.5), MARKING);
            }
        };
        match style {
            RoadStyle::Centre => {
                solid(self, 0.0, YELLOW);
                dashed(self, -half * 0.5);
                dashed(self, half * 0.5);
            }
            RoadStyle::Edges => {
                solid(self, 0.0, YELLOW);
                solid(self, -half * 0.85, MARKING);
                solid(self, half * 0.85, MARKING);
            }
            RoadStyle::Lanes => {
                solid(self, -half * 0.85, YELLOW);
                solid(self, half * 0.85, YELLOW);
                solid(self, -half / 3.0, MARKING);
                solid(self, half / 3.0, MARKING);
            }
            RoadStyle::Dashed => {
                solid(self, -half * 0.85, YELLOW);
                solid(self, half * 0.85, YELLOW);
                dashed(self, 0.0);
            }
            RoadStyle::Plain => {}
        }
    }

    /// Paints the strip of `line` between the sideways offsets `d0..d1`, over the stretch
    /// `s0..s1` of its length.
    fn strip(
        &mut self,
        line: &[[f32; 2]],
        (d0, d1): (f32, f32),
        (s0, s1): (f32, f32),
        paint: Paint,
    ) {
        let (inner, outer) = (offset(line, d0), offset(line, d1));
        let mut start = 0.0;
        for (i, pair) in line.windows(2).enumerate() {
            let &[a, b] = pair else { continue };
            let length = (b[0] - a[0]).hypot(b[1] - a[1]);
            let end = start + length;
            let (from, to) = (s0.max(start), s1.min(end));
            if to > from && length > 0.0 {
                let (t0, t1) = ((from - start) / length, (to - start) / length);
                let at = |side: &[[f32; 2]], t: f32| {
                    let p = side.get(i).copied().unwrap_or_default();
                    let q = side.get(i.wrapping_add(1)).copied().unwrap_or_default();
                    [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]
                };
                self.convex(
                    &[
                        at(&inner, t0),
                        at(&inner, t1),
                        at(&outer, t1),
                        at(&outer, t0),
                    ],
                    paint,
                );
            }
            start = end;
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

/// The length of the polyline `line`.
fn arc_length(line: &[[f32; 2]]) -> f32 {
    line.windows(2)
        .map(|pair| match *pair {
            [a, b] => (b[0] - a[0]).hypot(b[1] - a[1]),
            _ => 0.0,
        })
        .sum()
}

/// `line` moved `d` to its left (from `+x` toward `+z` seen along it), mitred at each joint.
fn offset(line: &[[f32; 2]], d: f32) -> Vec<[f32; 2]> {
    let normal = |a: [f32; 2], b: [f32; 2]| {
        let [dx, dz] = [b[0] - a[0], b[1] - a[1]];
        let length = dx.hypot(dz).max(1e-6);
        [-dz / length, dx / length]
    };
    line.iter()
        .enumerate()
        .map(|(i, &p)| {
            let before = i.checked_sub(1).and_then(|j| line.get(j)).copied();
            let after = line.get(i.wrapping_add(1)).copied();
            let n = match (before, after) {
                (Some(a), Some(b)) => {
                    let (n1, n2) = (normal(a, p), normal(p, b));
                    let mitre = [n1[0] + n2[0], n1[1] + n2[1]];
                    let along = (mitre[0] * n1[0] + mitre[1] * n1[1]).max(0.2);
                    [mitre[0] / along, mitre[1] / along]
                }
                (Some(a), None) => normal(a, p),
                (None, Some(b)) => normal(p, b),
                (None, None) => [0.0, 0.0],
            };
            [p[0] + n[0] * d, p[1] + n[1] * d]
        })
        .collect()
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

/// The simple polygon `outline` cut into triangles by clipping ears, for outlines that are not
/// star-shaped.
fn ear_pieces(outline: &[[f32; 2]]) -> Vec<Vec<[f32; 2]>> {
    let mut rest = counter_clockwise(&dedup(outline.to_vec()));
    let mut out = Vec::new();
    let mut misses = 0usize;
    while rest.len() > 3 && misses < rest.len() {
        let (Some(&a), Some(&b), Some(&c)) = (rest.first(), rest.get(1), rest.get(2)) else {
            break;
        };
        let turn = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
        let ear = turn > 1e-9 && !rest.iter().skip(3).any(|&p| within_triangle(p, [a, b, c]));
        if ear {
            out.push(vec![a, b, c]);
            rest.remove(1);
            misses = 0;
        } else {
            rest.rotate_left(1);
            misses = misses.saturating_add(1);
        }
    }
    if rest.len() == 3 {
        out.push(rest);
    }
    out
}

/// Whether `p` lies in the counter-clockwise triangle `t` or on its edges.
fn within_triangle(p: [f32; 2], t: [[f32; 2]; 3]) -> bool {
    let [a, b, c] = t;
    let side =
        |u: [f32; 2], v: [f32; 2]| (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]);
    side(a, b) >= -1e-9 && side(b, c) >= -1e-9 && side(c, a) >= -1e-9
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
            "flat:plot:sand:0,0_100,0_100,100_0,100:beige:50,50_50,75_100,75_100,50:khaki:0,100_50,100_50,50_100,50_100,0_0,0",
            "flat:plot:grey:0,0_100,0_100,100_0,100:moss:0,9_100,9_100,0_0,0:0,91_0,100_100,100_100,91",
            "flat:shore:0-12-25-25-25:25-25-25-38-50:sand",
            "flat:shore:50-54-58-62-67-71-75-71-67-62-58-54-50:25-21-17-12-8-4-20-4-8-12-17-21-25:sand:r",
            "flat:plot:lawn:0,0_100,0_100,100_0,100:cyan:0,69_0,81_25,88_38,100_62,100_75,75_62,56_50,50_37,50_9,56:grey:0,81_0,100_9,100",
            "flat:plot:water:0,0_100,0_100,100_0,100:field:19,50_13,25_0,25_13,50:50,0_13,0_0,25_13,25:50,25_63,0_50,0:100,50_100,0_63,0:50,88_75,100_100,100_81,75:100,100_100,50_63,50_81,75",
            "flat:shore:85-80-70-20-100-100:2:olive:j1",
        ] {
            let area = covered(&mesh(name).expect(name));
            assert!((area - 1.0).abs() < 1e-3, "{name} covers {area}");
        }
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
    fn a_bare_shore_leaves_its_water_side_empty() {
        // The road verge 0x057B: bare ground above the line from (0, 0) to (1, 0.55).
        let area = covered(&mesh("flat:shore:0-55:6:grey:wnone:ldark:p25x30").expect("verge"));
        // The grey pad (0.25 by 0.3) lies wholly in the bare triangle.
        let bare = 0.5 * 0.55 - 0.25 * 0.3;
        assert!((area - (1.0 - bare)).abs() < 1e-3, "covers {area}");
    }

    #[test]
    fn a_jagged_shore_differs_from_its_plain_line() {
        let plain = mesh("flat:shore:85-80-70-20-100-100:2:olive").expect("plain");
        let jagged = mesh("flat:shore:85-80-70-20-100-100:2:olive:j1").expect("jagged");
        assert_ne!(plain.triangles, jagged.triangles);
    }

    #[test]
    fn a_link_meets_the_edge_only_at_its_openings() {
        // Openings on z = 0 from x = 0.25 to 0.75, and on z = 1 from x = 0.75 to 0.25.
        let road = mesh("flat:link:centre:25-75:225-275").expect("link");
        for ([a, b, c], _) in &road.triangles {
            for p in [a, b, c] {
                let on_z_edge = p[2] < 1e-4 || p[2] > 1.0 - 1e-4;
                assert!(
                    !on_z_edge || (0.25 - 1e-4..=0.75 + 1e-4).contains(&p[0]),
                    "{p:?}"
                );
                assert!(p[0] > 1e-4 && p[0] < 1.0 - 1e-4, "{p:?} on an x edge");
            }
        }
    }

    #[test]
    fn a_plot_paints_each_outline_in_the_colour_named_before_it() {
        let plot = mesh("flat:plot:water:0,0_100,0_100,100_0,100:sand:0,0_50,0_50,100_0,100")
            .expect("plot");
        let mut by_colour: Vec<(u8, f32)> = Vec::new();
        for (t, colour) in &plot.triangles {
            let one = OpenModelMesh {
                triangles: vec![(*t, *colour)],
                ..OpenModelMesh::default()
            };
            match by_colour.iter_mut().find(|(c, _)| c == colour) {
                Some((_, area)) => *area += covered(&one),
                None => by_colour.push((*colour, covered(&one))),
            }
        }
        assert_eq!(by_colour.len(), 2);
        for (_, area) in by_colour {
            assert!((area - 0.5).abs() < 1e-4, "{area}");
        }
    }

    #[test]
    fn a_plot_fills_an_outline_that_is_not_star_shaped() {
        // A U: the square less a slot 0.5 wide and 0.75 deep.
        let u =
            mesh("flat:plot:khaki:0,0_100,0_100,100_75,100_75,25_25,25_25,100_0,100").expect("u");
        assert!((covered(&u) - 0.625).abs() < 1e-4, "{}", covered(&u));
    }

    #[test]
    fn unknown_parameters_have_no_mesh() {
        for name in [
            "flat:fill:mauve",
            "flat:cut:lawn:0:0:0",
            "flat:plot:khaki",
            "flat:plot:0,0_100,0_0,100",
            "flat:plot:khaki:0,0_50,50",
            "flat:plot:khaki:0,0_50,x_0,50",
            "flat:shore:50:10:sand",
            "flat:shore:0-50:10:sand:q",
            "ground:slab:mauve",
            "ground:dome:olive",
            "flat:link:wavy:0-50:200-250",
            "flat:link:centre:0-50",
            "flat:link:centre:50-25:200-250",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }
}
