//! Verifies that SOD lines (`MOVETO`/`ZLINETO`) draw one Mode 13h pixel wide at any distance,
//! decoded from synthetic shapes and read from `RenderedPage`.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{RANGES, Shot, assert_winners, film, push_mesh, shoot, vertex};
use crate::scene_renderer::world_of;

use std::collections::{BTreeSet, HashMap};

use stunt_core::contracts::{
    ActorTransform, CameraTransform, DecodeMode, NodeKind, SCENERY_PROP, SCENERY_TERRAIN,
    SodModelIr, SodVertex, VisibilityCondition,
};
use stunt_core::scene::FilmScene;
use stunt_core::sod::{
    OP_ID, OP_LINECOL, OP_MOVETO, OP_RETURN, OP_VECTORS, OP_ZLINETO, decode_sod,
};
use stunt_core::world::GROUND_NODE;
use stunt_render::{CameraController, LAYER_NONE, Offscreen, PageSize, RenderOptions};

const LINE_INDEX: u8 = 33;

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
        ir,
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
    let target = Offscreen {
        size: PageSize::new(320, 200),
        viewport_rows: Some(185),
    };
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

/// The offset half a pixel from the centre toward the outside of `pixel` (pixels from the
/// projection centre), which `placed_pixel` truncates to it.
#[expect(
    clippy::cast_precision_loss,
    reason = "a test offset is a few hundred pixels at most"
)]
fn inside(pixel: [i32; 2]) -> [f32; 2] {
    pixel.map(|p| p as f32 + if p < 0 { -0.5 } else { 0.5 })
}

/// A shape of `ZLINETO` segments, each between two points of the plane z = 0 that
/// `camera_at(distance)` projects to the offsets it pairs, its coordinates rounded to whole
/// metres. Every rounded point projects within 0.15 pixels of its offset.
fn lines_at(distance: f32, segments: &[([f32; 2], [f32; 2])]) -> SodModelIr {
    let points: Vec<[f32; 2]> = segments.iter().flat_map(|&(a, b)| [a, b]).collect();
    let count = u16::try_from(points.len()).expect("a test shape has few points");
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, count, 0];
    let [per_x, per_y, _] = at_offset(distance, [1.0, 1.0]);
    for &offset in &points {
        let [x, y, z] = at_offset(distance, offset);
        // VECTORS turns each point half a turn about z (`load_vectors`), so store it turned.
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a test point lies within a few kilometres of the origin"
        )]
        let raw = [-x, -y, z].map(|c| c.round() as i16);
        let [rx, ry, _] = raw.map(f32::from);
        for error in [(-rx - x) / per_x, (-ry - y) / per_y] {
            assert!(
                error.abs() < 0.15,
                "{offset:?} rounds {error} pixels off at {distance} m"
            );
        }
        words.extend(raw.iter().map(|&c| c.cast_unsigned()));
    }
    words.extend([OP_LINECOL, u16::from(LINE_INDEX)]);
    for k in 0..count / 2 {
        // MOVETO and ZLINETO name point i as register offset 12 i.
        words.extend([OP_MOVETO, 24 * k, OP_ZLINETO, 24 * k + 12]);
    }
    words.push(OP_RETURN);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "LINES", None, DecodeMode::Strict).expect("the line shape decodes")
}

/// Whether pixel centre `c` lies strictly inside the triangle `corners`, every corner moved
/// `VERTEX_BIAS` (1/64 pixel) up and left, all in pixels on the centres' integer grid. Exact in
/// integers: a centre on an edge between the unmoved corners falls to the side the move puts it
/// on, which only an edge parallel to (1, 1) leaves undecided.
fn inside_biased(corners: [(i32, i32); 3], c: (i32, i32)) -> bool {
    let side = |a: (i32, i32), b: (i32, i32)| {
        let (ux, uy) = (b.0 - a.0, b.1 - a.1);
        let on = ux * (c.1 - a.1) - uy * (c.0 - a.0);
        assert!(
            on != 0 || ux != uy,
            "an edge parallel to (1, 1) through a centre"
        );
        // The move adds (ux - uy) / 64, under one while the edge is under 64 pixels.
        if on == 0 {
            (ux - uy).signum()
        } else {
            on.signum()
        }
    };
    let [a, b, d] = corners;
    let sides = [side(a, b), side(b, d), side(d, a)];
    sides.iter().all(|&s| s > 0) || sides.iter().all(|&s| s < 0)
}

/// A terrain triangle (no outline) with an edge sloping half a pixel per column between placed
/// corners has a pixel centre on that edge at every other column. `VERTEX_BIAS`
/// (`mode13h.wgsl`) puts each corner up and left of its pixel centre, so every such centre
/// falls on one side of the edge by much more than rounding, and the fill is the same on any
/// rasteriser; with the corners on the centres, each rasteriser's tie rule would decide, and
/// the top-left rule takes the centres this edge leaves out (#1241).
#[test]
fn a_terrain_edge_through_pixel_centres_fills_the_same_pixels_on_any_rasteriser() {
    common::gpu_test(|| {
        const DISTANCE: f32 = 1000.0;
        // Pixels right and down of the projection centre, below the horizon: the edge from
        // the first corner to the second has the third above it.
        let pixels = [[-20, 15], [0, 25], [0, 5]];
        let corners = pixels.map(|p| at_offset(DISTANCE, inside(p)));
        let placed = pixels.map(|p| placed_pixel(inside(p)));
        let want: Pixels = (100..200)
            .flat_map(|x| (80..140).map(move |y| (x, y)))
            .filter(|&c| inside_biased(placed, c))
            .map(|(x, y)| {
                (
                    usize::try_from(x).expect("on the page"),
                    usize::try_from(y).expect("on the page"),
                )
            })
            .collect();
        let mut drawn = 0;
        for indices in [[0, 1, 2], [0, 2, 1]] {
            let mut ground = triangle(corners, indices);
            for vertex in &mut ground.vertices {
                vertex.scenery_class = SCENERY_TERRAIN;
            }
            let scene = FilmScene::new(
                common::still_timeline(camera_at(DISTANCE)),
                HashMap::new(),
                Some(world_of(ground)),
            );
            let Some(pixels) = covered_by(&scene) else {
                return;
            };
            let got: Pixels = pixels.into_iter().collect();
            if got.is_empty() {
                continue;
            }
            drawn += 1;
            assert_eq!(
                got,
                want,
                "{indices:?}: drawn but not expected {:?}, expected but not drawn {:?}",
                got.difference(&want).collect::<Vec<_>>(),
                want.difference(&got).collect::<Vec<_>>()
            );
        }
        assert!(drawn > 0, "the triangle draws");
    });
}

/// A 45-degree line between two placed ends covers its diagonal and nothing else. Its ends lie
/// as many columns apart as rows, so comparing the two as they round could orient one end's
/// half of its quad x-major and the other's y-major, twisting the quad off the diagonal;
/// `widen_line` takes a line within a quarter pixel of 45 degrees as x-major at both ends, as
/// `PLAYONE`'s line routine 0x7511 takes `|dx| >= |dy|` (#1241).
#[test]
fn a_diagonal_line_covers_its_diagonal_and_nothing_else() {
    common::gpu_test(|| {
        const DISTANCE: f32 = 2500.0;
        let mut segments = Vec::new();
        let mut want = Pixels::new();
        // Lines 9 to 14 pixels long in each of the four diagonal directions, in a grid of
        // cells 20 pixels across, so no two lines touch.
        for (cell, (column, row)) in (-7..7)
            .flat_map(|c| (-4..4).map(move |r| (c, r)))
            .enumerate()
        {
            let direction = [[1, 1], [1, -1], [-1, 1], [-1, -1]][cell % 4];
            let length = 9 + i32::try_from(cell % 6).expect("small");
            // Start where the line, run from the cell's middle, stays inside the cell.
            let start = [
                20 * column + 10 - direction[0] * length / 2,
                20 * row + 10 - direction[1] * length / 2,
            ];
            let end = [
                start[0] + direction[0] * length,
                start[1] + direction[1] * length,
            ];
            segments.push((inside(start), inside(end)));
            let (x, y) = placed_pixel(inside(start));
            want.extend((0..=length).map(|k| {
                (
                    usize::try_from(x + k * direction[0]).expect("on the page"),
                    usize::try_from(y + k * direction[1]).expect("on the page"),
                )
            }));
        }
        let Some(pixels) = covered(lines_at(DISTANCE, &segments), DISTANCE) else {
            return;
        };
        let got: Pixels = pixels.into_iter().collect();
        assert_eq!(
            got,
            want,
            "drawn but not expected {:?}, expected but not drawn {:?}",
            got.difference(&want).collect::<Vec<_>>(),
            want.difference(&got).collect::<Vec<_>>()
        );
    });
}

/// A polygon facing away, a sliver 0.9 pixels high whose corners all truncate to one pixel row,
/// draws nothing, and facing the eye it draws that row. Placed on their pixels, its corners lie
/// on one line, so an outline cull testing the placed apex finds no facing and keeps every
/// edge: the polygon then draws a streak its fill does not, as `LAND` 529 did on both classes.
/// The cull tests the apex's own projection, which lies on the polygon's side of each placed
/// edge and makes a triangle of over a pixel with it (#1241).
#[test]
fn a_sliver_facing_away_that_placement_flattens_draws_no_outline() {
    common::gpu_test(|| {
        const DISTANCE: f32 = 1000.0;
        // Pixels right and down of the projection centre, which sits mid-row: all three truncate
        // to its row, the top corner's own projection lying above that row's centre and the
        // other two's below it.
        let offsets = [[-20.3, 0.6], [20.3, 0.6], [0.3, -0.3]];
        let corners = offsets.map(|offset| at_offset(DISTANCE, offset));
        let (left, row) = placed_pixel(offsets[0]);
        let (right, _) = placed_pixel(offsets[1]);
        let row = usize::try_from(row).expect("on the page");
        let span = usize::try_from(left).expect("on the page")
            ..=usize::try_from(right).expect("on the page");
        // Corner 2 is the sliver's top: 2, 1, 0 winds clockwise on screen, facing the eye.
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
/// pixel whichever way it winds, as `PLAYONE`'s spans draw a polygon on one row (#1027).
#[test]
fn a_polygon_within_one_pixel_draws_it_either_way() {
    common::gpu_test(|| {
        for front in [true, false] {
            let Some(pixels) = covered(triangle_shape(front), 5000.0) else {
                return;
            };
            assert_eq!(pixels, vec![(160, 92)], "front {front}");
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
/// as terrain in the world mesh it is not, so the world render is the same triangle's fill
/// alone.
const NEAR_PLANE_CORNERS: [[f32; 3]; 3] =
    [[-30.0, -10.0, 0.0], [30.0, -10.0, 0.0], [0.0, -10.0, 150.0]];

/// A set of covered pixels as (column, row).
type Pixels = BTreeSet<(usize, usize)>;

/// The pixels `corners` wound as `indices` cover as the fill of a terrain triangle, which has
/// no outline, and as an actor's outlined polygon, in that order.
fn fill_and_outlined(corners: [[f32; 3]; 3], indices: [u32; 3]) -> Option<(Pixels, Pixels)> {
    let timeline = || common::still_timeline(camera_at(100.0));
    let mut ground = triangle(corners, indices);
    for vertex in &mut ground.vertices {
        vertex.scenery_class = SCENERY_TERRAIN;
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
