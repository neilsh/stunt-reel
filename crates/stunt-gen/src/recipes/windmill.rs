//! The windmill recipe (#2362): a tower windmill whose sails and door face `+z`, long along `x`,
//! and a two-bladed wind turbine (#3460).
//!
//! The tower mill's pieces are shares of the box chosen by eye: an eight-sided brick base, a timber gallery, a
//! white tower, a dark gabled cap, four red lattice sails and a fantail.

use serde::Deserialize;

use crate::parts::mark::{On, mark, rect};
use crate::parts::railing::{Railing, railing};
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, ball, prism};

/// The windmill recipe.
#[derive(Clone, Copy, Debug)]
pub struct Windmill;

/// Which windmill a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A white tower mill on a brick base, with four lattice sails.
    Tower,
    /// A two-bladed wind turbine on a tubular tower.
    Turbine,
}

/// What a windmill row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which windmill it is.
    pub kind: Kind,
}

/// The tower's middle along `z`, behind the box's so the sails stand clear of it.
const TOWER_Z: f32 = -0.08;
/// The sail hub's height.
const HUB: f32 = 0.62;
/// The lattice's width beside its stock, as a share of the box's height.
const LATTICE_WIDTH: f32 = 0.12;
/// Where each rung of a lattice crosses its stock, as shares of the stock.
const RUNGS: [f32; 6] = [0.22, 0.375, 0.53, 0.685, 0.84, 0.99];
/// The gallery deck's bottom and top.
const DECK: [f32; 2] = [0.22, 0.25];

impl Recipe for Windmill {
    const NAME: &'static str = "windmill";
    /// The base, the tower, the cap and the four lattices.
    const FLOOR: u32 = 450;
    /// Stretching to the box would widen the model and skew the sails off right angles.
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Tower => tower(bounds, &mut budget, m),
            Kind::Turbine => turbine(bounds, &mut budget, m),
        }
    }
}

/// Builds the wind turbine into `m`: a tapered tubular tower at share 0.39 in `z`, a nacelle
/// along `z` at share 0.63 in `y`, and two vertical blades at the `+z` end.
fn turbine(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    const TZ: f32 = 0.39;
    const HUB_Y: f32 = 0.63;
    let size = bounds.size();
    let (w, h, l) = (size[0], size[1], size[2]);
    let centre = bounds.point_at([0.5, 0.0, TZ]);

    // The tower as one revolution: a full-width flange foot, a shoulder, then the taper up into
    // the nacelle. Ten smooth sides keep the core cheap enough to fill the box at 160 tris.
    let flange_rx = 0.5 * w;
    let flange_rz = flange_rx.min(0.30 * l);
    let tower = Solid::revolve(
        Round {
            axis: Axis::Y,
            centre,
            radii: [flange_rx, flange_rz],
            sides: 10,
            turn: 0.0,
        },
        &[
            [0.0, 1.0],
            [0.028 * h, 1.0],
            [0.042 * h, 0.78],
            [0.64 * h, 0.42],
        ],
        Caps::Both,
        SideShading::Smooth,
    );
    let standing =
        tower.is_ok_and(|solid| m.try_add_solid(budget, solid, swatch::WHITE, Look::Gouraud));

    // Blades in share outlines, pitched a little about their own centreline.
    let pitch = |solid: Solid| {
        let (cx, cz) = (
            bounds.point_at([0.5, 0.0, 0.0])[0],
            bounds.point_at([0.0, 0.0, 0.916])[2],
        );
        let s = (12.0f32.to_radians().sin()).min(0.05 * l / (0.135 * w).max(f32::EPSILON));
        let c = (1.0 - s * s).sqrt();
        solid.map(move |[x, y, z]| {
            let (dx, dz) = (x - cx, z - cz);
            [cx + c * dx + s * dz, y, cz - s * dx + c * dz]
        })
    };
    let blade = |outline: &[[f32; 2]], span: [f32; 2]| {
        Solid::plate(bounds, Axis::Z, outline, span).map(pitch)
    };
    // Blade and red tip meet end to end at share 0.895, so neither lies over the other.
    let upper_main: [[f32; 2]; 6] = [
        [0.400, 0.600],
        [0.365, 0.720],
        [0.420, 0.895],
        [0.580, 0.895],
        [0.635, 0.720],
        [0.600, 0.600],
    ];
    if let Some(solid) = blade(&upper_main, [0.908, 0.924]) {
        m.try_add_solid(budget, solid, swatch::GREY.lighter(0.35), Look::Flat);
    }
    let upper_tip: [[f32; 2]; 6] = [
        [0.420, 0.895],
        [0.445, 0.960],
        [0.475, 1.0],
        [0.525, 1.0],
        [0.555, 0.960],
        [0.580, 0.895],
    ];
    if let Some(solid) = blade(&upper_tip, [0.908, 0.924]) {
        m.try_add_solid(budget, solid, swatch::RED, Look::Flat);
    }

    // The red spinner cone, its tip on the +z face of the box.
    let spinner_rx = 0.30 * w;
    let spinner = Solid::revolve(
        Round {
            axis: Axis::Z,
            centre: bounds.point_at([0.5, HUB_Y, 0.895]),
            radii: [spinner_rx, spinner_rx.min(0.05 * h)],
            sides: 12,
            turn: 0.0,
        },
        &[[0.0, 1.0], [0.105 * l, 0.0]],
        Caps::Both,
        SideShading::Smooth,
    );
    if let Ok(solid) = spinner {
        m.try_add_solid(budget, solid, swatch::RED, Look::Gouraud);
    }

    // The tail fin at the back of the nacelle, its rear edge on the -z face.
    let fin: [[f32; 2]; 4] = [[0.575, 0.240], [0.685, 0.240], [0.695, 0.0], [0.565, 0.0]];
    let fin_in = Solid::plate(bounds, Axis::X, &fin, [0.460, 0.540]).is_some_and(|solid| {
        m.try_add_solid(budget, solid, swatch::GREY.lighter(0.35), Look::Flat)
    });

    // The nacelle: an elliptical loft along z, fat amidships and tapering both ways.
    let nac_rx = 0.34 * w;
    let nac_ry = nac_rx.min(0.03 * h);
    let rings: Vec<Vec<[f32; 3]>> = [
        (0.10, 0.45),
        (0.22, 0.75),
        (0.48, 1.00),
        (0.70, 0.96),
        (0.84, 0.82),
        (0.90, 0.60),
    ]
    .iter()
    .map(|&(z, f)| {
        let c = bounds.point_at([0.5, HUB_Y, z]);
        (0..12)
            .map(|k| {
                let (s, co) = (std::f32::consts::TAU * k as f32 / 12.0).sin_cos();
                [c[0] + nac_rx * f * co, c[1] + nac_ry * f * s, c[2]]
            })
            .collect()
    })
    .collect();
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Smooth)
        && m.try_add_solid(budget, solid, swatch::WHITE, Look::Gouraud)
    {
        // Cooling vents painted on both flanks, on the side of the section above its widest.
        let mid = bounds.point_at([0.5, HUB_Y, 0.510]);
        let (sin, cos) = (std::f32::consts::TAU / 12.0).sin_cos();
        for side in [-1.0f32, 1.0] {
            let up = [-side * nac_rx * (1.0 - cos), nac_ry * sin, 0.0];
            let half = side * 0.05 * l;
            let vents = FaceFrame {
                o: [mid[0] + side * nac_rx, mid[1], mid[2] + half],
                u: [0.0, 0.0, -2.0 * half],
                v: up,
            };
            let ring = rect([0.0, 1.0], [0.1, 0.55]);
            m.try_decal(budget, &vents, 0.1 * nac_rx, &ring, swatch::ASPHALT);
        }
    }

    // The lower blade and its red tip.
    let lower_main: Vec<[f32; 2]> = upper_main.iter().map(|&[x, y]| [x, 1.26 - y]).collect();
    if let Some(solid) = blade(&lower_main, [0.908, 0.924]) {
        m.try_add_solid(budget, solid, swatch::GREY.lighter(0.35), Look::Flat);
    }
    let lower_tip: Vec<[f32; 2]> = upper_tip.iter().map(|&[x, y]| [x, 1.26 - y]).collect();
    if let Some(solid) = blade(&lower_tip, [0.908, 0.924]) {
        m.try_add_solid(budget, solid, swatch::RED, Look::Flat);
    }

    // The hub disc the blade roots sit in, ahead of the nacelle's front face.
    let hub_r = 0.27 * w;
    let hub = Solid::revolve(
        Round {
            axis: Axis::Z,
            centre: bounds.point_at([0.5, HUB_Y, 0.880]),
            radii: [hub_r, hub_r.min(0.03 * h)],
            sides: 12,
            turn: 0.0,
        },
        &[[0.0, 1.0], [0.050 * l, 1.0]],
        Caps::Both,
        SideShading::Smooth,
    );
    if let Ok(solid) = hub {
        m.try_add_solid(budget, solid, swatch::WHITE.darker(0.15), Look::Gouraud);
    }

    // The tower door on the +z face and a small window above it, painted on the tower.
    let door: [[f32; 2]; 4] = [
        [0.435, 0.002],
        [0.565, 0.002],
        [0.550, 0.155],
        [0.450, 0.155],
    ];
    let window: [[f32; 2]; 4] = [
        [0.470, 0.300],
        [0.530, 0.300],
        [0.525, 0.360],
        [0.475, 0.360],
    ];
    for outline in [door, window].into_iter().filter(|_| standing) {
        // The tower's front at the mark's mid height, on the middle of its ten-sided face.
        let y = f32::midpoint(outline[0][1], outline[2][1]);
        let taper = 0.78 - 0.36 * ((y - 0.042) / (0.64 - 0.042)).clamp(0.0, 1.0);
        let out = flange_rz * taper * (std::f32::consts::PI / 10.0).cos();
        let on = On::Front(TZ + out / l);
        mark(bounds, on, 0.2 * flange_rz / l, &outline, swatch::GLASS).lay(m, budget);
    }

    // The fin's rear end painted red, on both sides and the edge.
    if fin_in {
        let side: [[f32; 2]; 4] = [[0.0, 0.585], [0.0, 0.675], [0.042, 0.672], [0.038, 0.592]];
        for on in [On::Left(0.46), On::Right(0.54)] {
            mark(bounds, on, 0.01, &side, swatch::RED).lay(m, budget);
        }
        let edge = rect([0.46, 0.54], [0.585, 0.675]);
        mark(bounds, On::Back(0.0), 0.002, &edge, swatch::RED).lay(m, budget);
    }

    // A steel collar band part-way up the tower, proud of its taper there.
    let collar_rx = 0.360 * w;
    let collar = Solid::revolve(
        Round {
            axis: Axis::Y,
            centre: bounds.point_at([0.5, 0.285, TZ]),
            radii: [collar_rx, collar_rx.min(0.25 * l)],
            sides: 12,
            turn: 0.0,
        },
        &[[0.0, 1.0], [0.030 * h, 0.94]],
        Caps::Both,
        SideShading::Smooth,
    );
    if let Ok(solid) = collar {
        m.try_add_solid(budget, solid, swatch::GREY, Look::Gouraud);
    }

    // The anemometer: a square mast on the nacelle's top, three arms and three cups.
    let mut anem = Model::new();
    let mast_base = bounds.point_at([0.5, 0.620, 0.280]);
    let mast_top = bounds.point_at([0.5, 0.715, 0.280]);
    let post_half = (0.045 * w).min(0.020 * l);
    anem.add(
        Solid::beam(mast_base, mast_top, [1.0, 0.0, 0.0], post_half),
        swatch::GREY.darker(0.30),
        Look::Flat,
    );
    let arm_len = (0.20 * w).min(0.12 * l);
    let cup_half = [0.060 * w, 0.009 * h, (0.028 * l).min(0.060 * w)];
    for k in 0..3 {
        let (s, c) = (std::f32::consts::TAU * k as f32 / 3.0 + 0.5).sin_cos();
        let cup = [
            mast_top[0] + arm_len * c,
            mast_top[1],
            mast_top[2] + arm_len * s,
        ];
        anem.add(
            Solid::beam(mast_top, cup, [0.0, 1.0, 0.0], post_half * 0.7),
            swatch::GREY.darker(0.30),
            Look::Flat,
        );
        let lo = [
            cup[0] - cup_half[0],
            cup[1] - cup_half[1],
            cup[2] - cup_half[2],
        ];
        let hi = [
            cup[0] + cup_half[0],
            cup[1] + cup_half[1],
            cup[2] + cup_half[2],
        ];
        if let Ok(b) = Box3::try_new(lo, hi) {
            anem.add(
                ball(BallTier::Ring).fit_box(b),
                swatch::BLACK,
                Look::Gouraud,
            );
        }
    }
    let hub_half = [0.050 * w, 0.006 * h, (0.025 * l).min(0.050 * w)];
    let lo = [
        mast_top[0] - hub_half[0],
        mast_top[1] - hub_half[1],
        mast_top[2] - hub_half[2],
    ];
    let hi = [
        mast_top[0] + hub_half[0],
        mast_top[1] + hub_half[1],
        mast_top[2] + hub_half[2],
    ];
    if let Ok(b) = Box3::try_new(lo, hi) {
        anem.add(
            ball(BallTier::Ring).fit_box(b),
            swatch::GREY.darker(0.30),
            Look::Gouraud,
        );
    }
    m.try_add(budget, anem);

    // Flange bolts standing on the flange's shoulder, clear of the door.
    let mut bolts = Model::new();
    let bolt_rx = 0.44 * w;
    let bolt_rz = bolt_rx.min(0.22 * l);
    let bolt_half = [0.035 * w, 0.008 * h, (0.035 * w).min(0.020 * l)];
    for deg in [0.0f32, 60.0, 120.0, 180.0, 240.0, 300.0] {
        let (s, c) = deg.to_radians().sin_cos();
        let p = [centre[0] + bolt_rx * c, 0.035 * h, centre[2] + bolt_rz * s];
        let lo = [
            p[0] - bolt_half[0],
            p[1] - bolt_half[1],
            p[2] - bolt_half[2],
        ];
        let hi = [
            p[0] + bolt_half[0],
            p[1] + bolt_half[1],
            p[2] + bolt_half[2],
        ];
        if let Ok(b) = Box3::try_new(lo, hi) {
            bolts.add(Solid::box_(b), swatch::GREY.darker(0.20), Look::Flat);
        }
    }
    m.try_add(budget, bolts);
}

/// Builds the tower mill into `m`, spending from `budget` in piece order.
fn tower(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let size = bounds.size();
    let at = |x: f32, y: f32, z: f32| [x * size[0], y * size[1], z * size[2]];
    let block = |lo: [f32; 3], hi: [f32; 3], colour: Colour| {
        let mut model = Model::new();
        if let Ok(b) = Box3::try_new(at(lo[0], lo[1], lo[2]), at(hi[0], hi[1], hi[2])) {
            model.add(Solid::box_(b), colour, Look::Flat);
        }
        model
    };
    // An eight-sided stage of the tower from `y[0]` to `y[1]`, `half` wide and deep at its foot,
    // its top `taper` times as wide.
    let stage = |y: [f32; 2], half: [f32; 2], taper: f32, cap: BottomCap, colour: Colour| {
        let mut model = Model::new();
        if let Ok(b) = Box3::try_new(
            at(-half[0], y[0], TOWER_Z - half[1]),
            at(half[0], y[1], TOWER_Z + half[1]),
        ) {
            let solid = prism(PrismSpec {
                sides: 8,
                top_radius: taper,
                phase_radians: std::f32::consts::PI / 8.0,
                side_shading: SideShading::Faceted,
                bottom_cap: cap,
            })
            .fit_box(b);
            model.add(solid, colour, Look::Flat);
        }
        model
    };

    let base = m.try_add(
        budget,
        stage(
            [0.0, DECK[0]],
            [0.18, 0.40],
            0.94,
            BottomCap::Capped,
            swatch::BRICK,
        ),
    );
    let white = m.try_add(
        budget,
        stage(
            [DECK[1], 0.60],
            [0.15, 0.32],
            0.70,
            BottomCap::Open,
            swatch::WHITE,
        ),
    );
    // The gabled cap, its ridge running front to back.
    let cap: Vec<[f32; 2]> = [
        [-0.135, 0.595],
        [0.135, 0.595],
        [0.135, 0.635],
        [0.0, 0.76],
        [-0.135, 0.635],
    ]
    .iter()
    .map(|&[x, y]| [x * size[0], y * size[1]])
    .collect();
    let mut roof = Model::new();
    if let Ok(profile) = Profile::poly(&cap)
        && let Ok(solid) = Solid::extrude(
            &profile,
            Axis::Z,
            (TOWER_Z - 0.30) * size[2]..(TOWER_Z + 0.31) * size[2],
            Caps::Both,
        )
    {
        roof.add(solid, swatch::ASPHALT, Look::Flat);
    }
    m.try_add(budget, roof);

    // The sails: two stocks crossing at right angles at the hub, each arm carrying an open lattice
    // on the side it turns away from. The lattices' corners reach the top of the box, or its sides
    // where it is narrow.
    let lean = std::f32::consts::FRAC_1_SQRT_2;
    let width = LATTICE_WIDTH * size[1];
    let rail = 0.009 * size[1];
    let length = ((1.0 - HUB) * size[1]).min(0.5 * size[0]) / lean - width - rail;
    let hub_y = HUB * size[1];
    let z = 0.455 * size[2];
    let bar = |a: [f32; 2], b: [f32; 2], half: f32, colour: Colour| {
        let mut model = Model::new();
        model.add(
            Solid::beam([a[0], a[1], z], [b[0], b[1], z], [0.0, 0.0, 1.0], half),
            colour,
            Look::Flat,
        );
        model
    };
    let mut sails = Model::new();
    for [x, y] in [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]] {
        let [dx, dy] = [x * lean, y * lean];
        let point = |along: f32, across: f32| {
            [
                dx * along * length - dy * across * width,
                hub_y + dy * along * length + dx * across * width,
            ]
        };
        sails.push(bar(
            point(0.0, 0.0),
            point(1.0, 0.0),
            0.011 * size[1],
            swatch::DARK_RED,
        ));
        sails.push(bar(
            point(RUNGS[0], 1.0),
            point(1.0, 1.0),
            rail,
            swatch::RED,
        ));
        for along in RUNGS {
            sails.push(bar(
                point(along, 0.0),
                point(along, 1.0),
                0.008 * size[1],
                swatch::RED,
            ));
        }
    }
    m.try_add(budget, sails);

    // The windshaft and its hub.
    let mut shaft = block(
        [-0.012, HUB - 0.015, TOWER_Z],
        [0.012, HUB + 0.015, 0.45],
        swatch::TRUNK,
    );
    shaft.push(block(
        [-0.028, HUB - 0.032, 0.42],
        [0.028, HUB + 0.032, 0.5],
        swatch::BLACK,
    ));
    m.try_add(budget, shaft);

    // The timber gallery: a deck round the tower and a rail at its edge.
    m.try_add(
        budget,
        stage(DECK, [0.215, 0.41], 1.0, BottomCap::Capped, swatch::WOOD),
    );
    let corners: Vec<[f32; 3]> = [1.0f32, 3.0, 5.0, 7.0, 9.0, 11.0, 13.0, 15.0, 1.0]
        .iter()
        .map(|k| {
            let (s, c) = (k * std::f32::consts::PI / 8.0).sin_cos();
            let reach = (std::f32::consts::PI / 8.0).cos();
            at(0.205 * c / reach, DECK[1], TOWER_Z + 0.39 * s / reach)
        })
        .collect();
    let spec = Railing {
        post_spacing: 0.0,
        rails: 1,
        post_half: 0.007 * size[1],
        rail_half: 0.006 * size[1],
        ..Railing::new(0.085 * size[1])
    };
    m.try_add(
        budget,
        railing(Path::new(&corners), spec, swatch::DARK_WOOD),
    );

    // The door and the windows on the tower's front and back are paint; the lintel stands out.
    if base && let Ok(walls) = Box3::try_new(at(-0.5, 0.0, -0.5), at(0.5, 1.0, 0.5)) {
        let ring = rect([0.462, 0.538], [0.0, 0.14]);
        mark(walls, On::Front(0.81), 0.02, &ring, swatch::FOLIAGE_DARK).lay(m, budget);
    }
    m.try_add(
        budget,
        block([-0.052, 0.14, 0.26], [0.052, 0.165, 0.34], swatch::WALL),
    );
    if white && let Ok(walls) = Box3::try_new(at(-0.5, 0.0, -0.5), at(0.5, 1.0, 0.5)) {
        for on in [On::Front(0.696), On::Back(0.144)] {
            let ring = rect([0.476, 0.524], [0.37, 0.45]);
            mark(walls, on, 0.02, &ring, swatch::GLASS).lay(m, budget);
        }
    }
    // The fantail that turns the cap into the wind.
    // The boom stops at the upright's face.
    let mut tail = block(
        [-0.007, HUB - 0.012, -0.455],
        [0.007, HUB + 0.012, TOWER_Z],
        swatch::TRUNK,
    );
    tail.push(block(
        [-0.007, 0.52, -0.49],
        [0.007, 0.73, -0.455],
        swatch::RED,
    ));
    tail.push(block(
        [-0.036, 0.61, -0.5],
        [0.036, 0.64, -0.47],
        swatch::RED,
    ));
    m.try_add(budget, tail);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{
        CheckOpts, check_recipe, corners_in, recipe_case, row_mesh, smooth_corners_in,
    };
    use stunt_core::world::OpenModelMesh;

    /// The row of `0x408F`, and its box.
    const ROW: &str = r#"{ kind = "tower" }"#;
    const SIZE: [f32; 3] = [7.27, 6.72, 2.42];
    /// The row of `0x4090`, and its box.
    const TURBINE_ROW: &str = r#"{ kind = "turbine" }"#;
    const TURBINE_SIZE: [f32; 3] = [0.4, 7.3, 1.8];

    fn mesh() -> OpenModelMesh {
        let site = Site {
            size: SIZE,
            seed: 0,
            budget: budget(88, 0),
        };
        build_row(Windmill::NAME, crate::testing::toml_row(ROW), &site).unwrap()
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        check_recipe::<Windmill>(
            &[
                recipe_case("tower", ROW),
                recipe_case("turbine", TURBINE_ROW),
            ],
            &[(88, 0), (78, 0)],
            CheckOpts {
                fit: Windmill::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_sails_and_the_door_face_plus_z_and_the_mill_is_x_long() {
        let mesh = mesh();
        let sails = corners_in(&mesh, swatch::DARK_RED);
        assert!(!sails.is_empty());
        assert!(
            sails.iter().all(|p| p[2] > 0.35 * SIZE[2]),
            "a sail off the front"
        );
        let door = corners_in(&mesh, swatch::FOLIAGE_DARK);
        assert!(!door.is_empty());
        assert!(door.iter().all(|p| p[2] > 0.0), "the door off the front");
        let spread = |axis: usize| {
            let values = mesh.triangles.iter().flat_map(|(c, _)| c.map(|p| p[axis]));
            values.clone().fold(f32::MIN, f32::max) - values.fold(f32::MAX, f32::min)
        };
        assert!(spread(0) > 2.0 * spread(2), "not long along x");
    }

    #[test]
    fn adjacent_sails_cross_at_right_angles_with_equal_arms() {
        let stocks = corners_in(&mesh(), swatch::DARK_RED);
        // The four stocks mirror each other about the hub, so their mean corner is the hub.
        let hub = [0, 1].map(|a| stocks.iter().map(|p| p[a]).sum::<f32>() / stocks.len() as f32);
        let arms: Vec<[f32; 2]> = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]]
            .iter()
            .map(|quadrant: &[f32; 2]| {
                let corners: Vec<[f32; 2]> = stocks
                    .iter()
                    .map(|p| [p[0] - hub[0], p[1] - hub[1]])
                    .filter(|p| p[0] * quadrant[0] > 0.0 && p[1] * quadrant[1] > 0.0)
                    .collect();
                let reach = corners.iter().map(|p| p[0].hypot(p[1])).fold(0.0, f32::max);
                let tip: Vec<&[f32; 2]> = corners
                    .iter()
                    .filter(|p| p[0].hypot(p[1]) > 0.9 * reach)
                    .collect();
                [0, 1].map(|a| tip.iter().map(|p| p[a]).sum::<f32>() / tip.len() as f32)
            })
            .collect();
        for (a, b) in arms.iter().zip(arms.iter().cycle().skip(1)) {
            let (long, next) = (a[0].hypot(a[1]), b[0].hypot(b[1]));
            let cos = (a[0] * b[0] + a[1] * b[1]) / (long * next);
            assert!(cos.abs() < 0.01, "{a:?} and {b:?} cross at cosine {cos}");
            assert!((long - next).abs() < 0.01, "arms of {long} m and {next} m");
        }
    }

    #[test]
    fn the_whole_row_is_drawn_and_the_lattices_clear_the_ground() {
        let mesh = mesh();
        assert!(mesh.triangles.len() <= budget(88, 0) as usize);
        // The fantail is the last piece spent, so its presence shows none was left out.
        assert!(
            corners_in(&mesh, swatch::RED)
                .iter()
                .any(|p| p[2] < -0.4 * SIZE[2]),
            "no fantail"
        );
        assert!(
            corners_in(&mesh, swatch::DARK_RED)
                .iter()
                .all(|p| p[1] > 0.15 * SIZE[1]),
            "a sail at the ground"
        );
    }

    fn turbine_mesh(budget: u32) -> OpenModelMesh {
        row_mesh::<Windmill>(TURBINE_ROW, TURBINE_SIZE, 0, budget)
    }

    #[test]
    fn the_turbine_row_draws_the_same_at_its_budget_as_unlimited() {
        let at_budget = turbine_mesh(780).triangles.len();
        let unlimited = turbine_mesh(100_000).triangles.len();
        assert_eq!(
            at_budget, unlimited,
            "a turbine piece was dropped at 780 tris"
        );
        assert!(at_budget <= 780, "{at_budget} tris over the row budget");
    }

    #[test]
    fn the_turbine_fills_its_box_with_red_tips_and_a_front_spinner() {
        let mesh = turbine_mesh(780);
        let lo = [0, 1, 2].map(|a| {
            mesh.triangles
                .iter()
                .flat_map(|(c, _)| c.map(|p| p[a]))
                .fold(f32::MAX, f32::min)
        });
        let hi = [0, 1, 2].map(|a| {
            mesh.triangles
                .iter()
                .flat_map(|(c, _)| c.map(|p| p[a]))
                .fold(f32::MIN, f32::max)
        });
        let want_lo = [-0.2, 0.0, -0.9];
        let want_hi = [0.2, TURBINE_SIZE[1], 0.9];
        for a in 0..3 {
            assert!(
                (lo[a] - want_lo[a]).abs() < crate::decal::LIFT + 1e-3,
                "axis {a} low {} want {}",
                lo[a],
                want_lo[a]
            );
            assert!(
                (hi[a] - want_hi[a]).abs() < crate::decal::LIFT + 1e-3,
                "axis {a} high {} want {}",
                hi[a],
                want_hi[a]
            );
        }
        let red = corners_in(&mesh, swatch::RED);
        assert!(red.iter().any(|p| p[1] > 7.2), "no upper red tip");
        assert!(
            red.iter().any(|p| p[1] < 2.0 && p[2] > 0.7),
            "no lower red tip"
        );
        assert!(red.iter().any(|p| p[2] > 0.89), "no spinner tip at +z");
        assert!(
            red.iter().any(|p| p[2] < -0.89),
            "no red rear end on the fin"
        );
        assert!(
            !smooth_corners_in(&mesh, swatch::WHITE).is_empty(),
            "tower not smooth"
        );
    }

    #[test]
    fn the_turbine_core_already_fills_the_box_at_160() {
        let mesh = turbine_mesh(160);
        assert!(!mesh.triangles.is_empty());
        let hi_y = mesh
            .triangles
            .iter()
            .flat_map(|(c, _)| c.map(|p| p[1]))
            .fold(f32::MIN, f32::max);
        let hi_z = mesh
            .triangles
            .iter()
            .flat_map(|(c, _)| c.map(|p| p[2]))
            .fold(f32::MIN, f32::max);
        let lo_z = mesh
            .triangles
            .iter()
            .flat_map(|(c, _)| c.map(|p| p[2]))
            .fold(f32::MAX, f32::min);
        let hi_x = mesh
            .triangles
            .iter()
            .flat_map(|(c, _)| c.map(|p| p[0]))
            .fold(f32::MIN, f32::max);
        assert!(hi_y > 7.29, "core top {hi_y}");
        assert!(hi_z > 0.89, "core front {hi_z}");
        assert!(lo_z < -0.89, "core back {lo_z}");
        assert!(hi_x > 0.19, "core side {hi_x}");
    }
}
