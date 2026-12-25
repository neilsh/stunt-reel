//! A painted carved totem pole in three stacked figures: a thunderbird with wide painted
//! wings on top, a bear head in the middle and a crouching person at the bottom. Our own
//! design, built in the final box orientation with faces toward `+z`; the pole's centre is
//! at `x = 0.5`, `z = 0.40` in box shares.

use super::Scheme;
use crate::prelude::*;
use crate::solid::{SideShading, taper_box};

/// The pole's centre across the box.
const CENTRE_X: f32 = 0.5;
/// The pole's centre through the box.
const CENTRE_Z: f32 = 0.40;

/// One totem colour scheme.
#[derive(Clone, Copy)]
struct SchemeColours {
    /// The cedar wood.
    cedar: Colour,
    /// The paler cedar of the person's arms, hands and knees.
    cedar_light: Colour,
    /// The dark cedar.
    dark_cedar: Colour,
    /// The accent paint.
    teal: Colour,
    /// The bear head and wing backing.
    head: Colour,
    /// The thunderbird head, body and wing white.
    body_white: Colour,
    /// The red feather paint.
    feather: Colour,
    /// The beak gold paint.
    beak: Colour,
}

/// The flat front face's `z` share of a hexagonal ring point.
const HEX_FRONT: f32 = 0.866_025_4;

/// One hexagonal ring of half widths `hx`/`hz` at height `y`, about (`cx`, `cz`), its flat
/// front face at `cz + hz`.
fn hex_ring_c(bounds: Box3, cx: f32, cz: f32, y: f32, hx: f32, hz: f32) -> Vec<[f32; 3]> {
    let corners = [
        [1.0, 0.0],
        [0.5, HEX_FRONT],
        [-0.5, HEX_FRONT],
        [-1.0, 0.0],
        [-0.5, -HEX_FRONT],
        [0.5, -HEX_FRONT],
    ];
    corners
        .iter()
        .map(|&[nx, nz]| bounds.point_at([cx + hx * nx, y, cz + hz / HEX_FRONT * nz]))
        .collect()
}

/// Adds the closed hexagonal frustum about (`cx`, `cz`) from `y0` to `y1`.
#[expect(
    clippy::too_many_arguments,
    reason = "one argument per frustum property each call site sets"
)]
fn add_frustum_hex(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    cx: f32,
    cz: f32,
    y0: f32,
    y1: f32,
    bottom: [f32; 2],
    top: [f32; 2],
    colour: Colour,
) {
    let [hx0, hz0] = bottom;
    let [hx1, hz1] = top;
    let rings = [
        hex_ring_c(bounds, cx, cz, y0, hx0, hz0),
        hex_ring_c(bounds, cx, cz, y1, hx1, hz1),
    ];
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
}

/// Adds a tapered box from the share corners `lo` to `hi`, its top pulled in by `insets`.
fn add_taper(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    lo: [f32; 3],
    hi: [f32; 3],
    insets: [f32; 4],
    colour: Colour,
) {
    let Ok(b) = Box3::try_new(bounds.point_at(lo), bounds.point_at(hi)) else {
        return;
    };
    m.try_add_solid(
        budget,
        taper_box(insets, true).fit_box(b),
        colour,
        Look::Flat,
    );
}

/// Adds the closed plate of `outline` spanning `span` along `axis`.
fn add_plate(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    axis: Axis,
    outline: &[[f32; 2]],
    span: [f32; 2],
    colour: Colour,
) {
    if let Some(solid) = Solid::plate(bounds, axis, outline, span) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
}

/// Adds a closed axis-aligned box from the share corners `lo` to `hi`.
fn add_box_share(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) {
    let Ok(b) = Box3::try_new(bounds.point_at(lo), bounds.point_at(hi)) else {
        return;
    };
    if !b.has_volume() {
        return;
    }
    m.try_add_solid(budget, Solid::box_(b), colour, Look::Flat);
}

/// `outline` mirrored in `x`, its order reversed so it keeps its winding.
fn mirrored(outline: &[[f32; 2]]) -> Vec<[f32; 2]> {
    outline.iter().rev().map(|&[x, y]| [1.0 - x, y]).collect()
}

/// A hexagon outline centred at `centre` with `half` half sizes.
fn hex_outline(centre: [f32; 2], half: [f32; 2]) -> [[f32; 2]; 6] {
    let [cx, cy] = centre;
    let [hx, hy] = half;
    [
        [cx - hx, cy],
        [cx - hx * 0.5, cy - hy],
        [cx + hx * 0.5, cy - hy],
        [cx + hx, cy],
        [cx + hx * 0.5, cy + hy],
        [cx - hx * 0.5, cy + hy],
    ]
}

/// Adds a hexagon plate facing `+z` over `z`.
fn add_hex(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    centre: [f32; 2],
    half: [f32; 2],
    z: [f32; 2],
    colour: Colour,
) {
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &hex_outline(centre, half),
        z,
        colour,
    );
}

/// Adds a diamond plate facing `+z`, centred at `centre` with `half` half sizes over `z`.
fn add_diamond(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    centre: [f32; 2],
    half: [f32; 2],
    z: [f32; 2],
    colour: Colour,
) {
    let [cx, cy] = centre;
    let [hw, hh] = half;
    let outline = [[cx, cy + hh], [cx + hw, cy], [cx, cy - hh], [cx - hw, cy]];
    add_plate(bounds, budget, m, Axis::Z, &outline, z, colour);
}

/// Adds a rectangular plate facing `+z` spanning `x` by `y` over `z`.
fn add_rect_z(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    x: [f32; 2],
    y: [f32; 2],
    z: [f32; 2],
    colour: Colour,
) {
    let outline = [[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]];
    add_plate(bounds, budget, m, Axis::Z, &outline, z, colour);
}

/// The thunderbird wing's outline, the left one.
const WING: [[f32; 2]; 8] = [
    [0.41, 0.655],
    [0.14, 0.650],
    [0.06, 0.695],
    [0.015, 0.750],
    [0.00, 0.800],
    [0.07, 0.785],
    [0.20, 0.775],
    [0.41, 0.780],
];
/// The white inner plate of a wing, shrunk inside the black, the left one.
const WING_WHITE: [[f32; 2]; 7] = [
    [0.40, 0.665],
    [0.15, 0.662],
    [0.075, 0.702],
    [0.035, 0.748],
    [0.022, 0.782],
    [0.08, 0.772],
    [0.40, 0.766],
];
/// The short lower wing's outline, the left one.
const LOWER_WING: [[f32; 2]; 7] = [
    [0.40, 0.385],
    [0.40, 0.500],
    [0.33, 0.495],
    [0.25, 0.470],
    [0.23, 0.425],
    [0.29, 0.430],
    [0.36, 0.400],
];
/// The crowned style's small pale wing near the top, the left one.
const CROWN_WING: [[f32; 2]; 6] = [
    [0.41, 0.86],
    [0.30, 0.87],
    [0.20, 0.93],
    [0.24, 0.885],
    [0.30, 0.84],
    [0.41, 0.83],
];

/// Adds the thunderbird's hooked beak: diamond sections that narrow and drop from the face to
/// a tip at the front of the box.
fn add_beak(bounds: Box3, budget: &mut Budget, m: &mut Model, cols: &SchemeColours) {
    // Each section is its half width and its top, side and bottom heights at one depth.
    let rings: Vec<Vec<[f32; 3]>> = [
        (0.042f32, 0.915, 0.868, 0.830, 0.68f32),
        (0.032, 0.898, 0.858, 0.828, 0.89),
        (0.018, 0.868, 0.830, 0.812, 0.98),
        (0.004, 0.812, 0.800, 0.788, 1.00),
    ]
    .iter()
    .map(|&(half, top, side, bottom, z)| {
        [
            [CENTRE_X, top],
            [CENTRE_X - half, side],
            [CENTRE_X, bottom],
            [CENTRE_X + half, side],
        ]
        .iter()
        .map(|&[x, y]| bounds.point_at([x, y, z]))
        .collect()
    })
    .collect();
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        m.try_add_solid(budget, solid, cols.beak, Look::Flat);
    }
}

/// Paints one upper wing on both faces: the white inner plate, then red feather bars, teal
/// ovals with black dots and a teal-and-black tip fan, each layer proud of the one under it.
fn add_wing_paint(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    cols: &SchemeColours,
    left: bool,
) {
    let mx = |x: f32| if left { x } else { 1.0 - x };
    let white: Vec<[f32; 2]> = if left {
        WING_WHITE.to_vec()
    } else {
        mirrored(&WING_WHITE)
    };
    // Front white faces +z at 0.47, back white faces -z at 0.31.
    for (white_z, detail_z, dot_z) in [
        ([0.44, 0.47], [0.465, 0.495], [0.49, 0.517]),
        ([0.31, 0.34], [0.285, 0.315], [0.258, 0.290]),
    ] {
        add_plate(bounds, budget, m, Axis::Z, &white, white_z, cols.body_white);
        // Five long feather bars, narrow triangles with a pointed bottom.
        for cx in [0.375f32, 0.325, 0.275, 0.225, 0.175] {
            let c = mx(cx);
            let bar = [[c - 0.016, 0.728], [c + 0.016, 0.728], [c, 0.668]];
            add_plate(bounds, budget, m, Axis::Z, &bar, detail_z, cols.feather);
        }
        // Three leading-edge ovals, each with a black dot proud of it.
        for cx in [0.36f32, 0.27, 0.18] {
            let c = mx(cx);
            let oval = [[c - 0.030, 0.759], [c + 0.030, 0.759], [c, 0.737]];
            add_plate(bounds, budget, m, Axis::Z, &oval, detail_z, cols.teal);
            let dot = [[c - 0.010, 0.753], [c + 0.010, 0.753], [c, 0.743]];
            add_plate(bounds, budget, m, Axis::Z, &dot, dot_z, swatch::BLACK);
        }
        // Three tip slivers spreading from about (0.14, 0.70) toward the upturned tip.
        let slivers: [[[f32; 2]; 3]; 3] = [
            [[0.140, 0.700], [0.100, 0.735], [0.045, 0.755]],
            [[0.145, 0.710], [0.110, 0.745], [0.060, 0.775]],
            [[0.150, 0.720], [0.130, 0.755], [0.090, 0.780]],
        ];
        for (i, sliver) in slivers.iter().enumerate() {
            let placed: Vec<[f32; 2]> = if left {
                sliver.to_vec()
            } else {
                mirrored(sliver)
            };
            let colour = if i % 2 == 0 { cols.teal } else { swatch::BLACK };
            add_plate(bounds, budget, m, Axis::Z, &placed, detail_z, colour);
        }
    }
}

/// Builds the totem into `m` in `scheme`'s colours.
pub(super) fn build(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    scheme: Scheme,
    style: super::Style,
) {
    let cols = match scheme {
        Scheme::Tan => SchemeColours {
            cedar: Colour::rgb(0xb4, 0x84, 0x70),
            cedar_light: Colour::rgb(0xcd, 0x96, 0x73),
            dark_cedar: swatch::DARK_WOOD,
            teal: swatch::BLUE,
            head: swatch::BLACK,
            body_white: swatch::WHITE,
            feather: swatch::RED,
            beak: swatch::GOLD,
        },
        Scheme::Sage => SchemeColours {
            cedar: Colour::rgb(150, 160, 180),
            cedar_light: Colour::rgb(230, 235, 240),
            dark_cedar: Colour::rgb(81, 85, 102),
            teal: swatch::RED,
            head: Colour::rgb(58, 120, 62),
            body_white: Colour::rgb(230, 235, 240),
            feather: Colour::rgb(72, 150, 70),
            beak: swatch::GOLD,
        },
        Scheme::Moss => SchemeColours {
            cedar: Colour::rgb(72, 110, 70),
            cedar_light: Colour::rgb(110, 140, 90),
            dark_cedar: Colour::rgb(60, 72, 48),
            teal: swatch::GOLD,
            head: Colour::rgb(119, 100, 92),
            body_white: Colour::rgb(190, 200, 170),
            feather: Colour::rgb(150, 60, 60),
            beak: swatch::YELLOW,
        },
        Scheme::Crimson => SchemeColours {
            cedar: Colour::rgb(170, 60, 70),
            cedar_light: Colour::rgb(200, 90, 90),
            dark_cedar: Colour::rgb(110, 40, 45),
            teal: swatch::GOLD,
            head: Colour::rgb(130, 95, 70),
            body_white: Colour::rgb(230, 200, 160),
            feather: Colour::rgb(60, 110, 180),
            beak: swatch::YELLOW,
        },
    };
    let crowned = match style {
        super::Style::Paired => false,
        super::Style::Crowned => true,
        _ => return,
    };
    // First pieces, spanning the box: plinth, wings, pole core, head, crest, beak.
    // P1. Plinth: tapered frustum reaching z = 0 at its back.
    add_taper(
        bounds,
        budget,
        m,
        [0.35, 0.0, 0.0],
        [0.65, 0.04, 0.80],
        [0.067, 0.067, 0.075, 0.075],
        cols.dark_cedar,
    );
    // P2. Both black wings along z.
    add_plate(bounds, budget, m, Axis::Z, &WING, [0.34, 0.44], cols.head);
    let right_wing = mirrored(&WING);
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &right_wing,
        [0.34, 0.44],
        cols.head,
    );
    // P3. Pole core.
    add_box_share(
        bounds,
        budget,
        m,
        [0.40, 0.03, 0.16],
        [0.60, 0.62, 0.64],
        cols.cedar,
    );
    // P4. Thunderbird head: chamfered frusta, white, front z = 0.70.
    add_frustum_hex(
        bounds,
        budget,
        m,
        CENTRE_X,
        CENTRE_Z,
        0.78,
        0.91,
        [0.095, 0.30],
        [0.110, 0.30],
        cols.body_white,
    );
    add_taper(
        bounds,
        budget,
        m,
        [0.39, 0.91, 0.10],
        [0.61, 0.95, 0.70],
        [0.114, 0.114, 0.0, 0.0],
        cols.body_white,
    );
    // P5. Crest and ear tufts with smaller red triangles proud on the front.
    add_taper(
        bounds,
        budget,
        m,
        [0.415, 0.945, 0.096],
        [0.585, 0.975, 0.73],
        [0.088, 0.088, 0.0, 0.0],
        swatch::BLACK,
    );
    for tuft in [
        [[0.39, 0.96], [0.46, 0.96], [0.425, 1.00]],
        [[0.54, 0.96], [0.61, 0.96], [0.575, 1.00]],
    ] {
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &tuft,
            [0.30, 0.52],
            swatch::BLACK,
        );
    }
    for inner in [
        [[0.405, 0.965], [0.445, 0.965], [0.425, 0.990]],
        [[0.555, 0.965], [0.595, 0.965], [0.575, 0.990]],
    ] {
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &inner,
            [0.50, 0.55],
            cols.feather,
        );
    }
    // P6. Beak.
    add_beak(bounds, budget, m, &cols);

    // Thunderbird face on the head front (z = 0.70).
    let patch = [[0.408, 0.915], [0.420, 0.858], [0.478, 0.892]];
    add_plate(bounds, budget, m, Axis::Z, &patch, [0.68, 0.725], cols.teal);
    let patch_r = mirrored(&patch);
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &patch_r,
        [0.68, 0.725],
        cols.teal,
    );
    for cx in [0.437f32, 0.563] {
        add_diamond(
            bounds,
            budget,
            m,
            [cx, 0.887],
            [0.022, 0.015],
            [0.72, 0.750],
            swatch::WHITE,
        );
        let pupil = [[cx - 0.010, 0.894], [cx + 0.010, 0.894], [cx, 0.880]];
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &pupil,
            [0.745, 0.772],
            swatch::BLACK,
        );
    }
    // Black brow band dipping to a shallow V at the middle.
    let brow = [
        [0.40, 0.945],
        [0.50, 0.928],
        [0.60, 0.945],
        [0.60, 0.925],
        [0.40, 0.925],
    ];
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &brow,
        [0.68, 0.715],
        swatch::BLACK,
    );
    // Open mouth under the beak, with red lip strips proud of it.
    add_rect_z(
        bounds,
        budget,
        m,
        [0.425, 0.575],
        [0.790, 0.832],
        [0.68, 0.730],
        swatch::BLACK,
    );
    for cy in [0.828f32, 0.796] {
        add_hex(
            bounds,
            budget,
            m,
            [0.5, cy],
            [0.082, 0.007],
            [0.725, 0.755],
            cols.feather,
        );
    }

    // Thunderbird body, white, front z = 0.66, and its small chest face.
    add_frustum_hex(
        bounds,
        budget,
        m,
        CENTRE_X,
        CENTRE_Z,
        0.61,
        0.79,
        [0.075, 0.26],
        [0.095, 0.26],
        cols.body_white,
    );
    for cx in [0.46f32, 0.54] {
        add_diamond(
            bounds,
            budget,
            m,
            [cx, 0.735],
            [0.016, 0.011],
            [0.64, 0.685],
            swatch::BLACK,
        );
        let centre = [[cx - 0.008, 0.741], [cx + 0.008, 0.741], [cx, 0.729]];
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &centre,
            [0.68, 0.705],
            swatch::WHITE,
        );
    }
    add_rect_z(
        bounds,
        budget,
        m,
        [0.45, 0.55],
        [0.675, 0.695],
        [0.64, 0.685],
        cols.feather,
    );
    // A black U-shaped outline below the mouth, one plate.
    let u_outline = [
        [0.452, 0.675],
        [0.452, 0.635],
        [0.548, 0.635],
        [0.548, 0.675],
        [0.538, 0.675],
        [0.538, 0.645],
        [0.462, 0.645],
        [0.462, 0.675],
    ];
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &u_outline,
        [0.665, 0.695],
        swatch::BLACK,
    );
    // Folded-feather columns: alternating black and white scalloped bars, pointed at the
    // bottom.
    for (x0, x1) in [(0.43f32, 0.49f32), (0.51, 0.57)] {
        for (y0, y1, colour) in [
            (0.615f32, 0.630f32, swatch::BLACK),
            (0.632, 0.647, swatch::WHITE),
            (0.649, 0.665, swatch::BLACK),
        ] {
            let bar = [[x0, y1], [x1, y1], [f32::midpoint(x0, x1), y0]];
            add_plate(bounds, budget, m, Axis::Z, &bar, [0.645, 0.680], colour);
        }
    }

    // Legs: yellow tapered posts down to white three-toed claw feet on the bear head.
    for cx in [0.46f32, 0.54] {
        add_taper(
            bounds,
            budget,
            m,
            [cx - 0.018, 0.560, 0.45],
            [cx + 0.018, 0.625, 0.75],
            [0.14, 0.14, 0.0, 0.0],
            cols.beak,
        );
        let claw = [
            [cx - 0.030, 0.570],
            [cx + 0.030, 0.570],
            [cx + 0.018, 0.535],
            [cx + 0.003, 0.552],
            [cx - 0.006, 0.535],
            [cx - 0.018, 0.552],
            [cx - 0.026, 0.550],
        ];
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &claw,
            [0.62, 0.86],
            swatch::WHITE,
        );
    }

    // Wing paint on both faces of both wings.
    add_wing_paint(bounds, budget, m, &cols, true);
    add_wing_paint(bounds, budget, m, &cols, false);

    // Bear head: black chamfered frusta, front z = 0.74, with ears.
    add_frustum_hex(
        bounds,
        budget,
        m,
        CENTRE_X,
        CENTRE_Z,
        0.36,
        0.40,
        [0.105, 0.34],
        [0.125, 0.34],
        cols.head,
    );
    add_box_share(
        bounds,
        budget,
        m,
        [0.375, 0.40, 0.06],
        [0.625, 0.52, 0.74],
        cols.head,
    );
    add_taper(
        bounds,
        budget,
        m,
        [0.375, 0.52, 0.06],
        [0.625, 0.545, 0.74],
        [0.08, 0.08, 0.0, 0.0],
        cols.head,
    );
    for (x0, x1) in [(0.375f32, 0.430f32), (0.570, 0.625)] {
        add_box_share(
            bounds,
            budget,
            m,
            [x0, 0.520, 0.36],
            [x1, 0.585, 0.52],
            cols.head,
        );
    }
    for inner in [
        [[0.390, 0.535], [0.415, 0.535], [0.403, 0.565]],
        [[0.585, 0.535], [0.610, 0.535], [0.597, 0.565]],
    ] {
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &inner,
            [0.50, 0.55],
            cols.feather,
        );
    }
    // Bear face on the front (z = 0.74).
    let bear_patch = [[0.405, 0.515], [0.420, 0.460], [0.485, 0.495]];
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &bear_patch,
        [0.72, 0.765],
        cols.teal,
    );
    let bear_patch_r = mirrored(&bear_patch);
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &bear_patch_r,
        [0.72, 0.765],
        cols.teal,
    );
    for cx in [0.44f32, 0.56] {
        add_diamond(
            bounds,
            budget,
            m,
            [cx, 0.487],
            [0.020, 0.014],
            [0.76, 0.795],
            swatch::WHITE,
        );
        let pupil = [[cx - 0.009, 0.493], [cx + 0.009, 0.493], [cx, 0.481]];
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &pupil,
            [0.79, 0.815],
            swatch::BLACK,
        );
    }
    let bear_brow = [[0.405, 0.532], [0.485, 0.518], [0.405, 0.518]];
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &bear_brow,
        [0.72, 0.760],
        swatch::BLACK,
    );
    let bear_brow_r = mirrored(&bear_brow);
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &bear_brow_r,
        [0.72, 0.760],
        swatch::BLACK,
    );
    // Red nose wedge along x, blunt front at z = 0.95, with two black nostril dots.
    let nose = [[0.475, 0.70], [0.468, 0.95], [0.432, 0.95], [0.425, 0.70]];
    add_plate(
        bounds,
        budget,
        m,
        Axis::X,
        &nose,
        [0.455, 0.545],
        cols.feather,
    );
    for cx in [0.48f32, 0.52] {
        let nostril = [[cx - 0.009, 0.457], [cx + 0.009, 0.457], [cx, 0.443]];
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &nostril,
            [0.94, 0.972],
            swatch::BLACK,
        );
    }
    // Red lip plate, black mouth inset proud of it, white teeth and fangs.
    add_diamond(
        bounds,
        budget,
        m,
        [0.5, 0.3965],
        [0.11, 0.0285],
        [0.72, 0.765],
        cols.feather,
    );
    add_diamond(
        bounds,
        budget,
        m,
        [0.5, 0.3975],
        [0.08, 0.0175],
        [0.76, 0.790],
        swatch::BLACK,
    );
    for cx in [0.450f32, 0.470, 0.490, 0.510, 0.530, 0.550] {
        let tooth = [[cx - 0.008, 0.415], [cx + 0.008, 0.415], [cx, 0.398]];
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &tooth,
            [0.785, 0.815],
            swatch::WHITE,
        );
    }
    for cx in [0.425f32, 0.575] {
        let fang = [[cx - 0.010, 0.415], [cx + 0.010, 0.415], [cx, 0.375]];
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &fang,
            [0.785, 0.815],
            swatch::WHITE,
        );
    }
    for cx in [0.405f32, 0.422, 0.578, 0.595] {
        let dot = [[cx - 0.009, 0.449], [cx + 0.009, 0.449], [cx, 0.435]];
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &dot,
            [0.72, 0.760],
            swatch::WHITE,
        );
    }

    // Short lower wings on the paired style, striped on each face; on the crowned style a
    // small pale pair near the top instead, each with two tiny feather bars on each face.
    if crowned {
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &CROWN_WING,
            [0.34, 0.44],
            cols.body_white,
        );
        let right_crown = mirrored(&CROWN_WING);
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &right_crown,
            [0.34, 0.44],
            cols.body_white,
        );
        for left in [true, false] {
            for bar in [
                [[0.350, 0.860], [0.370, 0.858], [0.360, 0.842]],
                [[0.255, 0.888], [0.275, 0.884], [0.265, 0.874]],
            ] {
                let placed: Vec<[f32; 2]> = if left { bar.to_vec() } else { mirrored(&bar) };
                add_plate(
                    bounds,
                    budget,
                    m,
                    Axis::Z,
                    &placed,
                    [0.435, 0.465],
                    cols.feather,
                );
                add_plate(
                    bounds,
                    budget,
                    m,
                    Axis::Z,
                    &placed,
                    [0.315, 0.345],
                    cols.feather,
                );
            }
        }
    } else {
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &LOWER_WING,
            [0.32, 0.42],
            cols.head,
        );
        let right_lower = mirrored(&LOWER_WING);
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &right_lower,
            [0.32, 0.42],
            cols.head,
        );
        for left in [true, false] {
            let mx = |x: f32| if left { x } else { 1.0 - x };
            for (cx, colour) in [
                (0.355f32, cols.feather),
                (0.315, cols.body_white),
                (0.275, cols.teal),
            ] {
                let c = mx(cx);
                let stripe = [[c - 0.010, 0.480], [c + 0.010, 0.480], [c, 0.435]];
                add_plate(bounds, budget, m, Axis::Z, &stripe, [0.415, 0.445], colour);
                add_plate(bounds, budget, m, Axis::Z, &stripe, [0.290, 0.325], colour);
            }
        }
    }

    // Crouching person at the bottom, cedar.
    for cx in [0.42f32, 0.58] {
        add_taper(
            bounds,
            budget,
            m,
            [cx - 0.035, 0.03, 0.50],
            [cx + 0.035, 0.165, 0.88],
            [0.143, 0.143, 0.132, 0.132],
            cols.cedar,
        );
    }
    for (x0, x1) in [(0.462f32, 0.488f32), (0.512, 0.538)] {
        add_box_share(
            bounds,
            budget,
            m,
            [x0, 0.04, 0.62],
            [x1, 0.16, 0.80],
            cols.dark_cedar,
        );
    }
    add_box_share(
        bounds,
        budget,
        m,
        [0.415, 0.155, 0.52],
        [0.585, 0.164, 0.86],
        cols.teal,
    );
    add_box_share(
        bounds,
        budget,
        m,
        [0.415, 0.166, 0.52],
        [0.585, 0.175, 0.86],
        cols.beak,
    );
    // Torso, front z = 0.74.
    add_frustum_hex(
        bounds,
        budget,
        m,
        CENTRE_X,
        0.52,
        0.165,
        0.27,
        [0.075, 0.22],
        [0.090, 0.22],
        cols.cedar,
    );
    // Pale knee caps proud of the knee posts.
    for cx in [0.42f32, 0.58] {
        add_hex(
            bounds,
            budget,
            m,
            [cx, 0.142],
            [0.027, 0.020],
            [0.80, 0.90],
            cols.cedar_light,
        );
    }
    // Pale upper arms along both sides, forearms angled inward to the belly.
    for left in [true, false] {
        let arm_x = if left { 0.362f32 } else { 0.586 };
        add_box_share(
            bounds,
            budget,
            m,
            [arm_x, 0.19, 0.44],
            [arm_x + 0.052, 0.272, 0.70],
            cols.cedar_light,
        );
        let fore = if left {
            [[0.370, 0.62], [0.412, 0.62], [0.482, 0.83], [0.448, 0.85]]
        } else {
            [[0.588, 0.62], [0.630, 0.62], [0.552, 0.85], [0.518, 0.83]]
        };
        add_plate(
            bounds,
            budget,
            m,
            Axis::Y,
            &fore,
            [0.190, 0.222],
            cols.cedar_light,
        );
    }
    // Hands folded on the belly, with dark-cedar finger grooves on the front.
    for cx in [0.466f32, 0.534] {
        add_box_share(
            bounds,
            budget,
            m,
            [cx - 0.026, 0.195, 0.66],
            [cx + 0.026, 0.232, 0.88],
            cols.cedar_light,
        );
        for dy in [0.207f32, 0.220] {
            add_rect_z(
                bounds,
                budget,
                m,
                [cx - 0.020, cx + 0.020],
                [dy, dy + 0.003],
                [0.87, 0.895],
                cols.dark_cedar,
            );
        }
    }
    // Head: cedar drum, white mask proud on the front, black hair cap.
    add_taper(
        bounds,
        budget,
        m,
        [0.440, 0.265, 0.28],
        [0.560, 0.352, 0.72],
        [0.09, 0.09, 0.0, 0.0],
        cols.cedar,
    );
    add_hex(
        bounds,
        budget,
        m,
        [0.5, 0.309],
        [0.060, 0.038],
        [0.68, 0.84],
        swatch::WHITE,
    );
    for left in [true, false] {
        let patch = if left {
            [[0.455, 0.335], [0.460, 0.314], [0.492, 0.326]]
        } else {
            [[0.545, 0.335], [0.540, 0.314], [0.508, 0.326]]
        };
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &patch,
            [0.835, 0.865],
            cols.teal,
        );
        let cx = if left { 0.474f32 } else { 0.526 };
        let eye = [[cx - 0.009, 0.331], [cx + 0.009, 0.331], [cx, 0.319]];
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &eye,
            [0.86, 0.885],
            swatch::BLACK,
        );
    }
    add_hex(
        bounds,
        budget,
        m,
        [0.5, 0.289],
        [0.028, 0.007],
        [0.835, 0.865],
        cols.feather,
    );
    // Black hair over the top of the mask, proud of its front.
    let hair = [
        [0.438, 0.338],
        [0.562, 0.338],
        [0.545, 0.357],
        [0.455, 0.357],
    ];
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &hair,
        [0.83, 0.87],
        swatch::BLACK,
    );
    // The blue paint's level faces are paint, not water.
    let teal = cols.teal.0;
    m.ground(GroundKind::Plain, |c| {
        c == teal || c == swatch::BLUE.0 || c == swatch::DARK_BLUE.0
    });
}
