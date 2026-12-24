//! The winged totem pole (#3449).

use super::Scheme;
use crate::prelude::*;
use crate::solid::SideShading;

/// The tan scheme's warm mid wood.
const TAN_WOOD: Colour = Colour::rgb(0x9a, 0x78, 0x48);
/// The tan scheme's grey-green upper wings.
const TAN_UPPER_WING: Colour = Colour::rgb(0x58, 0x8c, 0x80);
/// The tan scheme's paler upper-wing coverts.
const TAN_UPPER_COVERT: Colour = Colour::rgb(0x84, 0xb0, 0xa0);

/// The pole's centre across the box.
const CENTRE_X: f32 = 0.5;
/// The pole's centre through the box.
const CENTRE_Z: f32 = 0.40;
/// The corner cut of an octagon ring, `tan(22.5°)`: a ring point at `(1, OCT_CUT)` and its
/// neighbours make flat faces at the half widths.
const OCT_CUT: f32 = 0.414_213_56;

/// One totem colour scheme.
#[derive(Clone, Copy)]
struct SchemeColours {
    /// The drums' wood.
    wood: Colour,
    /// The dark wood of the plinth, collars, head and brows.
    dark_wood: Colour,
    /// The upper wings.
    upper_wing: Colour,
    /// The overlay on each upper wing.
    upper_covert: Colour,
    /// The lower wings.
    lower_wing: Colour,
}

/// Where one drum's face sits: eye and mouth heights, its nose, and its front.
#[derive(Clone, Copy)]
struct FaceSpec {
    /// The eyes' height.
    eye_y: f32,
    /// The mouth's height.
    mouth_y: f32,
    /// The nose or beak's centre height.
    nose_y: f32,
    /// The nose or beak's colour.
    nose_colour: Colour,
    /// How far forward, in `z` shares, the nose or beak reaches.
    nose_tip_z: f32,
    /// The drum front's `z` at the eyes.
    front_z: f32,
    /// The mouth's white teeth.
    teeth: usize,
}

/// One octagonal ring of half widths `hx`/`hz` at height `y`, about the pole's centre.
fn oct_ring(bounds: Box3, y: f32, hx: f32, hz: f32) -> Vec<[f32; 3]> {
    let corners = [
        [1.0, OCT_CUT],
        [OCT_CUT, 1.0],
        [-OCT_CUT, 1.0],
        [-1.0, OCT_CUT],
        [-1.0, -OCT_CUT],
        [-OCT_CUT, -1.0],
        [OCT_CUT, -1.0],
        [1.0, -OCT_CUT],
    ];
    corners
        .iter()
        .map(|&[nx, nz]| bounds.point_at([CENTRE_X + hx * nx, y, CENTRE_Z + hz * nz]))
        .collect()
}

/// The closed faceted octagonal frustum from `y0` to `y1` between the two half widths.
fn frustum(bounds: Box3, y0: f32, y1: f32, bottom: [f32; 2], top: [f32; 2]) -> Option<Solid> {
    let [hx0, hz0] = bottom;
    let [hx1, hz1] = top;
    let rings = [
        oct_ring(bounds, y0, hx0, hz0),
        oct_ring(bounds, y1, hx1, hz1),
    ];
    Solid::loft(&rings, Caps::Both, SideShading::Faceted).ok()
}

/// Adds the octagonal frustum from `y0` to `y1` between `bottom` and `top` half widths.
#[expect(
    clippy::too_many_arguments,
    reason = "one argument per frustum property each call site sets"
)]
fn add_frustum(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    y0: f32,
    y1: f32,
    bottom: [f32; 2],
    top: [f32; 2],
    colour: Colour,
) {
    if let Some(solid) = frustum(bounds, y0, y1, bottom, top) {
        m.try_add_solid(budget, solid, colour, Look::Flat);
    }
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

/// `outline` mirrored in `x`, its order reversed so it keeps its winding.
fn mirrored(outline: &[[f32; 2]]) -> Vec<[f32; 2]> {
    outline.iter().rev().map(|&[x, y]| [1.0 - x, y]).collect()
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

/// Adds a pair of white diamond eyes with black pupils at `eye_y`, centred at `cx`±`dx`.
fn add_eyes(
    bounds: Box3,
    budget: &mut Budget,
    m: &mut Model,
    centres: [f32; 2],
    eye_y: f32,
    z_back: f32,
) {
    for cx in centres {
        add_diamond(
            bounds,
            budget,
            m,
            [cx, eye_y],
            [0.027, 0.038],
            [z_back, z_back + 0.075],
            swatch::WHITE,
        );
        add_diamond(
            bounds,
            budget,
            m,
            [cx, eye_y],
            [0.013, 0.020],
            [z_back + 0.04, z_back + 0.10],
            swatch::BLACK,
        );
    }
}

/// Builds one drum's face: slanted brows, diamond eyes, a hooked nose wedge, a black hexagonal
/// mouth and its white teeth, all on the drum front at `spec.front_z`.
fn add_face(bounds: Box3, budget: &mut Budget, m: &mut Model, spec: FaceSpec) {
    let FaceSpec {
        eye_y,
        mouth_y,
        nose_y,
        nose_colour,
        nose_tip_z,
        front_z,
        teeth,
    } = spec;
    let brow_z = [front_z - 0.07, front_z + 0.02];
    // A slanted brow wedge over each eye, the left one rising toward the middle.
    let brow = [
        [0.43, eye_y + 0.015],
        [0.505, eye_y + 0.055],
        [0.515, eye_y + 0.033],
        [0.44, eye_y - 0.005],
    ];
    add_plate(bounds, budget, m, Axis::Z, &brow, brow_z, swatch::DARK_WOOD);
    let right_brow = mirrored(&brow);
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &right_brow,
        brow_z,
        swatch::DARK_WOOD,
    );
    add_eyes(bounds, budget, m, [0.455, 0.545], eye_y, front_z - 0.06);
    // The nose or beak: a wedge along `z`, hooked down at its tip.
    let nose = [
        [nose_y + 0.034, front_z - 0.06],
        [nose_y + 0.014, nose_tip_z - 0.07],
        [nose_y - 0.034, nose_tip_z],
        [nose_y - 0.024, front_z - 0.06],
    ];
    add_plate(
        bounds,
        budget,
        m,
        Axis::X,
        &nose,
        [CENTRE_X - 0.015, CENTRE_X + 0.015],
        nose_colour,
    );
    // The black hexagonal mouth.
    let mouth = [
        [0.46, mouth_y + 0.028],
        [0.54, mouth_y + 0.028],
        [0.565, mouth_y],
        [0.54, mouth_y - 0.028],
        [0.46, mouth_y - 0.028],
        [0.435, mouth_y],
    ];
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &mouth,
        [front_z - 0.065, front_z + 0.015],
        swatch::BLACK,
    );
    // White teeth triangles hanging from the mouth's top edge, proud of the black.
    let centres: &[f32] = if teeth >= 3 {
        &[0.47, 0.5, 0.53]
    } else {
        &[0.482, 0.518]
    };
    for &cx in centres {
        let tooth = [
            [cx - 0.011, mouth_y + 0.022],
            [cx + 0.011, mouth_y + 0.022],
            [cx, mouth_y - 0.006],
        ];
        add_plate(
            bounds,
            budget,
            m,
            Axis::Z,
            &tooth,
            [front_z - 0.01, front_z + 0.04],
            swatch::WHITE,
        );
    }
}

/// The upper wings' outline, the left one.
const UPPER_WING: [[f32; 2]; 12] = [
    [0.40, 0.68],
    [0.40, 0.80],
    [0.20, 0.83],
    [0.00, 0.89],
    [0.02, 0.82],
    [0.09, 0.80],
    [0.08, 0.75],
    [0.17, 0.75],
    [0.16, 0.70],
    [0.26, 0.71],
    [0.27, 0.66],
    [0.34, 0.69],
];
/// The lower wings' outline, the left one.
const LOWER_WING: [[f32; 2]; 8] = [
    [0.41, 0.38],
    [0.41, 0.50],
    [0.33, 0.48],
    [0.22, 0.44],
    [0.25, 0.39],
    [0.30, 0.40],
    [0.30, 0.35],
    [0.36, 0.36],
];
/// The coverts' outline, the left one.
const COVERT: [[f32; 2]; 6] = [
    [0.40, 0.72],
    [0.40, 0.79],
    [0.22, 0.81],
    [0.10, 0.85],
    [0.20, 0.77],
    [0.30, 0.75],
];

/// Builds the totem into `m` in `scheme`'s colours: plinth, upper wings, the three drums and
/// their collars, the head, the drums' faces, the lower wings and the coverts.
pub(super) fn build(bounds: Box3, budget: &mut Budget, m: &mut Model, scheme: Scheme) {
    let colours = match scheme {
        Scheme::Tan => SchemeColours {
            wood: TAN_WOOD,
            dark_wood: swatch::DARK_WOOD,
            upper_wing: TAN_UPPER_WING,
            upper_covert: TAN_UPPER_COVERT,
            lower_wing: swatch::DARK_RED,
        },
    };
    // 1. Base plinth, its back face on the box's back and its foot on the floor.
    add_frustum(
        bounds,
        budget,
        m,
        0.0,
        0.06,
        [0.17, 0.40],
        [0.14, 0.32],
        colours.dark_wood,
    );
    // 2. Upper wings, touching both sides of the box.
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &UPPER_WING,
        [0.34, 0.44],
        colours.upper_wing,
    );
    let right_upper = mirrored(&UPPER_WING);
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &right_upper,
        [0.34, 0.44],
        colours.upper_wing,
    );
    // 3. The three drums and the collars between them, rising from the plinth.
    add_frustum(
        bounds,
        budget,
        m,
        0.06,
        0.30,
        [0.130, 0.35],
        [0.120, 0.32],
        colours.wood,
    );
    add_frustum(
        bounds,
        budget,
        m,
        0.29,
        0.34,
        [0.135, 0.37],
        [0.135, 0.37],
        colours.dark_wood,
    );
    add_frustum(
        bounds,
        budget,
        m,
        0.33,
        0.55,
        [0.120, 0.32],
        [0.110, 0.30],
        colours.wood,
    );
    add_frustum(
        bounds,
        budget,
        m,
        0.54,
        0.59,
        [0.125, 0.35],
        [0.125, 0.35],
        colours.dark_wood,
    );
    add_frustum(
        bounds,
        budget,
        m,
        0.58,
        0.80,
        [0.110, 0.30],
        [0.100, 0.28],
        colours.wood,
    );
    // 4. Head, cap, ear tufts reaching the top, the gold eagle beak and the eyes.
    add_frustum(
        bounds,
        budget,
        m,
        0.79,
        0.92,
        [0.095, 0.27],
        [0.11, 0.30],
        colours.dark_wood,
    );
    add_frustum(
        bounds,
        budget,
        m,
        0.92,
        0.96,
        [0.11, 0.30],
        [0.04, 0.13],
        colours.wood,
    );
    for tuft in [
        [[0.39, 0.91], [0.45, 0.91], [0.42, 1.0]],
        [[0.55, 0.91], [0.61, 0.91], [0.58, 1.0]],
    ] {
        add_plate(bounds, budget, m, Axis::Z, &tuft, [0.34, 0.46], swatch::RED);
    }
    let beak = [[0.89, 0.65], [0.87, 0.88], [0.82, 0.90], [0.84, 0.65]];
    add_plate(
        bounds,
        budget,
        m,
        Axis::X,
        &beak,
        [0.465, 0.535],
        swatch::GOLD,
    );
    add_eyes(bounds, budget, m, [0.44, 0.56], 0.895, 0.62);
    // 5. Faces on the three drums; drum B's gold beak reaches the box's front.
    add_face(
        bounds,
        budget,
        m,
        FaceSpec {
            eye_y: 0.19,
            mouth_y: 0.105,
            nose_y: 0.148,
            nose_colour: swatch::RED,
            nose_tip_z: 0.86,
            front_z: 0.734,
            teeth: 2,
        },
    );
    add_face(
        bounds,
        budget,
        m,
        FaceSpec {
            eye_y: 0.46,
            mouth_y: 0.365,
            nose_y: 0.418,
            nose_colour: swatch::GOLD,
            nose_tip_z: 1.0,
            front_z: 0.708,
            teeth: 3,
        },
    );
    add_face(
        bounds,
        budget,
        m,
        FaceSpec {
            eye_y: 0.71,
            mouth_y: 0.625,
            nose_y: 0.668,
            nose_colour: colours.dark_wood,
            nose_tip_z: 0.83,
            front_z: 0.688,
            teeth: 2,
        },
    );
    // 6. Lower wings, their inner edges sunk into the pole.
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &LOWER_WING,
        [0.36, 0.46],
        colours.lower_wing,
    );
    let right_lower = mirrored(&LOWER_WING);
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &right_lower,
        [0.36, 0.46],
        colours.lower_wing,
    );
    // 7. Coverts over the upper wings, sunk a share into them.
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &COVERT,
        [0.43, 0.50],
        colours.upper_covert,
    );
    let right_covert = mirrored(&COVERT);
    add_plate(
        bounds,
        budget,
        m,
        Axis::Z,
        &right_covert,
        [0.43, 0.50],
        colours.upper_covert,
    );
}
