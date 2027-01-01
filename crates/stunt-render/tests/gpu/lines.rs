//! Verifies that SOD lines (`MOVETO`/`ZLINETO`) draw one Mode 13h pixel wide at any distance,
//! decoded from synthetic shapes and read from `RenderedPage`.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{
    RANGES, Shot, assert_winners, film, film_with_sky, push_mesh, shoot, vertex,
};
use crate::modern::pixel;
use crate::scene_renderer::world_of;

use std::collections::{BTreeSet, HashMap};

use stunt_core::contracts::{
    ActorTransform, CameraTransform, DecodeMode, NodeKind, PaletteControls, SCENERY_OCEAN,
    SCENERY_PROP, SodModelIr, SodVertex, VisibilityCondition,
};
use stunt_core::scene::FilmScene;
use stunt_core::sod::{
    OP_COLOR, OP_ID, OP_LINECOL, OP_MOVETO, OP_POLYZ, OP_RETURN, OP_VECTORS, OP_ZLINETO, decode_sod,
};
use stunt_core::world::GROUND_NODE;
use stunt_render::{
    CameraController, LAYER_NONE, Look, ModernEffects, Offscreen, RenderOptions, RenderedPage,
};

const LINE_INDEX: u8 = 33;
const WALL_INDEX: u8 = 15;

/// A shape of one `ZLINETO` segment between two raw points, at scale 1.0.
fn line_shape(from: [i16; 3], to: [i16; 3]) -> SodModelIr {
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 2, 0];
    words.extend(from.iter().chain(&to).map(|&c| c.cast_unsigned()));
    words.extend([
        OP_LINECOL,
        u16::from(LINE_INDEX),
        OP_MOVETO,
        0,
        OP_ZLINETO,
        12,
        OP_RETURN,
    ]);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "LINE", None, DecodeMode::Strict).expect("the line shape decodes")
}

/// Renders the shape from `distance` metres down -Z on PLAYONE's 320x200 page with its
/// 185-row view, and returns the pixels the line covers as (column, row).
fn covered(ir: SodModelIr, distance: f32) -> Option<Vec<(usize, usize)>> {
    covered_by(&FilmScene::with_single_model(
        common::still_timeline(camera_at(distance)),
        common::as_decoded(ir),
    ))
}

/// The camera `distance` metres down +Z of the origin, looking at it.
fn camera_at(distance: f32) -> CameraTransform {
    CameraTransform {
        eye: [0.0, 0.0, distance],
        target: [0.0, 0.0, 0.0],
        fov_degrees: 45.0,
        roll_radians: 0.0,
        cut_from_previous: false,
        ..Default::default()
    }
}

/// [`covered`] for a whole scene.
fn covered_by(scene: &FilmScene) -> Option<Vec<(usize, usize)>> {
    covered_on(scene, Offscreen::new(320, 200).with_viewport_rows(185))
}

/// [`covered_by`] on `target`'s page.
fn covered_on(scene: &FilmScene, target: Offscreen) -> Option<Vec<(usize, usize)>> {
    let mut test = common::gpu_or_skip_offscreen(scene, target, RenderOptions::default())?;
    let page = test.draw(&scene.frame(0.0));
    let width = page.width() as usize;
    Some(
        page.layers()
            .iter()
            .zip(page.indices())
            .enumerate()
            .filter(|&(_, (&layer, &index))| layer != LAYER_NONE && index == LINE_INDEX)
            .map(|(at, _)| (at % width, at / width))
            .collect(),
    )
}

/// How many covered pixels fall on each value of one coordinate, over the values covered.
fn per_line(pixels: &[(usize, usize)], key: impl Fn(&(usize, usize)) -> usize) -> Vec<usize> {
    let lo = pixels
        .iter()
        .map(&key)
        .min()
        .expect("the line covers a pixel");
    let hi = pixels
        .iter()
        .map(&key)
        .max()
        .expect("the line covers a pixel");
    (lo..=hi)
        .map(|k| pixels.iter().filter(|p| key(p) == k).count())
        .collect()
}

#[test]
fn a_shallow_line_covers_one_pixel_per_column_near_and_far() {
    common::gpu_test(|| {
        // 40 m across, sloping 4 m: about 9 to 45 columns long between 1000 m and 200 m.
        for distance in [200.0, 1000.0] {
            let Some(pixels) = covered(line_shape([-20, -2, 0], [20, 2, 0]), distance) else {
                return;
            };
            let columns = per_line(&pixels, |&(x, _)| x);
            assert!(columns.len() >= 8, "{distance} m: {pixels:?}");
            assert!(
                columns.iter().all(|&n| n == 1),
                "{distance} m: one pixel in every column the line crosses, got {columns:?}"
            );
            let rows = per_line(&pixels, |&(_, y)| y);
            assert!(
                rows.iter().all(|&n| n > 0),
                "{distance} m: connected, {rows:?}"
            );
        }
    });
}

#[test]
fn a_steep_line_covers_one_pixel_per_row_near_and_far() {
    common::gpu_test(|| {
        for distance in [200.0, 1000.0] {
            let Some(pixels) = covered(line_shape([-1, -20, 0], [1, 20, 0]), distance) else {
                return;
            };
            let rows = per_line(&pixels, |&(_, y)| y);
            assert!(rows.len() >= 8, "{distance} m: {pixels:?}");
            assert!(
                rows.iter().all(|&n| n == 1),
                "{distance} m: one pixel in every row the line crosses, got {rows:?}"
            );
        }
    });
}

/// A world prop whose one triangle is the segment `from`..`to` with its third corner at `to`,
/// so it fills no pixel and only its line-list outline draws, the segment both ways.
fn world_segment(from: [f32; 3], to: [f32; 3]) -> stunt_core::world::World {
    let at = |p: [f32; 3]| vertex(p, [0.0, 0.0, 1.0], LINE_INDEX, SCENERY_PROP);
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    ir.vertices = vec![at(from), at(to), at(to)];
    push_mesh(&mut ir, "WORLD_PROP", 3, &[0, 1, 2], false);
    world_of(ir)
}

/// The pixels across a line's minor axis in each column (shallow) or row (steep) it crosses,
/// leaving out the two ends, which a brush stamp may shift by up to half its width.
fn widths(pixels: &[(usize, usize)], steep: bool) -> Vec<usize> {
    let mut counts = per_line(pixels, |&(x, y)| if steep { y } else { x });
    assert!(counts.len() >= 10, "the line is long enough: {pixels:?}");
    counts.pop();
    counts.remove(0);
    counts
}

/// A world prop's line-list outline is one Mode 13h column wide across its minor axis on any
/// page, as a shape's line quad is about (#1384): at least 1 page pixel in each column
/// (shallow) or row (steep) at 320x240 and 2 at 640x480, and at most one more, where the line
/// steps or, for a shallow quad, its Mode 13h row's height.
#[test]
fn world_and_shape_outlines_are_one_column_wide_at_1x_and_2x() {
    common::gpu_test(|| {
        let distance = 200.0;
        for (steep, from, to) in [
            (false, [-20i16, -2, 0], [20i16, 2, 0]),
            (true, [-1, -20, 0], [1, 20, 0]),
        ] {
            let world = FilmScene::new(
                common::still_timeline(camera_at(distance)),
                HashMap::new(),
                Some(world_segment(from.map(f32::from), to.map(f32::from))),
            );
            let shape = FilmScene::with_single_model(
                common::still_timeline(camera_at(distance)),
                line_shape(from, to),
            );
            for (width, height, want) in [(320, 240, 1), (640, 480, 2)] {
                for (label, scene) in [("world", &world), ("shape", &shape)] {
                    let Some(pixels) = covered_on(scene, Offscreen::new(width, height)) else {
                        return;
                    };
                    let got = widths(&pixels, steep);
                    assert!(
                        got.iter().min() == Some(&want) && got.iter().all(|&n| n <= want + 1),
                        "{label}, steep {steep}, {width}x{height}: {want} pixels across, got {got:?}"
                    );
                }
            }
        }
    });
}

/// Mode 13h pixels from the view's top left to the projection centre, as `playone_vertex`
/// (`mode13h.wgsl`) counts them on the 185-row view: `floor(0.5 / line_half_ndc)`.
const CENTRE_PIXEL: [i32; 2] = [160, 92];

/// Where the point in the plane z = 0 lies that `camera_at(distance)` projects `offset`
/// (pixels right and down from the projection centre, on the 185-row view).
fn at_offset(distance: f32, offset: [f32; 2]) -> [f32; 3] {
    let scene = FilmScene::with_single_model(
        common::still_timeline(camera_at(distance)),
        SodModelIr::new("NONE"),
    );
    let mut controller = CameraController::default();
    controller.set_authored_transform(scene.frame(0.0).view);
    controller.projection_y_scale = 200.0 / 185.0;
    let view_proj = controller.world_view_proj();
    // Pixels right and down per metre along x and y: half the view is 160 columns, 92.5 rows.
    let ndc = |p: glam::Vec3| {
        let clip = view_proj * p.extend(1.0);
        glam::Vec2::new(clip.x / clip.w, clip.y / clip.w)
    };
    let right = (ndc(glam::Vec3::X) - ndc(glam::Vec3::ZERO)).x * 160.0;
    let down = -(ndc(glam::Vec3::Y) - ndc(glam::Vec3::ZERO)).y * 92.5;
    [offset[0] / right, offset[1] / down, 0.0]
}

/// The pixel, as (column, row), `playone_vertex` puts a vertex projecting to `offset` on: its
/// offset from the projection centre truncated toward the centre.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test offset is a few hundred pixels at most"
)]
fn placed_pixel(offset: [f32; 2]) -> (i32, i32) {
    (
        CENTRE_PIXEL[0] + offset[0].trunc() as i32,
        CENTRE_PIXEL[1] + offset[1].trunc() as i32,
    )
}

/// Draws the triangle whose corners project to `offsets` (pixels right and down of the
/// projection centre, all truncating to one row) facing the eye (wound 2, 1, 0, corner 2 its
/// top) and facing away, and checks the first draws its placed row from corner 0's column to
/// corner 1's and the second draws nothing.
fn a_flat_triangle_draws_its_row_only_facing_the_eye(offsets: [[f32; 2]; 3]) {
    const DISTANCE: f32 = 1000.0;
    let corners = offsets.map(|offset| at_offset(DISTANCE, offset));
    let (left, row) = placed_pixel(offsets[0]);
    let (right, _) = placed_pixel(offsets[1]);
    let row = usize::try_from(row).expect("on the page");
    let span =
        usize::try_from(left).expect("on the page")..=usize::try_from(right).expect("on the page");
    for (indices, want) in [
        ([2, 1, 0], span.map(|column| (column, row)).collect()),
        ([0, 1, 2], Pixels::new()),
    ] {
        let Some(pixels) = covered(triangle(corners, indices), DISTANCE) else {
            return;
        };
        let got: Pixels = pixels.into_iter().collect();
        assert_eq!(got, want, "{indices:?}");
    }
}

/// A polygon facing away, a sliver 0.9 pixels high whose corners all truncate to one pixel
/// row, draws nothing. Placed on their pixels its corners lie on one line, so an outline cull
/// on placed points finds no facing and keeps every edge, drawing a streak its fill does not,
/// as `LAND` 529 did; the cull tests the corners' own projections, the polygon's true facing
/// (#1241).
#[test]
fn a_sliver_facing_away_that_placement_flattens_draws_no_outline() {
    common::gpu_test(|| {
        // The top corner's own projection lies above the row's centre, the other two below.
        a_flat_triangle_draws_its_row_only_facing_the_eye([[-20.3, 0.6], [20.3, 0.6], [0.3, -0.3]]);
    });
}

/// A thin polygon facing away draws nothing when placement moves its long edge past its apex:
/// the edge's corners lie 0.9 pixels below the row's centre and are placed on it, while the
/// apex lies 0.6 below, between the two. A cull on the placed edge and the apex's own
/// projection reverses that edge's facing, so facing away the edge's outline draws, and facing
/// the eye it is culled, which lost rows along `LAND` 34's runway (#1241).
#[test]
fn a_thin_polygon_facing_away_draws_no_outline_when_placement_crosses_its_apex() {
    common::gpu_test(|| {
        a_flat_triangle_draws_its_row_only_facing_the_eye([[-20.7, 0.9], [20.7, 0.9], [0.3, 0.6]]);
    });
}

/// A shape of one flat triangle 40 m across in the z = 0 plane, wound clockwise as seen from
/// +z (front-facing toward the test camera) when `front`, else anticlockwise.
fn triangle_shape(front: bool) -> SodModelIr {
    let corners = [[0.0, 20.0, 0.0], [20.0, -20.0, 0.0], [-20.0, -20.0, 0.0]];
    triangle(corners, if front { [0, 1, 2] } else { [0, 2, 1] })
}

/// A shape of one triangle with `corners`, wound in the order `indices`.
fn triangle(corners: [[f32; 3]; 3], indices: [u32; 3]) -> SodModelIr {
    let vertex = |position: [f32; 3]| SodVertex {
        position,
        normal: [0.0, 0.0, 1.0],
        palette_index: LINE_INDEX,
        flags: 0,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    let mut ir = SodModelIr::new("TRI");
    ir.vertices = corners.map(vertex).to_vec();
    ir.indices = indices.to_vec();
    let id = ir.allocate_node(
        "BASE",
        None,
        [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 3,
            index_offset: 0,
            index_count: 3,
            is_decal: false,
        },
    );
    if ir.root_nodes.is_empty() {
        ir.root_nodes = vec![id];
    }
    ir
}

/// A back-facing polygon's outline is culled with the polygon, as `PLAYONE` culls it, while a
/// front-facing one's is drawn (#686), near and while it spans a few pixels far away.
#[test]
fn only_a_front_facing_polygon_draws_its_outline() {
    common::gpu_test(|| {
        for distance in [200.0, 1500.0] {
            let Some(front) = covered(triangle_shape(true), distance) else {
                return;
            };
            assert!(
                !front.is_empty(),
                "{distance} m: the front-facing triangle draws"
            );
            let Some(back) = covered(triangle_shape(false), distance) else {
                return;
            };
            assert!(
                back.is_empty(),
                "{distance} m: the back-facing triangle and its outline draw nothing, got {back:?}"
            );
        }
    });
}

/// A polygon whose corners all truncate to the pixel under the projection centre draws that one
/// pixel when it faces the eye (#1027) and nothing when it faces away: the outline culls by the
/// corners' own projections, not by the placed points, which have no facing (#1241).
#[test]
fn a_polygon_within_one_pixel_draws_it_only_facing_the_eye() {
    common::gpu_test(|| {
        for (front, want) in [(true, vec![(160, 92)]), (false, vec![])] {
            let Some(pixels) = covered(triangle_shape(front), 5000.0) else {
                return;
            };
            assert_eq!(pixels, want, "front {front}");
        }
    });
}

/// A triangle seen edge-on, its plane through the eye, draws its outline as one unbroken line
/// whichever way it winds: its screen winding is rounding noise, so it is not culled (#717).
/// Without the exemption its corners disagree on the cull, breaking the line into dashes and
/// dragging slivers to the screen centre.
#[test]
fn an_edge_on_polygon_draws_its_outline_unbroken() {
    common::gpu_test(|| {
        let distance = 200.0;
        for height in [-30.0f32, -7.0, 11.0, 23.0] {
            // Two corners 40 m (50 columns) apart across the view, and the third halfway to
            // the eye on the ray through their midpoint: the plane holds the eye.
            let corners = [
                [-20.0, height, 0.0],
                [20.0, height, 0.0],
                [0.0, height / 2.0, distance / 2.0],
            ];
            for indices in [[0, 1, 2], [0, 2, 1]] {
                let Some(pixels) = covered(triangle(corners, indices), distance) else {
                    return;
                };
                assert!(
                    !pixels.is_empty(),
                    "{height} m, {indices:?}: the outline draws"
                );
                let rows = pixels.iter().map(|p| p.1);
                let (top, bottom) = (rows.clone().min().unwrap(), rows.max().unwrap());
                assert!(
                    bottom - top <= 1,
                    "{height} m, {indices:?}: the outline stays on its row, got rows {top}..={bottom}"
                );
                let columns = per_line(&pixels, |p| p.0);
                assert!(
                    columns.len() >= 48 && columns.iter().all(|&n| n >= 1),
                    "{height} m, {indices:?}: the outline is unbroken, got {columns:?}"
                );
            }
        }
    });
}

/// A triangle lying on the ground 10 m below an eye 100 m along +Z, whose third corner is 50 m
/// behind the eye, so the plane crosses the near plane. Drawn as an actor it is outlined; drawn
/// as ocean in the world mesh it is not, so the world render is the same triangle's fill alone.
const NEAR_PLANE_CORNERS: [[f32; 3]; 3] =
    [[-30.0, -10.0, 0.0], [30.0, -10.0, 0.0], [0.0, -10.0, 150.0]];

/// A set of covered pixels as (column, row).
type Pixels = BTreeSet<(usize, usize)>;

/// The pixels `corners` wound as `indices` cover as the fill of an ocean triangle, which has
/// no outline, and as an actor's outlined polygon, in that order.
fn fill_and_outlined(corners: [[f32; 3]; 3], indices: [u32; 3]) -> Option<(Pixels, Pixels)> {
    let timeline = || common::still_timeline(camera_at(100.0));
    let mut ground = triangle(corners, indices);
    for vertex in &mut ground.vertices {
        vertex.scenery_class = SCENERY_OCEAN;
    }
    let fill = covered_by(&FilmScene::new(
        timeline(),
        HashMap::new(),
        Some(world_of(ground)),
    ))?;
    let outlined = covered(triangle(corners, indices), 100.0)?;
    Some((fill.into_iter().collect(), outlined.into_iter().collect()))
}

/// A polygon that reaches behind the eye keeps its outline when it faces the eye and loses it
/// with the fill when it does not (#756): the cull's homogeneous determinant gives the
/// rasteriser's facing for the part in front of the eye, as it does for a polygon wholly in
/// front. A wrong sign would drop the outline beside a drawn polygon or draw it over a culled
/// one.
#[test]
fn a_polygon_across_the_near_plane_culls_its_outline_with_its_fill() {
    common::gpu_test(|| {
        let mut front_facing = 0;
        for indices in [[0, 1, 2], [0, 2, 1]] {
            let Some((fill, outlined)) = fill_and_outlined(NEAR_PLANE_CORNERS, indices) else {
                return;
            };
            if fill.is_empty() {
                assert!(
                    outlined.is_empty(),
                    "{indices:?}: back-facing, so its outline is culled with it, got {outlined:?}"
                );
                continue;
            }
            front_facing += 1;
            assert!(
                fill.is_subset(&outlined),
                "{indices:?}: the outline leaves the filled pixels as they are, missing {:?}",
                fill.difference(&outlined).collect::<Vec<_>>()
            );
            assert!(
                outlined.len() > fill.len(),
                "{indices:?}: front-facing, so its outline adds pixels to its {} filled ones",
                fill.len()
            );
        }
        assert_eq!(
            front_facing, 1,
            "exactly one winding of the triangle is front-facing"
        );
    });
}

const OUTLINED: u8 = LINE_INDEX;
const BACKDROP: u8 = 77;
const OUTLINED_SHAPE: u16 = 7;

/// A backdrop quad of index `BACKDROP`, `d` metres across each way from its centre, `0.2 d`
/// behind the plane z = 0 and facing the eye, as a scenery polygon of the world.
fn backdrop_world(d: f32) -> stunt_core::world::World {
    let z = -0.2 * d;
    let at = |x: f32, y: f32| vertex([x, y, z], [0.0, 0.0, 1.0], BACKDROP, SCENERY_PROP);
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    ir.vertices = vec![at(-d, -d), at(-d, d), at(d, d), at(d, -d)];
    push_mesh(&mut ir, "WORLD_PROP", 4, &[0, 1, 2, 0, 2, 3], false);
    world_of(ir)
}

/// A triangle of half-width `a` in the plane z = 0 facing +Z, wound front-facing when `front`,
/// outlined as an actor over `backdrop_world`, seen from `d` metres.
fn outlined_over_backdrop(d: f32, a: f32, front: bool) -> FilmScene {
    let corners = [[0.0, a, 0.0], [a, -a, 0.0], [-a, -a, 0.0]];
    let actor = ActorTransform {
        actor_id: 0,
        model_name: "TRI".to_string(),
        shape_id: OUTLINED_SHAPE,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0, 0.0, 0.0],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let shapes = HashMap::from([(
        OUTLINED_SHAPE,
        triangle(corners, if front { [0, 1, 2] } else { [0, 2, 1] }),
    )]);
    FilmScene::new(
        film([0.0, 0.0, d], vec![actor]),
        shapes,
        Some(backdrop_world(d)),
    )
}

/// The half-width near `0.1 d` at which the triangle's bottom edge, `a` below its centre,
/// projects a little way into a pixel row of `shot`'s page: the row's centre then lies outside
/// the triangle, so only its outline can draw there.
fn half_width_with_outline_only_edge_row(shot: &Shot, d: f32) -> f32 {
    (0..60u8)
        .map(|k| 0.1 * d * (1.0 + 0.003 * f32::from(k)))
        .find(|&a| {
            let row = shot.screen([0.0, -a, 0.0]).1;
            (0.1..0.4).contains(&row.fract())
        })
        .expect("some half-width puts the edge a little way into a row")
}

/// An outlined triangle wins its pixels over a backdrop of another index when it faces the eye
/// and none when it faces away, outline included, at 10 m and 2 km (#756, #776): the bottom
/// edge's row has no filled pixel centre, so the outline alone draws there.
#[test]
fn an_outlined_triangle_wins_over_its_backdrop_only_when_front_facing_near_and_far() {
    common::gpu_test(|| {
        for (label, d) in RANGES {
            let Some(probe) = shoot(&outlined_over_backdrop(d, 0.1 * d, true)) else {
                return;
            };
            let a = half_width_with_outline_only_edge_row(&probe, d);
            for (front, want) in [(true, OUTLINED), (false, BACKDROP)] {
                let Some(shot) = shoot(&outlined_over_backdrop(d, a, front)) else {
                    return;
                };
                assert_winners(
                    &format!("{label}, front {front}"),
                    &shot,
                    &[
                        // Inside the triangle, then on its bottom edge.
                        ([0.0, -a / 2.0, 0.0], want),
                        ([0.0, -a, 0.0], want),
                    ],
                );
            }
        }
    });
}

/// `LAND` tick 1025 (#922), moved so the eye stands over the origin: the eye, what it looks
/// at, and an asphalt prop triangle lying on the ground beside and behind it.
const NEAR_CUT_EYE: [f32; 3] = [0.0, 9.281_368, 0.0];
const NEAR_CUT_TARGET: [f32; 3] = [838.079_1, -332.518_9, -424.303_7];
const NEAR_CUT_CORNERS: [[f32; 3]; 3] = [
    [46.015_6, 0.0, -1.185],
    [-17.984_4, 0.0, -1.185],
    [-17.984_4, 0.0, -21.185],
];

/// Whether the ray from `origin` along `direction` meets the ground plane y = 0 in front of
/// the eye inside the triangle `corners`, seen from above.
fn ray_hits_ground_triangle(
    origin: glam::Vec3,
    direction: glam::Vec3,
    corners: [[f32; 3]; 3],
) -> bool {
    if direction.y >= 0.0 {
        return false;
    }
    let hit = origin + direction * (-origin.y / direction.y);
    let side =
        |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (hit.z - a[2]) - (b[2] - a[2]) * (hit.x - a[0]);
    let [a, b, c] = corners;
    let sides = [side(a, b), side(b, c), side(c, a)];
    sides.iter().all(|&s| s >= 0.0) || sides.iter().all(|&s| s <= 0.0)
}

/// A flat ground prop's outline that passes beside the eye and is cut by the near plane draws
/// only where the polygon is (#922): every pixel of its index has a point within 1.5 pixels on
/// each axis whose view ray meets the triangle. Lavapipe does not clip lines against the view's
/// sides, so without the outline clip band this edge reached its rasteriser tens of thousands of
/// pixels off the page and was drawn as a wedge over ground the polygon never covers.
#[test]
fn a_near_cut_ground_outline_draws_only_beside_its_polygon() {
    common::gpu_test(|| {
        let vertex = |position: [f32; 3]| SodVertex {
            position,
            normal: [0.0, 1.0, 0.0],
            palette_index: LINE_INDEX,
            flags: 4,
            scenery_class: SCENERY_PROP,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        let mut ir = SodModelIr::new("WORLD_SCENERY");
        ir.vertices = NEAR_CUT_CORNERS.map(vertex).to_vec();
        push_mesh(&mut ir, GROUND_NODE, 3, &[0, 1, 2], false);
        let camera = CameraTransform {
            eye: NEAR_CUT_EYE,
            target: NEAR_CUT_TARGET,
            fov_degrees: 42.673_717,
            roll_radians: 0.0,
            cut_from_previous: false,
            ..Default::default()
        };
        let scene = FilmScene::new(
            common::still_timeline(camera),
            HashMap::new(),
            Some(world_of(ir)),
        );
        let Some(shot) = shoot(&scene) else {
            return;
        };
        let covered = shot.covering(LINE_INDEX);
        assert!(!covered.is_empty(), "the triangle draws");
        let stray: Vec<_> = covered
            .into_iter()
            .filter(|&(col, row)| {
                let steps = [-1.5f32, -0.75, 0.0, 0.75, 1.5];
                !steps.iter().any(|&dx| {
                    steps.iter().any(|&dy| {
                        #[expect(
                            clippy::cast_precision_loss,
                            reason = "a page is far smaller than 2^24 pixels across"
                        )]
                        let at = (col as f32 + 0.5 + dx, row as f32 + 0.5 + dy);
                        let (origin, direction) = shot.ray(at);
                        ray_hits_ground_triangle(origin, direction, NEAR_CUT_CORNERS)
                    })
                })
            })
            .collect();
        assert!(
            stray.is_empty(),
            "{} pixels drawn away from the triangle, the first {:?}",
            stray.len(),
            stray.iter().take(8).collect::<Vec<_>>()
        );
    });
}

/// Where the modern-look line tests put their shapes: 200 m down +Z, 40 m across.
const MODERN_DISTANCE: f32 = 200.0;

/// The shapes the modern-look line tests draw, each with whether it is steep: a shallow and a
/// steep `line_shape`, and a two-vertex polygon, a triangle whose third corner is its second,
/// so it fills nothing and only its outline draws.
fn modern_line_shapes() -> [(&'static str, bool, SodModelIr); 3] {
    let (from, to) = ([-20.0, -2.0, 0.0], [20.0, 2.0, 0.0]);
    [
        ("line", false, line_shape([-20, -2, 0], [20, 2, 0])),
        ("steep line", true, line_shape([-1, -20, 0], [1, 20, 0])),
        ("polygon", false, triangle([from, to, to], [0, 1, 2])),
    ]
}

/// The modern look's page of a scene with `shape` (or none) at `MODERN_DISTANCE`, `size` page
/// pixels, with FXAA on or off; `None` without a GPU adapter.
fn modern_page(
    shape: Option<SodModelIr>,
    size: (u32, u32),
    antialias: bool,
) -> Option<RenderedPage> {
    let film = film_with_sky(
        [0.0, 0.0, MODERN_DISTANCE],
        Vec::new(),
        PaletteControls::default().sky,
    );
    let scene = match shape {
        Some(ir) => FilmScene::with_single_model(film, ir),
        None => FilmScene::new(film, HashMap::new(), None),
    };
    let options = RenderOptions {
        look: Look::Modern,
        effects: ModernEffects {
            antialias,
            ..ModernEffects::default()
        },
        ..RenderOptions::default()
    };
    let mut test = common::gpu_or_skip_offscreen(&scene, Offscreen::new(size.0, size.1), options)?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The pixels of `page` whose index plane is `index` and that some layer drew, as (column, row).
fn index_covered(page: &RenderedPage, index: u8) -> Pixels {
    let width = page.width() as usize;
    page.layers()
        .iter()
        .zip(page.indices())
        .enumerate()
        .filter(|&(_, (&layer, &i))| layer != LAYER_NONE && i == index)
        .map(|(at, _)| (at % width, at / width))
        .collect()
}

/// A modern-look line, or its two-vertex polygon, covers at least 4 page pixels across its minor
/// axis at 1280x960 and at least 8 at 3840x2160, one Mode 13h pixel scaled to the page, and its
/// centre keeps `LINE_INDEX`'s palette colour unshaded.
#[test]
fn a_modern_line_is_several_page_pixels_across_and_keeps_its_colour() {
    common::gpu_test(|| {
        let palette = PaletteControls::default().film_palette();
        let (r, g, b) = palette[usize::from(LINE_INDEX)];
        let colour = [r, g, b];
        for (size, want) in [((1280, 960), 4), ((3840, 2160), 8)] {
            for (label, steep, ir) in modern_line_shapes() {
                let Some(page) = modern_page(Some(ir), size, false) else {
                    return;
                };
                let pixels: Vec<_> = index_covered(&page, LINE_INDEX).into_iter().collect();
                let got = widths(&pixels, steep);
                assert!(
                    got.iter().min() >= Some(&want),
                    "{label} at {size:?}: {want} page pixels across, got {got:?}"
                );
                let (lo, hi) = (
                    pixels.iter().map(|p| p.0).min().expect("the line draws"),
                    pixels.iter().map(|p| p.0).max().expect("the line draws"),
                );
                let middle = usize::midpoint(lo, hi);
                let centre: Vec<[u8; 3]> = pixels
                    .iter()
                    .filter(|p| p.0 == middle)
                    .map(|&(x, y)| pixel(&page, x, y))
                    .collect();
                assert!(
                    !centre.is_empty() && centre.iter().all(|&rgb| rgb == colour),
                    "{label} at {size:?}: the centre column {middle} shows {centre:?}, \
                     expected palette {colour:?}"
                );
            }
        }
    });
}

/// A white `POLYZ` wall facing the camera, drawn both ways round, with a `ZLINETO` on it and
/// another above it in the same plane.
fn wall_with_lines() -> SodModelIr {
    wall_wound(&[[0, 1, 2, 3], [3, 2, 1, 0]])
}

/// [`wall_with_lines`] with the wall drawn in `windings` alone.
fn wall_wound(windings: &[[u16; 4]]) -> SodModelIr {
    let points: [[i16; 3]; 8] = [
        [-60, -60, 0],
        [-60, 30, 0],
        [60, 30, 0],
        [60, -60, 0],
        [-40, -15, 0],
        [40, -15, 0],
        [-40, 55, 0],
        [40, 55, 0],
    ];
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 8, 0];
    words.extend(points.iter().flatten().map(|&c| c.cast_unsigned()));
    for corners in windings {
        words.extend([OP_COLOR, u16::from(WALL_INDEX), OP_POLYZ, 4]);
        words.extend(corners.map(|c: u16| c * 12));
    }
    for from in [4, 6] {
        words.extend([OP_LINECOL, u16::from(LINE_INDEX), OP_MOVETO, from * 12]);
        words.extend([OP_ZLINETO, (from + 1) * 12]);
    }
    words.push(OP_RETURN);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "WALL", None, DecodeMode::Strict).expect("the wall shape decodes")
}

/// In the modern look a `ZLINETO` drawn on a lit face is lit as that face is, and one on no
/// face keeps its palette colour.
#[test]
fn a_modern_line_on_a_face_takes_its_light() {
    common::gpu_test(|| {
        let palette = PaletteControls::default().film_palette();
        let rgb = |index: u8| {
            let (r, g, b) = palette[usize::from(index)];
            [r, g, b]
        };
        let Some(page) = modern_page(Some(wall_with_lines()), (1280, 960), false) else {
            return;
        };
        let column = page.width() as usize / 2;
        let line = index_covered(&page, LINE_INDEX);
        let rows: Vec<usize> = line.iter().filter(|p| p.0 == column).map(|p| p.1).collect();
        let (top, bottom) = (
            *rows.iter().min().expect("the upper line draws"),
            *rows.iter().max().expect("the lower line draws"),
        );
        let middle = |from: usize| {
            let run: Vec<usize> = rows
                .iter()
                .copied()
                .filter(|&y| y.abs_diff(from) < 40)
                .collect();
            pixel(&page, column, run[run.len() / 2])
        };
        // Raw `y` runs down the page, so the line on the wall is the upper one.
        let (on, free) = (middle(top), middle(bottom));
        assert_eq!(free, rgb(LINE_INDEX), "the freestanding line is unlit");
        // The wall, a little below the line on it.
        let wall = pixel(&page, column, top + 40);
        for ((on, line), (wall, face)) in on
            .into_iter()
            .zip(rgb(LINE_INDEX))
            .zip(wall.into_iter().zip(rgb(WALL_INDEX)))
        {
            let lit = f32::from(wall) / f32::from(face);
            assert!(lit < 0.95, "the wall is shaded, by {lit}");
            let want = f32::from(line) * lit;
            assert!(
                (f32::from(on) - want).abs() <= 6.0,
                "the line on the wall is {on}, the wall's light gives {want}"
            );
        }
    });
}

/// The diagnostic look has no light: a `ZLINETO` on a face draws as a freestanding one does.
#[test]
fn a_diagnostic_line_on_a_face_keeps_its_own_colour() {
    common::gpu_test(|| {
        let scene = FilmScene::with_single_model(
            film_with_sky(
                [0.0, 0.0, MODERN_DISTANCE],
                Vec::new(),
                PaletteControls::default().sky,
            ),
            // Wound away from the camera, so the wall is culled and does not hide the line, which
            // still takes its normal.
            wall_wound(&[[3, 2, 1, 0]]),
        );
        let options = RenderOptions {
            look: Look::Diagnostic,
            ..RenderOptions::default()
        };
        let Some(mut test) =
            common::gpu_or_skip_offscreen(&scene, Offscreen::new(1280, 960), options)
        else {
            return;
        };
        let page = test.draw(&scene.frame(0.0));
        let column = page.width() as usize / 2;
        let rows: Vec<usize> = index_covered(&page, LINE_INDEX)
            .iter()
            .filter(|p| p.0 == column)
            .map(|p| p.1)
            .collect();
        let runs = 1 + rows.windows(2).filter(|w| w[1] > w[0] + 1).count();
        assert_eq!(runs, 2, "both lines draw, at rows {rows:?}");
        let middle = |from: Option<&usize>| {
            let from = *from.expect("both lines draw");
            let run: Vec<usize> = rows
                .iter()
                .copied()
                .filter(|&y| y.abs_diff(from) < 40)
                .collect();
            pixel(&page, column, run[run.len() / 2])
        };
        assert_eq!(
            middle(rows.iter().min()),
            middle(rows.iter().max()),
            "the line on the wall and the freestanding one"
        );
    });
}

/// With FXAA on, the pixels beside a modern-look line are blended toward it: each one that
/// changed from the empty scene's pixel lies strictly between the line's colour and the
/// background's on every channel. With FXAA off the line's page is the empty scene's everywhere
/// off the line, so no pixel beside it shows a blend.
#[test]
fn a_modern_lines_antialiasing_blends_only_the_pixels_beside_it() {
    common::gpu_test(|| {
        let size = (1280, 960);
        let (w, h) = (size.0 as usize, size.1 as usize);
        let Some(background) = modern_page(None, size, false) else {
            return;
        };
        for (label, _, ir) in modern_line_shapes() {
            let (Some(plain), Some(smoothed)) = (
                modern_page(Some(ir.clone()), size, false),
                modern_page(Some(ir), size, true),
            ) else {
                return;
            };
            let covered = index_covered(&plain, LINE_INDEX);
            assert!(!covered.is_empty(), "{label}: the line draws");
            let &(lx, ly) = covered.iter().next().expect("the line draws");
            let line = pixel(&plain, lx, ly);

            for y in 0..h {
                for x in 0..w {
                    if !covered.contains(&(x, y)) {
                        assert_eq!(
                            pixel(&plain, x, y),
                            pixel(&background, x, y),
                            "{label}, FXAA off: ({x}, {y}) is off the line but changed"
                        );
                    }
                }
            }

            // Pixels within two of the line but not on it.
            let mut beside = BTreeSet::new();
            for &(x, y) in &covered {
                for ny in y.saturating_sub(2)..=(y + 2).min(h - 1) {
                    for nx in x.saturating_sub(2)..=(x + 2).min(w - 1) {
                        if !covered.contains(&(nx, ny)) {
                            beside.insert((nx, ny));
                        }
                    }
                }
            }
            let mut blended = 0;
            for &(x, y) in &beside {
                let (before, after) = (pixel(&background, x, y), pixel(&smoothed, x, y));
                if before == after {
                    continue;
                }
                blended += 1;
                for channel in 0..3 {
                    let (a, b) = (line[channel], before[channel]);
                    let (lo, hi) = (a.min(b), a.max(b));
                    assert!(
                        lo < after[channel] && after[channel] < hi,
                        "{label}: ({x}, {y}) channel {channel} is {} with line {line:?} and background {before:?}",
                        after[channel]
                    );
                }
            }
            assert!(
                blended > 0,
                "{label}: FXAA blends some pixel beside the line"
            );
        }
    });
}

/// On a small page a one-pixel line is the film's own mark, which a blend would fade away: with
/// FXAA on, its pixels and the ones beside it across its minor axis keep their FXAA-off colour
/// (#3776). The pixel past a line's end may still soften.
#[test]
fn antialiasing_leaves_a_one_pixel_line_on_a_small_page_alone() {
    common::gpu_test(|| {
        let size = (320, 200);
        for (label, steep, ir) in modern_line_shapes() {
            let (Some(plain), Some(smoothed)) = (
                modern_page(Some(ir.clone()), size, false),
                modern_page(Some(ir), size, true),
            ) else {
                return;
            };
            let covered = index_covered(&plain, LINE_INDEX);
            assert!(!covered.is_empty(), "{label}: the line draws");
            let changed: Pixels = covered
                .iter()
                .flat_map(|&(x, y)| {
                    if steep {
                        [(x - 1, y), (x, y), (x + 1, y)]
                    } else {
                        [(x, y - 1), (x, y), (x, y + 1)]
                    }
                })
                .filter(|&(x, y)| pixel(&plain, x, y) != pixel(&smoothed, x, y))
                .collect();
            assert!(changed.is_empty(), "{label}: FXAA changes {changed:?}");
        }
    });
}
