//! Flags on poles: a folded two-sided cloth in many patterns, a stepped foot and a ball finial.

use serde::Deserialize;

use crate::parts::paint::Paint;
use crate::prelude::*;
use crate::solid::{BottomCap, Face, PrismSpec, SideShading, ball, facing, prism};

/// The flag recipe.
#[derive(Clone, Copy, Debug)]
pub struct Flag;

/// Which flag a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A cloth flag on a pole.
    Cloth,
}

/// A cloth pattern, in `(u, v)` with `u` from the pole and `v` from the bottom.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Pattern {
    /// One plain colour.
    Plain,
    /// Horizontal bands from the top.
    BandsH,
    /// Vertical bands from the hoist.
    BandsV,
    /// A hoist block beside a split fly.
    Hoist,
    /// A cross.
    Cross,
    /// Stripes with a canton.
    Canton,
    /// Thirteen stripes with a canton of fifty stars.
    StarsStripes,
    /// A disc on a plain field.
    Disc,
    /// Three bands with a hoist triangle.
    Chevron,
    /// A rhombus with a disc inside.
    Diamond,
    /// A plain field with a canton cross and fly diamonds.
    Ensign,
    /// A triangular pennant.
    Pennant,
    /// Two or three bands with a hoist triangle.
    Triangle,
    /// Stripes and a star.
    Stripes,
    /// Saltires and a cross.
    Union,
}

/// What a flag row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which flag it is.
    pub kind: Kind,
    /// The cloth pattern.
    pub pattern: Pattern,
    /// The pattern colours.
    pub colours: Vec<Paint>,
}

/// One convex piece of a cloth partition.
#[derive(Clone, Debug, PartialEq)]
struct Piece {
    /// The piece outline in `(u, v)`.
    poly: Vec<[f32; 2]>,
    /// The piece colour.
    colour: Paint,
    /// Whether a low budget may drop this piece.
    detail: bool,
    /// Whether this piece lies on top of others instead of beside them.
    overlay: bool,
}

/// The colour count `pattern` takes, as `(least, most)`.
fn colour_span(pattern: Pattern) -> (usize, usize) {
    match pattern {
        Pattern::Plain | Pattern::Pennant => (1, 1),
        Pattern::BandsH | Pattern::BandsV | Pattern::Hoist | Pattern::Cross => (2, 3),
        Pattern::Triangle => (3, 4),
        Pattern::Disc | Pattern::Stripes => (2, 2),
        Pattern::Canton
        | Pattern::StarsStripes
        | Pattern::Chevron
        | Pattern::Diamond
        | Pattern::Ensign
        | Pattern::Union => (3, 3),
    }
}

impl Recipe for Flag {
    const NAME: &'static str = "flag";
    const FLOOR: u32 = 200;
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        build_flag(p, site, m);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let (least, most) = colour_span(p.pattern);
        if (least..=most).contains(&p.colours.len()) {
            Ok(())
        } else {
            Err(RecipeError::invalid(format!(
                "pattern {:?} takes {least}..={most} colours, got {}",
                p.pattern,
                p.colours.len()
            )))
        }
    }
}

/// A convex cloth outline in `(u, v)`.
type Poly = Vec<[f32; 2]>;

/// One pattern layer: outline, colour and whether a low budget may drop it.
type Layer = (Poly, Paint, bool);

/// The signed area of `poly`.
fn signed_area(poly: &[[f32; 2]]) -> f32 {
    let mut sum = 0.0f32;
    for (a, b) in poly.iter().zip(poly.iter().cycle().skip(1)) {
        sum += a[0] * b[1] - b[0] * a[1];
    }
    sum * 0.5
}

/// `poly` cleaned counter-clockwise, or `None` when degenerate.
fn clean(poly: &[[f32; 2]]) -> Option<Vec<[f32; 2]>> {
    let mut out: Vec<[f32; 2]> = Vec::new();
    for &p in poly {
        if out
            .last()
            .is_none_or(|&q| (p[0] - q[0]).abs() > 1e-9 || (p[1] - q[1]).abs() > 1e-9)
        {
            out.push(p);
        }
    }
    if out.len() > 1
        && let (Some(first), Some(last)) = (out.first(), out.last())
        && (first[0] - last[0]).abs() <= 1e-9
        && (first[1] - last[1]).abs() <= 1e-9
    {
        out.pop();
    }
    if out.len() < 3 {
        return None;
    }
    let area = signed_area(&out);
    if area.abs() < 1e-9 {
        return None;
    }
    if area < 0.0 {
        out.reverse();
    }
    Some(out)
}

/// The parts of convex `polygon` left of and right of the line `a` to `b`.
fn split(polygon: &[[f32; 2]], a: [f32; 2], b: [f32; 2]) -> (Option<Poly>, Option<Poly>) {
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
    (clean(&left), clean(&right))
}

/// The part of `piece` with `u` in `[u0, u1]`.
fn clip_u(piece: &[[f32; 2]], u0: f32, u1: f32) -> Option<Vec<[f32; 2]>> {
    let (_, right) = split(piece, [u0, -2.0], [u0, 2.0]);
    let left = right?;
    let (inside, _) = split(&left, [u1, -2.0], [u1, 2.0]);
    inside
}

/// The rectangle `[u0, u1] x [v0, v1]`.
fn rect(u0: f32, v0: f32, u1: f32, v1: f32) -> Vec<[f32; 2]> {
    vec![[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
}

/// A diamond at `(cu, cv)` with half sizes `hu`, `hv`.
fn diamond(cu: f32, cv: f32, hu: f32, hv: f32) -> Vec<[f32; 2]> {
    vec![[cu - hu, cv], [cu, cv - hv], [cu + hu, cv], [cu, cv + hv]]
}

/// A round octagon at `(cu, cv)` of height radius `rv`, `aspect` scaling `u`.
fn octagon(cu: f32, cv: f32, rv: f32, aspect: f32) -> Vec<[f32; 2]> {
    (0..8)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / 8.0 + std::f32::consts::FRAC_PI_8;
            [cu + rv * aspect * a.cos(), cv + rv * a.sin()]
        })
        .collect()
}

/// One star triangle of `up`, radius `rv` in `v`, `aspect` scaling `u`.
fn star_triangle(up: bool, rv: f32, aspect: f32) -> Vec<[f32; 2]> {
    let s = if up { 1.0 } else { -1.0 };
    let ru = rv * aspect;
    vec![
        [0.5, 0.5 + s * rv],
        [0.5 - 0.866 * ru, 0.5 - s * 0.5 * rv],
        [0.5 + 0.866 * ru, 0.5 - s * 0.5 * rv],
    ]
}

/// The canton's share of the fly.
const CANTON_U: f32 = 0.4;
/// The share of the fly by the pole that the stars keep clear of, as the pole hides it.
const STAR_INSET: f32 = 0.02;

/// The `v` of stripe edge `k` of thirteen, from the bottom.
fn stripe_v(k: u8) -> f32 {
    f32::from(k) / 13.0
}

/// Fifty stars as single triangles over the canton, in nine rows of six and five by turns.
fn stars(colour: Paint, aspect: f32) -> impl Iterator<Item = Piece> {
    let bottom = stripe_v(6);
    let row = (1.0 - bottom) / 10.0;
    let radius = 0.5 * row;
    (0..9u8).flat_map(move |j| {
        let cv = 1.0 - f32::from(j + 1) * row;
        (0..6 - j % 2).map(move |i| {
            let cu = f32::from(2 * i + 1 + j % 2) * (CANTON_U - STAR_INSET) / 12.0 + STAR_INSET;
            let across = 0.866 * radius * aspect;
            Piece {
                poly: vec![
                    [cu, cv + radius],
                    [cu - across, cv - 0.5 * radius],
                    [cu + across, cv - 0.5 * radius],
                ],
                colour,
                detail: true,
                overlay: true,
            }
        })
    })
}

/// The base colour and layers of `pattern` in `colours` for cloth aspect `hc / cloth_len`.
fn pattern_parts(pattern: Pattern, colours: &[Paint], aspect: f32) -> (Poly, Paint, Vec<Layer>) {
    let get = |i: usize| colours.get(i).copied().unwrap_or(Paint::White);
    let a = get(0);
    let b = if colours.len() > 1 { get(1) } else { a };
    let c = if colours.len() > 2 { get(2) } else { a };
    let d = if colours.len() > 3 { get(3) } else { c };
    let last = colours.last().copied().unwrap_or(a);
    let full = rect(0.0, 0.0, 1.0, 1.0);
    let layer = |poly: Vec<[f32; 2]>, colour: Paint, detail: bool| (poly, colour, detail);
    match pattern {
        Pattern::Plain => (full, a, Vec::new()),
        Pattern::Pennant => (vec![[0.0, 0.0], [1.0, 0.5], [0.0, 1.0]], a, Vec::new()),
        Pattern::BandsH => (
            full,
            a,
            vec![
                layer(rect(0.0, 1.0 / 3.0, 1.0, 2.0 / 3.0), b, false),
                layer(rect(0.0, 0.0, 1.0, 1.0 / 3.0), c, false),
            ],
        ),
        Pattern::BandsV => (
            full,
            a,
            vec![
                layer(rect(1.0 / 3.0, 0.0, 2.0 / 3.0, 1.0), b, false),
                layer(rect(2.0 / 3.0, 0.0, 1.0, 1.0), c, false),
            ],
        ),
        Pattern::Hoist => (
            full,
            a,
            vec![
                layer(rect(1.0 / 3.0, 0.5, 1.0, 1.0), b, false),
                layer(rect(1.0 / 3.0, 0.0, 1.0, 0.5), last, false),
            ],
        ),
        Pattern::Cross => {
            let mut layers = vec![
                layer(rect(0.36 - 0.053, 0.0, 0.36 + 0.053, 1.0), b, false),
                layer(rect(0.0, 0.5 - 0.11, 1.0, 0.5 + 0.11), b, false),
            ];
            if colours.len() > 2 {
                layers.push(layer(rect(0.36 - 0.027, 0.0, 0.36 + 0.027, 1.0), c, false));
                layers.push(layer(rect(0.0, 0.5 - 0.055, 1.0, 0.5 + 0.055), c, false));
            }
            (full, a, layers)
        }
        Pattern::Canton => (
            full,
            b,
            vec![
                layer(rect(0.0, 0.6, 1.0, 0.8), c, false),
                layer(rect(0.0, 0.2, 1.0, 0.4), c, false),
                layer(rect(0.0, 0.4, CANTON_U, 1.0), a, false),
            ],
        ),
        Pattern::StarsStripes => {
            // The seven stripes of the first stripe colour lie over a field of the second, so
            // they stand proud and keep their width where outlines meet.
            let mut layers: Vec<Layer> = (0..7)
                .map(|k| {
                    let (lo, hi) = (stripe_v(2 * k), stripe_v(2 * k + 1));
                    layer(rect(0.0, lo, 1.0, hi), b, false)
                })
                .collect();
            layers.push(layer(rect(0.0, stripe_v(6), CANTON_U, 1.0), a, false));
            (full, c, layers)
        }
        Pattern::Disc => (
            full,
            a,
            vec![layer(octagon(0.5, 0.5, 0.3, aspect), b, false)],
        ),
        Pattern::Chevron => (
            full,
            b,
            vec![
                layer(rect(0.0, 1.0 / 3.0, 1.0, 2.0 / 3.0), c, false),
                layer(vec![[0.0, 0.0], [0.3, 0.5], [0.0, 1.0]], a, false),
            ],
        ),
        Pattern::Diamond => (
            full,
            a,
            vec![
                layer(
                    vec![[0.08, 0.5], [0.5, 0.1], [0.92, 0.5], [0.5, 0.9]],
                    b,
                    false,
                ),
                layer(octagon(0.5, 0.5, 0.2, aspect), c, false),
            ],
        ),
        Pattern::Ensign => {
            // A small union in the upper hoist quarter; the field already shows behind it.
            let layers: Vec<Layer> = union_layers(c, b)
                .into_iter()
                .map(|(poly, colour, detail)| {
                    let poly = poly
                        .into_iter()
                        .map(|[u, v]| [0.5 * u, 0.5 + 0.5 * v])
                        .collect();
                    (poly, colour, detail)
                })
                .collect();
            (full, a, layers)
        }
        Pattern::Triangle => {
            let mut layers = Vec::new();
            if colours.len() > 3 {
                layers.push(layer(rect(0.0, 1.0 / 3.0, 1.0, 2.0 / 3.0), c, false));
                layers.push(layer(rect(0.0, 0.0, 1.0, 1.0 / 3.0), d, false));
            } else {
                layers.push(layer(rect(0.0, 0.0, 1.0, 0.5), c, false));
            }
            layers.push(layer(vec![[0.0, 0.0], [0.4, 0.5], [0.0, 1.0]], a, false));
            (full, b, layers)
        }
        Pattern::Stripes => (
            full,
            a,
            vec![
                layer(rect(0.0, 0.12, 1.0, 0.22), b, false),
                layer(rect(0.0, 0.78, 1.0, 0.88), b, false),
                layer(star_triangle(true, 0.18, aspect), b, false),
                layer(star_triangle(false, 0.18, aspect), b, false),
            ],
        ),
        Pattern::Union => (full, a, union_layers(b, c)),
    }
}

/// The union's two saltires and two crosses over the unit cloth, `rim` edging each `core` bar.
fn union_layers(rim: Paint, core: Paint) -> Vec<Layer> {
    let saltire = |w: f32| {
        [
            vec![[0.0, 0.0], [1.0, 1.0 - w], [1.0, 1.0], [0.0, w]],
            vec![[0.0, 1.0 - w], [1.0, 0.0], [1.0, w], [0.0, 1.0]],
        ]
    };
    let mut layers: Vec<Layer> = saltire(0.12).map(|p| (p, rim, false)).into();
    layers.extend(saltire(0.06).map(|p| (p, core, true)));
    layers.push((rect(0.5 - 0.053, 0.0, 0.5 + 0.053, 1.0), rim, false));
    layers.push((rect(0.0, 0.5 - 0.11, 1.0, 0.5 + 0.11), rim, false));
    layers.push((rect(0.5 - 0.032, 0.0, 0.5 + 0.032, 1.0), core, false));
    layers.push((rect(0.0, 0.5 - 0.066, 1.0, 0.5 + 0.066), core, false));
    layers
}

/// The partition of `pattern` in `colours`: disjoint convex pieces covering the outline.
fn partition(pattern: Pattern, colours: &[Paint], aspect: f32, include_detail: bool) -> Vec<Piece> {
    let (outline, base, layers) = pattern_parts(pattern, colours, aspect);
    let Some(outline) = clean(&outline) else {
        return Vec::new();
    };
    let mut pieces = vec![Piece {
        poly: outline,
        colour: base,
        detail: false,
        overlay: false,
    }];
    for (poly, colour, detail) in layers {
        if detail && !include_detail {
            continue;
        }
        let Some(layer_poly) = clean(&poly) else {
            continue;
        };
        let mut next: Vec<Piece> = Vec::new();
        for piece in pieces {
            let mut rest = Some(piece.poly.clone());
            for (&ea, &eb) in layer_poly.iter().zip(layer_poly.iter().cycle().skip(1)) {
                let Some(current) = rest.take() else { break };
                let (inside, outside) = split(&current, ea, eb);
                if let Some(outside) = outside {
                    next.push(Piece {
                        poly: outside,
                        colour: piece.colour,
                        detail: piece.detail,
                        overlay: false,
                    });
                }
                rest = inside;
            }
            if let Some(inside) = rest {
                next.push(Piece {
                    poly: inside,
                    colour,
                    detail,
                    overlay: false,
                });
            }
        }
        pieces = next;
    }
    let marks: Vec<Piece> = match (pattern, colours.get(2)) {
        (Pattern::StarsStripes, Some(&star)) if include_detail => stars(star, aspect).collect(),
        (Pattern::Ensign, Some(&star)) if include_detail => {
            [(0.75, 0.72), (0.66, 0.3), (0.86, 0.4)]
                .map(|(cu, cv)| Piece {
                    poly: diamond(cu, cv, 0.035, 0.055),
                    colour: star,
                    detail: true,
                    overlay: true,
                })
                .into()
        }
        _ => Vec::new(),
    };
    pieces.extend(
        marks
            .into_iter()
            .filter_map(|p| clean(&p.poly).map(|poly| Piece { poly, ..p })),
    );
    pieces
}

/// A cloth station: `(u, cross offset, droop)`.
type Station = (f32, f32, f32);

/// The flat cloth: one facet from the pole to the fly end.
const FLAT: [Station; 2] = [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0)];

/// Where the flag stands in its box: its axes, the pole and the cloth's extent.
#[derive(Clone, Copy, Debug)]
struct Rig {
    /// Whether the cloth flies along `x`, not `z`.
    fly_is_x: bool,
    /// The pole's place on the fly axis.
    pole: f32,
    /// The cloth's run from the pole to the box end.
    run: f32,
    /// The cloth's height at the pole's top edge.
    top: f32,
    /// The cloth's height.
    height: f32,
}

impl Rig {
    /// The point at `fly` on the fly axis, `y` up and `cross` off the pole's plane.
    const fn at(self, fly: f32, y: f32, cross: f32) -> [f32; 3] {
        if self.fly_is_x {
            [fly, y, cross]
        } else {
            [cross, y, fly]
        }
    }
}

/// The `(offset, droop)` at `u` linearly interpolated over `stations`.
fn station_at(stations: &[Station], u: f32) -> (f32, f32) {
    for pair in stations.windows(2) {
        let &[(u0, o0, d0), (u1, o1, d1)] = pair else {
            continue;
        };
        if u <= u1 {
            let t = if u1 > u0 {
                ((u - u0) / (u1 - u0)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            return (o0 + (o1 - o0) * t, d0 + (d1 - d0) * t);
        }
    }
    stations.last().map_or((0.0, 0.0), |&(_, o, d)| (o, d))
}

/// The two-sided cloth of `pieces` folded through `stations`.
fn cloth_model(pieces: &[Piece], stations: &[Station], rig: Rig, lift: f32) -> Model {
    let point = |[u, v]: [f32; 2]| {
        let (offset, droop) = station_at(stations, u);
        rig.at(
            rig.pole - u * rig.run,
            rig.top - rig.height + v * rig.height - droop,
            offset,
        )
    };
    let [ax, ay, az] = rig.at(0.0, 0.0, 0.0);
    let [bx, by, bz] = rig.at(0.0, 0.0, 1.0);
    let across = [bx - ax, by - ay, bz - az];
    let mut model = Model::new();
    for piece in pieces {
        for pair in stations.windows(2) {
            let &[(u0, ..), (u1, ..)] = pair else {
                continue;
            };
            let Some(facet) = clip_u(&piece.poly, u0, u1) else {
                continue;
            };
            let mut solid = Solid::default();
            let Some(&first) = facet.first() else {
                continue;
            };
            for edge in facet.get(1..).unwrap_or_default().windows(2) {
                let &[b, c] = edge else { continue };
                if signed_area(&[first, b, c]).abs() < 1e-6 {
                    continue;
                }
                solid.append(Solid {
                    verts: vec![point(first), point(b), point(c)],
                    faces: vec![Face {
                        v: [0, 1, 2],
                        smooth: false,
                    }],
                });
            }
            let &[p, q, r, ..] = solid.verts.as_slice() else {
                continue;
            };
            let ([px, py, pz], [qx, qy, qz], [rx, ry, rz]) = (p, q, r);
            let normal = [
                (qy - py) * (rz - pz) - (qz - pz) * (ry - py),
                (qz - pz) * (rx - px) - (qx - px) * (rz - pz),
                (qx - px) * (ry - py) - (qy - py) * (rx - px),
            ];
            let facing: f32 = normal.iter().zip(across).map(|(n, a)| n * a).sum();
            // A piece lying on others stands `lift` proud of them on both sides.
            let step = if piece.overlay { lift } else { 0.0 } * facing.signum();
            let front = solid.verts.len();
            let mut both = solid.two_sided();
            for (i, vert) in both.verts.iter_mut().enumerate() {
                let side = if i < front { step } else { -step };
                for (v, a) in vert.iter_mut().zip(across) {
                    *v += a * side;
                }
            }
            // No outline: at a distance a stripe or star is under an outline's width.
            model.add(both, piece.colour.colour(), Look::Crisp);
        }
    }
    model
}

/// The cloths to try, richest first: folded, flat, without detail, then the plain outline.
fn cloths(p: &Params, depth: f32, rig: Rig) -> Vec<Model> {
    let aspect = rig.height / rig.run;
    let all = partition(p.pattern, &p.colours, aspect, true);
    let no_detail = partition(p.pattern, &p.colours, aspect, false);
    let (outline, base, _) = pattern_parts(p.pattern, &p.colours, aspect);
    let base_only: Vec<Piece> = clean(&outline)
        .map(|poly| Piece {
            poly,
            colour: base,
            detail: false,
            overlay: false,
        })
        .into_iter()
        .collect();
    let lift = (0.04 * depth).min(0.004);
    let mut out = Vec::new();
    if depth > 0.0 {
        let a = (0.33 * depth).min(0.05 * rig.run);
        let folded: Vec<Station> = [0.0f32, 0.3, 0.58, 0.82, 1.0]
            .into_iter()
            .zip([0.0f32, 1.0, -1.0, 0.7, -0.35])
            .map(|(u, f)| (u, f * a, 0.07 * rig.height * u * u))
            .collect();
        out.push(cloth_model(&all, &folded, rig, lift));
    }
    out.extend([&all, &no_detail, &base_only].map(|pieces| cloth_model(pieces, &FLAT, rig, lift)));
    out
}

/// A prism of `sides` on the pole's axis, `radius` at `y0` and `top` times that at `y1`.
fn post_prism(rig: Rig, sides: usize, radius: f32, top: f32, (y0, y1): (f32, f32)) -> Solid {
    let [cx, _, cz] = rig.at(rig.pole, 0.0, 0.0);
    prism(PrismSpec {
        sides,
        top_radius: top,
        phase_radians: 0.0,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Open,
    })
    .fit(
        [cx - radius, y0, cz - radius],
        [cx + radius, y1, cz + radius],
    )
}

/// Builds a flag of `p` at `site` into `m`: pole, the richest cloth that fits, foot and finial.
///
/// A box with no depth takes a flat card for a pole, with no foot or finial.
fn build_flag(p: &Params, site: &Site, m: &mut Model) {
    let [sx, h, sz] = site.size;
    let fly_is_x = sx >= sz;
    let (len, depth) = if fly_is_x { (sx, sz) } else { (sz, sx) };
    if !(len > 0.0 && h > 0.0) || p.colours.is_empty() {
        return;
    }
    let foot_r = if depth > 0.0 { depth / 2.0 } else { 0.15 }.min(len / 4.0);
    let pole = len / 2.0 - foot_r;
    let run = pole + len / 2.0;
    let (share, tall) = match p.pattern {
        Pattern::Pennant => (0.45, 0.24),
        // 10 to 19, the United States flag's hoist to fly.
        Pattern::StarsStripes => (10.0 / 19.0, 0.38),
        _ => (0.62, 0.38),
    };
    let rig = Rig {
        fly_is_x,
        pole,
        run,
        top: 0.965 * h,
        height: (share * run).min(tall * h),
    };
    let pole_colour = if p.pattern == Pattern::Pennant {
        swatch::WOOD
    } else {
        swatch::CHROME
    };
    let mut budget = site.budget();
    if depth <= 0.0 {
        let half = foot_r.min(0.055);
        let card = [
            rig.at(pole - half, 0.0, 0.0),
            rig.at(pole + half, 0.0, 0.0),
            rig.at(pole + half, h, 0.0),
            rig.at(pole - half, h, 0.0),
        ];
        let out = if fly_is_x {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let card = facing(&card, out).two_sided();
        m.try_add_solid(&mut budget, card, pole_colour, Look::Flat);
        for cloth in cloths(p, depth, rig) {
            if m.try_add(&mut budget, cloth) {
                break;
            }
        }
        return;
    }
    let radius = 0.055f32.min(foot_r * 0.7);
    let taper = 0.038f32.min(foot_r * 0.7) / radius;
    let shaft = |top: f32| post_prism(rig, 6, radius, taper, (0.0, top));
    // The foot fills the box's depth, so its cheap form is paid for before the cloth.
    let plain_foot = post_prism(rig, 6, foot_r, 1.0, (0.0, 0.14));
    let mut stepped_foot = post_prism(rig, 8, foot_r, 1.0, (0.0, 0.06));
    stepped_foot.append(post_prism(rig, 6, 0.6 * foot_r, 1.0, (0.06, 0.14)));
    let mut spare = budget
        .left()
        .saturating_sub(shaft(h).tris() + plain_foot.tris());
    let cloth = cloths(p, depth, rig)
        .into_iter()
        .find(|cloth| cloth.tris() <= spare);
    spare -= cloth.as_ref().map_or(0, Model::tris);
    let extra = stepped_foot.tris() - plain_foot.tris();
    let foot = if extra <= spare {
        spare -= extra;
        stepped_foot
    } else {
        plain_foot
    };
    let finial_r = 0.085f32.min(foot_r * 0.9);
    let finial = Box3::try_new(
        rig.at(pole - finial_r, h - 2.0 * finial_r, -finial_r),
        rig.at(pole + finial_r, h, finial_r),
    )
    .ok()
    .map(|b| ball(BallTier::Ico).fit_box(b))
    .filter(|ball| ball.tris() <= spare);
    let shaft_top = if finial.is_some() { 0.97 * h } else { h };
    m.try_add_solid(&mut budget, shaft(shaft_top), pole_colour, Look::Flat);
    m.try_add_solid(&mut budget, foot, swatch::NAVY_GREY, Look::Flat);
    if let Some(cloth) = cloth {
        m.try_add(&mut budget, cloth);
    }
    if let Some(finial) = finial {
        m.try_add_solid(&mut budget, finial, swatch::GOLD, Look::Flat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{dot, facet};
    use crate::testing::{CheckOpts, RecipeCase, check_recipe, corners_in, recipe_case, toml_row};
    use stunt_core::world::OpenModelMesh;

    /// A flag test row.
    fn flag_case(
        label: &'static str,
        pattern: &str,
        colours: &[&str],
    ) -> RecipeCase<'static, Params> {
        let list = colours
            .iter()
            .map(|c| format!("\"{c}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let text: &'static str = Box::leak(
            format!(r#"{{ kind = "cloth", pattern = "{pattern}", colours = [{list}] }}"#)
                .into_boxed_str(),
        );
        recipe_case(label, text)
    }

    /// Builds `row` at `size` with `budget` through the registry.
    fn flag_mesh(row: &str, size: [f32; 3], budget: u32) -> OpenModelMesh {
        let site = Site {
            size,
            seed: 0x0733,
            budget,
        };
        build_row(Flag::NAME, toml_row(row), &site).expect("a flag builds")
    }

    #[test]
    fn flag_rows_fill_their_boxes_within_budget() {
        let cases = [
            flag_case("0733", "bands_h", &["red", "white", "black"]),
            flag_case("0734", "bands_h", &["red", "white", "black"]),
            flag_case("0735", "bands_h", &["red", "white", "black"]),
            flag_case("3d5c", "stars_stripes", &["navy", "red", "white"]),
        ];
        check_recipe::<Flag>(
            &cases,
            &[(44, 2), (28, 2), (16, 2), (88, 0)],
            CheckOpts {
                fit: Flag::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The sample colours of every pattern.
    fn samples() -> Vec<(Pattern, Vec<Paint>)> {
        use Paint::{Black, Blue, Green, Navy, Red, White, Yellow};
        vec![
            (Pattern::Plain, vec![Red]),
            (Pattern::BandsH, vec![Red, White, Black]),
            (Pattern::BandsH, vec![Red, White]),
            (Pattern::BandsV, vec![Red, White, Black]),
            (Pattern::Hoist, vec![Red, White, Black]),
            (Pattern::Cross, vec![Red, White, Navy]),
            (Pattern::Cross, vec![Red, White]),
            (Pattern::Canton, vec![Navy, Red, White]),
            (Pattern::StarsStripes, vec![Navy, Red, White]),
            (Pattern::Disc, vec![Red, White]),
            (Pattern::Chevron, vec![Black, Blue, Yellow]),
            (Pattern::Diamond, vec![Green, Yellow, Navy]),
            (Pattern::Ensign, vec![Navy, Red, White]),
            (Pattern::Pennant, vec![Red]),
            (Pattern::Triangle, vec![White, Navy, Red]),
            (Pattern::Triangle, vec![Green, Red, White, Black]),
            (Pattern::Stripes, vec![White, Navy]),
            (Pattern::Union, vec![Navy, White, Red]),
        ]
    }

    #[test]
    fn patterns_partition_the_cloth_without_overlap() {
        for (pattern, colours) in samples() {
            let (outline, _, _) = pattern_parts(pattern, &colours, 0.4);
            let want = signed_area(&outline).abs();
            let pieces = partition(pattern, &colours, 0.4, true);
            let got: f32 = pieces
                .iter()
                .filter(|p| !p.overlay)
                .map(|p| signed_area(&p.poly).abs())
                .sum();
            assert!((got - want).abs() < 1e-4, "{pattern:?}: {got} vs {want}");
            assert!(!pieces.is_empty(), "{pattern:?}");
        }
    }

    #[test]
    fn patterns_give_distinct_pieces() {
        let mut seen: Vec<(Pattern, String)> = Vec::new();
        for (pattern, colours) in samples() {
            if seen.iter().any(|&(p, _)| p == pattern) {
                continue;
            }
            let pieces = partition(pattern, &colours, 0.4, true);
            for colour in &colours {
                assert!(
                    pieces.iter().any(|p| p.colour == *colour),
                    "{pattern:?} misses {colour:?}"
                );
            }
            // Colours by their place in the row, so only the layout tells patterns apart.
            let mut layout: Vec<String> = pieces
                .iter()
                .map(|p| {
                    let place = colours.iter().position(|c| *c == p.colour);
                    format!("{place:?} {:?}", p.poly)
                })
                .collect();
            layout.sort();
            let layout = layout.join(";");
            for (other, drawn) in &seen {
                assert_ne!(&layout, drawn, "{pattern:?} draws as {other:?}");
            }
            seen.push((pattern, layout));
        }
        assert_eq!(seen.len(), 15);
    }

    #[test]
    fn the_stars_and_stripes_has_thirteen_stripes_and_fifty_stars() {
        use Paint::{Navy, Red, White};
        let pieces = partition(Pattern::StarsStripes, &[Navy, Red, White], 0.53, true);
        let stars: Vec<&Piece> = pieces.iter().filter(|p| p.overlay).collect();
        assert_eq!(stars.len(), 50);
        for [u, v] in stars.iter().flat_map(|p| p.poly.iter().copied()) {
            assert!((0.0..CANTON_U).contains(&u) && v > stripe_v(6) && v < 1.0);
        }
        // Up the fly edge, clear of the canton, the stripes change colour thirteen times over.
        let fly: Vec<Paint> = (0..13)
            .map(|k| {
                let v = f32::midpoint(stripe_v(k), stripe_v(k + 1));
                pieces
                    .iter()
                    .find(|p| {
                        let (lo, hi) = p
                            .poly
                            .iter()
                            .fold((1.0f32, 0.0f32), |(lo, hi), q| (lo.min(q[1]), hi.max(q[1])));
                        p.poly.iter().any(|q| q[0] >= 0.99) && lo < v && v < hi
                    })
                    .expect("a stripe")
                    .colour
            })
            .collect();
        let want: Vec<Paint> = (0..13)
            .map(|k| if k % 2 == 0 { Red } else { White })
            .collect();
        assert_eq!(fly, want);
    }

    #[test]
    fn wrong_colour_counts_are_rejected() {
        for row in [
            r#"{ kind = "cloth", pattern = "plain", colours = ["red", "white"] }"#,
            r#"{ kind = "cloth", pattern = "canton", colours = ["navy", "red"] }"#,
            r#"{ kind = "cloth", pattern = "disc", colours = ["red"] }"#,
            r#"{ kind = "cloth", pattern = "triangle", colours = ["red", "white"] }"#,
            r#"{ kind = "cloth", pattern = "bands_h", colours = ["red"] }"#,
        ] {
            let err = check_row(Flag::NAME, toml_row(row)).expect_err(row);
            assert!(err.to_string().contains("flag"), "{row}: {err}");
        }
    }

    #[test]
    fn wrong_colour_spans_match_the_spec() {
        assert_eq!(colour_span(Pattern::Triangle), (3, 4));
        let ok = Params {
            kind: Kind::Cloth,
            pattern: Pattern::Triangle,
            colours: vec![Paint::Red, Paint::White, Paint::Black, Paint::Blue],
        };
        Flag::check(&ok).expect("four colours check");
    }

    /// The area of `colour` faces in `mesh` whose normal runs along `axis`.
    fn colour_area(mesh: &OpenModelMesh, colour: Colour, axis: usize, sign: f32) -> f32 {
        let mut sum = 0.0f32;
        for ((tri, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            if colours.iter().any(|&rgb| Colour(rgb) != colour) {
                continue;
            }
            let n = facet(*tri);
            if sign * n[axis] <= 0.0 {
                continue;
            }
            sum += n[axis].abs() * 0.5;
        }
        sum
    }

    #[test]
    fn both_faces_of_the_cloth_carry_the_pattern() {
        let size = [3.1, 3.83, 1.14];
        let mesh = flag_mesh(
            r#"{ kind = "cloth", pattern = "bands_h", colours = ["red", "white", "black"] }"#,
            size,
            2000,
        );
        // The fly runs along x, so the cloth faces ±z.
        for colour in [Paint::Red, Paint::White, Paint::Black] {
            let front = colour_area(&mesh, colour.colour(), 2, 1.0);
            let back = colour_area(&mesh, colour.colour(), 2, -1.0);
            assert!(front > 0.0, "{colour:?} front");
            assert!(
                (front - back).abs() < front * 0.05,
                "{colour:?}: {front} vs {back}"
            );
        }
    }

    /// The colours with corners in `mesh`.
    fn colours_present(mesh: &OpenModelMesh) -> Vec<Colour> {
        let mut out: Vec<Colour> = mesh
            .corner_colours
            .iter()
            .flat_map(|tri| tri.iter().copied())
            .map(Colour)
            .collect();
        out.sort_by_key(|c| c.0);
        out.dedup();
        out
    }

    #[test]
    fn rows_at_their_budget_draw_the_same_colours_as_at_a_huge_budget() {
        let size = [3.1, 3.83, 1.14];
        for (row, budget) in [
            (
                r#"{ kind = "cloth", pattern = "bands_h", colours = ["red", "white", "black"] }"#,
                budget(16, 0),
            ),
            (
                r#"{ kind = "cloth", pattern = "canton", colours = ["navy", "red", "white"] }"#,
                budget(16, 0),
            ),
        ] {
            let small = flag_mesh(row, size, budget);
            let huge = flag_mesh(row, size, 2500);
            assert_eq!(colours_present(&small), colours_present(&huge), "{row}");
            for colour in [Paint::Red, Paint::White, Paint::Black, Paint::Navy] {
                if corners_in(&huge, colour.colour()).is_empty() {
                    continue;
                }
                let area_small: f32 = small
                    .triangles
                    .iter()
                    .zip(&small.corner_colours)
                    .filter(|(_, cs)| cs.iter().all(|&rgb| Colour(rgb) == colour.colour()))
                    .map(|((tri, _), _)| facet(*tri)[2].abs() * 0.5)
                    .sum();
                let area_huge: f32 = huge
                    .triangles
                    .iter()
                    .zip(&huge.corner_colours)
                    .filter(|(_, cs)| cs.iter().all(|&rgb| Colour(rgb) == colour.colour()))
                    .map(|((tri, _), _)| facet(*tri)[2].abs() * 0.5)
                    .sum();
                assert!(area_small > 0.0, "{row} {colour:?} drawn small");
                assert!(
                    (area_small - area_huge).abs() < area_huge * 0.25,
                    "{row} {colour:?}: {area_small} vs {area_huge}"
                );
            }
        }
    }

    #[test]
    fn a_zero_depth_row_builds_flat_without_degenerate_triangles() {
        let size = [1.97, 3.74, 0.0];
        let mesh = flag_mesh(
            r#"{ kind = "cloth", pattern = "bands_h", colours = ["red", "white", "black"] }"#,
            size,
            200,
        );
        assert!(!mesh.triangles.is_empty());
        for (tri, _) in &mesh.triangles {
            let n = facet(*tri);
            assert!(dot(n, n) > 1e-12, "degenerate {tri:?}");
            assert!(tri.iter().all(|p| p[2].abs() < 1e-6), "flat in z: {tri:?}");
        }
        let top = mesh
            .triangles
            .iter()
            .flat_map(|(tri, _)| tri.iter().map(|p| p[1]))
            .fold(0.0f32, f32::max);
        assert!(
            (top - size[1]).abs() < size[1] * 0.01,
            "pole reaches the top: {top}"
        );
    }
}
