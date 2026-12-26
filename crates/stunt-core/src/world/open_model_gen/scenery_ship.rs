//! Generators for the carrier and warship hull sections of issue #2154: each a section of one
//! long ship the game builds from pieces, drawn as an olive flight deck over a dark hull, with a
//! grey island on the sections that carry one.
//!
//! A section is a table row in sheet terms: the deck's plan as the top view shows it (`u` across,
//! `v` down), the hull's profile as the side view shows it (`s` across, `h` up), and the island.

use super::{HANGAR_OLIVE, OpenModelMesh, Paint, ROOF_DARK, WALL_GREY, tri};

/// Weathered sage blocks: the olive hill ramp, the sage of the island's side strip.
const STRIP: Paint = Paint {
    base: 176,
    dim: 4,
    bright: 12,
};

/// The deck's thickness, below `h = 1` or the island's foot.
const DECK: f32 = 0.06;

/// How far the island's strip stands proud of the deck's top, so a strip lying on
/// the deck (the `hull:boat` pad under its block) never shares the deck's plane.
const STRIP_PROUD: f32 = 0.04;

/// One hull section.
struct Section {
    /// The deck's plan, `[u, v]`.
    plan: &'static [[f32; 2]],
    /// The hull's profile, `[s, h]`, extruded across the plan's narrowest `u` span.
    hull: &'static [[f32; 2]],
    /// The island: its strip's plan `[u, v]` beside the deck, and the block's height above it.
    island: Option<(&'static [[f32; 2]], f32)>,
}

/// A trapezoid with its top edge on `a0..a1` and its bottom edge on `b0..b1`.
macro_rules! trapezoid {
    ($a0:expr, $a1:expr, $b0:expr, $b1:expr) => {
        &[[$a0, 0.0], [$a1, 0.0], [$b1, 1.0], [$b0, 1.0]]
    };
}

/// The whole box side on.
const FULL: &[[f32; 2]] = &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
/// A hull whose left end slants back.
const SLANT: &[[f32; 2]] = &[[0.08, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
/// The lower half side on, under an island.
const LOW: &[[f32; 2]] = &[[0.0, 0.0], [1.0, 0.0], [1.0, 0.5], [0.0, 0.5]];

/// Generator names and their sections.
const TABLE: &[(&str, Section)] = &[
    (
        "ship:stern:0",
        Section {
            plan: trapezoid!(0.2, 0.8, 0.05, 0.95),
            hull: &[[0.0, 0.0], [0.62, 0.0], [1.0, 0.75], [1.0, 1.0], [0.0, 1.0]],
            island: None,
        },
    ),
    (
        "ship:deck:narrow",
        Section {
            plan: trapezoid!(0.12, 0.88, 0.12, 0.88),
            hull: FULL,
            island: None,
        },
    ),
    (
        "ship:deck:taper",
        Section {
            plan: trapezoid!(0.05, 0.95, 0.15, 0.85),
            hull: SLANT,
            island: None,
        },
    ),
    (
        "ship:bow:thin",
        Section {
            plan: &[
                [0.35, 0.0],
                [0.55, 0.0],
                [0.65, 0.45],
                [0.65, 1.0],
                [0.25, 1.0],
                [0.25, 0.45],
            ],
            hull: &[
                [0.0, 0.55],
                [0.9, 0.55],
                [1.0, 0.85],
                [1.0, 1.0],
                [0.0, 1.0],
            ],
            island: None,
        },
    ),
    (
        "ship:stern:thin",
        Section {
            plan: &[
                [0.3, 0.0],
                [0.62, 0.0],
                [0.62, 0.55],
                [0.55, 1.0],
                [0.4, 1.0],
                [0.3, 0.55],
            ],
            hull: &[[0.02, 0.5], [1.0, 0.5], [1.0, 1.0], [0.0, 1.0]],
            island: None,
        },
    ),
    (
        "ship:bow:1",
        Section {
            plan: trapezoid!(0.08, 0.92, 0.0, 1.0),
            hull: &[
                [0.0, 1.0],
                [0.25, 0.0],
                [0.5, 0.0],
                [0.52, 0.55],
                [1.0, 1.0],
            ],
            island: None,
        },
    ),
    (
        "ship:deck:flare",
        Section {
            plan: trapezoid!(0.08, 0.92, 0.0, 1.0),
            hull: FULL,
            island: None,
        },
    ),
    (
        "ship:deck:wide",
        Section {
            plan: trapezoid!(0.05, 0.95, 0.05, 0.95),
            hull: FULL,
            island: None,
        },
    ),
    (
        "ship:deck:end",
        Section {
            plan: trapezoid!(0.0, 1.0, 0.12, 0.88),
            hull: &[[0.0, 0.0], [0.88, 0.0], [1.0, 1.0], [0.0, 1.0]],
            island: None,
        },
    ),
    (
        "ship:island:0",
        Section {
            plan: trapezoid!(0.0, 0.62, 0.0, 0.62),
            hull: LOW,
            island: Some((&[[0.62, 0.0], [0.85, 0.0], [0.78, 1.0], [0.68, 1.0]], 0.4)),
        },
    ),
    (
        "ship:island:wedge",
        Section {
            plan: trapezoid!(0.0, 0.72, 0.0, 0.72),
            hull: &[[0.0, 0.0], [1.0, 0.0], [1.0, 0.65], [0.0, 0.65]],
            island: Some((&[[0.72, 0.0], [0.95, 1.0], [0.72, 1.0]], 0.25)),
        },
    ),
    (
        "ship:island:tall",
        Section {
            plan: trapezoid!(0.0, 0.72, 0.0, 0.72),
            hull: &[[0.0, 0.0], [1.0, 0.0], [1.0, 0.35], [0.0, 0.35]],
            island: Some((&[[0.72, 0.0], [0.95, 0.0], [0.95, 1.0], [0.72, 1.0]], 0.6)),
        },
    ),
    (
        "ship:island:block",
        Section {
            plan: trapezoid!(0.0, 0.7, 0.0, 0.7),
            hull: LOW,
            island: Some((&[[0.7, 0.0], [0.92, 0.0], [0.92, 1.0], [0.7, 1.0]], 0.45)),
        },
    ),
    (
        "ship:hull:boat",
        Section {
            plan: &[
                [0.5, 0.0],
                [0.75, 0.3],
                [0.75, 0.7],
                [0.5, 1.0],
                [0.25, 0.7],
                [0.25, 0.3],
            ],
            hull: &[[0.05, 0.0], [1.0, 0.0], [1.0, 0.2], [0.0, 0.2]],
            island: Some((&[[0.4, 0.4], [0.6, 0.4], [0.6, 0.6], [0.4, 0.6]], 0.6)),
        },
    ),
];

/// The mesh for the ship section `name`, or `None` for another name; a `:z` suffix
/// quarter-turns it for a box long in `z`, which the fitting turns back, and a `:t` suffix
/// half-turns it where the fitting leaves it facing the other way.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let (base, long_z, half) = suffixes(name);
    let (_, section) = TABLE.iter().find(|(n, _)| *n == base)?;
    let mut mesh = OpenModelMesh::default();
    let top = section.hull.iter().map(|p| p[1]).fold(0.0f32, f32::max);
    let (lo, hi) = section
        .plan
        .iter()
        .fold((1.0f32, 0.0f32), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])));
    let narrow = narrowest(section.plan).unwrap_or((lo, hi));
    // The hull: the profile, `s` along `z` reversed, extruded across the plan's narrow span.
    prism(
        &mut mesh,
        section.hull,
        |[s, h], end| [if end { narrow.1 } else { narrow.0 }, h - DECK, 1.0 - s],
        HULL,
    );
    // The deck on top of the hull.
    prism(
        &mut mesh,
        section.plan,
        |[u, v], end| [u, if end { top } else { top - DECK }, v],
        HANGAR_OLIVE,
    );
    if let Some((strip, rise)) = section.island {
        prism(
            &mut mesh,
            strip,
            |[u, v], end| {
                [
                    u,
                    if end {
                        top + STRIP_PROUD
                    } else {
                        top + STRIP_PROUD - DECK
                    },
                    v,
                ]
            },
            STRIP,
        );
        let (u0, u1) = strip
            .iter()
            .fold((1.0f32, 0.0f32), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])));
        let (v0, v1) = strip
            .iter()
            .fold((1.0f32, 0.0f32), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])));
        let (du, dv) = ((u1 - u0) * 0.2, (v1 - v0) * 0.2);
        super::cuboid(
            &mut mesh,
            [u0 + du, top, v0 + dv],
            [u1 - du, top + rise, v1 - dv],
            WALL_GREY,
        );
    }
    fit(&mut mesh);
    orient(&mut mesh, long_z, half);
    Some(mesh)
}

/// `name` without its `:z` and `:t` suffixes, and whether it had each.
pub(super) fn suffixes(name: &str) -> (&str, bool, bool) {
    let (name, half) = name
        .strip_suffix(":t")
        .map_or((name, false), |base| (base, true));
    let (base, long_z) = name
        .strip_suffix(":z")
        .map_or((name, false), |base| (base, true));
    (base, long_z, half)
}

/// Quarter-turns the fitted `mesh` when `long_z`, then half-turns it when `half`.
pub(super) fn orient(mesh: &mut OpenModelMesh, long_z: bool, half: bool) {
    for (corners, _) in &mut mesh.triangles {
        for c in corners.iter_mut() {
            if long_z {
                *c = [c[2], c[1], 1.0 - c[0]];
            }
            if half {
                *c = [1.0 - c[0], c[1], 1.0 - c[2]];
            }
        }
    }
}

/// The ship hull's dark grey.
const HULL: Paint = ROOF_DARK;

/// The `u` span the plan holds at every `v`: the overlap of its top and bottom rows.
fn narrowest(plan: &[[f32; 2]]) -> Option<(f32, f32)> {
    let span = |v: f32| {
        let us = plan
            .iter()
            .filter(|p| (p[1] - v).abs() < 1e-6)
            .map(|p| p[0]);
        us.clone()
            .fold(None, |acc: Option<(f32, f32)>, u| {
                Some(acc.map_or((u, u), |(lo, hi)| (lo.min(u), hi.max(u))))
            })
            .filter(|_| us.count() > 1)
    };
    let (top, bottom) = (span(0.0)?, span(1.0)?);
    Some((top.0.max(bottom.0), top.1.min(bottom.1)))
}

/// Appends the closed prism of the polygon `points`, placed by `at(point, end)` at either end.
pub(super) fn prism(
    mesh: &mut OpenModelMesh,
    points: &[[f32; 2]],
    at: impl Fn([f32; 2], bool) -> [f32; 3],
    paint: Paint,
) {
    #[expect(clippy::cast_precision_loss, reason = "a polygon has a few corners")]
    let n = points.len() as f32;
    let centre = [
        points.iter().map(|p| p[0]).sum::<f32>() / n,
        points.iter().map(|p| p[1]).sum::<f32>() / n,
    ];
    let (c0, c1) = (at(centre, false), at(centre, true));
    let inside = [
        f32::midpoint(c0[0], c1[0]),
        f32::midpoint(c0[1], c1[1]),
        f32::midpoint(c0[2], c1[2]),
    ];
    for (&p, &q) in points.iter().zip(points.iter().cycle().skip(1)) {
        outward(mesh, [c0, at(p, false), at(q, false)], inside, paint);
        outward(mesh, [c1, at(p, true), at(q, true)], inside, paint);
        outward(
            mesh,
            [at(p, false), at(q, false), at(q, true)],
            inside,
            paint,
        );
        outward(
            mesh,
            [at(p, false), at(q, true), at(p, true)],
            inside,
            paint,
        );
    }
}

/// Appends `a b c` wound away from `inside`, skipping a degenerate one.
pub(super) fn outward(
    mesh: &mut OpenModelMesh,
    [a, b, c]: [[f32; 3]; 3],
    inside: [f32; 3],
    paint: Paint,
) {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    if n[0] * n[0] + n[1] * n[1] + n[2] * n[2] < 1e-12 {
        return;
    }
    let away = [
        (a[0] + b[0] + c[0]) / 3.0 - inside[0],
        (a[1] + b[1] + c[1]) / 3.0 - inside[1],
        (a[2] + b[2] + c[2]) / 3.0 - inside[2],
    ];
    if n[0] * away[0] + n[1] * away[1] + n[2] * away[2] >= 0.0 {
        tri(mesh, a, b, c, paint);
    } else {
        tri(mesh, a, c, b, paint);
    }
}

/// Stretches `mesh` to span exactly `0..1` on each axis.
pub(super) fn fit(mesh: &mut OpenModelMesh) {
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for &[x, y, z] in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
        lo = [lo[0].min(x), lo[1].min(y), lo[2].min(z)];
        hi = [hi[0].max(x), hi[1].max(y), hi[2].max(z)];
    }
    let f = |v: f32, l: f32, h: f32| ((v - l) / (h - l).max(f32::EPSILON)).clamp(0.0, 1.0);
    for (corners, _) in &mut mesh.triangles {
        for c in corners.iter_mut() {
            *c = [
                f(c[0], lo[0], hi[0]),
                f(c[1], lo[1], hi[1]),
                f(c[2], lo[2], hi[2]),
            ];
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_section_is_a_listed_generator() {
        for (name, _) in super::TABLE {
            assert!(super::super::GENERATORS.contains(name), "{name}");
        }
    }
}
