//! Playground, park and fairground pieces.
//!
//! A slide (#2359), a sandbox (#2362), a picnic table, goalposts, a swing set, three benches,
//! fountains, a spring rider, a seesaw, a ferris wheel, a water slide and a beach court (#3459).
//! All build from the box's fractions in the final box orientation, `x` across and `y` up.
//! `kind` names the piece, and `style` picks a bench.

use serde::Deserialize;

use crate::parts::post::post;
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, prism, taper_box};

mod beach_court;
mod bench;
mod ferris_wheel;
mod fountain;
mod goalposts;
mod seesaw;
mod spring_rider;
mod swing;
mod water_slide;

use beach_court::beach_court;
use bench::bench;
use ferris_wheel::ferris_wheel;
use fountain::fountain;
use goalposts::goalposts;
use seesaw::seesaw;
use spring_rider::spring_rider;
use swing::swing;
use water_slide::water_slide;

/// The playground recipe.
#[derive(Clone, Copy, Debug)]
pub struct Playground;

/// Which playground structure a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A slide with a ladder, a railed platform and a red chute.
    Slide,
    /// A green-framed sandbox holding sand, a blue bucket full of it and a red shovel.
    Sandbox,
    /// A plank-topped picnic table on two splayed trestles, benches either side.
    PicnicTable,
    /// American-football goalposts: forked stem, padded base and ribbons.
    Goalposts,
    /// A swing set: A-frames, two plank seats and a tyre swing.
    Swing,
    /// A sand volleyball court with a net on two posts and four corner flags.
    BeachCourt,
    /// A bench; `style` says which.
    Bench,
    /// A ferris wheel on A-frames with hanging gondolas.
    FerrisWheel,
    /// A tiered fountain in a many-sided pool.
    Fountain,
    /// A seesaw on a plinth.
    Seesaw,
    /// A spring rider: an animal seat on a coil spring.
    SpringRider,
    /// A water slide with a stair up to it.
    WaterSlide,
}

/// Which bench a `bench` row is.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// A seat whose tall back is an advert board.
    #[default]
    Advert,
    /// One thick beam on two posts over a grass strip.
    Beam,
    /// A slatted park bench.
    Slatted,
}

/// What a playground row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which playground structure it is.
    pub kind: Kind,
    /// Which bench it is; only `bench` reads it.
    #[serde(default)]
    pub style: Style,
}

/// The green steel ladder, legs and hand rails.
const FRAME: Colour = Colour::rgb(52, 128, 84);
/// The wooden platform.
const WOOD: Colour = Colour::rgb(160, 112, 72);
/// The red chute, lips and run-out.
const RED: Colour = Colour::rgb(192, 48, 48);
/// How far the sandbox bucket's handle is lightened from the bucket's blue.
const HANDLE_TINT: f32 = 0.45;

impl Recipe for Playground {
    const NAME: &'static str = "playground";
    /// The ladder, platform and legs alone.
    const FLOOR: u32 = 120;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Slide => slide(bounds, &mut budget, m),
            Kind::Sandbox => sandbox(bounds, &mut budget, m),
            Kind::PicnicTable => picnic_table(bounds, &mut budget, m),
            Kind::Goalposts => goalposts(bounds, &mut budget, m),
            Kind::Swing => swing(bounds, &mut budget, m),
            Kind::BeachCourt => beach_court(bounds, &mut budget, m),
            Kind::Bench => bench(bounds, p.style, &mut budget, m),
            Kind::FerrisWheel => ferris_wheel(bounds, &mut budget, m),
            Kind::Fountain => fountain(bounds, &mut budget, m),
            Kind::Seesaw => seesaw(bounds, &mut budget, m),
            Kind::SpringRider => spring_rider(bounds, &mut budget, m),
            Kind::WaterSlide => water_slide(bounds, &mut budget, m),
        }
    }
}

/// Builds the slide into `m`, spending from `budget` in piece order.
fn slide(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let y0 = bounds.min()[1];
    let x = |f: f32| f.mul_add(width, bounds.min()[0]);
    let y = |f: f32| f.mul_add(height, y0);
    let z = |f: f32| f.mul_add(length, bounds.min()[2]);

    let mut rails = Model::new();
    for fx in [0.083f32, 0.917] {
        rails.push(post(
            [x(fx), y0, z(0.021)],
            1.0 * height,
            0.071 * width,
            FRAME,
        ));
    }
    m.try_add(budget, rails);

    let mut rungs = Model::new();
    for yf in [0.211f32, 0.421, 0.632, 0.842] {
        rungs.add(
            Solid::beam(
                [x(0.083), y(yf), z(0.021)],
                [x(0.917), y(yf), z(0.021)],
                [0.0, 0.0, 1.0],
                0.036 * width,
            ),
            FRAME,
            Look::Flat,
        );
    }
    m.try_add(budget, rungs);

    m.try_add_box(
        budget,
        [x(0.000), y(0.737), z(0.000)],
        [x(1.000), y(0.779), z(0.188)],
        WOOD,
    );

    let mut legs = Model::new();
    for fx in [0.083f32, 0.917] {
        legs.push(post(
            [x(fx), y0, z(0.167)],
            0.737 * height,
            0.071 * width,
            FRAME,
        ));
    }
    m.try_add(budget, legs);

    let mut rails = Model::new();
    push_box(
        &mut rails,
        [x(0.000), y(0.926), z(0.000)],
        [x(0.048), y(0.968), z(0.188)],
        FRAME,
    );
    push_box(
        &mut rails,
        [x(0.952), y(0.926), z(0.000)],
        [x(1.000), y(0.968), z(0.188)],
        FRAME,
    );
    m.try_add(budget, rails);

    let span = [z(0.188), z(0.875)];
    let thickness = 0.032 * height;
    m.try_add_solid(
        budget,
        Solid::sloped_slab(
            SlopeAxis::Z,
            span,
            [x(0.143), x(0.857)],
            [y(0.779), y(0.105)],
            thickness,
        ),
        RED,
        Look::Flat,
    );

    let mut lips = Model::new();
    for across in [[x(0.143), x(0.190)], [x(0.810), x(0.857)]] {
        lips.add(
            Solid::sloped_slab(SlopeAxis::Z, span, across, [y(0.832), y(0.158)], thickness),
            RED,
            Look::Flat,
        );
    }
    m.try_add(budget, lips);

    let mut run_out = Model::new();
    push_box(
        &mut run_out,
        [x(0.143), y(0.074), z(0.875)],
        [x(0.857), y(0.105), z(1.000)],
        RED,
    );
    for fx in [0.262f32, 0.738] {
        run_out.push(post(
            [x(fx), y0, z(0.958)],
            0.074 * height,
            0.048 * width,
            FRAME,
        ));
    }
    m.try_add(budget, run_out);
}

/// Builds the sandbox into `m`, spending from `budget` in piece order.
///
/// Every size and place is a share of the box chosen by eye.
fn sandbox(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let at = |fx: f32, fy: f32, fz: f32| {
        [
            fx.mul_add(width, bounds.min()[0]),
            fy.mul_add(height, bounds.min()[1]),
            fz.mul_add(length, bounds.min()[2]),
        ]
    };
    // A round piece of `sides` about `(fx, fz)`, `radius` a share of the width at its wider
    // end, from `y[0]` to `y[1]`; its top is `top` times its foot, and an apex at 0.
    let round = |[fx, fz]: [f32; 2], radius: f32, y: [f32; 2], sides: usize, top: f32| {
        let wide = radius * top.max(1.0);
        let spec = PrismSpec {
            sides,
            top_radius: top,
            phase_radians: 0.0,
            side_shading: SideShading::Faceted,
            bottom_cap: BottomCap::Open,
        };
        Box3::try_new(
            at(fx - wide, y[0], fz - wide),
            at(fx + wide, y[1], fz + wide),
        )
        .map(|b| prism(spec).fit_box(b))
    };

    let mut frame = Model::new();
    for [lo, hi] in [
        [[0.0, 0.0], [1.0, 0.08]],
        [[0.0, 0.92], [1.0, 1.0]],
        [[0.0, 0.08], [0.08, 0.92]],
        [[0.92, 0.08], [1.0, 0.92]],
    ] {
        push_box(
            &mut frame,
            at(lo[0], 0.0, lo[1]),
            at(hi[0], 0.489, hi[1]),
            swatch::GREEN,
        );
    }
    m.try_add(budget, frame);
    m.try_add_box(
        budget,
        at(0.08, 0.0, 0.08),
        at(0.92, 0.332, 0.92),
        swatch::SAND,
    );

    let bucket = [0.30, 0.66];
    let mut pail = Model::new();
    if let Ok(solid) = round(bucket, 0.09, [0.332, 0.762], 10, 1.35) {
        pail.add(solid, swatch::BLUE, Look::Flat);
    }
    m.try_add(budget, pail);
    let mut filling = Model::new();
    if let Ok(solid) = round(bucket, 0.10, [0.772, 0.880], 10, 0.0) {
        filling.add(solid, swatch::SAND.darker(0.08), Look::Flat);
    }
    m.try_add(budget, filling);

    // The shovel stands in the sand, leaning back, under a crossbar grip.
    let ring = |y: f32, fx: f32, fz: f32, half: [f32; 2]| {
        vec![
            at(fx - half[0], y, fz - half[1]),
            at(fx + half[0], y, fz - half[1]),
            at(fx + half[0], y, fz + half[1]),
            at(fx - half[0], y, fz + half[1]),
        ]
    };
    let mut shovel = Model::new();
    if let Ok(blade) = Solid::loft(
        &[
            ring(0.293, 0.66, 0.34, [0.045, 0.012]),
            ring(0.528, 0.70, 0.32, [0.07, 0.015]),
        ],
        Caps::Both,
        SideShading::Faceted,
    ) {
        shovel.add(blade, swatch::RED, Look::Flat);
    }
    let across = [0.0, 0.0, 1.0];
    for (from, to) in [
        (at(0.70, 0.508, 0.32), at(0.79, 0.899, 0.28)),
        (at(0.74, 0.899, 0.28), at(0.84, 0.899, 0.28)),
    ] {
        shovel.add(
            Solid::beam(from, to, across, 0.014 * width),
            swatch::RED,
            Look::Flat,
        );
    }
    m.try_add(budget, shovel);

    let mut handle = Model::new();
    let [fx, fz] = bucket;
    let bail = [
        at(fx - 0.12, 0.743, fz),
        at(fx - 0.07, 0.968, fz),
        at(fx + 0.07, 0.968, fz),
        at(fx + 0.12, 0.743, fz),
    ];
    for (from, to) in bail.iter().zip(bail.iter().skip(1)) {
        handle.add(
            Solid::beam(*from, *to, across, 0.010 * width),
            swatch::BLUE.lighter(HANDLE_TINT),
            Look::Flat,
        );
    }
    m.try_add(budget, handle);

    // Corner seats on two opposite corners, and two low heaps of sand.
    let mut seats = Model::new();
    for [corner, along_x, along_z] in [
        [[0.0, 0.0], [0.24, 0.0], [0.0, 0.24]],
        [[1.0, 1.0], [0.76, 1.0], [1.0, 0.76]],
    ] {
        let points = [corner, along_x, along_z].map(|[fx, fz]| at(fx, 0.489, fz));
        let lifted = points.map(|[px, _, pz]| [px, at(0.0, 0.567, 0.0)[1], pz]);
        if let Ok(seat) = Solid::loft(
            &[points.to_vec(), lifted.to_vec()],
            Caps::Both,
            SideShading::Faceted,
        ) {
            seats.add(seat, swatch::GREEN.lighter(0.2), Look::Flat);
        }
    }
    m.try_add(budget, seats);
    let mut heaps = Model::new();
    for (centre, radius, high) in [([0.62, 0.68], 0.17, 0.459), ([0.32, 0.30], 0.14, 0.420)] {
        if let Ok(solid) = round(centre, radius, [0.332, high], 7, 0.0) {
            heaps.add(solid, swatch::SAND.darker(0.08), Look::Flat);
        }
    }
    m.try_add(budget, heaps);

    // Paint, so its level faces are neither lawn nor water in the modern look.
    let paint = [
        swatch::GREEN,
        swatch::GREEN.lighter(0.2),
        swatch::BLUE,
        swatch::BLUE.lighter(HANDLE_TINT),
        swatch::RED,
    ];
    m.ground(GroundKind::Plain, |rgb| paint.iter().any(|c| c.0 == rgb));
}

/// Builds the picnic table into `m`, spending from `budget` in piece order.
///
/// The table top is five planks with chamfered ends and chamfered end boards under them; two
/// benches of two planks each flank it. Each end stands on a splayed trestle — a tapered centre
/// post between a foot beam and a seat beam — never crossed legs, and a ridge brace runs along
/// `z` below the top. The outer bench planks, one top plank and the foot beams go in first, so a
/// floor budget still fills the box on every axis.
fn picnic_table(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let at = |fx: f32, fy: f32, fz: f32| {
        let [width, height, length] = bounds.size();
        [
            fx.mul_add(width, bounds.min()[0]),
            fy.mul_add(height, bounds.min()[1]),
            fz.mul_add(length, bounds.min()[2]),
        ]
    };
    let bench_colour = swatch::WOOD.darker(0.18);
    // The box extremes first: both outer bench planks, the middle top plank and the foot beams.
    add_taper(
        m,
        budget,
        at(0.0, 0.52, 0.04),
        at(0.095, 0.60, 0.96),
        [0.0, 0.0, 0.10, 0.10],
        bench_colour,
    );
    add_taper(
        m,
        budget,
        at(0.905, 0.52, 0.04),
        at(1.0, 0.60, 0.96),
        [0.0, 0.0, 0.10, 0.10],
        bench_colour,
    );
    let plank_w = 0.094f32;
    let pitch = (0.52 - plank_w) / 4.0;
    let top_lo = |i: u32| 0.24 + pitch * i as f32;
    add_taper(
        m,
        budget,
        at(top_lo(2), 0.90, 0.04),
        at(top_lo(2) + plank_w, 1.0, 0.96),
        [0.0, 0.0, 0.10, 0.10],
        swatch::WOOD,
    );
    for (z0, z1) in [(0.0f32, 0.10f32), (0.90, 1.0)] {
        add_taper(
            m,
            budget,
            at(0.08, 0.0, z0),
            at(0.92, 0.10, z1),
            [0.15, 0.15, 0.0, 0.0],
            swatch::DARK_WOOD,
        );
    }
    // One tapered centre post per end, splayed wider at its foot, carrying a seat beam.
    for (z0, z1) in [(0.01f32, 0.09f32), (0.91, 0.99)] {
        m.try_add_solid(
            budget,
            taper_box([0.25; 4], true).fit(at(0.44, 0.10, z0), at(0.56, 0.90, z1)),
            swatch::DARK_WOOD,
            Look::Flat,
        );
        add_taper(
            m,
            budget,
            at(0.02, 0.44, z0),
            at(0.98, 0.52, z1),
            [0.15, 0.15, 0.0, 0.0],
            swatch::DARK_WOOD,
        );
    }
    add_taper(
        m,
        budget,
        at(0.46, 0.80, 0.05),
        at(0.54, 0.90, 0.95),
        [0.0, 0.0, 0.20, 0.20],
        swatch::DARK_WOOD,
    );
    for (z0, z1) in [(0.02f32, 0.08f32), (0.92, 0.98)] {
        add_taper(
            m,
            budget,
            at(0.22, 0.84, z0),
            at(0.78, 0.90, z1),
            [0.18, 0.18, 0.0, 0.0],
            swatch::DARK_WOOD,
        );
    }
    for i in 0..5u32 {
        if i == 2 {
            continue;
        }
        add_taper(
            m,
            budget,
            at(top_lo(i), 0.90, 0.04),
            at(top_lo(i) + plank_w, 1.0, 0.96),
            [0.0, 0.0, 0.10, 0.10],
            swatch::WOOD,
        );
    }
    for (x0, x1) in [(0.105f32, 0.20f32), (0.80, 0.905)] {
        add_taper(
            m,
            budget,
            at(x0, 0.52, 0.04),
            at(x1, 0.60, 0.96),
            [0.0, 0.0, 0.10, 0.10],
            bench_colour,
        );
    }
}

/// Adds a closed flat-shaded box from `lo` to `hi` to `model`, ignoring an invalid box.
fn push_box(model: &mut Model, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return;
    };
    model.add(Solid::box_(bounds), colour, Look::Flat);
}

/// Adds a closed tapered box (its top pulled in by `insets`) from `lo` to `hi` when
/// `budget` can pay for it, so planks and beams get chamfered ends instead of plain box ends.
fn add_taper(
    m: &mut Model,
    budget: &mut Budget,
    lo: [f32; 3],
    hi: [f32; 3],
    insets: [f32; 4],
    colour: Colour,
) {
    m.try_add_solid(
        budget,
        taper_box(insets, true).fit(lo, hi),
        colour,
        Look::Flat,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_overlap::coplanar_colour_overlaps;
    use crate::testing::{CheckOpts, check_recipe, check_rows, corners_in, recipe_case, toml_row};
    use stunt_core::world::OpenModelMesh;

    const SLIDE_ROW: &str = r#"{ kind = "slide" }"#;
    const SANDBOX_ROW: &str = r#"{ kind = "sandbox" }"#;
    const PICNIC_ROW: &str = r#"{ kind = "picnic_table" }"#;
    const GOALPOSTS_ROW: &str = r#"{ kind = "goalposts" }"#;
    const SWING_ROW: &str = r#"{ kind = "swing" }"#;
    const BEACH_COURT_ROW: &str = r#"{ kind = "beach_court" }"#;
    const ADVERT_BENCH_ROW: &str = r#"{ kind = "bench", style = "advert" }"#;
    const BEAM_BENCH_ROW: &str = r#"{ kind = "bench", style = "beam" }"#;
    const SLATTED_BENCH_ROW: &str = r#"{ kind = "bench", style = "slatted" }"#;
    const FERRIS_WHEEL_ROW: &str = r#"{ kind = "ferris_wheel" }"#;
    const FOUNTAIN_ROW: &str = r#"{ kind = "fountain" }"#;
    const SEESAW_ROW: &str = r#"{ kind = "seesaw" }"#;
    const SPRING_RIDER_ROW: &str = r#"{ kind = "spring_rider" }"#;
    const WATER_SLIDE_ROW: &str = r#"{ kind = "water_slide" }"#;

    fn site(size: [f32; 3], budget: u32) -> Site {
        Site {
            size,
            seed: 0,
            budget,
        }
    }

    fn mesh_bounds(mesh: &OpenModelMesh) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for (corners, _) in &mesh.triangles {
            for p in corners {
                for axis in 0..3 {
                    lo[axis] = lo[axis].min(p[axis]);
                    hi[axis] = hi[axis].max(p[axis]);
                }
            }
        }
        (lo, hi)
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        let cases = [
            recipe_case("sandbox", SANDBOX_ROW),
            recipe_case("picnic-table", PICNIC_ROW),
            recipe_case("goalposts", GOALPOSTS_ROW),
            recipe_case("beach_court", BEACH_COURT_ROW),
            recipe_case("advert_bench", ADVERT_BENCH_ROW),
            recipe_case("beam_bench", BEAM_BENCH_ROW),
            recipe_case("slatted_bench", SLATTED_BENCH_ROW),
            recipe_case("ferris_wheel", FERRIS_WHEEL_ROW),
            recipe_case("fountain", FOUNTAIN_ROW),
            recipe_case("seesaw", SEESAW_ROW),
            recipe_case("spring_rider", SPRING_RIDER_ROW),
            recipe_case("water_slide", WATER_SLIDE_ROW),
        ];
        check_recipe::<Playground>(
            &cases,
            &[
                (36, 0),
                (85, 0),
                (64, 0),
                (20, 2),
                (40, 0),
                (42, 0),
                (10, 0),
                (46, 0),
                (24, 0),
                (144, 0),
                (390, 0),
                (60, 0),
                (127, 0),
                (111, 0),
            ],
            CheckOpts {
                fit: Playground::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_slide_and_swing_fill_their_rows_boxes() {
        check_rows::<Playground>(
            &[
                (
                    recipe_case("slide", SLIDE_ROW),
                    &[([0.24, 1.03, 1.34], (36, 0))],
                ),
                (
                    recipe_case("swing", SWING_ROW),
                    &[([1.46, 0.98, 0.74], (40, 0))],
                ),
            ],
            CheckOpts {
                fit: Playground::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn slide_climbs_from_its_run_out_to_a_railed_platform() {
        let size = [0.24, 1.03, 1.34];
        let mesh = build_row(Playground::NAME, toml_row(SLIDE_ROW), &site(size, 1740))
            .expect("slide builds");
        let (lo, hi) = mesh_bounds(&mesh);
        let height = size[1];
        let length = hi[2] - lo[2];
        let red = RED.0;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (p, colour) in corners.iter().zip(colours) {
                if p[1] > 0.90 * height {
                    assert!(
                        p[2] < lo[2] + 0.30 * length,
                        "high corner away from the ladder: {p:?}",
                    );
                }
                if *colour == red && p[2] > lo[2] + 0.90 * length {
                    assert!(
                        p[1] < 0.15 * height,
                        "high red corner at the run-out: {p:?}",
                    );
                }
            }
        }
    }

    #[test]
    fn slide_is_z_long() {
        let size = [0.24, 1.03, 1.34];
        let mesh = build_row(Playground::NAME, toml_row(SLIDE_ROW), &site(size, 1740))
            .expect("slide builds");
        let (lo, hi) = mesh_bounds(&mesh);
        let x_span = hi[0] - lo[0];
        let z_span = hi[2] - lo[2];
        assert!(
            z_span > 3.0 * x_span,
            "z span {z_span} should be more than three times x span {x_span}"
        );
    }

    #[test]
    fn sandbox_holds_its_sand_inside_a_green_frame_with_a_bucket_and_shovel() {
        let size = [0.66, 0.20, 0.66];
        let mesh = build_row(
            Playground::NAME,
            toml_row(SANDBOX_ROW),
            &site(size, budget(85, 0)),
        )
        .expect("sandbox builds");
        let (lo, hi) = mesh_bounds(&mesh);
        let top = |points: &[[f32; 3]]| points.iter().fold(0.0f32, |high, p| high.max(p[1]));
        let frame = corners_in(&mesh, swatch::GREEN);
        for axis in [0, 2] {
            assert!(frame.iter().any(|p| (p[axis] - lo[axis]).abs() < 1e-4));
            assert!(frame.iter().any(|p| (p[axis] - hi[axis]).abs() < 1e-4));
        }
        let sand = corners_in(&mesh, swatch::SAND);
        assert!(sand.iter().any(|p| p[1] < top(&frame)), "the sand bed");
        for (name, colour) in [("bucket", swatch::BLUE), ("shovel", swatch::RED)] {
            let points = corners_in(&mesh, colour);
            assert!(
                top(&points) > top(&frame),
                "the {name} stands over the frame"
            );
        }
        let handle = corners_in(&mesh, swatch::BLUE.lighter(HANDLE_TINT));
        assert!((top(&handle) - hi[1]).abs() < 1e-4, "the handle is on top");
    }

    #[test]
    fn picnic_table_puts_its_top_over_two_benches_on_dark_trestles() {
        let size = [0.80, 0.40, 1.12];
        let mesh = build_row(Playground::NAME, toml_row(PICNIC_ROW), &site(size, 640))
            .expect("table builds");
        let (lo, hi) = mesh_bounds(&mesh);
        let top = corners_in(&mesh, swatch::WOOD);
        assert!(!top.is_empty(), "the table top");
        assert!(
            top.iter().all(|p| p[1] > lo[1] + 0.85 * (hi[1] - lo[1])),
            "the top sits high: {:?}",
            top.iter().map(|p| p[1]).fold(0.0f32, f32::max)
        );
        assert!((top.iter().map(|p| p[1]).fold(0.0f32, f32::max) - hi[1]).abs() < 1e-4);
        let benches = corners_in(&mesh, swatch::WOOD.darker(0.18));
        assert!(!benches.is_empty(), "the benches");
        for p in &benches {
            let fy = (p[1] - lo[1]) / (hi[1] - lo[1]);
            assert!(
                (0.50..=0.62).contains(&fy),
                "bench plank out of its band at y share {fy}: {p:?}"
            );
        }
        assert!(
            benches.iter().any(|p| (p[0] - lo[0]).abs() < 1e-4),
            "a bench reaches the left edge"
        );
        assert!(
            benches.iter().any(|p| (p[0] - hi[0]).abs() < 1e-4),
            "a bench reaches the right edge"
        );
        let frame = corners_in(&mesh, swatch::DARK_WOOD);
        assert!(!frame.is_empty(), "the trestle frame");
        assert!(
            frame.iter().any(|p| (p[1] - lo[1]).abs() < 1e-4),
            "the trestles stand on the floor"
        );
        assert!(
            frame
                .iter()
                .any(|p| (p[0] - lo[0]) < 0.1 * size[0] && (p[2] - lo[2]).abs() < 1e-4),
            "a trestle foot beam at the back end"
        );
    }

    #[test]
    fn goalposts_and_swing_have_no_flickering_faces() {
        for (row, size, triangles) in [
            (GOALPOSTS_ROW, [4.0, 5.0, 0.12], budget(20, 2)),
            (SWING_ROW, [1.46, 0.98, 0.74], budget(40, 0)),
        ] {
            let mesh = build_row(Playground::NAME, toml_row(row), &site(size, triangles))
                .expect("row builds");
            assert_eq!(
                coplanar_colour_overlaps(&mesh, 1e-4),
                Vec::<String>::new(),
                "{row}"
            );
        }
    }

    #[test]
    fn goalposts_leave_the_mouth_open_and_draw_every_piece_at_the_row_budget() {
        let size = [4.0, 5.0, 0.12];
        let mesh = build_row(
            Playground::NAME,
            toml_row(GOALPOSTS_ROW),
            &site(size, budget(20, 2)),
        )
        .expect("goalposts build");
        assert!(!mesh.triangles.is_empty(), "the goalposts");
        // Each triangle's bounds, not only its corners: a panel across the mouth has every
        // corner outside it.
        for (corners, _) in &mesh.triangles {
            let lo = |axis: usize| corners.iter().fold(f32::INFINITY, |v, p| v.min(p[axis]));
            let hi = |axis: usize| {
                corners
                    .iter()
                    .fold(f32::NEG_INFINITY, |v, p| v.max(p[axis]))
            };
            assert!(
                !(lo(0) < 1.6 && hi(0) > -1.6 && hi(1) > 1.8),
                "triangle in the goal mouth: {corners:?}",
            );
        }
        let generous = build_row(Playground::NAME, toml_row(GOALPOSTS_ROW), &site(size, 2000))
            .expect("goalposts build");
        assert_eq!(
            mesh.triangles.len(),
            generous.triangles.len(),
            "every piece is drawn at the row budget"
        );
    }

    #[test]
    fn swing_hangs_each_seat_under_the_beam_on_ropes() {
        let size = [1.46, 0.98, 0.74];
        let mesh = build_row(
            Playground::NAME,
            toml_row(SWING_ROW),
            &site(size, budget(40, 0)),
        )
        .expect("swing builds");
        assert!(!mesh.triangles.is_empty(), "the swing set");
        for (name, colour) in [("tyre seat", swatch::TYRE), ("plank seats", swatch::RED)] {
            let points = corners_in(&mesh, colour);
            assert!(!points.is_empty(), "the {name}");
            for p in &points {
                assert!(
                    p[1] > 0.15 * size[1] && p[1] < 0.5 * size[1],
                    "{name} vertex out of its hanging band: {p:?}",
                );
            }
        }
        let ropes = corners_in(&mesh, swatch::CHROME);
        assert!(!ropes.is_empty(), "the ropes");
        assert!(
            ropes.iter().any(|p| p[1] < 0.35 * size[1]),
            "the ropes reach down to the seats"
        );
        assert!(
            ropes.iter().any(|p| p[1] > 0.9 * size[1]),
            "the ropes reach up to the beam"
        );
        let generous = build_row(Playground::NAME, toml_row(SWING_ROW), &site(size, 2000))
            .expect("swing builds");
        assert_eq!(
            mesh.triangles.len(),
            generous.triangles.len(),
            "every piece is drawn at the row budget"
        );
    }
}
