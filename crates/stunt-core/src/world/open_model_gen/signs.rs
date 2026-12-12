//! Generators for the signs and flags family of issues #2054 and #2340: `sign`, a plate on a
//! centred pole, `sign:<plate>:<colours>` road signs, and `flag:<pattern>:<colours>`, simplified
//! colour bands, a pennant and a union of our own on a pole, each in a unit box.

use super::{
    HANGAR_OLIVE, OpenModelMesh, Paint, ROOF_DARK, WALL_BRICK, WALL_GREY, WALL_TAN, cuboid, quad,
    tri,
};

/// The flag patterns, each with the fewest and most colours it takes.
pub(super) const FLAG_PATTERNS: &[(&str, usize, usize)] = &[
    ("plain", 1, 1),
    ("bands-h", 2, 3),
    ("bands-v", 2, 3),
    ("hoist", 2, 3),
    ("cross", 2, 3),
    ("canton", 3, 3),
    ("disc", 2, 2),
    ("chevron", 3, 3),
    ("diamond", 3, 3),
    ("ensign", 3, 3),
    ("pennant", 1, 1),
    ("triangle", 3, 4),
    ("stripes", 2, 2),
    ("union", 3, 3),
];

/// The flag colour names, each on a ramp an older generator already paints with.
pub(super) const FLAG_COLOURS: &[(&str, Paint)] = &[
    ("red", RED),
    ("white", WHITE),
    ("blue", BLUE),
    ("green", GREEN),
    ("yellow", YELLOW),
    ("black", BLACK),
    ("navy", NAVY),
    ("olive", HANGAR_OLIVE),
    ("rust", WALL_BRICK),
    ("gold", GOLD),
];

/// The red ramp of the vehicle and roof paints.
const RED: Paint = Paint {
    base: 16,
    dim: 5,
    bright: 13,
};
/// The white ramp of `WALL_WHITE`.
const WHITE: Paint = Paint {
    base: 48,
    dim: 4,
    bright: 15,
};
/// The blue ramp of the vehicle glass.
const BLUE: Paint = Paint {
    base: 224,
    dim: 2,
    bright: 9,
};
/// The green ramp of the lawn.
const GREEN: Paint = Paint {
    base: 192,
    dim: 1,
    bright: 7,
};
/// The yellow ramp of the egg yolk.
const YELLOW: Paint = Paint {
    base: 64,
    dim: 20,
    bright: 30,
};
/// The black ramp of the tyres.
const BLACK: Paint = Paint {
    base: 0,
    dim: 1,
    bright: 4,
};

/// The deep blue of the effect ramp at 205, which the island recolour leaves alone.
const NAVY: Paint = Paint {
    base: 200,
    dim: 5,
    bright: 5,
};

/// The effect ramp's yellow at 203, which the island recolour leaves alone (`YELLOW` draws as sand).
const GOLD: Paint = Paint {
    base: 203,
    dim: 0,
    bright: 0,
};

/// The brown of the lean-to's wooden posts.
const WOOD: Paint = Paint {
    base: 112,
    dim: 0,
    bright: 4,
};

/// `1/√2`, the octagon corner's offset from the box edge.
const OCTAGON_EDGE: f32 = core::f32::consts::FRAC_1_SQRT_2;

/// The road-sign plate names.
pub(super) const SIGN_PLATES: &[&str] = &["diamond", "octagon", "round", "shield", "square"];

/// The road-sign plates, each as its corners in plate coordinates `(u, v)`.
const PLATES: &[(&str, &[[f32; 2]])] = &[
    ("diamond", &[[0.5, 0.0], [1.0, 0.5], [0.5, 1.0], [0.0, 0.5]]),
    (
        "octagon",
        &[
            [1.0, OCTAGON_EDGE],
            [OCTAGON_EDGE, 1.0],
            [0.292_893_2, 1.0],
            [0.0, OCTAGON_EDGE],
            [0.0, 0.292_893_2],
            [0.292_893_2, 0.0],
            [OCTAGON_EDGE, 0.0],
            [1.0, 0.292_893_2],
        ],
    ),
    (
        "round",
        &[
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0, 0.5],
            [0.933_012_7, 0.75],
            [0.75, 0.933_012_7],
            [0.5, 1.0],
            [0.25, 0.933_012_7],
            [0.066_987_3, 0.75],
            [0.0, 0.5],
        ],
    ),
    (
        "shield",
        &[
            [0.5, 0.0],
            [0.85, 0.2],
            [1.0, 0.5],
            [1.0, 1.0],
            [0.0, 1.0],
            [0.0, 0.5],
            [0.15, 0.2],
        ],
    ),
    ("square", &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
];

/// The shield's cap band across its top fifth, in plate coordinates.
const SHIELD_CAP: &[[f32; 2]] = &[[0.0, 0.8], [1.0, 0.8], [1.0, 1.0], [0.0, 1.0]];

/// The centre disc: a regular octagon of radius 0.3 about `(0.5, 0.5)`, at the plate octagon's phase.
const CENTRE_DISC: &[[f32; 2]] = &[
    [0.777_163_86, 0.614_805_03],
    [0.614_805_03, 0.777_163_86],
    [0.385_194_97, 0.777_163_86],
    [0.222_836_14, 0.614_805_03],
    [0.222_836_14, 0.385_194_97],
    [0.385_194_97, 0.222_836_14],
    [0.614_805_03, 0.222_836_14],
    [0.777_163_86, 0.385_194_97],
];

/// The road-sign glyphs, each as one or more convex polygons in plate coordinates.
const GLYPHS: &[(&str, &[&[[f32; 2]]])] = &[
    (
        "bar",
        &[&[[0.2, 0.42], [0.8, 0.42], [0.8, 0.58], [0.2, 0.58]]],
    ),
    (
        "block",
        &[&[[0.3, 0.3], [0.7, 0.3], [0.7, 0.62], [0.3, 0.62]]],
    ),
    (
        "turn",
        &[
            &[[0.3, 0.2], [0.42, 0.2], [0.42, 0.72], [0.3, 0.72]],
            &[[0.3, 0.6], [0.62, 0.6], [0.62, 0.72], [0.3, 0.72]],
            &[[0.6, 0.5], [0.8, 0.66], [0.6, 0.82]],
        ],
    ),
    (
        "uturn",
        &[
            &[[0.3, 0.25], [0.4, 0.25], [0.4, 0.72], [0.3, 0.72]],
            &[[0.3, 0.62], [0.66, 0.62], [0.66, 0.72], [0.3, 0.72]],
            &[[0.56, 0.42], [0.66, 0.42], [0.66, 0.72], [0.56, 0.72]],
            &[[0.61, 0.25], [0.72, 0.44], [0.5, 0.44]],
        ],
    ),
    (
        "wiggle",
        &[
            &[[0.45, 0.18], [0.55, 0.18], [0.62, 0.4], [0.52, 0.4]],
            &[[0.52, 0.4], [0.62, 0.4], [0.48, 0.6], [0.38, 0.6]],
            &[[0.33, 0.58], [0.58, 0.58], [0.45, 0.8]],
        ],
    ),
    (
        "merge",
        &[
            &[[0.45, 0.18], [0.55, 0.18], [0.55, 0.65], [0.45, 0.65]],
            &[[0.35, 0.62], [0.65, 0.62], [0.5, 0.82]],
            &[[0.25, 0.3], [0.33, 0.25], [0.52, 0.48], [0.44, 0.53]],
        ],
    ),
];

/// Appends the convex cloth-plane polygon `corners` (`(x, y)`) as a closed slab through `z`.
fn mark(mesh: &mut OpenModelMesh, corners: &[[f32; 2]], z: (f32, f32), paint: Paint) {
    let at = |[x, y]: [f32; 2], z: f32| [x, y, z];
    let Some((&first, rest)) = corners.split_first() else {
        return;
    };
    for pair in rest.windows(2) {
        if let &[b, c] = pair {
            tri(mesh, at(first, z.0), at(c, z.0), at(b, z.0), paint);
            tri(mesh, at(first, z.1), at(b, z.1), at(c, z.1), paint);
        }
    }
    for (&a, &b) in corners
        .iter()
        .zip(rest.iter().chain(core::iter::once(&first)))
    {
        quad(
            mesh,
            [at(a, z.0), at(b, z.0), at(b, z.1), at(a, z.1)],
            paint,
        );
    }
}

/// The flag pole's `x` extent, at the box's min-x side.
const POLE_X: (f32, f32) = (0.0, 0.06);

/// The cloth's lower and upper `y`.
const CLOTH_Y: (f32, f32) = (0.55, 1.0);

/// The cloth's `z` slab; marks on the cloth sit in the slightly thicker `MARK_Z`.
const CLOTH_Z: (f32, f32) = (0.45, 0.55);
const MARK_Z: (f32, f32) = (0.44, 0.56);

/// The road-sign centre disc and glyph slabs, each thicker than the last.
const CENTRE_Z: (f32, f32) = (0.43, 0.57);
const GLYPH_Z: (f32, f32) = (0.42, 0.58);

/// The mesh for `sign`, `sign:street`, `barricade:stop`, a `sign:<plate>:<colours>[:<glyph>-<colour>]` or a
/// `flag:<pattern>:<c1>[-<c2>[-<c3>]]` name, or `None` for another name or an unknown part.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    if name == "sign" {
        return Some(sign());
    }
    if name == "sign:street" {
        return Some(street_sign());
    }
    if name == "barricade:stop" {
        return Some(stop_barricade());
    }
    if let Some(rest) = name.strip_prefix("sign:") {
        return road_sign(rest);
    }
    let (pattern, colours) = name.strip_prefix("flag:")?.split_once(':')?;
    let colours = colours.split('-').map(colour).collect::<Option<Vec<_>>>()?;
    flag(pattern, &colours)
}

/// The paint of the flag colour `name`.
fn colour(name: &str) -> Option<Paint> {
    FLAG_COLOURS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|&(_, paint)| paint)
}

/// The flag of `pattern` in `colours`, on a pole at max x, or `None` for an unknown pattern or the
/// wrong number of colours.
fn flag(pattern: &str, colours: &[Paint]) -> Option<OpenModelMesh> {
    let &(_, least, most) = FLAG_PATTERNS.iter().find(|(known, ..)| *known == pattern)?;
    if !(least..=most).contains(&colours.len()) {
        return None;
    }
    let mut mesh = OpenModelMesh::default();
    cuboid(
        &mut mesh,
        [POLE_X.0, 0.0, 0.47],
        [POLE_X.1, 1.0, 0.53],
        if pattern == "pennant" {
            WALL_TAN
        } else {
            ROOF_DARK
        },
    );
    let (x0, x1) = (POLE_X.1, 1.0);
    let (y0, y1) = CLOTH_Y;
    let (a, b, c, d) = match *colours {
        [a] => (a, a, a, a),
        [a, b] => (a, b, a, b),
        [a, b, c] => (a, b, c, c),
        [a, b, c, d] => (a, b, c, d),
        _ => return None,
    };
    let last = *colours.last()?;
    let rect = |mesh: &mut OpenModelMesh, a: [f32; 2], b: [f32; 2], z: (f32, f32), paint| {
        cuboid(mesh, [a[0], a[1], z.0], [b[0], b[1], z.1], paint);
    };
    match pattern {
        "plain" => rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a),
        "bands-h" => {
            for (k, paint) in [(0.0, a), (1.0, b), (2.0, c)] {
                let lo = y1 - (y1 - y0) * (k + 1.0) / 3.0;
                let hi = y1 - (y1 - y0) * k / 3.0;
                rect(&mut mesh, [x0, lo], [x1, hi], CLOTH_Z, paint);
            }
        }
        "bands-v" => {
            for (k, paint) in [(0.0, a), (1.0, b), (2.0, c)] {
                let lo = x0 + (x1 - x0) * k / 3.0;
                let hi = x0 + (x1 - x0) * (k + 1.0) / 3.0;
                rect(&mut mesh, [lo, y0], [hi, y1], CLOTH_Z, paint);
            }
        }
        "hoist" => {
            let split = x0 + (x1 - x0) / 3.0;
            let mid = f32::midpoint(y0, y1);
            rect(&mut mesh, [x0, y0], [split, y1], CLOTH_Z, a);
            rect(&mut mesh, [split, mid], [x1, y1], CLOTH_Z, b);
            rect(&mut mesh, [split, y0], [x1, mid], CLOTH_Z, last);
        }
        "cross" => {
            rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a);
            let (cx, cy) = (x0 + (x1 - x0) * 0.36, f32::midpoint(y0, y1));
            rect(&mut mesh, [cx - 0.05, y0], [cx + 0.05, y1], MARK_Z, b);
            rect(
                &mut mesh,
                [x0, cy - 0.05],
                [cx - 0.05, cy + 0.05],
                MARK_Z,
                b,
            );
            rect(
                &mut mesh,
                [cx + 0.05, cy - 0.05],
                [x1, cy + 0.05],
                MARK_Z,
                b,
            );
            if colours.len() == 3 {
                let thick = (MARK_Z.0 - 0.01, MARK_Z.1 + 0.01);
                rect(&mut mesh, [cx - 0.025, y0], [cx + 0.025, y1], thick, c);
                rect(
                    &mut mesh,
                    [x0, cy - 0.025],
                    [cx - 0.025, cy + 0.025],
                    thick,
                    c,
                );
                rect(
                    &mut mesh,
                    [cx + 0.025, cy - 0.025],
                    [x1, cy + 0.025],
                    thick,
                    c,
                );
            }
        }
        "canton" => {
            for (k, paint) in [(0.0, b), (1.0, c), (2.0, b), (3.0, c), (4.0, b)] {
                let lo = y1 - (y1 - y0) * (k + 1.0) / 5.0;
                let hi = y1 - (y1 - y0) * k / 5.0;
                rect(&mut mesh, [x0, lo], [x1, hi], CLOTH_Z, paint);
            }
            let corner = [x0 + (x1 - x0) * 0.4, y1 - (y1 - y0) * 0.6];
            rect(&mut mesh, [x0, corner[1]], [corner[0], y1], MARK_Z, a);
        }
        "disc" => {
            rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a);
            let (cx, cy, half) = (
                f32::midpoint(x0, x1),
                f32::midpoint(y0, y1),
                (y1 - y0) * 0.3,
            );
            rect(
                &mut mesh,
                [cx - half, cy - half],
                [cx + half, cy + half],
                MARK_Z,
                b,
            );
        }
        "chevron" => {
            for (k, paint) in [(0.0, b), (1.0, c), (2.0, b)] {
                let lo = y1 - (y1 - y0) * (k + 1.0) / 3.0;
                let hi = y1 - (y1 - y0) * k / 3.0;
                rect(&mut mesh, [x0, lo], [x1, hi], CLOTH_Z, paint);
            }
            let tip = [x0 + (x1 - x0) * 0.3, f32::midpoint(y0, y1)];
            mark(&mut mesh, &[[x0, y0], tip, [x0, y1]], MARK_Z, a);
        }
        "diamond" => {
            rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a);
            let (cx, cy) = (f32::midpoint(x0, x1), f32::midpoint(y0, y1));
            let (dx, dy) = ((x1 - x0) * 0.42, (y1 - y0) * 0.4);
            mark(
                &mut mesh,
                &[[cx - dx, cy], [cx, cy - dy], [cx + dx, cy], [cx, cy + dy]],
                MARK_Z,
                b,
            );
            let half = (y1 - y0) * 0.18;
            rect(
                &mut mesh,
                [cx - half, cy - half],
                [cx + half, cy + half],
                (MARK_Z.0 - 0.01, MARK_Z.1 + 0.01),
                c,
            );
        }
        "ensign" => {
            rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a);
            let corner = [f32::midpoint(x0, x1), f32::midpoint(y0, y1)];
            rect(&mut mesh, [x0, corner[1]], [corner[0], y1], MARK_Z, b);
            let (cx, cy) = (f32::midpoint(x0, corner[0]), f32::midpoint(corner[1], y1));
            let thick = (MARK_Z.0 - 0.01, MARK_Z.1 + 0.01);
            rect(&mut mesh, [cx - 0.04, corner[1]], [cx + 0.04, y1], thick, c);
            rect(&mut mesh, [x0, cy - 0.03], [corner[0], cy + 0.03], thick, c);
        }
        "pennant" => {
            mark(&mut mesh, &[[x0, 0.75], [x1, 0.875], [x0, 1.0]], CLOTH_Z, a);
        }
        "triangle" => {
            let bands = [b, c, d];
            let count = if colours.len() == 3 { 2usize } else { 3usize };
            for (k, &paint) in bands.iter().take(count).enumerate() {
                let lo = y1 - (y1 - y0) * (k as f32 + 1.0) / count as f32;
                let hi = y1 - (y1 - y0) * k as f32 / count as f32;
                rect(&mut mesh, [x0, lo], [x1, hi], CLOTH_Z, paint);
            }
            mark(
                &mut mesh,
                &[
                    [x0, y0],
                    [x0 + 0.4 * (x1 - x0), f32::midpoint(y0, y1)],
                    [x0, y1],
                ],
                MARK_Z,
                a,
            );
        }
        "stripes" => {
            rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a);
            for (lo, hi) in [(0.12, 0.22), (0.78, 0.88)] {
                rect(
                    &mut mesh,
                    [x0, y0 + (y1 - y0) * lo],
                    [x1, y0 + (y1 - y0) * hi],
                    MARK_Z,
                    b,
                );
            }
            let (cx, cy) = (f32::midpoint(x0, x1), f32::midpoint(y0, y1));
            let r = 0.18 * (y1 - y0);
            mark(
                &mut mesh,
                &[
                    [cx, cy + r],
                    [cx - 0.866 * r, cy - 0.5 * r],
                    [cx + 0.866 * r, cy - 0.5 * r],
                ],
                MARK_Z,
                b,
            );
            mark(
                &mut mesh,
                &[
                    [cx, cy - r],
                    [cx + 0.866 * r, cy + 0.5 * r],
                    [cx - 0.866 * r, cy + 0.5 * r],
                ],
                (MARK_Z.0 - 0.01, MARK_Z.1 + 0.01),
                b,
            );
        }
        "union" => {
            rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a);
            let (cx, cy) = (f32::midpoint(x0, x1), f32::midpoint(y0, y1));
            let saltire = |w: f32| {
                [
                    [[x0, y0], [x1, y1 - 2.0 * w], [x1, y1], [x0, y0 + 2.0 * w]],
                    [[x0, y1 - 2.0 * w], [x1, y0], [x1, y0 + 2.0 * w], [x0, y1]],
                ]
            };
            let white = 0.06 * (y1 - y0);
            for bar in saltire(white) {
                mark(&mut mesh, &bar, MARK_Z, b);
            }
            let red = 0.03 * (y1 - y0);
            let thick = (MARK_Z.0 - 0.01, MARK_Z.1 + 0.01);
            for bar in saltire(red) {
                mark(&mut mesh, &bar, thick, c);
            }
            let white_cross = (MARK_Z.0 - 0.02, MARK_Z.1 + 0.02);
            rect(&mut mesh, [cx - 0.05, y0], [cx + 0.05, y1], white_cross, b);
            rect(&mut mesh, [x0, cy - 0.05], [x1, cy + 0.05], white_cross, b);
            let red_cross = (MARK_Z.0 - 0.03, MARK_Z.1 + 0.03);
            rect(&mut mesh, [cx - 0.03, y0], [cx + 0.03, y1], red_cross, c);
            rect(&mut mesh, [x0, cy - 0.03], [x1, cy + 0.03], red_cross, c);
        }
        _ => return None,
    }
    // Built with the pole at min x, then mirrored so the cloth flies to -x as the game's do.
    for (corners, _) in &mut mesh.triangles {
        corners.swap(1, 2);
        for c in corners.iter_mut() {
            c[0] = 1.0 - c[0];
        }
    }
    Some(mesh)
}

/// The road sign: a centred dark pole carrying a red plate with a white face, in a unit box.
fn sign() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.46, 0.0, 0.47], [0.54, 0.55, 0.53], ROOF_DARK);
    cuboid(&mut mesh, [0.0, 0.55, 0.45], [1.0, 1.0, 0.55], RED);
    cuboid(&mut mesh, [0.12, 0.62, 0.44], [0.88, 0.93, 0.56], WHITE);
    mesh
}

/// The road sign `sign:<plate>:<face>[-<rim>[-<centre>]][:<glyph>-<colour>]`, or `None` for an
/// unknown plate, colour or glyph or the wrong count.
///
/// A shield's second colour is a cap band across its top fifth (the interstate cap), not an
/// outline.
fn road_sign(rest: &str) -> Option<OpenModelMesh> {
    let mut parts = rest.split(':');
    let plate = parts.next()?;
    let colours = parts.next()?;
    let glyph = parts.next();
    if parts.next().is_some() || !SIGN_PLATES.contains(&plate) {
        return None;
    }
    let colours = colours.split('-').map(colour).collect::<Option<Vec<_>>>()?;
    if !(1..=3).contains(&colours.len()) {
        return None;
    }
    let glyph = match glyph {
        Some(spec) => Some(parse_glyph(spec)?),
        None => None,
    };
    let corners = PLATES
        .iter()
        .find(|(known, _)| *known == plate)
        .map(|&(_, corners)| corners)?;
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.46, 0.0, 0.47], [0.54, 0.775, 0.53], WOOD);
    let &face = colours.first()?;
    if let Some(&rim) = colours.get(1) {
        if plate == "shield" {
            mark(&mut mesh, &place(corners), CLOTH_Z, face);
            mark(&mut mesh, &place(SHIELD_CAP), MARK_Z, rim);
        } else {
            mark(&mut mesh, &place(corners), CLOTH_Z, rim);
            mark(&mut mesh, &scale(corners, 0.85), MARK_Z, face);
        }
    } else {
        mark(&mut mesh, &place(corners), CLOTH_Z, face);
    }
    if let Some(&centre) = colours.get(2) {
        mark(&mut mesh, &place(CENTRE_DISC), CENTRE_Z, centre);
    }
    if let Some((polygons, paint)) = glyph {
        for polygon in polygons {
            mark(&mut mesh, &place(polygon), GLYPH_Z, paint);
        }
    }
    Some(mesh)
}

/// The polygons and paint of `glyph-colour`, or `None` for an unknown glyph or colour.
fn parse_glyph(spec: &str) -> Option<(&'static [&'static [[f32; 2]]], Paint)> {
    let (name, colour_name) = spec.split_once('-')?;
    let &(_, polygons) = GLYPHS.iter().find(|(known, _)| *known == name)?;
    Some((polygons, colour(colour_name)?))
}

/// The mesh `(x, y)` of plate point `(u, v)`.
fn plate_at([u, v]: [f32; 2]) -> [f32; 2] {
    [u, 0.55 + 0.45 * v]
}

/// `corners` in the mesh's `(x, y)`.
fn place(corners: &[[f32; 2]]) -> Vec<[f32; 2]> {
    corners.iter().map(|&corner| plate_at(corner)).collect()
}

/// `corners` scaled by `factor` about the plate centre, in the mesh's `(x, y)`.
fn scale(corners: &[[f32; 2]], factor: f32) -> Vec<[f32; 2]> {
    corners
        .iter()
        .map(|&[u, v]| plate_at([0.5 + (u - 0.5) * factor, 0.5 + (v - 0.5) * factor]))
        .collect()
}

/// The street-name sign: a grey pole the box's height with two navy name blades crossed at its
/// top, along x and along z, each with a white strip of lettering.
fn street_sign() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.46, 0.0, 0.46], [0.54, 1.0, 0.54], WALL_GREY);
    cuboid(&mut mesh, [0.0, 0.9, 0.47], [1.0, 0.98, 0.53], NAVY);
    cuboid(&mut mesh, [0.08, 0.925, 0.46], [0.92, 0.955, 0.54], WHITE);
    cuboid(&mut mesh, [0.47, 0.8, 0.0], [0.53, 0.88, 1.0], NAVY);
    cuboid(&mut mesh, [0.46, 0.825, 0.08], [0.54, 0.855, 0.92], WHITE);
    mesh
}

/// The STOP barricade: an A-frame of two leaves meeting along the box's top, each a gold band
/// with navy diagonal stripes at its top and its foot and a red octagon with a white bar between.
fn stop_barricade() -> OpenModelMesh {
    let mut leaf = OpenModelMesh::default();
    for (low, high) in [(0.0, 0.25), (0.75, 1.0)] {
        mark(
            &mut leaf,
            &[[0.0, low], [1.0, low], [1.0, high], [0.0, high]],
            (0.01, 0.03),
            GOLD,
        );
        for x in [0.0, 0.25, 0.5, 0.75] {
            mark(
                &mut leaf,
                &[[x, low], [x + 0.1, low], [x + 0.25, high], [x + 0.15, high]],
                (0.005, 0.035),
                NAVY,
            );
        }
    }
    let octagon = PLATES
        .iter()
        .find(|(known, _)| *known == "octagon")
        .map_or(&[][..], |&(_, corners)| corners);
    let middle = |[u, v]: [f32; 2]| [0.28 + 0.44 * u, 0.28 + 0.44 * v];
    mark(
        &mut leaf,
        &octagon.iter().map(|&c| middle(c)).collect::<Vec<_>>(),
        (0.01, 0.03),
        RED,
    );
    mark(
        &mut leaf,
        &[[0.33, 0.46], [0.67, 0.46], [0.67, 0.54], [0.33, 0.54]],
        (0.005, 0.035),
        WHITE,
    );
    // Lean the leaf from the front foot (z = 0) to the ridge (z = 0.5); a shear keeps its winding.
    for (corners, _) in &mut leaf.triangles {
        for c in corners.iter_mut() {
            c[2] += 0.47 * c[1];
        }
    }
    // The back leaf is the front one mirrored through z = 0.5, its winding flipped to match.
    let mut mesh = leaf.clone();
    for (corners, paint) in &leaf.triangles {
        let mut back = *corners;
        back.swap(1, 2);
        for c in &mut back {
            c[2] = 1.0 - c[2];
        }
        mesh.triangles.push((back, *paint));
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each corner of `mesh` shaded from `paint`'s ramp.
    fn corners_of(mesh: &OpenModelMesh, paint: Paint) -> Vec<[f32; 3]> {
        let shades = paint.base.saturating_add(paint.dim)..=paint.base.saturating_add(paint.bright);
        mesh.triangles
            .iter()
            .filter(|(_, index)| shades.contains(index))
            .flat_map(|(corners, _)| corners.iter().copied())
            .collect()
    }

    #[test]
    fn a_flag_pole_stands_on_the_ground_at_max_x() {
        let mesh = mesh("flag:bands-h:red-white-blue").expect("a known flag");
        let pole = corners_of(&mesh, ROOF_DARK);
        assert!(
            pole.iter().any(|c| c[1].abs() < 1e-6),
            "the pole touches y = 0"
        );
        assert!(
            pole.iter().any(|c| (c[1] - 1.0).abs() < 1e-6),
            "the pole spans the full height"
        );
        assert!(
            pole.iter().all(|c| c[0] >= 1.0 - POLE_X.1),
            "the pole is at max x"
        );
        let cloth = corners_of(&mesh, RED);
        assert!(
            cloth
                .iter()
                .all(|c| c[1] >= CLOTH_Y.0 && c[0] <= 1.0 - POLE_X.1)
        );
        assert!(
            cloth.iter().any(|c| c[0].abs() < 1e-6),
            "the cloth reaches -x"
        );
    }

    #[test]
    fn a_flag_has_each_named_band_colour() {
        let cases: &[(&str, &[Paint])] = &[
            ("flag:bands-v:green-white-red", &[GREEN, WHITE, RED]),
            ("flag:canton:blue-red-white", &[BLUE, RED, WHITE]),
            ("flag:hoist:black-yellow-green", &[BLACK, YELLOW, GREEN]),
            ("flag:chevron:black-blue-yellow", &[BLACK, BLUE, YELLOW]),
            ("flag:diamond:green-yellow-navy", &[GREEN, YELLOW, NAVY]),
            ("flag:ensign:navy-red-white", &[NAVY, RED, WHITE]),
            ("flag:cross:red-white-navy", &[RED, WHITE, NAVY]),
            (
                "flag:triangle:green-red-white-black",
                &[GREEN, RED, WHITE, BLACK],
            ),
            ("flag:triangle:white-navy-red", &[WHITE, NAVY, RED]),
            ("flag:stripes:white-navy", &[WHITE, NAVY]),
            ("flag:union:navy-white-red", &[NAVY, WHITE, RED]),
        ];
        for &(name, colours) in cases {
            let mesh = mesh(name).expect("a known flag");
            for &paint in colours {
                assert!(!corners_of(&mesh, paint).is_empty(), "{name} has {paint:?}");
            }
        }
    }

    #[test]
    fn a_pennant_is_a_triangle_on_a_tan_pole() {
        let mesh = mesh("flag:pennant:red").expect("a known flag");
        let pole = corners_of(&mesh, WALL_TAN);
        assert!(!pole.is_empty(), "the pole is tan");
        assert!(
            pole.iter().any(|c| c[1].abs() < 1e-6),
            "the pole touches y = 0"
        );
        let cloth = corners_of(&mesh, RED);
        assert!(
            cloth.iter().all(|c| c[1] >= 0.75 - 1e-6),
            "the pennant holds the top of the cloth"
        );
        assert!(
            cloth.iter().any(|c| c[0].abs() < 1e-6),
            "the pennant reaches -x"
        );
    }

    #[test]
    fn a_two_colour_cross_is_unchanged_by_the_third_colour() {
        let two = mesh("flag:cross:red-white").expect("a known flag");
        let three = mesh("flag:cross:red-white-navy").expect("a known flag");
        assert!(three.triangles.len() > two.triangles.len());
        assert_eq!(
            three.triangles.get(..two.triangles.len()),
            Some(&two.triangles[..]),
            "the two-colour cross draws first, unchanged"
        );
        assert!(
            !corners_of(&three, NAVY).is_empty(),
            "the third bars are navy"
        );
    }

    #[test]
    fn an_unknown_flag_pattern_or_colour_has_no_mesh() {
        for name in [
            "flag:stars:red-white",
            "flag:plain:purple",
            "flag:plain:red-white",
            "flag:canton:red-white",
            "flag:pennant:red-white",
            "flag:union:navy-white",
            "flag:plain",
            "flags:plain:red",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }

    #[test]
    fn a_sign_plate_sits_centred_on_its_pole() {
        let mesh = sign();
        let pole = corners_of(&mesh, ROOF_DARK);
        assert!(pole.iter().any(|c| c[1].abs() < 1e-6));
        let top = pole.iter().map(|c| c[1]).fold(0.0, f32::max);
        let plate = corners_of(&mesh, RED);
        let bottom = plate.iter().map(|c| c[1]).fold(1.0, f32::min);
        assert!((top - bottom).abs() < 1e-6, "the plate rests on the pole");
        let centre = |cs: &[[f32; 3]]| {
            let (lo, hi) = cs
                .iter()
                .fold((1.0f32, 0.0f32), |(lo, hi), c| (lo.min(c[0]), hi.max(c[0])));
            f32::midpoint(lo, hi)
        };
        assert!((centre(&pole) - 0.5).abs() < 1e-6 && (centre(&plate) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn a_road_sign_has_its_face_rim_centre_and_glyph_colours() {
        let sign = mesh("sign:square:white-black-red:uturn-navy").expect("a known road sign");
        for (paint, part) in [
            (WHITE, "face"),
            (BLACK, "rim"),
            (RED, "centre"),
            (NAVY, "glyph"),
        ] {
            assert!(
                !corners_of(&sign, paint).is_empty(),
                "the {part} is {paint:?}"
            );
        }
    }

    #[test]
    fn a_road_sign_post_is_wood_and_stands_on_the_ground() {
        let sign = mesh("sign:octagon:red-white").expect("a known road sign");
        let post = corners_of(&sign, WOOD);
        assert!(!post.is_empty(), "the post is wood");
        assert!(
            post.iter().any(|c| c[1].abs() < 1e-6),
            "the post touches the ground"
        );
        assert!(
            post.iter().all(|c| (0.46..=0.54).contains(&c[0])),
            "the post is centred"
        );
    }

    #[test]
    fn a_road_sign_plate_fills_the_upper_box() {
        for &plate in SIGN_PLATES {
            let sign = mesh(&format!("sign:{plate}:red")).expect("a known road sign");
            let corners = corners_of(&sign, RED);
            let min_x = corners.iter().map(|c| c[0]).fold(f32::INFINITY, f32::min);
            let max_x = corners
                .iter()
                .map(|c| c[0])
                .fold(f32::NEG_INFINITY, f32::max);
            let min_y = corners.iter().map(|c| c[1]).fold(f32::INFINITY, f32::min);
            let max_y = corners
                .iter()
                .map(|c| c[1])
                .fold(f32::NEG_INFINITY, f32::max);
            assert!(
                (min_x - 0.0).abs() < 1e-5
                    && (max_x - 1.0).abs() < 1e-5
                    && (min_y - 0.55).abs() < 1e-5
                    && (max_y - 1.0).abs() < 1e-5,
                "{plate} fills the upper box: {min_x}..{max_x} by {min_y}..{max_y}"
            );
        }
    }

    #[test]
    fn a_shield_cap_is_a_band_across_its_top() {
        let sign = mesh("sign:shield:navy-red").expect("a known road sign");
        let cap = corners_of(&sign, RED);
        assert!(!cap.is_empty(), "the cap is red");
        let bottom = 0.55 + 0.45 * 0.8;
        assert!(
            cap.iter().all(|c| c[1] >= bottom - 1e-5),
            "the cap is a band across the top"
        );
        let top = cap.iter().map(|c| c[1]).fold(f32::NEG_INFINITY, f32::max);
        assert!((top - 1.0).abs() < 1e-5, "the cap reaches the top");
    }

    #[test]
    fn every_sign_polygon_is_counter_clockwise() {
        fn twice_area(corners: &[[f32; 2]]) -> f32 {
            let mut sum = 0.0;
            for (i, &[x0, y0]) in corners.iter().enumerate() {
                let [x1, y1] = corners[(i + 1) % corners.len()];
                sum += x0 * y1 - x1 * y0;
            }
            sum
        }
        for &(name, corners) in PLATES {
            assert!(twice_area(corners) > 0.0, "{name} is counter-clockwise");
        }
        for &(name, polygons) in GLYPHS {
            for (i, polygon) in polygons.iter().enumerate() {
                assert!(
                    twice_area(polygon) > 0.0,
                    "{name} polygon {i} is counter-clockwise"
                );
            }
        }
    }

    #[test]
    fn a_street_sign_crosses_two_blades_at_the_top_of_its_pole() {
        let sign = mesh("sign:street").expect("a known sign");
        let pole = corners_of(&sign, WALL_GREY);
        assert!(
            pole.iter().any(|c| c[1].abs() < 1e-6)
                && pole.iter().any(|c| (c[1] - 1.0).abs() < 1e-6)
        );
        let blades = corners_of(&sign, NAVY);
        assert!(blades.iter().all(|c| c[1] >= 0.8 - 1e-6));
        for axis in [0, 2] {
            assert!(
                blades.iter().any(|c| c[axis].abs() < 1e-6),
                "a blade spans axis {axis}"
            );
        }
    }

    #[test]
    fn a_stop_barricade_leans_two_leaves_together_at_its_top() {
        let barricade = mesh("barricade:stop").expect("a known sign");
        let gold = corners_of(&barricade, GOLD);
        let feet = gold.iter().filter(|c| c[1].abs() < 1e-6);
        assert!(feet.clone().any(|c| c[2] < 0.05) && feet.clone().any(|c| c[2] > 0.95));
        assert!(
            gold.iter()
                .filter(|c| (c[1] - 1.0).abs() < 1e-6)
                .all(|c| (c[2] - 0.5).abs() < 0.05),
            "the leaves meet at the ridge"
        );
        assert!(
            !corners_of(&barricade, RED).is_empty() && !corners_of(&barricade, WHITE).is_empty()
        );
    }

    #[test]
    fn an_unknown_road_sign_has_no_mesh() {
        for name in [
            "sign:star:red",
            "sign:square:purple",
            "sign:square:red-white-blue-green",
            "sign:square",
            "sign:square:red:spiral-white",
            "sign:square:red:bar-purple",
            "sign:square:red:bar",
            "sign:square:red:bar-white:x",
        ] {
            assert!(mesh(name).is_none(), "{name}");
        }
    }
}
