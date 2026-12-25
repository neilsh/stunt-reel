//! Flat ground plans (issues #2298-#2306): the fills, discs and `flat:plan` compounds still
//! drawn here (the `flat:air` airfield tiles and the apron, spur and windsock tiles are
//! `stunt-gen` recipes now), each painted onto a [`Canvas`] in layers.
//!
//! A later layer cuts its outline out of the layers under it, so the mesh is tiled: no two of its
//! faces share a point of the plane, and nothing fights for depth.

use super::geometry::{Path, area, counter_clockwise, dedup};
use super::{OpenModelMesh, Paint, mark_paving, tri};

mod air;
mod runway_glyphs;

pub use runway_glyphs::{GLYPHS, Glyph};

#[cfg(test)]
/// Every name of this module's families that a prop row draws, or a test pins.
pub(super) const FLAT: &[&str] = &[
    "flat:fill:sage",
    "flat:fill:dirt",
    "flat:fill:moss",
    "flat:disc:moss",
    "flat:plan:pale@0-48,0-48:field@p8,8/48,8/48,48/1,48/8,40:dark@p38,8/48,0/48,48:grass@p24,24/36,40/12,40:dirt@8-16,8-16:paint@9-10,9-10:paint@14-15,9-10:paint@9-10,14-15:paint@14-15,14-15",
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
/// A road's centre dashes, softer than its solid lines.
const DASH: Paint = flat_paint(47);
const LAWN: Paint = flat_paint(196);
const APRON: Paint = flat_paint(39);
const CONCRETE: Paint = flat_paint(43);
/// The airfield's light slabs.
const SLAB_CONCRETE: Paint = flat_paint(46);

/// The paints the modern look draws as paving ([`mark_paving`]).
const PAVING: [Paint; 4] = [ASPHALT, APRON, CONCRETE, SLAB_CONCRETE];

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
    // Airfield greys and roofs: a lighter apron, pale pads, hangar roofs, red brick, brown
    // earth and slate blue.
    ("apron", APRON),
    ("pale", flat_paint(48)),
    ("roof", flat_paint(45)),
    ("red", flat_paint(22)),
    ("brown", flat_paint(145)),
    ("slate", flat_paint(153)),
    // Lots, rails, parks and painted markings: concrete, dark tarmac, rust-brown ties, steel
    // rails, park grass, pale paths, red clay, white and grey paint and dune sand.
    ("concrete", CONCRETE),
    ("tar", flat_paint(11)),
    ("rust", flat_paint(132)),
    ("rail", flat_paint(40)),
    ("grass", flat_paint(197)),
    ("path", flat_paint(165)),
    ("clay", flat_paint(134)),
    ("white", flat_paint(62)),
    ("paint", flat_paint(52)),
    ("dune", flat_paint(82)),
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
        ["disc", c] => disc(colour(c)?),
        ["air" | "plan", pieces @ ..] => air::compound(pieces)?,
        _ => return None,
    };
    Some(canvas.into_mesh())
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

/// The distance from `from` to `to`.
fn from_to(from: [f32; 2], to: [f32; 2]) -> f32 {
    (to[0] - from[0]).hypot(to[1] - from[1])
}

/// Road-line yellow.
const YELLOW: Paint = flat_paint(84);

/// A marking line's half width.
const LINE: f32 = 0.008;

/// Flat ground being painted: convex pieces in the unit square on `y = 0`, none overlapping, and
/// the lamps standing on it.
struct Canvas {
    pieces: Vec<(Vec<[f32; 2]>, Paint)>,
    /// Lamps at `x, z` in the square, each with its palette index, [`LAMP_HEIGHT`] up.
    lamps: Vec<([f32; 2], u8)>,
}

/// How high a ground lamp stands, in metres: a flat mesh's fit keeps a lamp's height in metres,
/// and this is above the ground plane's tolerance, so the lamp is not baked into the ground.
const LAMP_HEIGHT: f32 = 0.3;

/// Pieces and outlines smaller than this area are dropped as slivers.
const SLIVER: f32 = 1e-7;

impl Canvas {
    /// Bare ground: nothing drawn.
    fn blank() -> Self {
        Self {
            pieces: Vec::new(),
            lamps: Vec::new(),
        }
    }

    /// Stands a lamp glowing in palette `index` at `x, z`, if it is in the square.
    fn lamp(&mut self, at: [f32; 2], index: u8) {
        if at.iter().all(|v| (0.0..=1.0).contains(v)) {
            self.lamps.push((at, index));
        }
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
        Path::new(line).visit_strip((s0, s1), &inner, &outer, |corners| {
            self.convex(&corners, paint);
        });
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
                let start = mesh.triangles.len();
                if cross < 0.0 {
                    tri(&mut mesh, lift(first), lift(b), lift(c), paint);
                } else {
                    tri(&mut mesh, lift(first), lift(c), lift(b), paint);
                }
                if PAVING.contains(&paint) {
                    mark_paving(&mut mesh, start);
                }
            }
        }
        mesh.lamps = self
            .lamps
            .into_iter()
            .map(|([x, z], index)| ([x, LAMP_HEIGHT, z], index))
            .collect();
        mesh
    }
}

/// The length of the polyline `line`.
fn arc_length(line: &[[f32; 2]]) -> f32 {
    Path::new(line).length()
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
    super::geometry::triangles(outline).map_or_else(Vec::new, |pieces| {
        pieces.into_iter().map(Vec::from).collect()
    })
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

#[cfg(test)]
mod tests {
    use super::*;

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
        let (name, want) = ("flat:coast", PINNED_COAST);
        let got = fingerprint(&super::super::generator_mesh(name).expect(name));
        assert_eq!(got.0, want.0, "{name} triangle count");
        assert!((got.1 - want.1).abs() < 1e-3, "{name}: {got:?} is {want:?}");
    }

    const PINNED_COAST: (usize, f64) = (6, 3_821.400_002);

    #[test]
    fn unknown_parameters_have_no_mesh() {
        for name in [
            "flat:fill:mauve",
            "flat:plan:mauve@0-24,0-48",
            "flat:plan:grey@24",
            "flat:plan:grey@0-49,0-48",
            "flat:plan:grey@10-5,0-48",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }
}
