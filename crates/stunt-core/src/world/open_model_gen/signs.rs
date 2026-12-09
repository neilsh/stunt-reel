//! Generators for the signs and flags family of issue #2054: `sign`, a plate on a centred pole,
//! and `flag:<pattern>:<colours>`, simplified colour bands of our own on a pole, each in a unit box.

use super::{OpenModelMesh, Paint, ROOF_DARK, cuboid, quad, tri};

/// The flag patterns, each with the fewest and most colours it takes.
pub(super) const FLAG_PATTERNS: &[(&str, usize, usize)] = &[
    ("plain", 1, 1),
    ("bands-h", 2, 3),
    ("bands-v", 2, 3),
    ("hoist", 2, 3),
    ("cross", 2, 2),
    ("canton", 3, 3),
    ("disc", 2, 2),
    ("chevron", 3, 3),
    ("diamond", 3, 3),
    ("ensign", 3, 3),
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

/// Appends the convex cloth-plane polygon `corners` (`(x, y)`) as a closed slab through `MARK_Z`.
fn mark(mesh: &mut OpenModelMesh, corners: &[[f32; 2]], paint: Paint) {
    let at = |[x, y]: [f32; 2], z: f32| [x, y, z];
    let Some((&first, rest)) = corners.split_first() else {
        return;
    };
    for pair in rest.windows(2) {
        if let &[b, c] = pair {
            tri(
                mesh,
                at(first, MARK_Z.0),
                at(c, MARK_Z.0),
                at(b, MARK_Z.0),
                paint,
            );
            tri(
                mesh,
                at(first, MARK_Z.1),
                at(b, MARK_Z.1),
                at(c, MARK_Z.1),
                paint,
            );
        }
    }
    for (&a, &b) in corners
        .iter()
        .zip(rest.iter().chain(core::iter::once(&first)))
    {
        quad(
            mesh,
            [
                at(a, MARK_Z.0),
                at(b, MARK_Z.0),
                at(b, MARK_Z.1),
                at(a, MARK_Z.1),
            ],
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

/// The mesh for `sign` or a `flag:<pattern>:<c1>[-<c2>[-<c3>]]` name, or `None` for another name
/// or an unknown pattern or colour.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    if name == "sign" {
        return Some(sign());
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
        ROOF_DARK,
    );
    let (x0, x1) = (POLE_X.1, 1.0);
    let (y0, y1) = CLOTH_Y;
    let (a, b, c) = match *colours {
        [a] => (a, a, a),
        [a, b] => (a, b, a),
        [a, b, c] => (a, b, c),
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
            mark(&mut mesh, &[[x0, y0], tip, [x0, y1]], a);
        }
        "diamond" => {
            rect(&mut mesh, [x0, y0], [x1, y1], CLOTH_Z, a);
            let (cx, cy) = (f32::midpoint(x0, x1), f32::midpoint(y0, y1));
            let (dx, dy) = ((x1 - x0) * 0.42, (y1 - y0) * 0.4);
            mark(
                &mut mesh,
                &[[cx - dx, cy], [cx, cy - dy], [cx + dx, cy], [cx, cy + dy]],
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
        for (name, colours) in [
            ("flag:bands-v:green-white-red", [GREEN, WHITE, RED]),
            ("flag:canton:blue-red-white", [BLUE, RED, WHITE]),
            ("flag:hoist:black-yellow-green", [BLACK, YELLOW, GREEN]),
            ("flag:chevron:black-blue-yellow", [BLACK, BLUE, YELLOW]),
            ("flag:diamond:green-yellow-navy", [GREEN, YELLOW, NAVY]),
            ("flag:ensign:navy-red-white", [NAVY, RED, WHITE]),
        ] {
            let mesh = mesh(name).expect("a known flag");
            for paint in colours {
                assert!(!corners_of(&mesh, paint).is_empty(), "{name} has {paint:?}");
            }
        }
    }

    #[test]
    fn an_unknown_flag_pattern_or_colour_has_no_mesh() {
        for name in [
            "flag:stars:red-white",
            "flag:plain:purple",
            "flag:plain:red-white",
            "flag:canton:red-white",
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
}
