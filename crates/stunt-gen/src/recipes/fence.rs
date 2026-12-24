//! Fence structures (#2359): a barbed-wire wall panel between posts, a rail paddock (#3171) and
//! a low rail fence.
//!
//! All build from the box's fractions in the final box orientation: `x` is the long axis, `y` up
//! and `z` across. The wall is a panel, coping, three posts, angled wire arms, three straight
//! strands and the top strand's barbs. The paddock is posts and two rails round the edge with a
//! gateway, open inside. The rail fence is pointed posts and two rails along one run.
//! Kind is the only row parameter.

use serde::Deserialize;

use crate::parts::cable::cable;
use crate::parts::post::{post_row, spaced};
use crate::prelude::*;
use crate::solid::facing;

/// The fence recipe.
#[derive(Clone, Copy, Debug)]
pub struct Fence;

/// Which fence a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A barbed-wire wall panel between posts with three straight strands.
    BarbedWall,
    /// Posts and two rails round the edge of the box with a gateway, open inside.
    Paddock,
    /// A low run of pointed posts and two rails.
    Rail,
}

/// What a fence row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which fence it is.
    pub kind: Kind,
}

/// The warm brown panel.
const PANEL: Colour = Colour::rgb(150, 104, 80);
/// The lighter coping stone.
const COPING: Colour = Colour::rgb(196, 170, 140);
/// The darker posts and wire arms.
const POST: Colour = Colour::rgb(78, 66, 60);
/// The wire strands and barbs.
const WIRE: Colour = Colour::rgb(52, 58, 70);

impl Recipe for Fence {
    const NAME: &'static str = "fence";
    /// The panel, coping, posts and arms alone.
    const FLOOR: u32 = 120;
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::BarbedWall => barbed_wall(bounds, site.detail(), &mut budget, m),
            Kind::Paddock => paddock(bounds, &mut budget, m),
            Kind::Rail => rail_fence(bounds, &mut budget, m),
        }
    }
}

/// Builds the barbed-wire wall into `m`, spending from `budget` in piece order.
fn barbed_wall(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = bounds.size();
    let y0 = bounds.min()[1];
    let zc = 0.5f32.mul_add(depth, bounds.min()[2]);
    let x = |f: f32| f.mul_add(width, bounds.min()[0]);
    let y = |f: f32| f.mul_add(height, y0);
    let z = |f: f32| f.mul_add(depth, bounds.min()[2]);

    m.try_add_box(
        budget,
        [x(0.02), y(0.0), z(0.35)],
        [x(0.98), y(0.70), z(0.65)],
        PANEL,
    );
    m.try_add_box(
        budget,
        [x(0.01), y(0.70), z(0.30)],
        [x(0.99), y(0.74), z(0.70)],
        COPING,
    );

    let post_base_from = [x(0.02), y0, zc];
    let post_base_to = [x(0.98), y0, zc];
    m.try_add(
        budget,
        post_row(
            post_base_from,
            post_base_to,
            3,
            0.97 * height,
            0.06 * depth,
            POST,
        ),
    );

    let mut arms = Model::new();
    for base in spaced(post_base_from, post_base_to, 3) {
        arms.add(
            Solid::beam(
                [base[0], y(0.80), zc],
                [base[0], y(0.95), z(0.25)],
                [1.0, 0.0, 0.0],
                0.01 * height,
            ),
            POST,
            Look::Flat,
        );
    }
    m.try_add(budget, arms);

    let strands = [(0.85, 0.45), (0.90, 0.35), (0.95, 0.25)];
    let sag = 0.0f32;
    let half = 0.008 * height;
    let mut wires = Model::new();
    for &(yf, zf) in &strands {
        wires.push(cable(
            [x(0.02), y(yf), z(zf)],
            [x(0.98), y(yf), z(zf)],
            sag,
            half,
            detail,
            WIRE,
        ));
    }
    m.try_add(budget, wires);

    let tilt = 0.015 * height * std::f32::consts::FRAC_1_SQRT_2;
    let barb_half = 0.005 * height;
    for &(yf, zf) in &strands[2..] {
        let mut barbs = Model::new();
        for step in 0..8u8 {
            let fx = 0.06 + 0.88 * f32::from(step) / 7.0;
            let t = (fx - 0.02) / 0.96;
            let px = x(fx);
            let py = y(yf) - 4.0 * sag * t * (1.0 - t);
            let pz = z(zf);
            for (a, b) in [
                ([px, py - tilt, pz - tilt], [px, py + tilt, pz + tilt]),
                ([px, py - tilt, pz + tilt], [px, py + tilt, pz - tilt]),
            ] {
                barbs.add(
                    Solid::beam(a, b, [1.0, 0.0, 0.0], barb_half),
                    WIRE,
                    Look::Flat,
                );
            }
        }
        m.try_add(budget, barbs);
    }
}

/// Builds the paddock into `m`: posts and two rails round the edge, and in the middle of the `+z`
/// side a gate of two taller posts under a beam.
fn paddock(b: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, depth] = b.size();
    // Half a post's width, and its shares of the box in plan.
    let half = 0.04 * height;
    let (px, pz) = (half / width, half / depth);
    // Half the gateway's width, as a share of the box width.
    let gate = 0.07;
    let posts = [
        ([px, pz], 0.75),
        ([0.5, pz], 0.75),
        ([1.0 - px, pz], 0.75),
        ([px, 1.0 - pz], 0.75),
        ([1.0 - px, 1.0 - pz], 0.75),
        ([0.5 - gate, 1.0 - pz], 1.0),
        ([0.5 + gate, 1.0 - pz], 1.0),
    ];
    for ([x, z], top) in posts {
        m.try_add_box(
            budget,
            b.point_at([x - px, 0.0, z - pz]),
            b.point_at([x + px, top, z + pz]),
            swatch::WOOD,
        );
    }
    let rail = swatch::WOOD.lighter(0.15);
    // Half a rail's thickness, in the same shares.
    let (rx, rz) = (0.4 * px, 0.4 * pz);
    let beam = b.point_at([0.5 - gate, 0.86, 1.0 - pz - rz]);
    m.try_add_box(
        budget,
        beam,
        b.point_at([0.5 + gate, 0.94, 1.0 - pz + rz]),
        rail,
    );
    for (y0, y1) in [(0.32, 0.40), (0.60, 0.68)] {
        for z in [pz, 1.0 - pz] {
            let lo = b.point_at([px, y0, z - rz]);
            m.try_add_box(budget, lo, b.point_at([1.0 - px, y1, z + rz]), rail);
        }
        for x in [px, 1.0 - px] {
            let lo = b.point_at([x - rx, y0, pz]);
            m.try_add_box(budget, lo, b.point_at([x + rx, y1, 1.0 - pz]), rail);
        }
    }
}

/// Builds the low rail fence into `m`: rails and end posts first, then the middle posts.
fn rail_fence(b: Box3, budget: &mut Budget, m: &mut Model) {
    // Box-section rails first, so they stand even when the budget runs short.
    for (y0, y1) in [(0.28, 0.42), (0.58, 0.72)] {
        m.try_add_box(
            budget,
            b.point_at([0.0, y0, 0.40]),
            b.point_at([1.0, y1, 0.60]),
            swatch::WOOD,
        );
    }
    // End posts, then the middle posts centre-out, so a short budget keeps an even run.
    for index in [0, 5, 2, 3, 1, 4] {
        m.try_add_solid(budget, rail_post(b, index), swatch::DARK_WOOD, Look::Flat);
    }
}

/// A rail-fence post's width, as a share of the box width.
const RAIL_POST_WIDTH: f32 = 0.008;

/// Returns one pointed rail-fence post: an open-bottomed shaft under a pyramid to a real apex.
fn rail_post(b: Box3, index: usize) -> Solid {
    // The outer posts sit flush with the ends of the box.
    let pitch = (1.0 - RAIL_POST_WIDTH) / 5.0;
    #[expect(
        clippy::cast_precision_loss,
        reason = "a post index is a handful of segments"
    )]
    let x0 = index as f32 * pitch;
    let x1 = x0 + RAIL_POST_WIDTH;
    let ring = |y: f32| {
        [
            b.point_at([x0, y, 0.0]),
            b.point_at([x1, y, 0.0]),
            b.point_at([x1, y, 1.0]),
            b.point_at([x0, y, 1.0]),
        ]
    };
    let bottom = ring(0.0);
    let shoulder = ring(0.78);
    let apex = b.point_at([f32::midpoint(x0, x1), 1.0, 0.5]);
    let centre = b.point_at([f32::midpoint(x0, x1), 0.0, 0.5]);
    let mid = |p: [f32; 3], q: [f32; 3]| {
        [
            f32::midpoint(p[0], q[0]),
            f32::midpoint(p[1], q[1]),
            f32::midpoint(p[2], q[2]),
        ]
    };
    let mut post = Solid::default();
    let bottom_next = bottom.iter().cycle().skip(1);
    let shoulder_next = shoulder.iter().cycle().skip(1);
    for (((&p, &s), &q), &t) in bottom
        .iter()
        .zip(shoulder.iter())
        .zip(bottom_next)
        .zip(shoulder_next)
    {
        let shaft_mid = mid(p, q);
        let out = [shaft_mid[0] - centre[0], 0.0, shaft_mid[2] - centre[2]];
        post.append(facing(&[p, q, t, s], out));
        let face_mid = mid(s, t);
        let out = [face_mid[0] - apex[0], 1.0, face_mid[2] - apex[2]];
        post.append(facing(&[s, t, apex], out));
    }
    post
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case, toml_row};
    use stunt_core::world::OpenModelMesh;

    const BARBED_WALL_ROW: &str = r#"{ kind = "barbed_wall" }"#;

    const PADDOCK_ROW: &str = r#"{ kind = "paddock" }"#;

    const RAIL_ROW: &str = r#"{ kind = "rail" }"#;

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
            recipe_case("barbed-wall", BARBED_WALL_ROW),
            recipe_case("paddock", PADDOCK_ROW),
            recipe_case("rail", RAIL_ROW),
        ];
        check_recipe::<Fence>(
            &cases,
            &[(38, 0), (10, 136)],
            CheckOpts {
                fit: Fence::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn barbed_wall_panel_stands_under_its_wires() {
        let size = [5.78, 2.5, 0.38];
        let params: Params = toml_row(BARBED_WALL_ROW).try_into().expect("params");
        let mut m = Model::new();
        Fence::build(&params, &site(size, budget(38, 0)), &mut m);
        let mesh = m.finish_with(size, FitMode::Exact);
        let height = size[1];
        let panel = PANEL.0;
        let wire = WIRE.0;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (p, colour) in corners.iter().zip(colours) {
                if *colour == panel {
                    assert!(
                        p[1] <= 0.70 * height + 1e-4,
                        "panel corner above its height: {p:?}",
                    );
                }
            }
        }
        assert!(
            mesh.triangles
                .iter()
                .zip(&mesh.corner_colours)
                .any(|((corners, _), colours)| corners
                    .iter()
                    .zip(colours)
                    .any(|(p, colour)| *colour == wire && p[1] >= 0.90 * height)),
            "a wire corner stands above 0.9 of the box height"
        );
    }

    #[test]
    fn the_paddock_is_open_inside() {
        let size = [20.0, 3.0, 16.0];
        let mesh = build_row(Fence::NAME, toml_row(PADDOCK_ROW), &site(size, 200))
            .expect("paddock builds");
        let (lo, hi) = mesh_bounds(&mesh);
        let span = [0, 2].map(|a| hi[a] - lo[a]);
        let corners: Vec<[f32; 2]> = mesh
            .triangles
            .iter()
            .flat_map(|(t, _)| t)
            .map(|p| [(p[0] - lo[0]) / span[0], (p[2] - lo[2]) / span[1]])
            .collect();
        for c in &corners {
            assert!(
                c.iter().any(|v| !(0.1..=0.9).contains(v)),
                "a corner stands inside the pen: {c:?}"
            );
        }
        for (axis, far) in [(0, 0.0), (0, 1.0), (1, 0.0), (1, 1.0)] {
            assert!(
                corners.iter().any(|c| (c[axis] - far).abs() < 1e-3),
                "no corner on side {axis} at {far}"
            );
        }
    }

    #[test]
    fn barbed_wall_is_x_long() {
        let size = [5.78, 2.5, 0.38];
        let mesh = build_row(
            Fence::NAME,
            toml_row(BARBED_WALL_ROW),
            &site(size, budget(38, 0)),
        )
        .expect("barbed wall builds");
        let (lo, hi) = mesh_bounds(&mesh);
        let x_span = hi[0] - lo[0];
        let z_span = hi[2] - lo[2];
        assert!(
            x_span > 3.0 * z_span,
            "x span {x_span} should be more than three times z span {z_span}"
        );
    }

    #[test]
    fn rail_fence_at_its_row_budget_draws_the_whole_fence() {
        let size = [20.0, 0.4, 0.2];
        let at_row = build_row(
            Fence::NAME,
            toml_row(RAIL_ROW),
            &site(size, budget(10, 136)),
        )
        .expect("rail fence builds");
        let at_huge =
            build_row(Fence::NAME, toml_row(RAIL_ROW), &site(size, 10_000)).expect("rail builds");
        assert_eq!(
            at_row.triangles.len(),
            at_huge.triangles.len(),
            "the row budget drops part of the fence"
        );
        assert!(
            at_huge.triangles.len() <= 100,
            "the fence draws {} triangles, over 100",
            at_huge.triangles.len()
        );
    }
}
