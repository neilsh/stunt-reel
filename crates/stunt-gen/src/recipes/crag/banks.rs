//! Bank crags: ledges, wedges and ridges built from one broken surface each, with water,
//! turf, masonry or loose stones by layout.

use super::Feature;
use super::{coping, masonry, stone};
use crate::parts::rock::{Profile, Rock, prism, surface, tones};
use crate::prelude::*;
use crate::solid::facet;

/// The ledge surface's points `[p, q, height]`, chosen by eye: boundary points `W0`–`W4` at
/// height 0, then `S`, `E`, `M`, `N` inside at heights 0.34, 0.42, 1.0 and 0.48.
pub(super) const LEDGE_POINTS: &[[f32; 3]] = &[
    [0.16, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [1.0, 0.52, 0.0],
    [0.76, 0.80, 0.0],
    [0.05, 0.98, 0.0],
    [0.34, 0.24, 0.34],
    [0.84, 0.24, 0.42],
    [0.62, 0.46, 1.0],
    [0.36, 0.70, 0.48],
];

/// The ledge surface's triangulation over [`LEDGE_POINTS`], in point indices.
pub(super) const LEDGE_TRIS: &[[usize; 3]] = &[
    [0, 1, 5],
    [1, 6, 5],
    [1, 2, 6],
    [2, 7, 6],
    [6, 7, 5],
    [2, 3, 7],
    [3, 8, 7],
    [3, 4, 8],
    [4, 5, 8],
    [5, 7, 8],
    [0, 5, 4],
];

/// The water strip's outline, chosen by eye: the part of the box along `p = 0` that the
/// surface's footprint leaves open.
pub(super) const WATER_OUTLINE: &[[f32; 2]] = &[[0.0, 0.0], [0.16, 0.0], [0.05, 0.98], [0.0, 1.0]];

/// A ledge stone astride the waterline near `q = 0.10`, chosen by eye: 5 corners over the
/// surface's edge and the water, height 0.34.
pub(super) const LEDGE_STONE_1: Rock<'_> = Rock {
    outline: &[
        [0.09, 0.05],
        [0.20, 0.07],
        [0.22, 0.13],
        [0.16, 0.16],
        [0.08, 0.13],
    ],
    peak: [0.15, 0.10],
    height: 0.34,
    foot: 0.0,
    crown: 0.0,
    profile: Profile::Domed,
};

/// A ledge stone astride the waterline near `q = 0.45`, chosen by eye: 5 corners over the
/// surface's edge and the water, height 0.26.
pub(super) const LEDGE_STONE_2: Rock<'_> = Rock {
    outline: &[
        [0.05, 0.40],
        [0.16, 0.42],
        [0.17, 0.49],
        [0.12, 0.52],
        [0.04, 0.48],
    ],
    peak: [0.11, 0.46],
    height: 0.26,
    foot: 0.0,
    crown: 0.0,
    profile: Profile::Domed,
};

/// A ledge stone astride the waterline near `q = 0.72`, chosen by eye: 5 corners over the
/// surface's edge and the water, height 0.22.
pub(super) const LEDGE_STONE_3: Rock<'_> = Rock {
    outline: &[
        [0.04, 0.67],
        [0.15, 0.69],
        [0.16, 0.77],
        [0.10, 0.80],
        [0.03, 0.75],
    ],
    peak: [0.09, 0.73],
    height: 0.22,
    foot: 0.0,
    crown: 0.0,
    profile: Profile::Domed,
};

/// The wedge surface's points `[p, q, height]`, chosen by eye: corners `A` and `C` at height
/// 0, `B` at height 1.0; `M` inside at 0.92; `R` on `B`–`C`'s edge at 0.62, `S` on `A`–`B`'s
/// at 0.38 and `T` on `A`–`C`'s at 0.10.
pub(super) const WEDGE_POINTS: &[[f32; 3]] = &[
    [0.02, 0.23, 0.0],
    [1.0, 0.0, 1.0],
    [1.0, 1.0, 0.0],
    [0.56, 0.46, 0.92],
    [1.0, 0.48, 0.62],
    [0.55, 0.106, 0.38],
    [0.55, 0.646, 0.10],
];

/// The wedge surface's triangulation over [`WEDGE_POINTS`], in point indices.
pub(super) const WEDGE_TRIS: &[[usize; 3]] = &[
    [0, 5, 3],
    [0, 3, 6],
    [5, 1, 3],
    [1, 4, 3],
    [4, 2, 3],
    [2, 6, 3],
];

/// A ledge: one broken surface rising to its full-height point `M`, with the water strip
/// along `p = 0` when the row asks for it and three small stones astride the waterline.
///
/// The surface's boundary points are at height 0 and `M` at height 1.0 (see
/// [`LEDGE_POINTS`]); the stones stand on the floor astride its `p = 0` side edge, at
/// heights 0.34, 0.26 and 0.22 from south to north.
pub(super) fn ledge(
    site: &Site,
    features: &[Feature],
    bounds: Box3,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    if features.contains(&Feature::Water) {
        let mut child = Model::new();
        child.add(
            prism(bounds, WATER_OUTLINE, 0.0, 0.04),
            swatch::WATER,
            Look::Flat,
        );
        m.try_add(budget, child);
        m.ground(GroundKind::Water, |c| c == swatch::WATER.0);
    }
    let mut rng = site.rng("ledge-surface");
    let surf = surface(bounds, LEDGE_POINTS, LEDGE_TRIS, 1, &[], &mut rng);
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
    stone(
        site,
        bounds,
        &LEDGE_STONE_1,
        "ledge-stone-1",
        base,
        budget,
        m,
    );
    stone(
        site,
        bounds,
        &LEDGE_STONE_2,
        "ledge-stone-2",
        base,
        budget,
        m,
    );
    stone(
        site,
        bounds,
        &LEDGE_STONE_3,
        "ledge-stone-3",
        base,
        budget,
        m,
    );
}

/// A wedge: one broken surface over the footprint triangle `A`–`B`–`C`, reaching height 1.0
/// at `B` and 0 at `A` and `C`.
///
/// The surface's other points sit on the triangle's edges or inside it (see
/// [`WEDGE_POINTS`]).
pub(super) fn wedge(site: &Site, bounds: Box3, base: Colour, budget: &mut Budget, m: &mut Model) {
    let mut rng = site.rng("wedge-surface");
    let surf = surface(bounds, WEDGE_POINTS, WEDGE_TRIS, 2, &[], &mut rng);
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
}

/// Whether the plan point `point` lies inside `polygon` (ray casting, either winding).
fn inside_polygon([p, q]: [f32; 2], polygon: &[[f32; 2]]) -> bool {
    let mut inside = false;
    for (&[x1, y1], &[x2, y2]) in polygon
        .iter()
        .zip(polygon.iter().skip(1).chain(polygon.first()))
    {
        if (y1 > q) != (y2 > q) && p < (x2 - x1) * (q - y1) / (y2 - y1) + x1 {
            inside = !inside;
        }
    }
    inside
}

/// The turf the banks paint.
pub(super) fn turf() -> Colour {
    swatch::GRASS.darker(0.25)
}

/// Paints every upward face of `solid` whose middle lies inside `polygon` (plan shares)
/// turf green, in place in `colours`.
fn paint_turf(solid: &Solid, colours: &mut [[u8; 3]], b: Box3, polygon: &[[f32; 2]]) {
    let turf = turf().0;
    let (lo, size) = (b.min(), b.size());
    for (face, colour) in solid.faces.iter().zip(colours.iter_mut()) {
        let corners = solid.corners(*face);
        if facet(corners)[1] <= 0.0 {
            continue;
        }
        let [a, b, c] = corners;
        let centre = [
            (a[0] + b[0] + c[0]) / 3.0,
            (a[1] + b[1] + c[1]) / 3.0,
            (a[2] + b[2] + c[2]) / 3.0,
        ];
        let plan = [
            1.0 - (centre[0] - lo[0]) / size[0],
            (centre[2] - lo[2]) / size[2],
        ];
        if inside_polygon(plan, polygon) {
            *colour = turf;
        }
    }
}

/// The `turf_end` surface's points, chosen by eye: corners at heights 0, 0.92 and 1.0, a
/// west point at 0.42, a slope point at 0.78 and turf points at full height.
pub(super) const TURF_END_POINTS: &[[f32; 3]] = &[
    [1.0, 1.0, 0.0],
    [1.0, 0.55, 0.92],
    [1.0, 0.0, 1.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.22, 0.42],
    [0.28, 0.42, 0.78],
    [0.45, 0.35, 1.0],
];

/// The `turf_end` triangulation over [`TURF_END_POINTS`]; triangle 3 is the turf top.
pub(super) const TURF_END_TRIS: &[[usize; 3]] = &[
    [0, 1, 5],
    [1, 6, 5],
    [1, 2, 6],
    [2, 3, 6],
    [3, 5, 6],
    [3, 4, 5],
    [0, 5, 4],
];

/// The `turf_end` wedge: stone faces falling from a flat turf top at full height.
///
/// The turf triangle (points 2, 3, 6, all at height 1.0) never jitters and paints turf;
/// the `p = 1` edge below it stands at heights 0.92 to 1.0 and the `q = 0` edge at full
/// height, as today.
pub(super) fn turf_end(
    site: &Site,
    bounds: Box3,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut rng = site.rng("wedge-turf-end-surface");
    let surf = surface(
        bounds,
        TURF_END_POINTS,
        TURF_END_TRIS,
        2,
        &[2, 3, 6],
        &mut rng,
    );
    let mut colours = tones(&surf, base, &mut rng);
    paint_turf(
        &surf,
        &mut colours,
        bounds,
        &[[1.0, 0.0], [0.0, 0.0], [0.45, 0.35]],
    );
    let mut child = Model::new();
    child.add_painted(surf, colours, Look::Flat);
    m.try_add(budget, child);
}

/// The `plateau` surface's points, chosen by eye: a notched foot on the wedge the flat `0x04AD`
/// row drew before (#3510), then the rim above it, drawn in by about 4% of the box.
const PLATEAU_POINTS: &[[f32; 3]] = &[
    [1.00, 0.00, 0.0],
    [0.66, 0.17, 0.0],
    [0.58, 0.27, 0.0],
    [0.00, 0.47, 0.0],
    [0.00, 0.55, 0.0],
    [0.30, 0.77, 0.0],
    [0.40, 0.90, 0.0],
    [0.50, 1.00, 0.0],
    [1.00, 1.00, 0.0],
    [0.96, 0.07, 1.0],
    [0.67, 0.21, 1.0],
    [0.60, 0.32, 1.0],
    [0.07, 0.49, 1.0],
    [0.07, 0.54, 1.0],
    [0.32, 0.73, 1.0],
    [0.43, 0.87, 1.0],
    [0.53, 0.96, 1.0],
    [0.96, 0.96, 1.0],
];
/// The walls, foot to rim, then the top.
const PLATEAU_TRIS: &[[usize; 3]] = &[
    [0, 1, 9],
    [1, 10, 9],
    [1, 2, 10],
    [2, 11, 10],
    [2, 3, 11],
    [3, 12, 11],
    [3, 4, 12],
    [4, 13, 12],
    [4, 5, 13],
    [5, 14, 13],
    [5, 6, 14],
    [6, 15, 14],
    [6, 7, 15],
    [7, 16, 15],
    [7, 8, 16],
    [8, 17, 16],
    [8, 0, 17],
    [0, 9, 17],
    [11, 12, 13],
    [11, 13, 14],
    [11, 14, 15],
    [11, 15, 16],
    [11, 16, 17],
    [11, 17, 9],
    [9, 10, 11],
];
/// The rim's indices into [`PLATEAU_POINTS`].
const PLATEAU_RIM: std::ops::Range<usize> = 9..18;
/// A raised turf top on rock walls, the rim never jittered.
pub(super) fn plateau(site: &Site, bounds: Box3, base: Colour, budget: &mut Budget, m: &mut Model) {
    let mut rng = site.rng("wedge-plateau-surface");
    let surf = surface(
        bounds,
        PLATEAU_POINTS,
        PLATEAU_TRIS,
        1,
        &PLATEAU_RIM.collect::<Vec<_>>(),
        &mut rng,
    );
    let mut colours = tones(&surf, base, &mut rng);
    let rim: Vec<[f32; 2]> = PLATEAU_POINTS
        .iter()
        .skip(PLATEAU_RIM.start)
        .map(|p| [p[0], p[1]])
        .collect();
    paint_turf(&surf, &mut colours, bounds, &rim);
    let mut child = Model::new();
    child.add_painted(surf, colours, Look::Flat);
    m.try_add(budget, child);
}

/// The `turf_bank` surface's points, chosen by eye: ground points west and south-west,
/// turf points at full height along the east and the `q = 0` side, and a slope point at
/// 0.75 inside.
pub(super) const TURF_BANK_POINTS: &[[f32; 3]] = &[
    [0.0, 0.92, 0.0],
    [0.25, 1.0, 0.45],
    [0.70, 1.0, 1.0],
    [1.0, 1.0, 1.0],
    [1.0, 0.0, 1.0],
    [0.38, 0.0, 1.0],
    [0.10, 0.30, 0.0],
    [0.45, 0.55, 0.75],
    [0.55, 0.30, 1.0],
    [0.72, 0.62, 1.0],
];

/// The `turf_bank` triangulation over [`TURF_BANK_POINTS`]; the last four triangles are
/// the turf top.
pub(super) const TURF_BANK_TRIS: &[[usize; 3]] = &[
    [0, 1, 7],
    [1, 2, 9],
    [1, 9, 7],
    [9, 8, 7],
    [8, 5, 7],
    [5, 6, 7],
    [6, 0, 7],
    [5, 4, 8],
    [8, 4, 9],
    [4, 3, 9],
    [3, 2, 9],
];

/// The `turf_bank` wedge: a turf top at full height falling by stone faces to the west
/// point and the south-west corner, both at the ground.
pub(super) fn turf_bank(
    site: &Site,
    bounds: Box3,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut rng = site.rng("wedge-turf-bank-surface");
    let surf = surface(
        bounds,
        TURF_BANK_POINTS,
        TURF_BANK_TRIS,
        1,
        &[2, 3, 4, 5, 8, 9],
        &mut rng,
    );
    let mut colours = tones(&surf, base, &mut rng);
    paint_turf(
        &surf,
        &mut colours,
        bounds,
        &[
            [0.38, 0.0],
            [1.0, 0.0],
            [1.0, 1.0],
            [0.70, 1.0],
            [0.72, 0.62],
            [0.55, 0.30],
        ],
    );
    let mut child = Model::new();
    child.add_painted(surf, colours, Look::Flat);
    m.try_add(budget, child);
}

/// The ridge `wall` surface's points, chosen by eye: ground points south, a crest point at
/// 0.97, and turf-strip points at full height along the `q = 0` edge.
pub(super) const RIDGE_WALL_POINTS: &[[f32; 3]] = &[
    [0.0, 1.0, 0.0],
    [0.5, 0.55, 0.0],
    [1.0, 0.5, 0.0],
    [1.0, 0.0, 1.0],
    [0.0, 0.0, 1.0],
    [0.5, 0.16, 0.97],
    [1.0, 0.07, 1.0],
    [0.0, 0.07, 1.0],
    [0.5, 0.07, 1.0],
];

/// The ridge `wall` triangulation over [`RIDGE_WALL_POINTS`]; the last three triangles are
/// the turf strip.
pub(super) const RIDGE_WALL_TRIS: &[[usize; 3]] = &[
    [0, 5, 1],
    [1, 5, 2],
    [2, 6, 5],
    [6, 8, 5],
    [8, 7, 5],
    [7, 0, 5],
    [4, 3, 8],
    [4, 8, 7],
    [3, 6, 8],
];

/// The ridge `wall`: a jagged cliff line at full height along the `q = 0` edge, falling
/// south to the ground, with a turf strip along its top edge.
pub(super) fn ridge_wall(
    site: &Site,
    bounds: Box3,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut rng = site.rng("ridge-wall-surface");
    let surf = surface(
        bounds,
        RIDGE_WALL_POINTS,
        RIDGE_WALL_TRIS,
        2,
        &[3, 4, 6, 7, 8],
        &mut rng,
    );
    let mut colours = tones(&surf, base, &mut rng);
    paint_turf(
        &surf,
        &mut colours,
        bounds,
        &[
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0, 0.07],
            [0.5, 0.07],
            [0.0, 0.07],
        ],
    );
    let mut child = Model::new();
    child.add_painted(surf, colours, Look::Flat);
    m.try_add(budget, child);
}

/// The ridge `strip` surface's points, chosen by eye: corners at full height west and at
/// the ground east, a crooked turf crest line at full height, and slope points east at
/// 0.42, 0.28 and 0.75.
pub(super) const RIDGE_STRIP_POINTS: &[[f32; 3]] = &[
    [0.0, 0.0, 1.0],
    [1.0, 0.0, 0.0],
    [1.0, 1.0, 0.0],
    [0.0, 1.0, 1.0],
    [0.205, 1.0, 1.0],
    [0.265, 0.70, 1.0],
    [0.345, 0.45, 1.0],
    [0.245, 0.18, 1.0],
    [0.205, 0.0, 1.0],
    [0.255, 1.0, 1.0],
    [0.335, 0.70, 1.0],
    [0.415, 0.45, 1.0],
    [0.315, 0.18, 1.0],
    [0.275, 0.0, 1.0],
    [0.60, 0.62, 0.42],
    [0.66, 0.18, 0.28],
    [0.45, 0.45, 0.75],
];

/// The ridge `strip` triangulation over [`RIDGE_STRIP_POINTS`]: a west plateau fan, the
/// turf crest band (triangles 5–12) and the east slope.
pub(super) const RIDGE_STRIP_TRIS: &[[usize; 3]] = &[
    [3, 4, 5],
    [3, 5, 6],
    [3, 6, 7],
    [3, 7, 8],
    [3, 8, 0],
    [4, 9, 10],
    [4, 10, 5],
    [5, 10, 11],
    [5, 11, 6],
    [6, 11, 12],
    [6, 12, 7],
    [7, 12, 13],
    [7, 13, 8],
    [9, 2, 14],
    [9, 14, 10],
    [10, 14, 16],
    [10, 16, 11],
    [11, 16, 15],
    [11, 15, 12],
    [12, 15, 1],
    [12, 1, 13],
    [14, 2, 1],
    [14, 1, 15],
    [14, 15, 16],
];

/// The ridge `strip`: a thin crooked rock fin, full height at the west edge and along its
/// crest, falling east to the ground, with a narrow turf crest at full height.
pub(super) fn ridge_strip(
    site: &Site,
    bounds: Box3,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut rng = site.rng("ridge-strip-surface");
    let surf = surface(
        bounds,
        RIDGE_STRIP_POINTS,
        RIDGE_STRIP_TRIS,
        1,
        &[4, 5, 6, 7, 8, 9, 10, 11, 12, 13],
        &mut rng,
    );
    let mut colours = tones(&surf, base, &mut rng);
    paint_turf(
        &surf,
        &mut colours,
        bounds,
        &[
            [0.205, 1.0],
            [0.255, 1.0],
            [0.335, 0.70],
            [0.415, 0.45],
            [0.315, 0.18],
            [0.275, 0.0],
            [0.205, 0.0],
            [0.245, 0.18],
            [0.345, 0.45],
            [0.265, 0.70],
        ],
    );
    let mut child = Model::new();
    child.add_painted(surf, colours, Look::Flat);
    m.try_add(budget, child);
}

/// The ridge `spine` surface's points, chosen by eye: ground points north, two summits at
/// full height on the `q = 0` ridge and a col at 0.55 between them.
pub(super) const RIDGE_SPINE_POINTS: &[[f32; 3]] = &[
    [0.0, 0.6, 0.0],
    [0.18, 1.0, 0.0],
    [0.5, 0.42, 0.0],
    [0.2, 0.18, 1.0],
    [0.5, 0.30, 0.55],
    [0.8, 0.18, 1.0],
    [0.88, 0.9, 0.0],
    [1.0, 0.8, 0.0],
    [1.0, 0.0, 1.0],
    [0.0, 0.0, 1.0],
];

/// The ridge `spine` triangulation over [`RIDGE_SPINE_POINTS`].
pub(super) const RIDGE_SPINE_TRIS: &[[usize; 3]] = &[
    [0, 1, 4],
    [1, 2, 4],
    [2, 6, 4],
    [6, 7, 4],
    [7, 8, 5],
    [8, 4, 5],
    [7, 5, 4],
    [8, 9, 4],
    [9, 0, 3],
    [0, 4, 3],
    [9, 3, 4],
];

/// The ridge `spine`: a bare rocky spine at full height along the `q = 0` edge, with two
/// summits and a col between them, falling north to the ground.
pub(super) fn ridge_spine(
    site: &Site,
    bounds: Box3,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    let mut rng = site.rng("ridge-spine-surface");
    let surf = surface(
        bounds,
        RIDGE_SPINE_POINTS,
        RIDGE_SPINE_TRIS,
        1,
        &[],
        &mut rng,
    );
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
}

/// The ledge `vee` surface's points, chosen by eye: a triangle of ground points with its
/// point at `[0.52, 0.05]`, edge points at height 0 and an apex at `[0.5, 0.65]` at full
/// height.
pub(super) const VEE_POINTS: &[[f32; 3]] = &[
    [0.05, 1.0, 0.0],
    [0.52, 1.0, 0.0],
    [1.0, 1.0, 0.0],
    [0.76, 0.52, 0.0],
    [0.52, 0.05, 0.0],
    [0.28, 0.52, 0.0],
    [0.5, 0.65, 1.0],
];

/// The ledge `vee` triangulation over [`VEE_POINTS`]: a fan from the apex to the boundary.
pub(super) const VEE_TRIS: &[[usize; 3]] = &[
    [0, 1, 6],
    [1, 2, 6],
    [2, 3, 6],
    [3, 4, 6],
    [4, 5, 6],
    [5, 0, 6],
];

/// The ledge `vee` layout's small stone at the triangle's point, chosen by eye: 5 corners,
/// height 0.30, standing on the floor astride the point.
pub(super) const VEE_STONE: Rock<'_> = Rock {
    outline: &[
        [0.42, 0.03],
        [0.50, 0.02],
        [0.53, 0.08],
        [0.48, 0.12],
        [0.42, 0.07],
    ],
    peak: [0.47, 0.07],
    height: 0.30,
    foot: 0.0,
    crown: 0.0,
    profile: Profile::Domed,
};

/// The ledge `vee`: a triangle of rock with its point toward `q = 0` and its base along
/// `q = 1`, water strips along both sides, and a small stone at the point.
pub(super) fn vee(
    site: &Site,
    features: &[Feature],
    bounds: Box3,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    if features.contains(&Feature::Water) {
        for outline in [
            &[[0.0, 1.0], [0.05, 1.0], [0.52, 0.05], [0.5, 0.0]][..],
            &[[1.0, 0.75], [1.0, 0.67], [0.53, 0.02], [0.5, 0.03]][..],
        ] {
            let mut child = Model::new();
            child.add(prism(bounds, outline, 0.0, 0.04), swatch::WATER, Look::Flat);
            m.try_add(budget, child);
        }
        m.ground(GroundKind::Water, |c| c == swatch::WATER.0);
    }
    let mut rng = site.rng("ledge-vee-surface");
    let surf = surface(bounds, VEE_POINTS, VEE_TRIS, 2, &[], &mut rng);
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
    stone(site, bounds, &VEE_STONE, "ledge-vee-stone", base, budget, m);
}

/// The sea wall layout's water outline, chosen by eye: wide water over the west of the box.
pub(super) const SEA_WATER_OUTLINE: &[[f32; 2]] = &[
    [0.0, 1.0],
    [0.40, 0.64],
    [0.23, 0.36],
    [0.46, 0.07],
    [0.0, 0.07],
];

/// The sea wall's south leg outline: along `q = 0` to `p = 0.55`, its top edge at
/// `q = 0.07`.
pub(super) const SEA_WALL_SOUTH: &[[f32; 2]] =
    &[[0.0, 0.0], [0.55, 0.0], [0.55, 0.07], [0.0, 0.07]];

/// The sea wall's east leg outline: along `p = 0.50..0.55` from `q = 0.07` to `q = 0.55`.
pub(super) const SEA_WALL_EAST: &[[f32; 2]] =
    &[[0.50, 0.07], [0.55, 0.07], [0.55, 0.55], [0.50, 0.55]];

/// The spur abutment's outline: `p` 0.38..0.44, `q` 0.0..0.35.
pub(super) const ABUTMENT_OUTLINE: &[[f32; 2]] =
    &[[0.38, 0.0], [0.44, 0.0], [0.44, 0.35], [0.38, 0.35]];

/// The sea wall rock surface's points, chosen by eye: a ground boundary behind the wall
/// legs and inside the east and north sides, an apex at full height and slope points at
/// 0.6 and 0.7.
pub(super) const SEA_WALL_POINTS: &[[f32; 3]] = &[
    [0.55, 0.07, 0.0],
    [1.0, 0.07, 0.0],
    [1.0, 0.62, 0.0],
    [0.78, 0.92, 0.0],
    [0.45, 0.95, 0.0],
    [0.30, 0.55, 0.0],
    [0.62, 0.45, 1.0],
    [0.8, 0.3, 0.6],
    [0.55, 0.7, 0.7],
];

/// The sea wall rock triangulation over [`SEA_WALL_POINTS`].
pub(super) const SEA_WALL_TRIS: &[[usize; 3]] = &[
    [0, 1, 7],
    [1, 2, 7],
    [2, 3, 8],
    [2, 8, 7],
    [3, 4, 8],
    [4, 5, 8],
    [5, 0, 6],
    [5, 6, 8],
    [0, 6, 7],
    [6, 8, 7],
];

/// The ledge `sea_wall`: wide water over the west, an L-shaped masonry wall at full height
/// (a leg along `q = 0` to `p = 0.55`, a leg along `p = 0.50..0.55` to `q = 0.55`, each
/// with a lighter coping band) and broken rock filling the east behind it.
pub(super) fn sea_wall(
    site: &Site,
    features: &[Feature],
    bounds: Box3,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    if features.contains(&Feature::Water) {
        let mut child = Model::new();
        child.add(
            prism(bounds, SEA_WATER_OUTLINE, 0.0, 0.04),
            swatch::WATER,
            Look::Flat,
        );
        m.try_add(budget, child);
        m.ground(GroundKind::Water, |c| c == swatch::WATER.0);
    }
    let mut rng = site.rng("ledge-sea-wall-surface");
    let surf = surface(bounds, SEA_WALL_POINTS, SEA_WALL_TRIS, 1, &[], &mut rng);
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
    masonry(
        site,
        bounds,
        "ledge-sea-wall-south",
        SEA_WALL_SOUTH,
        [0.0, 0.93],
        budget,
        m,
    );
    coping(bounds, SEA_WALL_SOUTH, 0.93, 1.0, budget, m);
    masonry(
        site,
        bounds,
        "ledge-sea-wall-east",
        SEA_WALL_EAST,
        [0.0, 0.93],
        budget,
        m,
    );
    coping(bounds, SEA_WALL_EAST, 0.93, 1.0, budget, m);
}

/// The wedge `spur` surface's points, chosen by eye: a ground boundary, a corner at 0.9,
/// an apex at full height and spur points at 0.72 and 0.35 rising along the spur.
pub(super) const SPUR_POINTS: &[[f32; 3]] = &[
    [0.55, 1.0, 0.9],
    [1.0, 0.0, 0.0],
    [0.3, 0.0, 0.0],
    [0.3, 0.36, 0.0],
    [0.0, 0.5, 0.0],
    [0.52, 0.90, 1.0],
    [0.48, 0.62, 0.72],
    [0.38, 0.30, 0.35],
];

/// The wedge `spur` triangulation over [`SPUR_POINTS`].
pub(super) const SPUR_TRIS: &[[usize; 3]] = &[
    [0, 1, 6],
    [1, 2, 6],
    [2, 3, 7],
    [3, 6, 7],
    [2, 7, 6],
    [3, 4, 6],
    [4, 0, 5],
    [0, 6, 5],
    [4, 5, 6],
];

/// The wedge `spur`: a rock spur rising along its length from the ground at its
/// south-west foot to full height at its north end, with a masonry abutment block (top
/// 0.45 share, lighter coping) at `p` 0.38..0.44, `q` 0.0..0.35.
pub(super) fn spur(site: &Site, bounds: Box3, base: Colour, budget: &mut Budget, m: &mut Model) {
    let mut rng = site.rng("wedge-spur-surface");
    let surf = surface(bounds, SPUR_POINTS, SPUR_TRIS, 1, &[], &mut rng);
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
    masonry(
        site,
        bounds,
        "wedge-spur-abutment",
        ABUTMENT_OUTLINE,
        [0.0, 0.38],
        budget,
        m,
    );
    coping(bounds, ABUTMENT_OUTLINE, 0.38, 0.45, budget, m);
}

/// The ledge `slope` surface's points, chosen by eye: boundary heights 0.58 and 0.55 on
/// the west side falling to 0 east and south, an apex at full height and slope points at
/// 0.45 and 0.65.
pub(super) const SLOPE_POINTS: &[[f32; 3]] = &[
    [0.0, 1.0, 0.58],
    [1.0, 1.0, 0.0],
    [0.75, 0.0, 0.0],
    [0.0, 0.312, 0.55],
    [0.45, 0.562, 1.0],
    [0.55, 0.187, 0.45],
    [0.25, 0.688, 0.65],
];

/// The ledge `slope` triangulation over [`SLOPE_POINTS`].
pub(super) const SLOPE_TRIS: &[[usize; 3]] = &[
    [0, 1, 4],
    [1, 2, 4],
    [2, 3, 5],
    [3, 4, 5],
    [2, 5, 4],
    [3, 0, 6],
    [0, 4, 6],
    [3, 6, 4],
];

/// The ledge `slope`: a broad low mound rock slope, full height at its apex point and
/// falling to the ground at its east and south edges.
pub(super) fn slope(site: &Site, bounds: Box3, base: Colour, budget: &mut Budget, m: &mut Model) {
    let mut rng = site.rng("ledge-slope-surface");
    let surf = surface(bounds, SLOPE_POINTS, SLOPE_TRIS, 1, &[], &mut rng);
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
}

/// The wedge `fin` surface's points, chosen by eye: a ground hexagon with a spine rising
/// from 0.22 to full height at the `q = 1` end.
pub(super) const FIN_POINTS: &[[f32; 3]] = &[
    [0.0, 1.0, 0.0],
    [0.5, 1.0, 0.0],
    [1.0, 1.0, 0.0],
    [0.75, 0.5, 0.0],
    [0.5, 0.0, 0.0],
    [0.25, 0.5, 0.0],
    [0.52, 0.92, 1.0],
    [0.5, 0.55, 0.55],
    [0.48, 0.25, 0.22],
];

/// The wedge `fin` triangulation over [`FIN_POINTS`].
pub(super) const FIN_TRIS: &[[usize; 3]] = &[
    [0, 1, 7],
    [1, 2, 6],
    [2, 7, 6],
    [1, 6, 7],
    [2, 3, 7],
    [3, 4, 7],
    [4, 5, 8],
    [5, 7, 8],
    [4, 8, 7],
    [5, 0, 7],
];

/// The wedge `fin`: a fin rising from the ground at its `q = 0` point to full height at
/// its `q = 1` end, over a hexagonal footprint.
pub(super) fn fin(site: &Site, bounds: Box3, base: Colour, budget: &mut Budget, m: &mut Model) {
    let mut rng = site.rng("wedge-fin-surface");
    let surf = surface(bounds, FIN_POINTS, FIN_TRIS, 1, &[], &mut rng);
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
}

/// The wedge `pair` layout's large mass points, chosen by eye: a triangle with its
/// `p = 1` edge at full height, an apex point at full height inside it and a slope point
/// at 0.55.
pub(super) const PAIR_MAIN_POINTS: &[[f32; 3]] = &[
    [0.28, 0.0, 0.0],
    [1.0, 0.0, 1.0],
    [1.0, 0.82, 1.0],
    [0.97, 0.42, 1.0],
    [0.62, 0.35, 0.55],
];

/// The wedge `pair` large mass triangulation over [`PAIR_MAIN_POINTS`].
pub(super) const PAIR_MAIN_TRIS: &[[usize; 3]] =
    &[[0, 1, 4], [1, 2, 3], [2, 4, 3], [1, 3, 4], [2, 0, 4]];

/// The wedge `pair` layout's small mass points, chosen by eye: a small triangle apart
/// from the large mass, its top points at 0.25.
pub(super) const PAIR_SMALL_POINTS: &[[f32; 3]] = &[
    [0.0, 0.8, 0.0],
    [0.25, 1.0, 0.25],
    [0.25, 0.6, 0.25],
    [0.24, 0.8, 0.25],
];

/// The wedge `pair` small mass triangulation over [`PAIR_SMALL_POINTS`].
pub(super) const PAIR_SMALL_TRIS: &[[usize; 3]] = &[[0, 1, 3], [1, 2, 3], [2, 0, 3]];

/// The wedge `pair`: a large sloping mass full height along its `p = 1` edge, and a small
/// mass apart from it at the north-west, its top points at 0.25.
pub(super) fn pair(site: &Site, bounds: Box3, base: Colour, budget: &mut Budget, m: &mut Model) {
    let mut rng = site.rng("wedge-pair-main");
    let surf = surface(bounds, PAIR_MAIN_POINTS, PAIR_MAIN_TRIS, 1, &[], &mut rng);
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
    let mut rng = site.rng("wedge-pair-small");
    let surf = surface(bounds, PAIR_SMALL_POINTS, PAIR_SMALL_TRIS, 1, &[], &mut rng);
    let mut child = Model::new();
    child.add_painted(surf.clone(), tones(&surf, base, &mut rng), Look::Flat);
    m.try_add(budget, child);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipes::crag::Crag;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    #[test]
    fn ledge_fills_its_box_within_its_budget() {
        let cases = [recipe_case(
            "ledge",
            r#"{ kind = "ledge", stone = "grey", features = ["water"] }"#,
        )];
        check_recipe::<Crag>(
            &cases,
            &[(10, 5)],
            CheckOpts {
                fit: Crag::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn wedge_fills_its_box_within_its_budget() {
        let cases = [recipe_case(
            "wedge",
            r#"{ kind = "wedge", stone = "grey" }"#,
        )];
        check_recipe::<Crag>(
            &cases,
            &[(5, 1)],
            CheckOpts {
                fit: Crag::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The plateau is authored to the box's size, so the fit does not move it.
    #[test]
    fn the_plateau_fills_its_box_without_stretching() {
        let size = [512.0, 24.0, 512.0];
        let site = Site {
            size,
            seed: 0x04AD,
            budget: 200,
        };
        let row: toml::Value = toml::from_str::<toml::Table>(
            r#"p = { kind = "wedge", layout = "plateau", stone = "grey", features = ["turf"] }"#,
        )
        .expect("toml")["p"]
            .clone();
        let params = row.try_into().expect("crag params");
        let mut m = Model::new();
        Crag::build(&params, &site, &mut m);
        let fitted = m.clone().finish_with(size, Crag::FIT);
        let exact = m.finish_with(size, FitMode::Exact);
        assert_eq!(fitted.triangles.len(), exact.triangles.len());
        for ((a, _), (b, _)) in fitted.triangles.iter().zip(&exact.triangles) {
            for (p, q) in a.iter().zip(b) {
                for axis in 0..3 {
                    assert!((p[axis] - q[axis]).abs() < 1e-3, "{p:?} moved to {q:?}");
                }
            }
        }
    }

    #[test]
    fn every_wedge_corner_lies_inside_its_triangle() {
        assert!(WEDGE_POINTS.len() > 2);
        let plan = |i: usize| {
            let p = WEDGE_POINTS[i];
            [p[0], p[1]]
        };
        let (a, b, c) = (plan(0), plan(1), plan(2));
        let inside = |[p, q]: [f32; 2]| {
            let cross = |[ex, ey]: [f32; 2], [sx, sy]: [f32; 2]| {
                (ex - sx) * (q - sy) - (ey - sy) * (p - sx)
            };
            cross(b, a) >= -1e-6 && cross(c, b) >= -1e-6 && cross(a, c) >= -1e-6
        };
        let unit = Box3::try_new([0.0; 3], [1.0; 3]).expect("a box");
        let piece = surface(
            unit,
            WEDGE_POINTS,
            WEDGE_TRIS,
            2,
            &[],
            &mut Rng::new(0, "wedge-surface"),
        );
        for [x, _, z] in &piece.verts {
            let point = [1.0 - x, *z];
            assert!(inside(point), "corner {point:?} is outside");
        }
    }

    #[test]
    fn bank_rows_fill_their_boxes_within_their_budgets() {
        let cases = [
            recipe_case(
                "turf-end-0x030c",
                r#"{ kind = "wedge", layout = "turf_end", stone = "grey", features = ["turf"] }"#,
            ),
            recipe_case(
                "turf-end-0x030d",
                r#"{ kind = "wedge", layout = "turf_end", stone = "grey", features = ["turf"] }"#,
            ),
            recipe_case(
                "turf-bank-0x030e",
                r#"{ kind = "wedge", layout = "turf_bank", stone = "grey", features = ["turf"] }"#,
            ),
            recipe_case(
                "turf-bank-0x030f",
                r#"{ kind = "wedge", layout = "turf_bank", stone = "grey", features = ["turf"] }"#,
            ),
            recipe_case(
                "ridge-wall-0x0310",
                r#"{ kind = "ridge", layout = "wall", stone = "grey", features = ["turf"] }"#,
            ),
            recipe_case(
                "ridge-wall-0x0311",
                r#"{ kind = "ridge", layout = "wall", stone = "grey", features = ["turf"] }"#,
            ),
            recipe_case(
                "ridge-strip-0x0314",
                r#"{ kind = "ridge", layout = "strip", stone = "grey", features = ["strip"] }"#,
            ),
            recipe_case(
                "ridge-strip-0x0315",
                r#"{ kind = "ridge", layout = "strip", stone = "grey", features = ["strip"] }"#,
            ),
            recipe_case(
                "ridge-spine-0x0369",
                r#"{ kind = "ridge", layout = "spine", stone = "brown" }"#,
            ),
            recipe_case(
                "vee-0x02a6",
                r#"{ kind = "ledge", layout = "vee", stone = "grey", features = ["water"] }"#,
            ),
            recipe_case(
                "sea-wall-0x034e",
                r#"{ kind = "ledge", layout = "sea_wall", stone = "grey", features = ["water"] }"#,
            ),
            recipe_case(
                "spur-0x0350",
                r#"{ kind = "wedge", layout = "spur", stone = "grey" }"#,
            ),
            recipe_case(
                "slope-0x0450",
                r#"{ kind = "ledge", layout = "slope", stone = "grey" }"#,
            ),
            recipe_case(
                "slope-0x0451",
                r#"{ kind = "ledge", layout = "slope", stone = "grey" }"#,
            ),
            recipe_case(
                "fin-0x0646",
                r#"{ kind = "wedge", layout = "fin", stone = "grey" }"#,
            ),
            recipe_case(
                "pair-0x0647",
                r#"{ kind = "wedge", layout = "pair", stone = "grey" }"#,
            ),
        ];
        check_recipe::<Crag>(
            &cases,
            &[(16, 0)],
            CheckOpts {
                fit: Crag::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_sea_walls_legs_reach_full_height() {
        let size = [16.0, 4.0, 16.0];
        let site = Site {
            size,
            seed: 0,
            budget: 2000,
        };
        let mut m = Model::new();
        Crag::build(
            &super::super::Params {
                kind: super::super::Kind::Ledge,
                layout: Some(super::super::Layout::SeaWall),
                stone: super::super::Stone::Grey,
                features: vec![Feature::Water],
            },
            &site,
            &mut m,
        );
        let mesh = m.finish_with(size, Crag::FIT);
        let plan = |[x, y, z]: [f32; 3]| (1.0 - (x + 8.0) / 16.0, (z + 8.0) / 16.0, y);
        let full: Vec<(f32, f32)> = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| corners.iter())
            .map(|&c| plan(c))
            .filter(|&(_, _, y)| y > 3.999)
            .map(|(p, q, _)| (p, q))
            .collect();
        assert!(
            full.iter().any(|&(p, q)| p <= 0.55 && q <= 0.07),
            "south leg never reaches full height: {full:?}"
        );
        assert!(
            full.iter()
                .any(|&(p, q)| (0.50..=0.55).contains(&p) && (0.07..=0.55).contains(&q)),
            "east leg never reaches full height: {full:?}"
        );
    }

    #[test]
    fn the_wedge_surface_reaches_full_height_at_b() {
        let unit = Box3::try_new([0.0; 3], [1.0; 3]).expect("a box");
        let solid = surface(
            unit,
            WEDGE_POINTS,
            WEDGE_TRIS,
            2,
            &[],
            &mut Rng::new(0, "wedge-surface"),
        );
        assert!(
            solid
                .verts
                .iter()
                .any(|&[x, y, z]| x == 0.0 && z == 0.0 && (y - 1.0).abs() < 1e-6),
            "no corner at B ([1, 0] plan) at full height"
        );
    }
}
