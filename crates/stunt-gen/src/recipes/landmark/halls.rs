//! The hall and complex landmarks: the United Nations Secretariat and General Assembly
//! buildings in New York and the Sydney Opera House.

use crate::parts::bands::{paint, windows};
use crate::prelude::*;
use crate::solid::taper_box;

use super::{add, add_box, add_outline_tier, part, upright};

/// Likeness colour: white Vermont marble.
const MARBLE: Colour = swatch::WHITE;
/// Likeness colour: the Secretariat's blue-green curtain glass.
const GLASS_TEAL: Colour = Colour::hex(0x5f_9e_a0);
/// Likeness colour: the dark window strip in that glass.
const GLASS_DARK: Colour = Colour::hex(0x3c_6c_70);
/// Likeness colour: the dark louvred grille bands.
const GRILLE: Colour = Colour::hex(0x3a_46_48);
/// Likeness colour: pale granite paving and podium stone.
const GRANITE: Colour = Colour::hex(0xa8_a0_88);
/// Likeness colour: blue-grey glazed walls.
const GLASS_BLUE: Colour = Colour::hex(0x4a_5e_72);

/// The United Nations Secretariat in `b`: a 154 m, 39-storey slab whose broad east and west
/// faces are a blue-green glass curtain wall and whose narrow ends are blank white Vermont
/// marble, with dark louvred grille bands across two of the mechanical floors and a rooftop penthouse.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn un_secretariat(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0],
        [1.0, 0.031, 1.0],
        GRANITE.lighter(0.1),
    );
    add_box(m, budget, b, [0.0, 0.031, 0.0], [0.07, 0.928, 1.0], MARBLE);
    add_box(m, budget, b, [0.93, 0.031, 0.0], [1.0, 0.928, 1.0], MARBLE);
    if let Some(piece) = part(b, [0.07, 0.031, 0.03], [0.93, 0.928, 0.97]) {
        let panes = windows(GLASS_DARK, 39, 0, 0.0);
        for face in [BoxFace::N, BoxFace::S] {
            m.try_add(budget, paint(&piece.face_frame(face), GLASS_TEAL, &panes));
        }
        m.try_add(
            budget,
            paint(&piece.face_frame(BoxFace::Top), GLASS_TEAL.darker(0.2), &[]),
        );
    }
    add_box(m, budget, b, [0.07, 0.433, 0.0], [0.93, 0.485, 1.0], GRILLE);
    add_box(m, budget, b, [0.07, 0.866, 0.0], [0.93, 0.928, 1.0], GRILLE);
    if let Some(piece) = part(b, [0.28, 0.928, 0.18], [0.72, 1.0, 0.82]) {
        add(
            m,
            budget,
            taper_box([0.10, 0.10, 0.15, 0.15], true).fit_box(piece),
            MARBLE.darker(0.10),
        );
    }
    add_box(
        m,
        budget,
        b,
        [0.07, 0.928, 0.03],
        [0.93, 0.933, 0.97],
        GRILLE.lighter(0.2),
    );
    m.ground(GroundKind::Tarmac, |c| c == GRANITE.lighter(0.1).0);
}

/// The General Assembly hall's plan, `[x, z]` shares: wide at the glass front (`x` low) and
/// narrowing toward the rear, its long walls curving in.
const PLAN: [[f32; 2]; 10] = [
    [0.03, 0.00],
    [0.18, 0.07],
    [0.42, 0.15],
    [0.70, 0.21],
    [1.00, 0.24],
    [1.00, 0.76],
    [0.70, 0.79],
    [0.42, 0.85],
    [0.18, 0.93],
    [0.03, 1.00],
];

/// The United Nations General Assembly building in `b`, built with its wide glass front at
/// `-x`: a long low white-marble hall on a trapezoid plan wide at its glass entrance front and
/// narrowing toward the rear, its long walls curving in, under a flat roof carrying one shallow
/// dome over the Assembly Hall, on the plaza.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn un_general_assembly(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0],
        [1.0, 0.075, 1.0],
        GRANITE.lighter(0.15),
    );
    m.ground(GroundKind::Tarmac, |c| c == GRANITE.lighter(0.15).0);
    add_outline_tier(m, budget, b, &PLAN, [0.075, 0.65], [1.0, 1.0], MARBLE);
    add_outline_tier(
        m,
        budget,
        b,
        &PLAN,
        [0.65, 0.75],
        [0.97, 0.92],
        MARBLE.darker(0.12),
    );
    // The glazed entrance front: the painted face where the budget pays, else the plain box.
    let painted = part(b, [0.002, 0.075, 0.0], [0.03, 0.688, 1.0]).is_some_and(|front| {
        m.try_add(
            budget,
            paint(
                &front.face_frame(BoxFace::W),
                GLASS_BLUE,
                &windows(GLASS_BLUE.darker(0.35), 3, 14, 0.04),
            ),
        )
    });
    if !painted {
        add_box(
            m,
            budget,
            b,
            [0.002, 0.075, 0.0],
            [0.03, 0.688, 1.0],
            GLASS_BLUE,
        );
    }
    add_box(
        m,
        budget,
        b,
        [0.0, 0.625, 0.0],
        [0.06, 0.675, 1.0],
        MARBLE.darker(0.05),
    );
    // The shallow dome over the Assembly Hall, toward the wide front.
    let depth = b.size()[2];
    for (y, share, top, dark) in [
        ([0.75, 0.85], 0.30, 0.85, 0.20),
        ([0.85, 0.938], 0.255, 0.70, 0.25),
        ([0.938, 1.0], 0.178, 0.35, 0.30),
    ] {
        add(
            m,
            budget,
            upright(b, [0.28, 0.5], y, share * depth, top, 12),
            MARBLE.darker(dark),
        );
    }
}

/// The United Nations headquarters in `b`: [`un_secretariat`] in its `+x` half, full height,
/// [`un_general_assembly`] low in the `-x` corner at `+z`, and a low banded block at `-z` joined
/// to the slab by a link. A part its detailed form cannot pay for is drawn as plain masses, so
/// all three stay at the floor budget.
pub(super) fn un_headquarters(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(m, budget, b, [0.25, 0.0, 0.0], [0.75, 0.134, 0.27], MARBLE);
    add_box(
        m,
        budget,
        b,
        [0.25, 0.134, 0.0],
        [0.75, 0.175, 0.27],
        GRILLE,
    );
    add_box(m, budget, b, [0.56, 0.0, 0.27], [0.66, 0.082, 0.38], GRILLE);
    let detailed = |lo, hi, draw: fn(Box3, &mut Budget, &mut Model)| {
        part(b, lo, hi).map(|piece| {
            let mut full = Model::new();
            draw(piece, &mut Budget(u32::MAX), &mut full);
            full
        })
    };
    let slab = ([0.5, 0.0, 0.38], [1.0, 1.0, 0.55]);
    let hall = ([0.0, 0.0, 0.62], [0.5, 0.107, 1.0]);
    // What the plain hall below costs, held back from the slab.
    let hall_floor = 2 * 12;
    let full = detailed(slab.0, slab.1, un_secretariat);
    let drawn = full
        .is_some_and(|full| full.tris() + hall_floor <= budget.left() && m.try_add(budget, full));
    if !drawn {
        add_box(m, budget, b, [0.5, 0.0, 0.38], [0.535, 1.0, 0.55], MARBLE);
        add_box(m, budget, b, [0.965, 0.0, 0.38], [1.0, 1.0, 0.55], MARBLE);
        add_box(
            m,
            budget,
            b,
            [0.535, 0.0, 0.385],
            [0.965, 0.97, 0.545],
            GLASS_TEAL,
        );
    }
    let full = detailed(hall.0, hall.1, un_general_assembly);
    if !full.is_some_and(|full| m.try_add(budget, full)) {
        add_box(m, budget, b, hall.0, [0.5, 0.103, 1.0], MARBLE);
        add_box(
            m,
            budget,
            b,
            [0.1, 0.103, 0.7],
            [0.35, 0.134, 0.92],
            MARBLE.darker(0.2),
        );
    }
}

/// The podium top share of the Opera House box height.
const YP: f32 = 0.122;

/// Adds one opera-house shell: the `[z, y]` share profile `profile` extruded across the `x`
/// shares, its width about the hall centre narrowed by `taper` from its foot to its apex,
/// when `budget` can pay.
fn add_sail(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    x: [f32; 2],
    profile: &[[f32; 2]],
    taper: f32,
    colour: Colour,
) {
    let points: Vec<[f32; 2]> = profile
        .iter()
        .map(|&[z, y]| {
            let p = b.point_at([0.0, y, z]);
            [p[1], p[2]]
        })
        .collect();
    let span = b.point_at([x[0], 0.0, 0.0])[0]..b.point_at([x[1], 0.0, 0.0])[0];
    let cx = f32::midpoint(span.start, span.end);
    if let Ok(outline) = Profile::poly(&points)
        && let Ok(solid) = Solid::extrude(&outline, Axis::X, span, Caps::Both)
    {
        let y_base = b.point_at([0.0, YP, 0.0])[1];
        let y_apex = points.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
        let tapered = solid.map(|[px, py, pz]| {
            let t = if y_apex > y_base {
                ((py - y_base) / (y_apex - y_base)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let k = 1.0 - (1.0 - taper) * t;
            [cx + (px - cx) * k, py, pz]
        });
        add(m, budget, tapered, colour);
    }
}

/// The forward sail profile (`[z, y]` shares) over the base `z` range `base` with its crest at
/// `crest_z` and the crest height share `yc`, rising from the podium top.
fn sail_profile(base: [f32; 2], crest_z: f32, yc: f32) -> [[f32; 2]; 5] {
    let [za, zb] = base;
    [
        [za, YP],
        [crest_z - 0.02, YP + 0.80 * (yc - YP)],
        [crest_z, yc],
        [crest_z + 0.45 * (zb - crest_z), YP + 0.35 * (yc - YP)],
        [zb, YP],
    ]
}

/// A shell: its base `z` shares, its crest `z` share and the crest height share.
type Sail = ([f32; 2], f32, f32);

/// Adds a forward shell over the `x` shares for `sail`.
fn add_forward_sail(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    x: [f32; 2],
    sail: Sail,
    taper: f32,
    colour: Colour,
) {
    let (base, crest_z, yc) = sail;
    add_sail(
        m,
        budget,
        b,
        x,
        &sail_profile(base, crest_z, yc),
        taper,
        colour,
    );
}

/// Adds the backward-facing shell for `sail`: the forward shell mirrored in `z` within its
/// base.
fn add_backward_sail(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    x: [f32; 2],
    sail: Sail,
    taper: f32,
    colour: Colour,
) {
    let (base, crest_z, yc) = sail;
    let [za, zb] = base;
    let mut profile = sail_profile(base, crest_z, yc);
    for point in &mut profile {
        point[0] = za + zb - point[0];
    }
    profile.reverse();
    add_sail(m, budget, b, x, &profile, taper, colour);
}

/// The Sydney Opera House in `b`: two main halls side by side, each a nest of tall white tiled
/// shells leaning toward the harbour front with a smaller set of shells facing back, glass
/// walls closing their open mouths, and a smaller third group of shells at the front beside
/// them, all on a broad granite podium with a wide flight of steps.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn sydney_opera_house(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(m, budget, b, [0.0, 0.0, 0.0], [1.0, YP, 0.88], GRANITE);
    m.ground(GroundKind::Tarmac, |c| c == GRANITE.0);
    let halls: [[f32; 2]; 2] = [[0.05, 0.47], [0.53, 0.95]];
    let forward: [Sail; 3] = [
        ([0.04, 0.34], 0.12, 1.0),
        ([0.18, 0.48], 0.24, 0.816),
        ([0.32, 0.62], 0.36, 0.633),
    ];
    for (index, &sail) in forward.iter().enumerate() {
        let colour = if index % 2 == 0 {
            MARBLE
        } else {
            MARBLE.darker(0.07)
        };
        for hall in halls {
            add_forward_sail(m, budget, b, hall, sail, 0.35, colour);
        }
    }
    let backward: [Sail; 2] = [([0.48, 0.74], 0.58, 0.571), ([0.58, 0.84], 0.68, 0.469)];
    for &sail in &backward {
        for hall in halls {
            add_backward_sail(m, budget, b, hall, sail, 0.35, MARBLE.darker(0.04));
        }
    }
    // The smaller third group of shells at the front.
    for (index, &sail) in [([0.74, 0.96], 0.78, 0.408), ([0.80, 0.98], 0.83, 0.306)]
        .iter()
        .enumerate()
    {
        let colour = if index % 2 == 0 {
            MARBLE
        } else {
            MARBLE.darker(0.07)
        };
        add_forward_sail(m, budget, b, [0.06, 0.40], sail, 0.4, colour);
    }
    // The glass walls closing each hall's mouth.
    for [x0, x1] in halls {
        add_box(
            m,
            budget,
            b,
            [x0 + 0.03, YP, 0.50],
            [x1 - 0.03, 0.408, 0.56],
            GLASS_BLUE,
        );
    }
    // The wide flight of steps at the front of the podium, falling toward `+z`.
    for (lo, hi) in [
        ([0.10, 0.0, 0.88], [0.90, 0.061, 0.94]),
        ([0.10, 0.0, 0.94], [0.90, 0.031, 1.0]),
    ] {
        if let Some(piece) = part(b, lo, hi) {
            add(
                m,
                budget,
                taper_box([0.0, 0.0, 0.0, 1.0], true).fit_box(piece),
                GRANITE.lighter(0.12),
            );
        }
    }
}
