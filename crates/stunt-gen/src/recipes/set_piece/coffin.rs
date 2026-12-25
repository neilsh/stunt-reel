//! A six-sided coffin with handles (#3460).

use crate::prelude::*;
use crate::solid::SideShading;

/// Coffin plan in box shares (`x`, `z`): narrow foot at `z = 0`, wide shoulders at `z = 0.74`,
/// head end at `z = 1`. The wide end faces `+z`, as in the original's top view.
const HEX: [[f32; 2]; 6] = [
    [0.30, 0.00],
    [0.70, 0.00],
    [1.00, 0.74],
    [0.84, 1.00],
    [0.16, 1.00],
    [0.00, 0.74],
];

/// The coffin plan scaled about the box centre, at share height `y`.
fn hex_ring(b: Box3, y: f32, s: f32) -> Vec<[f32; 3]> {
    HEX.iter()
        .map(|&[x, z]| b.point_at([0.5 + (x - 0.5) * s, y, 0.5 + (z - 0.5) * s]))
        .collect()
}

/// A box solid between two shares, empty when the part is invalid.
fn block(b: Box3, lo: [f32; 3], hi: [f32; 3]) -> Solid {
    b.part(lo, hi).map_or_else(Solid::default, Solid::box_)
}

/// One brass bail handle on a long side, swept as a triangular bar along a hanging `U`.
fn handle(b: Box3, edge: ([f32; 2], [f32; 2]), t: f32) -> Solid {
    let (foot, shoulder) = edge;
    let mid = [
        f32::midpoint(foot[0], shoulder[0]),
        f32::midpoint(foot[1], shoulder[1]),
    ];
    let at = |u: f32| -> [f32; 2] {
        // `u` is the fraction along the edge, read back through the body scale.
        let p = [
            foot[0] + (shoulder[0] - foot[0]) * u,
            foot[1] + (shoulder[1] - foot[1]) * u,
        ];
        [0.5 + (p[0] - 0.5) * 0.93, 0.5 + (p[1] - 0.5) * 0.93]
    };
    let c_share = at(t);
    let c = b.point_at([c_share[0], 0.36, c_share[1]]);
    let y = |share: f32| b.point_at([0.0, share, 0.0])[1];
    // Along-edge and outward directions in plan metres, outward away from the centre.
    let d = [
        (shoulder[0] - foot[0]) * b.width(),
        (shoulder[1] - foot[1]) * b.length(),
    ];
    let len = d[0].hypot(d[1]).max(f32::EPSILON);
    let along = [d[0] / len, d[1] / len];
    let mut normal = [along[1], -along[0]];
    let away = [(mid[0] - 0.5) * b.width(), (mid[1] - 0.5) * b.length()];
    if normal[0] * away[0] + normal[1] * away[1] < 0.0 {
        normal = [-normal[0], -normal[1]];
    }
    let point = |v: f32, out: f32, y_share: f32| {
        [
            c[0] + along[0] * v + normal[0] * out,
            y(y_share),
            c[2] + along[1] * v + normal[1] * out,
        ]
    };
    let path = [
        (point(-0.080, -0.015, 0.38), 1.0),
        (point(-0.080, 0.035, 0.24), 1.0),
        (point(0.080, 0.035, 0.24), 1.0),
        (point(0.080, -0.015, 0.38), 1.0),
    ];
    let section = [[-0.0075, -0.005], [0.0075, -0.005], [0.0, 0.0075]];
    Solid::sweep(
        &section,
        &path,
        [normal[0], 0.0, normal[1]],
        Ends::Open,
        SideShading::Smooth,
    )
    .unwrap_or_default()
}

/// Builds into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let body = swatch::DARK_WOOD;
    let brass = swatch::GOLD.darker(0.30);
    // The tapered body first, so the box fills well before the handles are spent.
    let body_solid = Solid::loft(
        &[hex_ring(b, 0.0, 0.90), hex_ring(b, 0.60, 0.96)],
        Caps::Both,
        SideShading::Faceted,
    )
    .unwrap_or_default();
    m.try_add_solid(budget, body_solid, body, Look::Flat);
    // The overhanging lid: a straight flange, then a bevel up to the top plateau.
    let lid = Solid::loft(
        &[
            hex_ring(b, 0.52, 1.00),
            hex_ring(b, 0.66, 1.00),
            hex_ring(b, 0.82, 0.90),
            hex_ring(b, 0.90, 0.845),
        ],
        Caps::Both,
        SideShading::Faceted,
    )
    .unwrap_or_default();
    m.try_add_solid(budget, lid, body.darker(0.12), Look::Flat);
    // The raised centre panel in warmer, lighter wood, bevelled to its top.
    let panel = Solid::loft(
        &[
            hex_ring(b, 0.88, 0.58),
            hex_ring(b, 0.94, 0.58),
            hex_ring(b, 0.97, 0.53),
        ],
        Caps::Both,
        SideShading::Faceted,
    )
    .unwrap_or_default();
    m.try_add_solid(budget, panel, swatch::WOOD, Look::Flat);
    // The small brass plate on the panel, reaching the top of the box.
    m.try_add_solid(
        budget,
        block(b, [0.43, 0.95, 0.60], [0.57, 1.0, 0.76]),
        swatch::GOLD.darker(0.15),
        Look::Flat,
    );
    // Three brass bail handles along each long side.
    let edges = [
        ([HEX[1][0], HEX[1][1]], [HEX[2][0], HEX[2][1]]),
        ([HEX[0][0], HEX[0][1]], [HEX[5][0], HEX[5][1]]),
    ];
    for edge in edges {
        for t in [0.27, 0.50, 0.73] {
            m.try_add_solid(budget, handle(b, edge, t), brass, Look::Gouraud);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::SetPiece;
    use crate::prelude::*;
    use crate::testing::{corners_in, row_mesh};

    const SIZE: [f32; 3] = [0.68, 0.30, 1.38];

    #[test]
    fn the_coffin_draws_every_piece_at_its_budget() {
        let at_budget = row_mesh::<SetPiece>(r#"{ kind = "coffin" }"#, SIZE, 0, 240);
        let full = row_mesh::<SetPiece>(r#"{ kind = "coffin" }"#, SIZE, 0, 100_000);
        assert_eq!(at_budget.triangles.len(), full.triangles.len());
        assert!(full.triangles.len() <= 240, "{}", full.triangles.len());
    }

    #[test]
    fn brass_handles_sit_on_both_long_sides() {
        let mesh = row_mesh::<SetPiece>(r#"{ kind = "coffin" }"#, SIZE, 0, 240);
        let brass = corners_in(&mesh, swatch::GOLD.darker(0.30));
        assert!(!brass.is_empty(), "brass handles");
        assert!(
            brass.iter().any(|p| p[0] > 0.2),
            "a handle on +x: {brass:?}"
        );
        assert!(
            brass.iter().any(|p| p[0] < -0.2),
            "a handle on -x: {brass:?}"
        );
        let plate = corners_in(&mesh, swatch::GOLD.darker(0.15));
        assert!(
            plate.iter().any(|p| p[1] >= SIZE[1] - 1e-4),
            "brass plate reaches the top: {plate:?}"
        );
    }
}
