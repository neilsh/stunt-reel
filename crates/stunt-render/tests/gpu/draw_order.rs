//! Pins which polygon wins a pixel for each draw-order class the renderer resolves, near (10 m)
//! and far (2 km): a decal over its base polygon, a `ZLINETO` line on a coplanar facet, a tile
//! lying on the terrain within `GROUND_LIE_TOLERANCE`, an actor crossing a scenery polygon,
//! a list-ranked shape's later polygon over an earlier, nearer one (ADR 0056), a raised world
//! prop just below the eye behind a nearer face, one just above it in front of a farther face, and
//! a steep face standing on the ground seen from just above it (ADR 0065), and an actor painted in list order in the parity look (ADR 0066).
//!
//! Each case reads the winning palette index at probe pixels well inside its regions, so a
//! depth-format or bias change that flips a class at range fails here, on lavapipe, before the
//! GPU judge runs. Far near-coplanar ties fall to depth rounding, 24-bit in the parity look (#637), and a decal can
//! lose to its own base when backend rounding outgrows its bias (#638), so the coplanar cases
//! tilt their plane against the camera: a tie that rounds the same at every pixel would pass
//! with no bias at all.
//!
//! The back-face outline class is pinned in `lines.rs` (#756): near and far over a backdrop in
//! `an_outlined_triangle_wins_over_its_backdrop_only_when_front_facing_near_and_far`, and across
//! the near plane in `a_polygon_across_the_near_plane_culls_its_outline_with_its_fill`.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::modern_ambient_occlusion;
use crate::modern_lamps;
use crate::modern_sun_shadow;
use crate::scene_renderer::world_of;

use std::collections::HashMap;

use glam::Vec4;
use stunt_core::anchor::AnchorPoint;
use stunt_core::contracts::{
    ActorTransform, CameraTransform, NodeKind, PaletteControls, SCENERY_PROP, ShapeSprite,
    SodModelIr, SodVertex, TrajectoryRecord, VisibilityCondition,
};
use stunt_core::flm::{FilmTimeline, SliceKeyframe};
use stunt_core::scene::FilmScene;
use stunt_core::sod::{
    DecodeMode, OP_COLOR, OP_ID, OP_LINECOL, OP_MOVETO, OP_POLYZ, OP_RETURN, OP_VECTORS,
    OP_ZLINETO, ShadeLight, decode_sod,
};
use stunt_core::sprite::SpriteImage;
use stunt_core::world::{LodSpan, World, WorldInputs, build_world};
use stunt_render::{
    CameraController, LAYER_FIRST_ACTOR, LAYER_NONE, Look, ModernEffects, Offscreen, Projection,
    RenderOptions, RenderedPage,
};

/// Every look: the parity look snaps its vertices to Mode 13h pixels, the viewer looks leave
/// them where they project, and a tie must hold either way.
pub(crate) const LOOKS: [Look; 3] = [Look::Mode13h, Look::Modern, Look::Diagnostic];

/// Distances (metres) the eye stands from the probed surface: about 10 m, and about 2 km.
pub(crate) const RANGES: [(&str, f32); 2] = [("near", 10.0), ("far", 2000.0)];

/// `SodVertex::flags` of a flat-coloured face, so no shade changes its index.
const UNSHADED: u8 = 4;

/// What a render of tick 0 shows, with the camera that drew it.
pub(crate) struct Shot {
    view_proj: glam::Mat4,
    pub(crate) width: usize,
    pub(crate) height: usize,
    indices: Vec<u8>,
    layers: Vec<u32>,
}

impl Shot {
    /// Where `point` (world metres) projects on the page, in pixels from the top left.
    #[expect(
        clippy::cast_precision_loss,
        reason = "a page is far smaller than 2^24 pixels across"
    )]
    pub(crate) fn screen(&self, point: [f32; 3]) -> (f32, f32) {
        let clip = self.view_proj * Vec4::new(point[0], point[1], point[2], 1.0);
        let (x, y) = (clip.x / clip.w, clip.y / clip.w);
        (
            f32::midpoint(x, 1.0) * self.width as f32,
            f32::midpoint(1.0, -y) * self.height as f32,
        )
    }

    /// The pixel `point` (world metres) projects to.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a probe point projects to a pixel inside the page"
    )]
    fn pixel(&self, point: [f32; 3]) -> (usize, usize) {
        let (col, row) = self.screen(point);
        assert!(
            col >= 0.0 && row >= 0.0,
            "{point:?} projects off the page at ({col}, {row})"
        );
        (col as usize, row as usize)
    }

    /// The palette index at pixel `(col, row)`, or `None` where only the sky is drawn.
    #[expect(
        clippy::indexing_slicing,
        reason = "test helper: an out-of-page pixel is the assertion failure"
    )]
    pub(crate) fn at(&self, (col, row): (usize, usize)) -> Option<u8> {
        let at = row * self.width + col;
        (self.layers[at] != LAYER_NONE).then(|| self.indices[at])
    }

    /// The winning index where `point` projects.
    pub(crate) fn winner(&self, point: [f32; 3]) -> Option<u8> {
        self.at(self.pixel(point))
    }

    /// The pixels, as (column, row), whose winning index is `index`.
    pub(crate) fn covering(&self, index: u8) -> Vec<(usize, usize)> {
        (0..self.height)
            .flat_map(|row| (0..self.width).map(move |col| (col, row)))
            .filter(|&pixel| self.at(pixel) == Some(index))
            .collect()
    }

    /// The view ray through page position `(col, row)` (pixels from the top left), as a
    /// point on the near plane and a direction away from the eye, in world metres.
    #[expect(
        clippy::cast_precision_loss,
        reason = "a page is far smaller than 2^24 pixels across"
    )]
    pub(crate) fn ray(&self, (col, row): (f32, f32)) -> (glam::Vec3, glam::Vec3) {
        let x = 2.0 * col / self.width as f32 - 1.0;
        let y = 1.0 - 2.0 * row / self.height as f32;
        let inverse = self.view_proj.inverse();
        // Depth is reversed: 1 on the near plane, 0.5 at twice its distance.
        let near = inverse.project_point3(glam::Vec3::new(x, y, 1.0));
        let further = inverse.project_point3(glam::Vec3::new(x, y, 0.5));
        (near, further - near)
    }
}

/// Renders tick 0 of `scene`, or `None` without a GPU adapter.
pub(crate) fn shoot(scene: &FilmScene) -> Option<Shot> {
    shoot_in(scene, Look::Mode13h)
}

/// [`shoot`] in `look`, whose plane output carries the same whole palette index.
pub(crate) fn shoot_in(scene: &FilmScene, look: Look) -> Option<Shot> {
    shoot_at(scene, look, Offscreen::default())
}

/// [`shoot_in`] on a page of size `page`.
pub(crate) fn shoot_at(scene: &FilmScene, look: Look, page: Offscreen) -> Option<Shot> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        page,
        RenderOptions {
            look,
            ..RenderOptions::default()
        },
    )?;
    let frame = scene.frame(0.0);
    let mut controller = CameraController::default();
    controller.set_authored_transform(frame.view);
    let page = test.draw(&frame);
    Some(Shot {
        view_proj: controller.world_view_proj(),
        width: page.width() as usize,
        height: page.height() as usize,
        indices: page.indices().to_vec(),
        layers: page.layers().to_vec(),
    })
}

/// Asserts every `(point, winner)` of `expected` wins its pixel in `shot`.
pub(crate) fn assert_winners(label: &str, shot: &Shot, expected: &[([f32; 3], u8)]) {
    for &(point, want) in expected {
        let got = shot.winner(point);
        assert_eq!(
            got,
            Some(want),
            "{label}: {point:?} at pixel {:?} shows {got:?}, expected index {want}",
            shot.pixel(point)
        );
    }
}

/// A film variable 13 past the end of dusk: full night.
pub(crate) const NIGHT_SKY: u16 = 0x6000;

/// The modern pages of `scene`'s first frame at full, half and no film brightness (variable 14),
/// with variable 13 at `sky` if given; `None` without a GPU adapter.
pub(crate) fn shoot_fades(
    scene: &FilmScene,
    page: Offscreen,
    effects: ModernEffects,
    sky: Option<u16>,
) -> Option<[RenderedPage; 3]> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        page,
        RenderOptions {
            look: Look::Modern,
            effects,
            ..RenderOptions::default()
        },
    )?;
    Some([0x8000, 0x4000, 0].map(|brightness| {
        let mut frame = scene.frame(0.0);
        frame.palette.brightness = brightness;
        if let Some(sky) = sky {
            frame.palette.sky = sky;
        }
        test.draw(&frame)
    }))
}

/// The modern page of `scene`'s first frame in a grey film (variable 15 at 0) at full
/// brightness, with variable 13 at `sky` if given; `None` without a GPU adapter.
pub(crate) fn shoot_grey(
    scene: &FilmScene,
    page: Offscreen,
    effects: ModernEffects,
    sky: Option<u16>,
) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        page,
        RenderOptions {
            look: Look::Modern,
            effects,
            ..RenderOptions::default()
        },
    )?;
    let mut frame = scene.frame(0.0);
    frame.palette.brightness = 0x8000;
    frame.palette.saturation = 0;
    if let Some(sky) = sky {
        frame.palette.sky = sky;
    }
    Some(test.draw(&frame))
}

/// Asserts that no pixel of a grey film's `page` has a colour.
pub(crate) fn assert_grey(label: &str, page: &RenderedPage) {
    let spread = page
        .rgba()
        .chunks_exact(4)
        .filter_map(|p| p.get(..3))
        .filter_map(|p| Some(p.iter().max()? - p.iter().min()?))
        .max();
    assert!(spread <= Some(8), "{label}: a colour {spread:?} from grey");
}

/// Asserts that a light's summed colour at full, half and no film brightness fades with it.
pub(crate) fn assert_fades(label: &str, [full, half, none]: [i32; 3]) {
    assert!(full > 40, "{label}: no light to fade: {full}");
    let share = f64::from(half) / f64::from(full);
    assert!(
        (0.35..=0.65).contains(&share),
        "{label}: {full} at full brightness, {half} at half"
    );
    assert_eq!(none, 0, "{label}: lit with no brightness");
}

/// A one-slice film seen from `eye` towards the origin, with `actors` in it.
pub(crate) fn film(eye: [f32; 3], actors: Vec<ActorTransform>) -> FilmTimeline {
    film_with_sky(eye, actors, PaletteControls::default().sky)
}

/// [`film`] with film variable 13 (`palette.sky`, which also sets the sun) at `sky`.
pub(crate) fn film_with_sky(eye: [f32; 3], actors: Vec<ActorTransform>, sky: u16) -> FilmTimeline {
    film_looking_at(eye, [0.0, 0.0, 0.0], actors, sky)
}

/// [`film_with_sky`] with the camera aimed at `target`.
pub(crate) fn film_looking_at(
    eye: [f32; 3],
    target: [f32; 3],
    actors: Vec<ActorTransform>,
    sky: u16,
) -> FilmTimeline {
    let palette = PaletteControls {
        sky,
        ..Default::default()
    };
    film_in_palette(eye, target, actors, palette)
}

/// [`film_looking_at`] with all three palette variables.
pub(crate) fn film_in_palette(
    eye: [f32; 3],
    target: [f32; 3],
    actors: Vec<ActorTransform>,
    palette: PaletteControls,
) -> FilmTimeline {
    let record = TrajectoryRecord {
        tick: 0,
        camera: CameraTransform {
            eye,
            target,
            fov_degrees: 45.0,
            roll_radians: 0.0,
            cut_from_previous: false,
            ..Default::default()
        },
        actors,
        audio_cues: Vec::new(),
        palette,
        bank: Default::default(),
    };
    FilmTimeline::new(
        vec![SliceKeyframe {
            record,
            tick: 0,
            tick_duration: 1,
        }],
        Vec::new(),
    )
}

pub(crate) fn vertex(
    position: [f32; 3],
    normal: [f32; 3],
    palette_index: u8,
    class: u8,
) -> SodVertex {
    SodVertex {
        position,
        normal,
        palette_index,
        flags: UNSHADED,
        scenery_class: class,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    }
}

/// Appends a root mesh node over the last `vertex_count` vertices of `ir`, drawn by `indices`
/// (absolute positions in `ir.vertices`).
pub(crate) fn push_mesh(
    ir: &mut SodModelIr,
    name: &str,
    vertex_count: usize,
    indices: &[u32],
    is_decal: bool,
) {
    let index_offset = u32::try_from(ir.indices.len()).unwrap();
    let vertex_offset = u32::try_from(ir.vertices.len() - vertex_count).unwrap();
    ir.indices.extend_from_slice(indices);
    ir.allocate_node(
        name,
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset,
            vertex_count: u32::try_from(vertex_count).unwrap(),
            index_offset,
            index_count: u32::try_from(indices.len()).unwrap(),
            is_decal,
        },
    );
}

// ---- A decal over its base polygon ----------------------------------------------------------

const BASE: u8 = 40;
const DECAL: u8 = 15;

/// A square base polygon and a diamond decal on it, in the plane `z = plane(x, y)` with
/// (unit) normal `normal`, against a camera facing the origin, so depth varies across both and
/// the two triangulate differently. `s` is the base's half-width; the diamond reaches `0.6 s`.
/// Its vertices carry scenery class `class`: 0 for a shape, or `SCENERY_PROP` for a world prop,
/// whose vertices are then in a decal tie (`decal_tie`), as the decoder marks a decal and the
/// base it overlaps.
fn decal_on_base(s: f32, plane: fn(f32, f32) -> f32, normal: [f32; 3], class: u8) -> SodModelIr {
    let on_plane = |x: f32, y: f32, index: u8| SodVertex {
        decal_tie: u8::from(class != 0),
        ..vertex([x, y, plane(x, y)], normal, index, class)
    };
    let mut ir = SodModelIr::new("DECAL");
    // Clockwise from the camera, like the SOD models.
    ir.vertices = vec![
        on_plane(-s, -s, BASE),
        on_plane(-s, s, BASE),
        on_plane(s, s, BASE),
        on_plane(s, -s, BASE),
    ];
    push_mesh(&mut ir, "BASE", 4, &[0, 1, 2, 0, 2, 3], false);
    let r = 0.6 * s;
    ir.vertices.extend([
        on_plane(0.0, -r, DECAL),
        on_plane(-r, 0.0, DECAL),
        on_plane(0.0, r, DECAL),
        on_plane(r, 0.0, DECAL),
    ]);
    push_mesh(&mut ir, "DECAL", 4, &[4, 5, 6, 4, 6, 7], true);
    ir
}

/// A plane tilted 35 degrees about the vertical: steep, so a vertex slides in its facet's plane.
fn steep_plane(x: f32, _y: f32) -> f32 {
    x * 35f32.to_radians().tan()
}

/// A plane within 24 degrees of horizontal (`y = 0.4 z + 0.15 x`), which `slide_normal` slides
/// horizontally, so each vertex of the base and of the decal leaves the plane by its own amount.
fn flat_plane(x: f32, y: f32) -> f32 {
    (y - 0.15 * x) / 0.4
}

/// The decal wins inside its diamond and the base between it and the square, near and far and
/// in every look, on `plane` seen by a camera at distance `d`: a shape for class 0, else in the
/// world mesh with scenery class `class`.
fn assert_decal_wins_over_its_base(plane: fn(f32, f32) -> f32, normal: [f32; 3], class: u8) {
    common::gpu_test(|| {
        for ((range, d), look) in RANGES.into_iter().flat_map(|r| LOOKS.map(|l| (r, l))) {
            let label = format!("{range}, {look:?}");
            let s = 0.2 * d;
            let ir = decal_on_base(s, plane, normal, class);
            let film = film([0.0, 0.0, d], Vec::new());
            let scene = if class == 0 {
                FilmScene::with_single_model(film, ir)
            } else {
                FilmScene::new(film, HashMap::new(), Some(world_of(ir)))
            };
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            // Inside the diamond the decal wins; between it and the square the base does.
            let mut expected = Vec::new();
            for (x, y) in [(0.0, 0.0), (0.3, 0.0), (-0.3, 0.0), (0.0, 0.3), (0.0, -0.3)] {
                expected.push(([x * s, y * s, plane(x * s, y * s)], DECAL));
            }
            for (x, y) in [
                (0.8, 0.8),
                (-0.8, 0.8),
                (0.8, -0.8),
                (-0.8, -0.8),
                (0.85, 0.0),
            ] {
                expected.push(([x * s, y * s, plane(x * s, y * s)], BASE));
            }
            assert_winners(&label, &shot, &expected);
        }
    });
}

#[test]
fn a_decal_wins_over_its_base_near_and_far() {
    assert_decal_wins_over_its_base(steep_plane, [0.0, 0.0, 1.0], 0);
}

/// A world prop's steep facet in a decal tie slides in its own plane, as a shape's does, so the
/// decal (a hangar's wall stripe, #1100) keeps its tie with the wall.
#[test]
fn a_decal_on_a_steep_world_prop_facet_wins_over_its_base_near_and_far() {
    assert_decal_wins_over_its_base(steep_plane, [0.0, 0.0, 1.0], SCENERY_PROP);
}

/// Near horizontal, a vertex slides in the horizontal plane through it, not its facet's (#1064);
/// a decal and its base, one plane, still tie there.
#[test]
fn a_decal_on_a_near_horizontal_facet_wins_over_its_base_near_and_far() {
    let n = (0.15f32 * 0.15 + 1.0 + 0.4 * 0.4).sqrt();
    assert_decal_wins_over_its_base(flat_plane, [-0.15 / n, 1.0 / n, -0.4 / n], 0);
}

/// A plane 75 degrees about the vertical, which the camera sees at a shallow angle.
fn shallow_plane(x: f32, _y: f32) -> f32 {
    x * 75f32.to_radians().tan()
}

/// A plane a degree or so off face-on: neighbouring pixels' depths differ by very little, so the
/// triangulations' interpolation errors are not hidden by a large depth gradient.
fn nearly_level(x: f32, y: f32) -> f32 {
    0.017 * x + 0.011 * y
}

/// In the modern look's float depth, a mark whose triangles differ from its base's wins at
/// every range, face-on and shallow. Lavapipe passes this with any constant bias, zero too: it
/// pins the decal and pushed-back draws there, not the constant's size.
#[test]
fn a_modern_decal_wins_over_its_base_face_on_and_shallow() {
    common::gpu_test(|| {
        let level: fn(f32, f32) -> f32 = |_, _| 0.0;
        let tilt = 75f32.to_radians();
        let views = [
            ("face-on", level, [0.0, 0.0, 1.0], 0.2),
            (
                "nearly face-on",
                nearly_level,
                [-0.017, -0.011, 0.9998],
                0.2,
            ),
            (
                "shallow",
                shallow_plane,
                [-tilt.sin(), 0.0, tilt.cos()],
                0.1,
            ),
        ];
        for d in [10.0, 100.0, 1000.0] {
            for (view, plane, normal, scale) in views {
                for class in [0, SCENERY_PROP] {
                    let s = scale * d;
                    let ir = decal_on_base(s, plane, normal, class);
                    let film = film([0.0, 0.0, d], Vec::new());
                    let scene = if class == 0 {
                        FilmScene::with_single_model(film, ir)
                    } else {
                        FilmScene::new(film, HashMap::new(), Some(world_of(ir)))
                    };
                    let Some(shot) = shoot_in(&scene, Look::Modern) else {
                        return;
                    };
                    let label = format!("{view} at {d} m, class {class}");
                    // The diamond, shrunk clear of its own edges, as it lands on the page.
                    let r = 0.55 * s;
                    let corners = [(0.0, -r), (-r, 0.0), (0.0, r), (r, 0.0)]
                        .map(|(x, y)| shot.screen([x, y, plane(x, y)]));
                    let within = |(col, row): (usize, usize)| {
                        #[expect(
                            clippy::cast_precision_loss,
                            reason = "a page is far smaller than 2^24 pixels across"
                        )]
                        let (x, y) = (col as f32 + 0.5, row as f32 + 0.5);
                        let sides = (0..4).map(|k| {
                            let (ax, ay) = corners[k];
                            let (bx, by) = corners[(k + 1) % 4];
                            (bx - ax) * (y - ay) - (by - ay) * (x - ax)
                        });
                        sides.clone().all(|side| side > 0.0) || sides.clone().all(|side| side < 0.0)
                    };
                    let lost = shot
                        .covering(BASE)
                        .into_iter()
                        .filter(|&p| within(p))
                        .count();
                    let won = shot
                        .covering(DECAL)
                        .into_iter()
                        .filter(|&p| within(p))
                        .count();
                    assert!(won > 50, "{label}: the decal covers {won} pixels");
                    assert_eq!(lost, 0, "{label}: the base shows through the decal");
                }
            }
        }
    });
}

/// Two world faces 10 cm apart at 1 km, the farther listed second, so drawn first, and keeping a
/// depth tie:
/// 24-bit depth holds them on one step (about 60 cm there), so only the modern look's float
/// depth shows the nearer one (#3519).
#[test]
fn the_modern_look_resolves_faces_ten_centimetres_apart_at_a_kilometre() {
    common::gpu_test(|| {
        let mut ir = SodModelIr::new("CLOSE_FACES");
        for (name, z, index) in [("NEAR", 0.0, DECAL), ("FAR", -0.1, BEHIND)] {
            let first = u32::try_from(ir.vertices.len()).unwrap();
            // Clockwise from the camera.
            ir.vertices.extend(
                [
                    (-100.0, -100.0),
                    (-100.0, 100.0),
                    (100.0, 100.0),
                    (100.0, -100.0),
                ]
                .map(|(x, y)| vertex([x, y, z], [0.0, 0.0, 1.0], index, SCENERY_PROP)),
            );
            let indices = [0, 1, 2, 0, 2, 3].map(|i| first + i);
            push_mesh(&mut ir, name, 4, &indices, false);
        }
        let film = film([0.0, 0.0, 1000.0], Vec::new());
        let scene = FilmScene::new(film, HashMap::new(), Some(world_of(ir)));
        let Some(shot) = shoot_in(&scene, Look::Modern) else {
            return;
        };
        let expected = [[0.0, 0.0, 0.0], [60.0, 20.0, 0.0], [-60.0, -20.0, 0.0]];
        assert_winners("modern at 1 km", &shot, &expected.map(|p| (p, DECAL)));
    });
}

// ---- A ZLINETO line on a coplanar facet -------------------------------------------------------

const LINE: u8 = 33;

/// A shape stream: a square facet (`BASE`), a diamond on it (`DECAL`), then a `ZLINETO` line
/// across the diamond (`LINE`), all in the plane `z = x` (45 degrees about the vertical).
/// `k` metres is the unit: the square reaches `3k`, the diamond `2k`, the line `k`.
///
/// The decoder marks the diamond a decal for being coplanar with the square and the line a
/// decal for lying on the diamond, so the decal pass draws all three in stream order (#448).
fn line_on_facet(k: i16) -> SodModelIr {
    let at = |x: i16, y: i16| [x * k, y * k, x * k];
    let vertices: [[i16; 3]; 10] = [
        at(-3, -3),
        at(-3, 3),
        at(3, 3),
        at(3, -3),
        at(0, -2),
        at(-2, 0),
        at(0, 2),
        at(2, 0),
        at(-1, 0),
        at(1, 0),
    ];
    let mut words: Vec<u16> = vec![OP_ID, 100, 0, 0, 0, OP_VECTORS, 10, 0];
    words.extend(vertices.iter().flatten().map(|&c| c.cast_unsigned()));
    // A register is 12 bytes: vertex `n` sits at `12 n`.
    let polygon = |first: u16| {
        [
            first * 12,
            (first + 1) * 12,
            (first + 2) * 12,
            (first + 3) * 12,
        ]
    };
    words.extend([OP_COLOR, u16::from(BASE), OP_POLYZ, 4]);
    words.extend(polygon(0));
    words.extend([OP_COLOR, u16::from(DECAL), OP_POLYZ, 4]);
    words.extend(polygon(4));
    words.extend([
        OP_LINECOL,
        u16::from(LINE),
        OP_MOVETO,
        8 * 12,
        OP_ZLINETO,
        9 * 12,
    ]);
    words.push(OP_RETURN);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    decode_sod(&bytes, "LINEFACET", None, DecodeMode::Strict).expect("the facet shape decodes")
}

#[test]
fn a_zlineto_line_wins_over_the_facet_it_lies_on_near_and_far() {
    common::gpu_test(|| {
        for (label, d) in RANGES {
            let k = if d < 100.0 { 1 } else { 100 };
            let scene =
                FilmScene::with_single_model(film([0.0, 0.0, d], Vec::new()), line_on_facet(k));
            let Some(shot) = shoot(&scene) else {
                return;
            };
            let k = f32::from(k);
            // The decoder turns each vector half a turn about z, `(-x, -y, z)` (`Vm::load`), so
            // the stream's plane `z = x` is `z = -x` here.
            let plane = |x: f32, y: f32| [-x * k, -y * k, x * k];
            // The line is one pixel wide, so a column of it shows `LINE` on the row of its
            // centre or the row beside it, never the decal it lies on.
            let line_in_column = |x: f32| {
                let (col, row) = shot.pixel(plane(x, 0.0));
                (row - 1..=row + 1).any(|r| shot.at((col, r)) == Some(LINE))
            };
            for x in [-0.8, -0.4, 0.0, 0.4, 0.8] {
                assert!(line_in_column(x), "{label}: no line pixel at x = {x} k");
            }
            // Beside the line the decal still wins over the facet, and the facet outside it.
            assert_winners(
                label,
                &shot,
                &[
                    (plane(0.0, 1.0), DECAL),
                    (plane(0.0, -1.0), DECAL),
                    (plane(0.8, -0.8), DECAL),
                    (plane(2.5, 2.0), BASE),
                    (plane(-2.5, -2.0), BASE),
                ],
            );
        }
    });
}

// ---- A tile lying on the terrain --------------------------------------------------------------

pub(crate) const TERRAIN: u8 = 200;
pub(crate) const TILE: u8 = 170;
const TILE_SHAPE: u16 = 0x0105;

/// A square tile of half-width `half` whose vertices all stand `lift` metres over the ground.
pub(crate) fn tile(half: f32, lift: f32) -> SodModelIr {
    let at = |x: f32, z: f32| vertex([x, lift, z], [0.0, 1.0, 0.0], TILE, SCENERY_PROP);
    let mut ir = SodModelIr::new("TILE");
    // Clockwise from above: far-left, far-right, near-right, near-left.
    ir.vertices = vec![
        at(-half, -half),
        at(half, -half),
        at(half, half),
        at(-half, half),
    ];
    push_mesh(&mut ir, "TILE", 4, &[0, 1, 2, 0, 2, 3], false);
    ir
}

/// One 30-byte `MAP.BIN` record: in use, `color`, indexing `verts` of the anchor table.
fn map_record(color: u8, verts: &[u16]) -> Vec<u8> {
    let mut rec = Vec::with_capacity(30);
    rec.extend(0x01FFu16.to_le_bytes());
    rec.resize(10, 0);
    rec.extend([color, 0]);
    rec.extend(i16::try_from(verts.len()).unwrap().to_le_bytes());
    for v in verts {
        rec.extend(v.to_le_bytes());
    }
    rec.resize(30, 0);
    rec
}

/// A level 3 km square of terrain under a tile of half-width `0.05 d` at the origin whose
/// vertices stand `lift` metres off the ground, seen from `d` metres at 45 degrees.
pub(crate) fn tile_on_terrain(d: f32, lift: f32) -> FilmScene {
    let eye = d * std::f32::consts::FRAC_1_SQRT_2;
    FilmScene::new(
        film([0.0, eye, eye], Vec::new()),
        HashMap::new(),
        Some(terrain_world(tile(0.05 * d, lift))),
    )
}

/// The world of [`tile_on_terrain`]: the square of terrain, `shape` placed once at the origin.
pub(crate) fn terrain_world(shape: SodModelIr) -> World {
    let anchor = |x: i16, z: i16| AnchorPoint { x, y: 0, z };
    let anchors = [
        anchor(-1500, -1500),
        anchor(-1500, 1500),
        anchor(1500, 1500),
        anchor(1500, -1500),
    ];
    let mut map = 0i16.to_le_bytes().to_vec();
    map.extend(map_record(TERRAIN, &[0, 1, 2, 3]));
    // A `SCENERY.scn` of one `SP_POS` at the origin over one `SP_LEAF` of the tile.
    let mut words = [0i32; 8];
    words[5] = 12;
    words[6] = 10;
    words[7] = i32::from(TILE_SHAPE);
    let scenery: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let inputs = WorldInputs {
        anchors: &anchors,
        map: Some(&map),
        scenery: Some(scenery.as_slice().into()),
        view_eyes: &[],
        max_zoom: 1.0,
        lod_spans: &LodSpan::path(&[], 1, 0.804),
        scenery_detail: 1,
        anchored_shapes: &HashMap::new(),
        stand_ins: None,
        light: ShadeLight::default(),
    };
    let shapes = HashMap::from([(TILE_SHAPE, shape)]);
    let world = build_world(&inputs, &shapes).expect("the synthetic world builds");
    assert_eq!(world.props_placed, 1, "the tile is placed");
    world
}

#[test]
fn a_tile_within_the_lie_tolerance_wins_over_the_terrain_near_and_far() {
    common::gpu_test(|| {
        for ((label, d), look) in RANGES.into_iter().flat_map(|r| LOOKS.map(|l| (r, l))) {
            // Snapped onto the ground, a tile 8 cm under it or over it (the tolerance is
            // 10 cm) is drawn after the terrain and wins; 8 cm is far under the 24-bit
            // depth step at 2 km, so in the 24-bit looks a tile left in the depth test would tie or lose.
            for lift in [-0.08, 0.08] {
                let Some(shot) = shoot_in(&tile_on_terrain(d, lift), look) else {
                    return;
                };
                let a = 0.05 * d;
                assert_winners(
                    &format!("{label}, {look:?}, lift {lift}"),
                    &shot,
                    &[
                        ([0.0, 0.0, 0.0], TILE),
                        ([0.5 * a, 0.0, 0.5 * a], TILE),
                        ([-0.5 * a, 0.0, -0.5 * a], TILE),
                        ([0.5 * a, 0.0, -0.5 * a], TILE),
                        ([3.0 * a, 0.0, 0.0], TERRAIN),
                        ([0.0, 0.0, 3.0 * a], TERRAIN),
                    ],
                );
            }
        }
    });
}

#[test]
fn a_tile_beyond_the_lie_tolerance_stays_under_the_terrain_near_and_far() {
    common::gpu_test(|| {
        for ((label, d), look) in RANGES.into_iter().flat_map(|r| LOOKS.map(|l| (r, l))) {
            // Out of tolerance it is no ground tile: its depth, `0.1 + 0.01 d` metres under the ground,
            // loses to the terrain.
            let Some(shot) = shoot_in(&tile_on_terrain(d, -(0.1 + 0.01 * d)), look) else {
                return;
            };
            let a = 0.05 * d;
            assert_winners(
                &format!("{label}, {look:?}"),
                &shot,
                &[
                    ([0.0, 0.0, 0.0], TERRAIN),
                    ([0.5 * a, 0.0, 0.5 * a], TERRAIN),
                    ([-0.5 * a, 0.0, -0.5 * a], TERRAIN),
                ],
            );
        }
    });
}

// ---- An actor crossing a scenery polygon ------------------------------------------------------

const WALL: u8 = 60;
const ACTOR: u8 = 90;
const ACTOR_SHAPE: u16 = 7;
/// The sprite image of [`small_sized_shape_with_a_sprite`].
const CEL: u16 = 0x1F00;

/// A wall of half-width `0.3 d` in the plane `z = 0` and the world holding it.
fn wall_world(d: f32) -> World {
    let w = 0.3 * d;
    let at = |x: f32, y: f32| vertex([x, y, 0.0], [0.0, 0.0, 1.0], WALL, SCENERY_PROP);
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    ir.vertices = vec![at(-w, -w), at(-w, w), at(w, w), at(w, -w)];
    push_mesh(&mut ir, "WORLD_PROP", 4, &[0, 1, 2, 0, 2, 3], false);
    world_of(ir)
}

/// An actor quad of half-width `a` turned 40 degrees about the vertical, so its right half
/// stands in front of the wall's plane and its left half behind it.
fn crossing_quad(a: f32) -> SodModelIr {
    let tilt = 40f32.to_radians().tan();
    let at = |x: f32, y: f32| vertex([x, y, x * tilt], [0.0, 0.0, 1.0], ACTOR, 0);
    let mut ir = SodModelIr::new("CROSS");
    ir.vertices = vec![at(-a, -a), at(-a, a), at(a, a), at(a, -a)];
    push_mesh(&mut ir, "CROSS", 4, &[0, 1, 2, 0, 2, 3], false);
    ir
}

#[test]
fn an_actor_crossing_a_scenery_polygon_wins_where_it_is_nearer_near_and_far() {
    common::gpu_test(|| {
        for (label, d) in RANGES {
            let a = 0.1 * d;
            let actor = ActorTransform {
                actor_id: 0,
                model_name: "CROSS".to_string(),
                shape_id: ACTOR_SHAPE,
                rotation_quat: [0.0, 0.0, 0.0, 1.0],
                position_meters: [0.0, 0.0, 0.0],
                state_mask: 0,
                casts_shadow: false,
                view: false,
                joint_angles_bam: Vec::new(),
            };
            let shapes = HashMap::from([(ACTOR_SHAPE, crossing_quad(a))]);
            let scene = FilmScene::new(
                film([0.0, 0.0, d], vec![actor]),
                shapes,
                Some(wall_world(d)),
            );
            let Some(shot) = shoot(&scene) else {
                return;
            };
            let tilt = 40f32.to_radians().tan();
            let on_actor = |x: f32, y: f32| [x * a, y * a, x * a * tilt];
            // Right of the crossing the actor is nearer; left of it the wall hides the actor.
            // The nearest probes lie 0.15 a from the crossing, 0.0126 d of depth apart.
            assert_winners(
                label,
                &shot,
                &[
                    (on_actor(0.15, 0.0), ACTOR),
                    (on_actor(0.6, 0.0), ACTOR),
                    (on_actor(0.6, 0.5), ACTOR),
                    (on_actor(-0.15, 0.0), WALL),
                    (on_actor(-0.6, 0.0), WALL),
                    (on_actor(-0.6, -0.5), WALL),
                ],
            );
        }
    });
}

// ---- A list-ranked shape (ADR 0056) ----------------------------------------------------------

const EARLIER: u8 = 40;
const LATER: u8 = 15;

/// Two overlapping squares of one list-ranked shape facing a camera at `+z`, half-width `s`:
/// the earlier (rank 1) nearer the camera at `z = 0.5 s`, the later (rank 2) behind it at
/// `z = -0.5 s`, with a rank sphere about the origin that holds both.
fn ranked_squares(s: f32) -> SodModelIr {
    let ranked = |x: f32, y: f32, z: f32, index: u8, list_rank: u32| SodVertex {
        list_rank,
        ..vertex([x, y, z], [0.0, 0.0, 1.0], index, 0)
    };
    let square = |x0: f32, x1: f32, z: f32, index: u8, rank: u32| {
        let h = 0.5 * s;
        [
            ranked(x0, -h, z, index, rank),
            ranked(x0, h, z, index, rank),
            ranked(x1, h, z, index, rank),
            ranked(x1, -h, z, index, rank),
        ]
    };
    let mut ir = SodModelIr::new("RANKED");
    ir.vertices = square(-s, 0.4 * s, 0.5 * s, EARLIER, 1).to_vec();
    push_mesh(&mut ir, "EARLIER", 4, &[0, 1, 2, 0, 2, 3], false);
    ir.vertices.extend(square(-0.4 * s, s, -0.5 * s, LATER, 2));
    push_mesh(&mut ir, "LATER", 4, &[4, 5, 6, 4, 6, 7], false);
    ir.rank_spheres.push(stunt_core::contracts::RankSphere {
        vertices: 0..8,
        centre: [0.0, 0.0, 0.0],
        radius: 1.2 * s,
    });
    ir
}

#[test]
fn a_ranked_shapes_later_polygon_covers_an_earlier_nearer_one_near_and_far() {
    common::gpu_test(|| {
        for (label, d) in RANGES {
            let s = 0.2 * d;
            let film = film([0.0, 0.0, d], Vec::new());
            let scene = FilmScene::with_single_model(film, ranked_squares(s));
            let Some(shot) = shoot(&scene) else {
                return;
            };
            assert_winners(
                label,
                &shot,
                &[
                    // Where they overlap the later square wins, though it lies behind.
                    ([0.0, 0.0, -0.5 * s], LATER),
                    ([-0.8 * s, 0.0, 0.5 * s], EARLIER),
                    ([0.8 * s, 0.0, -0.5 * s], LATER),
                ],
            );
        }
    });
}

// ---- A raised world prop behind a nearer one, just below the eye (ADR 0065) --------------------

const NEAR_FACE: u8 = 70;
const ROOF: u8 = 25;

/// The indices of the quad on vertices `b` to `b + 3`, as two triangles wound each way, so either
/// side faces the eye.
fn both_ways(b: u32) -> [u32; 12] {
    [
        b,
        b + 1,
        b + 2,
        b,
        b + 2,
        b + 3,
        b + 2,
        b + 1,
        b,
        b + 3,
        b + 2,
        b,
    ]
}

/// The heights below the eye's 34.4 m of the tops of [`wall_before_ramps`]' ramps, one ramp
/// each, so that some top truncates far enough toward the centre row whatever its sub-pixel.
const RAMP_TOPS: [f32; 4] = [33.9, 33.65, 33.4, 33.15];

/// The x of ramp `i` of [`wall_before_ramps`], 12 m wide.
fn ramp_x(i: usize) -> f32 {
    -30.0 + 16.0 * f32::from(u8::try_from(i).unwrap())
}

/// A world holding a wall facing the eye 350 m off and, behind it, ramps rising from the
/// ground 140 m behind the wall to just below the eye's height of 34.4 m 100 m behind it, as
/// `location`'s mountain hides the legs of shape 0x644's far tunnel roof (#1684). Every face is
/// wound both ways, so either side faces the eye.
fn wall_before_ramps() -> World {
    let toward = [0.0, 0.0, -1.0];
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    let wall = |x: f32, y: f32| vertex([x, y, -100.0], toward, NEAR_FACE, SCENERY_PROP);
    ir.vertices = vec![
        wall(-60.0, 0.0),
        wall(-60.0, 70.0),
        wall(60.0, 70.0),
        wall(60.0, 0.0),
    ];
    push_mesh(&mut ir, "WALL", 4, &both_ways(0), false);
    for (i, top) in RAMP_TOPS.into_iter().enumerate() {
        let (x0, x1) = (ramp_x(i), ramp_x(i) + 12.0);
        let ramp = |x: f32, y: f32, z: f32| vertex([x, y, z], toward, ROOF, SCENERY_PROP);
        ir.vertices.extend([
            ramp(x0, 0.0, 40.0),
            ramp(x0, top, 0.0),
            ramp(x1, top, 0.0),
            ramp(x1, 0.0, 40.0),
        ]);
        let b = u32::try_from(ir.vertices.len() - 4).unwrap();
        push_mesh(&mut ir, "RAMP", 4, &both_ways(b), false);
    }
    world_of(ir)
}

/// The ramps' tops lie just below the eye's height, so the snapped pixel's ray grazes their
/// horizontal plane and the slide would pull them in front of the wall; they keep their own
/// depth, and the wall hides every ramp as it does in true depth.
#[test]
fn a_raised_world_prop_behind_a_nearer_face_is_not_slid_in_front_of_it() {
    common::gpu_test(|| {
        let film = film([0.0, 34.4, -450.0], Vec::new());
        let scene = FilmScene::new(film, HashMap::new(), Some(wall_before_ramps()));
        let Some(shot) = shoot(&scene) else {
            return;
        };
        let shown = shot.covering(ROOF);
        assert!(shown.is_empty(), "ramps drawn over the wall at {shown:?}");
        assert_winners(
            "ramps behind the wall",
            &shot,
            &[([0.0, 20.0, -100.0], NEAR_FACE)],
        );
    });
}

// ---- A raised world prop face in front of a farther one, just above the eye (ADR 0065) ---------

const TOWER: u8 = 18;

/// How many ramps [`ramps_before_tower`] holds, their tops spread just above the eye's height
/// so that some top's snapped ray grazes its horizontal plane whatever its sub-pixel.
const TOWER_RAMPS: u8 = 16;

/// A world holding [`TOWER_RAMPS`] ramps facing the eye, 8 m wide and overlapping a metre so
/// no seam shows between them, rising from the ground 40 m in front of their tops to 0.1 to
/// 1.6 m above the eye's height of 34.4 m 350 m off, and behind them a tower 650 m off whose top
/// lies far below every ramp's top in the view, as `location`'s mountain hides bridge tower
/// 0x295 (#1692). Every face is wound both ways, so either side faces the eye.
fn ramps_before_tower() -> World {
    let toward = [0.0, 0.0, -1.0];
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    let tower = |x: f32, y: f32| vertex([x, y, 200.0], toward, TOWER, SCENERY_PROP);
    ir.vertices = vec![
        tower(-60.0, 0.0),
        tower(-60.0, 27.0),
        tower(60.0, 27.0),
        tower(60.0, 0.0),
    ];
    push_mesh(&mut ir, "TOWER", 4, &both_ways(0), false);
    for i in 0..TOWER_RAMPS {
        let x0 = -64.0 + 8.0 * f32::from(i);
        let x1 = x0 + 9.0;
        let top = 34.5 + 0.1 * f32::from(i);
        let ramp = |x: f32, y: f32, z: f32| vertex([x, y, z], toward, NEAR_FACE, SCENERY_PROP);
        ir.vertices.extend([
            ramp(x0, 0.0, -140.0),
            ramp(x0, top, -100.0),
            ramp(x1, top, -100.0),
            ramp(x1, 0.0, -140.0),
        ]);
        let b = u32::try_from(ir.vertices.len() - 4).unwrap();
        push_mesh(&mut ir, "RAMP", 4, &both_ways(b), false);
    }
    world_of(ir)
}

/// The view is pitched down past the ramps' tops, so truncation moves each down toward the
/// centre row; its snapped ray then grazes the horizontal plane through it and the slide would
/// push it far behind the tower, taking the ramp's upper rows with it. Such a top keeps its own
/// depth, and the ramps hide the tower as in true depth.
#[test]
fn a_raised_world_prop_in_front_of_a_farther_face_is_not_slid_behind_it() {
    common::gpu_test(|| {
        let film = film([0.0, 34.4, -450.0], Vec::new());
        let scene = FilmScene::new(film, HashMap::new(), Some(ramps_before_tower()));
        let Some(shot) = shoot(&scene) else {
            return;
        };
        let shown = shot.covering(TOWER);
        assert!(shown.is_empty(), "tower drawn over the ramps at {shown:?}");
        assert_winners(
            "ramps before the tower",
            &shot,
            &[([0.0, 20.0, -110.0], NEAR_FACE)],
        );
    });
}

// ---- A steep world prop face with its foot on the ground, seen from just above it (ADR 0065) ----

/// The distances of [`towers_before_roofs`]' towers, spread so that the feet, which project 1 to
/// 3 rows below the horizon from 0.2 m up, fall at several places within a pixel.
const TOWER_DISTANCES: [f32; 8] = [18.0, 20.5, 23.0, 26.0, 29.5, 33.0, 37.0, 42.0];

/// A world holding, for each of [`TOWER_DISTANCES`], a tower face standing on the ground that
/// far from the eye and, a tenth farther, a roof wholly more than 1 m up and well inside the
/// tower's outline, as BOMB's church nave stands behind its tower (#3766). Every face is wound
/// both ways, so either side faces the eye.
fn towers_before_roofs() -> World {
    let toward = [0.0, 0.0, -1.0];
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    for (i, d) in (0u8..).zip(TOWER_DISTANCES) {
        let across = -0.35 + 0.1 * f32::from(i);
        let mut face = |half: f32, y0: f32, y1: f32, z: f32, index: u8| {
            let (x0, x1) = ((across - half) * z, (across + half) * z);
            let at = |x: f32, y: f32| vertex([x, y, z], toward, index, SCENERY_PROP);
            let b = u32::try_from(ir.vertices.len()).unwrap();
            ir.vertices
                .extend([at(x0, y0), at(x0, y1), at(x1, y1), at(x1, y0)]);
            push_mesh(&mut ir, "FACE", 4, &both_ways(b), false);
        };
        face(0.04, 0.0, 0.3 * d, d, TOWER);
        face(0.02, 1.1, 0.15 * d, 1.1 * d, ROOF);
    }
    world_of(ir)
}

/// From 0.2 m up, the snapped ray to a tower's foot grazes the ground, and the slide would push
/// the foot far off, leaning the face back behind its roof. The foot of a steep face keeps its
/// own depth, and the tower hides the roof as in true depth.
#[test]
fn a_steep_world_prop_face_seen_from_near_the_ground_is_not_leant_back() {
    common::gpu_test(|| {
        let film = film_looking_at(
            [0.0, 0.2, 0.0],
            [0.0, 0.2, 100.0],
            Vec::new(),
            PaletteControls::default().sky,
        );
        let scene = FilmScene::new(film, HashMap::new(), Some(towers_before_roofs()));
        let Some(shot) = shoot(&scene) else {
            return;
        };
        let shown = shot.covering(ROOF);
        assert!(shown.is_empty(), "roofs drawn over the towers at {shown:?}");
        assert!(!shot.covering(TOWER).is_empty(), "no tower drawn");
    });
}

// ---- An actor painted in list order in the parity look (ADR 0066) ------------------------------

/// `ir` painted with each triangle at `places` and `sorts` (`start, mid, end` and gate).
fn painted(
    mut ir: SodModelIr,
    places: Vec<u32>,
    sorts: Vec<stunt_core::contracts::SortBranches>,
) -> SodModelIr {
    assert_eq!(places.len(), ir.indices.len() / 3, "one place a triangle");
    ir.paint = Some(stunt_core::contracts::ListPaint { places, sorts });
    ir
}

/// An actor of shape [`ACTOR_SHAPE`] at the origin, unturned.
fn actor_at(actor_id: u32, shape_id: u16, position_meters: [f32; 3]) -> ActorTransform {
    ActorTransform {
        actor_id,
        model_name: "PAINTED".to_string(),
        shape_id,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters,
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    }
}

/// [`ranked_squares`] unranked, each square wound both ways, so either side faces the eye.
fn two_squares(s: f32) -> SodModelIr {
    let mut ir = ranked_squares(s);
    for v in &mut ir.vertices {
        v.list_rank = 0;
    }
    ir.rank_spheres.clear();
    ir.indices.clear();
    ir.nodes.clear();
    ir.root_nodes.clear();
    let (b0, b1) = (both_ways(0), both_ways(4));
    ir.indices.extend_from_slice(&b0);
    let id = ir.allocate_node(
        "EARLIER",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 4,
            index_offset: 0,
            index_count: 12,
            is_decal: false,
        },
    );
    ir.root_nodes.push(id);
    ir.indices.extend_from_slice(&b1);
    let id = ir.allocate_node(
        "LATER",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 4,
            vertex_count: 4,
            index_offset: 12,
            index_count: 12,
            is_decal: false,
        },
    );
    ir.root_nodes.push(id);
    ir
}

/// In the parity look a painted actor's later polygon covers an earlier, nearer one, as
/// `PLAYONE` paints it; the other looks keep the nearer one.
#[test]
fn a_painted_actors_later_polygon_covers_an_earlier_nearer_one_near_and_far() {
    common::gpu_test(|| {
        for ((label, d), look) in RANGES.into_iter().flat_map(|r| LOOKS.map(|l| (r, l))) {
            let s = 0.2 * d;
            let shape = painted(
                two_squares(s),
                [vec![0; 4], vec![1; 4]].concat(),
                Vec::new(),
            );
            let film = film([0.0, 0.0, d], vec![actor_at(0, ACTOR_SHAPE, [0.0; 3])]);
            let scene = FilmScene::new(film, HashMap::from([(ACTOR_SHAPE, shape)]), None);
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            let overlap = if look == Look::Mode13h {
                LATER
            } else {
                EARLIER
            };
            assert_winners(
                &format!("{label} {look:?}"),
                &shot,
                &[
                    ([0.0, 0.0, 0.5 * s], overlap),
                    ([-0.8 * s, 0.0, 0.5 * s], EARLIER),
                    ([0.8 * s, 0.0, -0.5 * s], LATER),
                ],
            );
        }
    });
}

/// A `SORT` whose flag is a face between the squares runs its second branch first when the
/// eye is behind the face, so in the parity look the square painted last swaps with the side
/// the eye is on.
#[test]
fn a_painted_actors_sort_swaps_its_branches_with_the_eye_near_and_far() {
    common::gpu_test(|| {
        for ((label, d), side) in RANGES
            .into_iter()
            .flat_map(|r| [1.0f32, -1.0].map(|k| (r, k)))
        {
            let s = 0.2 * d;
            let sort = stunt_core::contracts::SortBranches {
                start: 0,
                mid: 1,
                end: 2,
                gate: VisibilityCondition::FacesEye {
                    point: [0.0; 3],
                    normal: [0.0, 0.0, 1.0],
                    replay: None,
                },
            };
            let shape = painted(
                two_squares(s),
                [vec![0; 4], vec![1; 4]].concat(),
                vec![sort],
            );
            let film = film(
                [0.0, 0.0, side * d],
                vec![actor_at(0, ACTOR_SHAPE, [0.0; 3])],
            );
            let scene = FilmScene::new(film, HashMap::from([(ACTOR_SHAPE, shape)]), None);
            let Some(shot) = shoot(&scene) else {
                return;
            };
            // In front of the face the inline branch (EARLIER) runs first and LATER covers it;
            // behind it LATER runs first and EARLIER, now the farther, covers it.
            let want = if side > 0.0 { LATER } else { EARLIER };
            assert_winners(
                &format!("{label} side {side}"),
                &shot,
                &[([0.0, 0.0, 0.0], want)],
            );
        }
    });
}

/// A painted actor still loses to a nearer scenery polygon: it is painted inside itself only.
#[test]
fn a_painted_actor_crossing_a_scenery_polygon_wins_where_it_is_nearer_near_and_far() {
    common::gpu_test(|| {
        for (label, d) in RANGES {
            let a = 0.1 * d;
            let shape = painted(crossing_quad(a), vec![0, 0], Vec::new());
            let film = film([0.0, 0.0, d], vec![actor_at(0, ACTOR_SHAPE, [0.0; 3])]);
            let scene = FilmScene::new(
                film,
                HashMap::from([(ACTOR_SHAPE, shape)]),
                Some(wall_world(d)),
            );
            let Some(shot) = shoot(&scene) else {
                return;
            };
            let tilt = 40f32.to_radians().tan();
            let on_actor = |x: f32, y: f32| [x * a, y * a, x * a * tilt];
            assert_winners(
                label,
                &shot,
                &[(on_actor(0.6, 0.0), ACTOR), (on_actor(-0.6, 0.0), WALL)],
            );
        }
    });
}

/// An actor of one decal quad of half-width `a` in the plane `z`, colour `index`.
fn decal_quad(a: f32, z: f32, index: u8) -> SodModelIr {
    let at = |x: f32, y: f32| vertex([x, y, z], [0.0, 0.0, 1.0], index, 0);
    let mut ir = SodModelIr::new("DECAL");
    ir.vertices = vec![at(-a, -a), at(-a, a), at(a, a), at(a, -a)];
    push_mesh(&mut ir, "DECAL", 4, &[0, 1, 2, 0, 2, 3], true);
    painted(ir, vec![0, 0], Vec::new())
}

/// A painted actor's decal coplanar with a world prop's face wins the tie through the `[I5]`
/// bias, as `bomb` 3466's markings do.
#[test]
fn a_painted_actors_decal_wins_a_tie_with_a_world_face_near_and_far() {
    common::gpu_test(|| {
        for (label, d) in RANGES {
            let shape = decal_quad(0.1 * d, 0.0, ACTOR);
            let film = film([0.0, 0.0, d], vec![actor_at(0, ACTOR_SHAPE, [0.0; 3])]);
            let scene = FilmScene::new(
                film,
                HashMap::from([(ACTOR_SHAPE, shape)]),
                Some(wall_world(d)),
            );
            let Some(shot) = shoot(&scene) else {
                return;
            };
            assert_winners(
                label,
                &shot,
                &[([0.0, 0.0, 0.0], ACTOR), ([0.2 * d, 0.0, 0.0], WALL)],
            );
        }
    });
}

/// A painted actor's decal writes its depth after it is painted, so an actor behind it is
/// hidden there whichever is drawn first.
#[test]
fn a_painted_actors_decal_hides_an_actor_behind_it_near_and_far() {
    common::gpu_test(|| {
        for (label, d) in RANGES {
            let a = 0.1 * d;
            let near = decal_quad(a, 0.2 * d, ACTOR);
            let far = painted(
                two_squares(a),
                [vec![0; 4], vec![1; 4]].concat(),
                Vec::new(),
            );
            let film = film(
                [0.0, 0.0, d],
                vec![
                    actor_at(0, ACTOR_SHAPE, [0.0; 3]),
                    actor_at(1, ACTOR_SHAPE + 1, [0.0; 3]),
                ],
            );
            let scene = FilmScene::new(
                film,
                HashMap::from([(ACTOR_SHAPE, near), (ACTOR_SHAPE + 1, far)]),
                None,
            );
            let Some(shot) = shoot(&scene) else {
                return;
            };
            assert_winners(label, &shot, &[([0.0, 0.0, 0.2 * d], ACTOR)]);
        }
    });
}

// ---- Actors painted over each other in the scenery walk's order (ADR 0081) -------------------

/// A one-slice film from `height` metres over the origin toward `+z` with zero view words, so
/// the game's own words cull and order its `actors`.
fn film_the_game_orders(height: f32, actors: Vec<ActorTransform>) -> FilmTimeline {
    film_the_game_orders_under(height, actors, PaletteControls::default().sky)
}

/// [`film_the_game_orders`] with film variable 13 (`palette.sky`, which also sets the sun) at
/// `sky`.
fn film_the_game_orders_under(height: f32, actors: Vec<ActorTransform>, sky: u16) -> FilmTimeline {
    let record = TrajectoryRecord {
        tick: 0,
        camera: CameraTransform {
            eye: [0.0, height, 0.0],
            target: [0.0, height, 1000.0],
            view_bam: Some([0; 3]),
            ..CameraTransform::default()
        },
        actors,
        audio_cues: Vec::new(),
        palette: PaletteControls {
            sky,
            ..Default::default()
        },
        bank: Default::default(),
    };
    FilmTimeline::new(
        vec![SliceKeyframe {
            record,
            tick: 0,
            tick_duration: 1,
        }],
        Vec::new(),
    )
}

/// A painted square of half-width `a` in the plane `z` of its model, wound both ways.
fn painted_square(a: f32, z: f32, index: u8) -> SodModelIr {
    let at = |x: f32, y: f32| vertex([x, y, z], [0.0, 0.0, -1.0], index, 0);
    let mut ir = SodModelIr::new("SQUARE");
    ir.vertices = vec![at(-a, -a), at(-a, a), at(a, a), at(a, -a)];
    push_mesh(&mut ir, "SQUARE", 4, &both_ways(0), false);
    painted(ir, vec![0; 4], Vec::new())
}

/// The parity and modern looks paint the actor whose slot is nearer over the farther one, though
/// its square lies behind the other's. Given in either slot order.
#[test]
fn actors_are_painted_in_the_walks_order_not_by_their_faces_depths() {
    common::gpu_test(|| {
        for swap in [false, true] {
            // The far slot's square at 70 m, the near slot's at 100 m.
            let far_slot = (ACTOR_SHAPE, [0.0, 0.0, 100.0]);
            let near_slot = (ACTOR_SHAPE + 1, [0.0, 0.0, 80.0]);
            let slots = if swap {
                [near_slot, far_slot]
            } else {
                [far_slot, near_slot]
            };
            let actors = (0u32..)
                .zip(slots)
                .map(|(id, (shape, at))| actor_at(id, shape, at))
                .collect();
            let shapes = HashMap::from([
                (ACTOR_SHAPE, painted_square(5.0, -30.0, EARLIER)),
                (ACTOR_SHAPE + 1, painted_square(10.0, 20.0, LATER)),
            ]);
            let scene = FilmScene::new(film_the_game_orders(0.0, actors), shapes, None);
            for (look, want) in [(Look::Mode13h, LATER), (Look::Modern, LATER)] {
                let Some(shot) = shoot_in(&scene, look) else {
                    return;
                };
                assert_winners(
                    &format!("swap {swap} {look:?}"),
                    &shot,
                    &[([0.0, 0.0, 70.0], want)],
                );
            }
        }
    });
}

/// A painted actor still loses to a nearer scenery polygon.
#[test]
fn an_actor_painted_in_the_walks_order_stays_behind_a_nearer_wall() {
    common::gpu_test(|| {
        let shapes = HashMap::from([(ACTOR_SHAPE, painted_square(5.0, 0.0, ACTOR))]);
        let film = film_the_game_orders(0.0, vec![actor_at(0, ACTOR_SHAPE, [0.0, 0.0, 100.0])]);
        let at = |x: f32, y: f32| vertex([x, y, 50.0], [0.0, 0.0, -1.0], WALL, SCENERY_PROP);
        let mut wall = SodModelIr::new("WORLD_SCENERY");
        wall.vertices = vec![
            at(-15.0, -15.0),
            at(-15.0, 15.0),
            at(15.0, 15.0),
            at(15.0, -15.0),
        ];
        push_mesh(&mut wall, "WORLD_PROP", 4, &both_ways(0), false);
        let scene = FilmScene::new(film, shapes, Some(world_of(wall)));
        for look in [Look::Mode13h, Look::Modern] {
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            assert_winners(&format!("{look:?}"), &shot, &[([0.0, 0.0, 100.0], WALL)]);
        }
    });
}

/// The parity and modern looks paint an actor wholly under the ground over it, as `PLAYONE`
/// paints the ground first.
#[test]
fn the_ground_never_hides_an_actor_painted_in_the_walks_order() {
    common::gpu_test(|| {
        let shapes = HashMap::from([(ACTOR_SHAPE, painted_square(3.0, 0.0, ACTOR))]);
        let at = [0.0, -5.0, 100.0];
        let film = film_the_game_orders(30.0, vec![actor_at(0, ACTOR_SHAPE, at)]);
        let scene = FilmScene::new(film, shapes, Some(terrain_world(tile(0.5, 0.0))));
        for (look, want) in [(Look::Mode13h, ACTOR), (Look::Modern, ACTOR)] {
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            assert_winners(&format!("{look:?}"), &shot, &[(at, want)]);
        }
    });
}

/// A huge ground prop at a grazing eye never hides an actor painted in the walk's order.
///
/// The ground is one corner triangle of the 384 m plaza prop `0x064A` at `egalloc-egalloc4`
/// tick 9120, relative to its placement, with the corners' `floor_bias` values: the snapped
/// corners' rasterised depth can reach in front of the analytic plane `painted_depth` holds the
/// actor at.
#[test]
fn a_ground_prop_never_hides_an_actor_at_a_grazing_eye() {
    common::gpu_test(|| {
        let at = [54.52, -0.114_227_3, -16.62];
        let shapes = HashMap::from([(ACTOR_SHAPE, painted_square(0.5, 0.0, ACTOR))]);
        let record = TrajectoryRecord {
            tick: 0,
            camera: CameraTransform {
                eye: [53.5, 0.114_227_295, -15.4],
                target: [681.691, 193.699_83, -768.991_8],
                fov_degrees: 42.673_717,
                roll_radians: 0.007_669_904_3,
                view_bam: Some([0; 3]),
                ..CameraTransform::default()
            },
            actors: vec![actor_at(0, ACTOR_SHAPE, at)],
            audio_cues: Vec::new(),
            palette: PaletteControls::default(),
            bank: Default::default(),
        };
        let film = FilmTimeline::new(
            vec![SliceKeyframe {
                record,
                tick: 0,
                tick_duration: 1,
            }],
            Vec::new(),
        );
        let corners = [
            ([0.031_25, 0.0, 191.843_75], 2.5),
            ([0.031_25, 0.0, -191.781_25], -0.5),
            ([191.843_75, 0.0, -191.843_75], 1.0),
        ];
        let mut ground = SodModelIr::new("PLAZA");
        ground.vertices = corners
            .iter()
            .map(|&(position, floor_bias)| {
                let mut v = vertex(position, [0.0, -1.0, 0.0], TILE, SCENERY_PROP);
                v.flags = 1;
                v.decal_tie = 1;
                v.floor_bias = floor_bias;
                v
            })
            .collect();
        push_mesh(&mut ground, "WORLD_GROUND", 3, &[0, 1, 2, 0, 2, 1], false);
        let scene = FilmScene::new(film, shapes, Some(world_of(ground)));
        for (look, want) in [(Look::Mode13h, ACTOR), (Look::Modern, ACTOR)] {
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            assert_winners(&format!("{look:?}"), &shot, &[(at, want)]);
        }
    });
}

/// A shadow height half a metre under the ground, and one the ground does not hide.
const SUNK: f32 = -0.5;
const PROUD: f32 = 0.5;

/// The camera [`shadow_pixels`] draws with.
#[derive(Clone, Copy)]
enum ShadowView {
    Film,
    Free,
    Orthographic,
    /// Orthographic from 2 m up, looking up: the view where a painted shadow would show through a
    /// nearer wall.
    OrthographicUp,
}

/// The shadow pixels of a flat actor 60 m ahead whose ground shadow is moved to `y`, over
/// `world`, seen by the film's camera, which looks down at it, or one that is `view`.
fn shadow_pixels(world: World, y: f32, view: ShadowView, culled: bool) -> Option<usize> {
    let shapes = HashMap::from([(ACTOR_SHAPE, painted_floor(3.0, ACTOR))]);
    let actor = ActorTransform {
        casts_shadow: true,
        ..actor_at(0, ACTOR_SHAPE, [0.0, 3.0, 60.0])
    };
    let scene = FilmScene::new(film_the_game_orders(20.0, vec![actor]), shapes, Some(world));
    let mut test =
        common::gpu_or_skip_offscreen(&scene, Offscreen::default(), RenderOptions::default())?;
    let mut frame = scene.frame(0.0);
    frame.actors[0].shadow_matrix.as_mut().expect("a shadow")[13] = y;
    // Looking down, so that no camera here sees the flat shadow edge-on.
    frame.view.target = [0.0, 0.0, 60.0];
    if let ShadowView::OrthographicUp = view {
        frame.view.eye[1] = 2.0;
        frame.view.target[1] = 10.0;
    }
    if culled {
        // The game's cull drops the body and keeps the shadow, so no actor is painted.
        frame.actors[0].culled = true;
        frame.paint_order.clear();
    }
    let mut controller = CameraController::default();
    controller.set_authored_transform(frame.view);
    match view {
        ShadowView::Film => {}
        ShadowView::Free => controller.use_free_cam(1.0, 0.01),
        // Still the film's own transform, so only the projection tells it from the film's.
        ShadowView::Orthographic | ShadowView::OrthographicUp => {
            controller.projection = Projection::Orthographic { half_height: 20.0 };
        }
    }
    let page = test.draw_with(&frame, Some(&controller));
    Some(
        page.layers()
            .iter()
            .zip(page.indices())
            .filter(|&(&layer, &index)| layer == LAYER_FIRST_ACTOR && index == 0)
            .count(),
    )
}

/// Under the film's camera the parity look paints a shadow over the ground it lies under, as
/// `PLAYONE` does; a nearer wall still hides it, and another camera keeps the ground's depth.
#[test]
fn flat_ground_hides_no_shadow_under_the_films_camera() {
    common::gpu_test(|| {
        let ground = || terrain_world(tile(0.5, 0.0));
        let Some(film) = shadow_pixels(ground(), SUNK, ShadowView::Film, false) else {
            return;
        };
        assert!(film > 100, "the sunk shadow shows: {film}");
        // The shadow of an actor whose body the game culls, with no actor left to paint.
        let alone = shadow_pixels(ground(), SUNK, ShadowView::Film, true).expect("adapter");
        assert!(alone > 100, "the shadow of a culled actor shows: {alone}");
        assert_eq!(
            shadow_pixels(ground(), SUNK, ShadowView::Free, false),
            Some(0),
            "a detached camera keeps the ground's depth"
        );
        let proud = shadow_pixels(ground(), PROUD, ShadowView::Orthographic, false);
        assert!(
            proud.expect("adapter") > 20,
            "the camera sees it: {proud:?}"
        );
        assert_eq!(
            shadow_pixels(ground(), SUNK, ShadowView::Orthographic, false),
            Some(0),
            "an orthographic camera keeps the ground's depth"
        );
        let wall = || {
            let at = |x: f32, y: f32| vertex([x, y, 30.0], [0.0, 0.0, -1.0], WALL, SCENERY_PROP);
            let mut wall = SodModelIr::new("WORLD_SCENERY");
            wall.vertices = vec![
                at(-10.0, -5.0),
                at(-10.0, 18.0),
                at(10.0, 18.0),
                at(10.0, -5.0),
            ];
            push_mesh(&mut wall, "WORLD_PROP", 4, &both_ways(0), false);
            world_of(wall)
        };
        assert_eq!(
            shadow_pixels(wall(), SUNK, ShadowView::Film, false),
            Some(0),
            "a nearer wall hides it"
        );
        let up = shadow_pixels(ground(), PROUD, ShadowView::OrthographicUp, false);
        assert!(up.expect("adapter") > 20, "the camera sees it: {up:?}");
        assert_eq!(
            shadow_pixels(wall(), PROUD, ShadowView::OrthographicUp, false),
            Some(0),
            "an orthographic camera keeps the wall in front of the shadow"
        );
    });
}

/// The parity look draws a still slot's shadow through its level matrix; the modern look keeps
/// the ground's.
#[test]
fn only_the_parity_look_draws_a_shadow_through_the_still_matrix() {
    common::gpu_test(|| {
        let shapes = HashMap::from([(ACTOR_SHAPE, painted_floor(3.0, ACTOR))]);
        let actor = ActorTransform {
            casts_shadow: true,
            ..actor_at(0, ACTOR_SHAPE, [0.0, 3.0, 60.0])
        };
        let film = film_the_game_orders(20.0, vec![actor]);
        let world = terrain_world(tile(0.5, 0.0));
        let scene = FilmScene::new(film, shapes, Some(world));
        for (look, same) in [(Look::Mode13h, false), (Look::Modern, true)] {
            let options = RenderOptions {
                look,
                ..RenderOptions::default()
            };
            let Some(mut test) =
                common::gpu_or_skip_offscreen(&scene, Offscreen::default(), options)
            else {
                return;
            };
            let mut frame = scene.frame(0.0);
            let mut away = frame.actors[0].shadow_matrix.expect("a shadow");
            away[12] += 1000.0;
            let with = test.draw(&frame).indices().to_vec();
            frame.actors[0].still_shadow_matrix = Some(away);
            let moved = test.draw(&frame).indices().to_vec();
            assert_eq!(with == moved, same, "{look:?}");
        }
    });
}

/// An actor painted first, nearer than a wall, shows though one painted after it lies behind
/// the wall: the wall's depth must not let either repaint through.
#[test]
fn a_near_painted_actor_shows_over_a_wall_and_a_farther_one_painted_later() {
    common::gpu_test(|| {
        // The far slot, painted first, holds a square 50 m away; the near slot, painted last,
        // one 120 m away.
        let shapes = HashMap::from([
            (ACTOR_SHAPE, painted_square(5.0, -50.0, EARLIER)),
            (ACTOR_SHAPE + 1, painted_square(30.0, 40.0, LATER)),
        ]);
        let actors = vec![
            actor_at(0, ACTOR_SHAPE, [0.0, 0.0, 100.0]),
            actor_at(1, ACTOR_SHAPE + 1, [0.0, 0.0, 80.0]),
        ];
        let at = |x: f32, y: f32| vertex([x, y, 85.0], [0.0, 0.0, -1.0], WALL, SCENERY_PROP);
        let mut wall = SodModelIr::new("WORLD_SCENERY");
        wall.vertices = vec![
            at(-15.0, -15.0),
            at(-15.0, 15.0),
            at(15.0, 15.0),
            at(15.0, -15.0),
        ];
        push_mesh(&mut wall, "WORLD_PROP", 4, &both_ways(0), false);
        let scene = FilmScene::new(
            film_the_game_orders(0.0, actors),
            shapes,
            Some(world_of(wall)),
        );
        for look in [Look::Mode13h, Look::Modern] {
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            assert_winners(&format!("{look:?}"), &shot, &[([0.0, 0.0, 50.0], EARLIER)]);
        }
    });
}

/// A detached camera's view is not the game's: the modern look keeps the nearer square there.
#[test]
fn the_modern_look_depth_tests_actors_under_a_detached_camera() {
    common::gpu_test(|| {
        let actors = vec![
            actor_at(0, ACTOR_SHAPE, [0.0, 0.0, 100.0]),
            actor_at(1, ACTOR_SHAPE + 1, [0.0, 0.0, 80.0]),
        ];
        let shapes = HashMap::from([
            (ACTOR_SHAPE, painted_square(5.0, -30.0, EARLIER)),
            (ACTOR_SHAPE + 1, painted_square(10.0, 20.0, LATER)),
        ]);
        let scene = FilmScene::new(film_the_game_orders(0.0, actors), shapes, None);
        let Some(mut test) = common::gpu_or_skip_offscreen(
            &scene,
            Offscreen::default(),
            RenderOptions {
                look: Look::Modern,
                ..RenderOptions::default()
            },
        ) else {
            return;
        };
        let frame = scene.frame(0.0);
        let mut controller = CameraController::default();
        controller.set_authored_transform(frame.view);
        controller.use_free_cam(1.0, 0.01);
        let page = test.draw_with(&frame, Some(&controller));
        let shot = Shot {
            view_proj: controller.world_view_proj(),
            width: page.width() as usize,
            height: page.height() as usize,
            indices: page.indices().to_vec(),
            layers: page.layers().to_vec(),
        };
        assert_winners("detached", &shot, &[([0.0, 0.0, 70.0], EARLIER)]);
    });
}

// ---- The modern look's other passes see the painted actors (ADR 0085) -------------------------

/// The height of the camera over the ground in the shadow scenes.
const LOOKOUT: f32 = 20.0;

/// The ground, and one actor per `(shape, position, casts_shadow)`, seen by the game's own
/// words from [`LOOKOUT`] metres up.
fn over_ground(actors: &[(SodModelIr, [f32; 3], bool)]) -> FilmScene {
    let ids = (0u16..).map(|n| ACTOR_SHAPE + n);
    let transforms = (0u32..)
        .zip(ids.clone().zip(actors))
        .map(|(id, (shape, &(_, at, casts_shadow)))| ActorTransform {
            casts_shadow,
            ..actor_at(id, shape, at)
        })
        .collect();
    let shapes = ids
        .zip(actors.iter().map(|(ir, ..)| ir.clone()))
        .collect::<HashMap<_, _>>();
    FilmScene::new(
        film_the_game_orders_under(LOOKOUT, transforms, modern_sun_shadow::SUN_45),
        shapes,
        Some(terrain_world(tile(0.5, 0.0))),
    )
}

/// Tick 0 of `scene` in the modern look, with sun shadows when `sun_shadows`.
fn modern_page(scene: &FilmScene, sun_shadows: bool) -> Option<RenderedPage> {
    modern_sun_shadow::shoot(scene, Look::Modern, sun_shadows)
}

/// Where the sun throws the shadow of a point `height` metres over `foot`, on the ground.
fn sun_throws(foot: [f32; 3], height: f32) -> [f32; 3] {
    let [x, y, z] = ShadeLight::world(modern_sun_shadow::SUN_45).sun_direction();
    [foot[0] - x * height / y, 0.0, foot[2] - z * height / y]
}

/// A horizontal painted square of half-width `a`, wound both ways.
fn painted_floor(a: f32, index: u8) -> SodModelIr {
    let at = |x: f32, z: f32| vertex([x, 0.0, z], [0.0, 1.0, 0.0], index, 0);
    let mut ir = SodModelIr::new("FLOOR");
    ir.vertices = vec![at(-a, -a), at(-a, a), at(a, a), at(a, -a)];
    push_mesh(&mut ir, "FLOOR", 4, &both_ways(0), false);
    painted(ir, vec![0; 4], Vec::new())
}

/// A painted square of half-width `a` leaning 45 degrees back from upright, wound both ways, so
/// its shadow, straight under it, covers some ground.
fn painted_leaning(a: f32, index: u8) -> SodModelIr {
    let at = |x: f32, y: f32| vertex([x, y, y], [0.0, 0.0, -1.0], index, 0);
    let mut ir = SodModelIr::new("LEANING");
    ir.vertices = vec![at(-a, -a), at(-a, a), at(a, a), at(a, -a)];
    push_mesh(&mut ir, "LEANING", 4, &both_ways(0), false);
    painted(ir, vec![0; 4], Vec::new())
}

/// The pixels of `page` whose index is `index`.
fn pixels_of(page: &RenderedPage, index: u8) -> Vec<usize> {
    (0..page.indices().len())
        .filter(|&n| page.layers()[n] != LAYER_NONE && page.indices()[n] == index)
        .collect()
}

/// Asserts each of `index`'s pixels more than two pixels inside its outline (the shadow's soft
/// edge reaches that far) has one colour in both pages, and that the pages differ.
fn assert_only_elsewhere_differs(shadowed: &RenderedPage, plain: &RenderedPage, index: u8) {
    let (own, w) = (pixels_of(shadowed, index), shadowed.width() as usize);
    let inside: Vec<usize> = own
        .iter()
        .copied()
        .filter(|&n| {
            [n - 2, n + 2, n - 2 * w, n + 2 * w]
                .iter()
                .all(|m| own.contains(m))
        })
        .collect();
    assert!(inside.len() > 50, "only {} pixels of {index}", inside.len());
    for n in inside {
        assert_eq!(
            shadowed.rgba()[n * 4..n * 4 + 4],
            plain.rgba()[n * 4..n * 4 + 4],
            "pixel {n} of {index} darkened"
        );
    }
    assert!(shadowed.rgba() != plain.rgba(), "no shadow was drawn");
}

/// A painted actor partly under the ground takes no shadow on its own pixels, whether it casts
/// one itself or another's falls where it stands.
#[test]
fn a_painted_actor_through_the_ground_is_not_darkened_by_a_shadow() {
    common::gpu_test(|| {
        let foot = [0.0, 0.0, 60.0];
        // Half its height under the ground.
        let square = painted_leaning(4.0, ACTOR);
        let own = |casts| over_ground(&[(square.clone(), foot, casts)]);
        // A floor held over the square, whose shadow falls straight down round its foot.
        let above = [0.0, 8.0, 60.0];
        let others = |casts| {
            over_ground(&[
                (square.clone(), foot, false),
                (painted_floor(5.0, EARLIER), above, casts),
            ])
        };
        for (lit, unlit) in [(own(true), own(false)), (others(true), others(false))] {
            let (Some(shadowed), Some(plain)) =
                (modern_page(&lit, false), modern_page(&unlit, false))
            else {
                return;
            };
            assert_only_elsewhere_differs(&shadowed, &plain, ACTOR);
        }
    });
}

/// A painted actor casts into the sun map.
#[test]
fn a_painted_actor_casts_into_the_sun_map() {
    common::gpu_test(|| {
        let foot = [0.0, 0.0, 60.0];
        let height = 10.0;
        let scene = over_ground(&[(painted_floor(5.0, ACTOR), [0.0, height, 60.0], false)]);
        let (Some(cast), Some(plain)) = (modern_page(&scene, true), modern_page(&scene, false))
        else {
            return;
        };
        let n = modern_sun_shadow::pixel(&scene, &cast, sun_throws(foot, height));
        assert!(
            cast.rgba()[n * 4..n * 4 + 3] != plain.rgba()[n * 4..n * 4 + 3],
            "the ground under the sun's throw is as bright as without sun shadows"
        );
    });
}

/// A painted actor darkens the ground at its foot under the modern look's ambient occlusion.
#[test]
fn a_painted_actor_occludes_the_ground_at_its_foot() {
    common::gpu_test(|| {
        // A floor under the eye with a wall standing on it.
        let actors = vec![
            actor_at(0, ACTOR_SHAPE, [0.0, 0.0, 14.0]),
            actor_at(1, ACTOR_SHAPE + 1, [0.0, 2.0, 14.0]),
        ];
        let scene = FilmScene::new(
            film_the_game_orders(5.0, actors),
            HashMap::from([
                (ACTOR_SHAPE, painted_floor(8.0, EARLIER)),
                (ACTOR_SHAPE + 1, painted_square(2.0, 0.0, ACTOR)),
            ]),
            None,
        );
        let (Some(on), Some(off)) = (
            modern_ambient_occlusion::shoot(&scene, Look::Modern, true),
            modern_ambient_occlusion::shoot(&scene, Look::Modern, false),
        ) else {
            return;
        };
        let darkened = (0..on.indices().len())
            .filter(|&n| {
                on.indices()[n] == EARLIER
                    && on.rgba()[n * 4..n * 4 + 3] != off.rgba()[n * 4..n * 4 + 3]
            })
            .count();
        assert!(darkened > 20, "only {darkened} pixels of ground darkened");
    });
}

/// A painted actor's lamp takes a glow.
#[test]
fn a_painted_actors_lamp_takes_a_glow() {
    common::gpu_test(|| {
        let mut dot = modern_lamps::dot_shape();
        let triangles = dot.indices.len() / 3;
        dot = painted(dot, vec![0; triangles], Vec::new());
        let shoot = |ir: SodModelIr| {
            let actors = vec![actor_at(0, ACTOR_SHAPE, [0.0, 0.0, 40.0])];
            let scene = FilmScene::new(
                film_the_game_orders(0.0, actors),
                HashMap::from([(ACTOR_SHAPE, ir)]),
                None,
            );
            assert_eq!(scene.frame(0.0).paint_order, [0]);
            let mut test = common::gpu_or_skip_offscreen(
                &scene,
                Offscreen::new(1280, 960),
                RenderOptions {
                    look: Look::Modern,
                    effects: modern_lamps::PLAIN,
                    ..RenderOptions::default()
                },
            )?;
            Some(test.draw(&scene.frame(0.0)))
        };
        let (Some(lit), Some(unlit)) = (shoot(dot), shoot(SodModelIr::new("EMPTY"))) else {
            return;
        };
        let ring = modern_lamps::glow_ring(modern_lamps::centre(&lit), 40.0);
        let glowing = ring
            .iter()
            .filter(|&&(x, y)| {
                crate::modern::pixel(&lit, x, y) != crate::modern::pixel(&unlit, x, y)
            })
            .count();
        assert!(
            glowing * 2 > ring.len(),
            "{glowing} of {} ring pixels glow",
            ring.len()
        );
    });
}

// ---- An actor `PLAYONE` culls (image `0x1B0C`) -----------------------------------------------

/// A square of half-width 20 m and no `bounding_size`, wound both ways, that draws a sprite
/// 8 m across 25 m above its right side.
fn small_sized_shape_with_a_sprite() -> SodModelIr {
    let corners: [[i16; 3]; 4] = [[-20, -20, 0], [-20, 20, 0], [20, 20, 0], [20, -20, 0]];
    let mut words: Vec<u16> = vec![OP_ID, 0, 0, 0, 0, OP_VECTORS, 4, 0];
    words.extend(corners.iter().flatten().map(|&c| c.cast_unsigned()));
    words.extend([OP_COLOR, u16::from(ACTOR)]);
    words.extend([OP_POLYZ, 4, 0, 12, 24, 36, OP_POLYZ, 4, 36, 24, 12, 0]);
    words.push(OP_RETURN);
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let mut ir = decode_sod(&bytes, "SMALL", None, DecodeMode::Strict).expect("the shape decodes");
    ir.sprites.push(ShapeSprite {
        anchor: [12.0, 25.0, 0.0],
        size: 8.0,
        selector: 0x10,
        frames: vec![CEL],
        visibility: VisibilityCondition::Always,
    });
    ir
}

/// The parity look skips the body and sprite of an actor the game culls, here one whose centre
/// lies just off the side of the view though its square reaches into it; the modern look,
/// which can be wider than the game's view, draws both.
#[test]
fn an_actor_the_game_culls_is_not_drawn_in_the_parity_look() {
    common::gpu_test(|| {
        let record = TrajectoryRecord {
            tick: 0,
            // Zero view words look toward `+z`, as the target does.
            camera: CameraTransform {
                eye: [0.0; 3],
                target: [0.0, 0.0, 1000.0],
                view_bam: Some([0; 3]),
                ..CameraTransform::default()
            },
            actors: vec![actor_at(0, ACTOR_SHAPE, [-70.0, 0.0, 100.0])],
            audio_cues: Vec::new(),
            palette: PaletteControls::default(),
            bank: Default::default(),
        };
        let timeline = FilmTimeline::new(
            vec![SliceKeyframe {
                record,
                tick: 0,
                tick_duration: 1,
            }],
            Vec::new(),
        );
        let image = SpriteImage {
            width: 2,
            height: 1,
            pixels: vec![DECAL, DECAL],
        };
        let scene = FilmScene::new(
            timeline,
            HashMap::from([(ACTOR_SHAPE, small_sized_shape_with_a_sprite())]),
            None,
        )
        .with_images(HashMap::from([(CEL, image)]));
        assert!(scene.frame(0.0).actors[0].culled);
        let (body, sprite) = ([-55.0, 0.0, 100.0], [-58.0, 25.0, 100.0]);
        for (look, drawn) in [(Look::Mode13h, false), (Look::Modern, true)] {
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            assert_eq!(shot.winner(body).is_some(), drawn, "body, {look:?}");
            assert_eq!(shot.winner(sprite).is_some(), drawn, "sprite, {look:?}");
        }
    });
}

/// The modern look, which draws a culled actor's sprite, still draws it when another actor is
/// painted in the walk's order.
#[test]
fn a_culled_actors_sprite_draws_beside_a_painted_actor_in_the_modern_look() {
    common::gpu_test(|| {
        let actors = vec![
            actor_at(0, ACTOR_SHAPE, [-70.0, 0.0, 100.0]),
            actor_at(1, ACTOR_SHAPE + 1, [20.0, 0.0, 100.0]),
        ];
        let image = SpriteImage {
            width: 2,
            height: 1,
            pixels: vec![DECAL, DECAL],
        };
        let scene = FilmScene::new(
            film_the_game_orders(0.0, actors),
            HashMap::from([
                (ACTOR_SHAPE, small_sized_shape_with_a_sprite()),
                (ACTOR_SHAPE + 1, painted_square(3.0, 0.0, LATER)),
            ]),
            None,
        )
        .with_images(HashMap::from([(CEL, image)]));
        let frame = scene.frame(0.0);
        assert!(frame.actors[0].culled && !frame.actors[1].culled);
        let Some(shot) = shoot_in(&scene, Look::Modern) else {
            return;
        };
        assert!(shot.winner([-58.0, 25.0, 100.0]).is_some(), "sprite");
        assert_winners("placed", &shot, &[([20.0, 0.0, 100.0], LATER)]);
    });
}

/// A culled actor's sprite has no place, so it keeps the depth test against a placed actor in
/// front of it, with a paint list or without one, though the walk places it among a world's
/// props.
#[test]
fn a_culled_actors_sprite_stays_behind_a_nearer_placed_actor_in_the_modern_look() {
    common::gpu_test(|| {
        for paint_list in [true, false] {
            let actors = vec![
                actor_at(0, ACTOR_SHAPE, [-70.0, 0.0, 100.0]),
                // Halfway from the eye to the sprite.
                actor_at(1, ACTOR_SHAPE + 1, [-29.0, 12.5, 50.0]),
            ];
            let image = SpriteImage {
                width: 2,
                height: 1,
                pixels: vec![DECAL, DECAL],
            };
            let mut square = painted_square(8.0, 0.0, ACTOR);
            if !paint_list {
                square.paint = None;
            }
            let scene = FilmScene::new(
                film_the_game_orders(0.0, actors),
                HashMap::from([
                    (ACTOR_SHAPE, small_sized_shape_with_a_sprite()),
                    (ACTOR_SHAPE + 1, square),
                ]),
                Some(terrain_world(tile(0.5, 0.0))),
            )
            .with_images(HashMap::from([(CEL, image)]));
            let frame = scene.frame(0.0);
            assert!(frame.actors[0].culled && !frame.actors[1].culled);
            assert!(frame.sprites[0].after.is_some());
            let Some(shot) = shoot_in(&scene, Look::Modern) else {
                return;
            };
            assert_winners("nearer", &shot, &[([-58.0, 25.0, 100.0], ACTOR)]);
        }
    });
}

// ---- A decal over nothing, and one past its base's edge (ADR 0080) ----------------------------

const BEHIND: u8 = 33;

/// The decal of [`decal_on_base`] in the plane `z = 0` over a base of half-width `0.3 s`, or
/// with `base` false over nothing, then a later decal of half-width `s` at `z = -behind`,
/// facing the same way. The first decal reaches `0.6 s`, so it overhangs the base.
fn decal_before_one_behind(s: f32, behind: f32, base: bool, class: u8) -> SodModelIr {
    let at = |x: f32, y: f32, z: f32, index: u8| SodVertex {
        decal_tie: u8::from(class != 0),
        ..vertex([x, y, z], [0.0, 0.0, 1.0], index, class)
    };
    // Clockwise from the camera.
    let square = |h: f32, z: f32, index: u8| {
        [(-h, -h), (-h, h), (h, h), (h, -h)].map(|(x, y)| at(x, y, z, index))
    };
    let quad = |ir: &mut SodModelIr, name: &str, corners: [SodVertex; 4], is_decal: bool| {
        let first = u32::try_from(ir.vertices.len()).unwrap();
        ir.vertices.extend(corners);
        let indices = [0, 1, 2, 0, 2, 3].map(|i| first + i);
        push_mesh(ir, name, 4, &indices, is_decal);
    };
    let mut ir = SodModelIr::new("OVERHANG");
    if base {
        quad(&mut ir, "BASE", square(0.3 * s, 0.0, BASE), false);
    }
    let r = 0.6 * s;
    let diamond = [(0.0, -r), (-r, 0.0), (0.0, r), (r, 0.0)].map(|(x, y)| at(x, y, 0.0, DECAL));
    quad(&mut ir, "DECAL", diamond, true);
    quad(&mut ir, "LATER", square(s, -behind, BEHIND), true);
    ir
}

/// How a scene holds a shape under test.
#[derive(Clone, Copy, Debug)]
enum HeldAs {
    Model,
    WorldProp,
    Actor,
}

/// [`decal_before_one_behind`] held each way, near and far and in every look.
fn assert_a_decal_hides_a_later_one_behind_it(base: bool) {
    common::gpu_test(|| {
        let holders = [HeldAs::Model, HeldAs::WorldProp, HeldAs::Actor];
        for (((range, d), look), held) in RANGES
            .into_iter()
            .flat_map(|r| LOOKS.map(|l| (r, l)))
            .flat_map(|at| holders.map(|h| (at, h)))
        {
            let label = format!("{range}, {look:?}, {held:?}");
            let s = 0.2 * d;
            let class = match held {
                HeldAs::WorldProp => SCENERY_PROP,
                HeldAs::Model | HeldAs::Actor => 0,
            };
            let ir = decal_before_one_behind(s, 0.05 * d, base, class);
            let eye = [0.0, 0.0, d];
            let scene = match held {
                HeldAs::Model => FilmScene::with_single_model(film(eye, Vec::new()), ir),
                HeldAs::WorldProp => {
                    FilmScene::new(film(eye, Vec::new()), HashMap::new(), Some(world_of(ir)))
                }
                HeldAs::Actor => FilmScene::new(
                    film(eye, vec![actor_at(0, ACTOR_SHAPE, [0.0; 3])]),
                    HashMap::from([(ACTOR_SHAPE, ir)]),
                    None,
                ),
            };
            let Some(shot) = shoot_in(&scene, look) else {
                return;
            };
            let on_decal = |x: f32, y: f32| ([x * s, y * s, 0.0], DECAL);
            // The middle, then past the base's edge at 0.3 s, then clear of the first decal.
            assert_winners(
                &label,
                &shot,
                &[
                    on_decal(0.0, 0.0),
                    on_decal(0.45, 0.0),
                    on_decal(-0.45, 0.0),
                    on_decal(0.0, 0.45),
                    on_decal(0.0, -0.45),
                    ([0.8 * s, 0.8 * s, 0.0], BEHIND),
                    ([-0.8 * s, -0.8 * s, 0.0], BEHIND),
                ],
            );
        }
    });
}

#[test]
fn a_decal_over_nothing_hides_a_later_decal_behind_it_near_and_far() {
    assert_a_decal_hides_a_later_one_behind_it(false);
}

#[test]
fn a_decal_that_overhangs_its_base_hides_a_later_decal_behind_it_near_and_far() {
    assert_a_decal_hides_a_later_one_behind_it(true);
}

/// A wing almost flat to the eye: a decal of half-width `w` in the plane `y = 0`, then a later
/// one in the same plane over all of it, from the same far edge to past its near edge, so the
/// later fill covers the earlier outline where that runs across the screen.
fn two_decals_on_a_flat_wing(w: f32) -> SodModelIr {
    let mut ir = SodModelIr::new("WING");
    for (name, half, near, index) in [
        ("EARLIER", w, w, DECAL),
        ("LATER", 1.6 * w, 1.6 * w, BEHIND),
    ] {
        let first = u32::try_from(ir.vertices.len()).unwrap();
        // Clockwise from above.
        ir.vertices.extend(
            [(-half, -w), (half, -w), (half, near), (-half, near)]
                .map(|(x, z)| vertex([x, 0.0, z], [0.0, 1.0, 0.0], index, 0)),
        );
        let indices = [0, 1, 2, 0, 2, 3].map(|i| first + i);
        push_mesh(&mut ir, name, 4, &indices, true);
    }
    ir
}

#[test]
fn a_later_decal_covers_an_earlier_outline_on_a_wing_almost_flat_to_the_eye() {
    common::gpu_test(|| {
        for ((range, d), look) in RANGES.into_iter().flat_map(|r| LOOKS.map(|l| (r, l))) {
            for height in [0.02, 0.05] {
                for (width, page) in [(640, 480), (1920, 1440)] {
                    let scene = FilmScene::with_single_model(
                        film([0.0, height * d, d], Vec::new()),
                        two_decals_on_a_flat_wing(0.15 * d),
                    );
                    let Some(mut test) = common::gpu_or_skip_offscreen(
                        &scene,
                        Offscreen::new(width, page),
                        RenderOptions {
                            look,
                            ..RenderOptions::default()
                        },
                    ) else {
                        return;
                    };
                    let drawn = test.draw(&scene.frame(0.0));
                    let count = |index: u8| {
                        drawn
                            .indices()
                            .iter()
                            .zip(drawn.layers())
                            .filter(|&(&i, &layer)| i == index && layer != LAYER_NONE)
                            .count()
                    };
                    let label = format!("{range}, {look:?}, eye {height} d up, {width}x{page}");
                    assert!(count(BEHIND) > 100, "{label}: {}", count(BEHIND));
                    assert_eq!(count(DECAL), 0, "{label}: the earlier decal shows");
                }
            }
        }
    });
}

/// A flat, level shape of half-width `h` in `index`, facing up.
fn level_square(h: f32, index: u8, is_decal: bool) -> SodModelIr {
    let mut ir = SodModelIr::new("LEVEL");
    // Clockwise from above.
    ir.vertices = [(-h, -h), (h, -h), (h, h), (-h, h)]
        .map(|(x, z)| vertex([x, 0.0, z], [0.0, 1.0, 0.0], index, 0))
        .to_vec();
    push_mesh(&mut ir, "LEVEL", 4, &[0, 1, 2, 0, 2, 3], is_decal);
    ir
}

/// A ground shadow lies over whatever is under it in the picture only by being painted: it
/// writes no depth, so a later decal behind it, here a second actor's under the ground, still
/// draws over it.
#[test]
fn a_ground_shadow_writes_no_depth() {
    const CASTER: u16 = 21;
    const UNDER: u16 = 22;
    common::gpu_test(|| {
        for look in LOOKS {
            let shadow_pixels = |under: bool| {
                let caster = ActorTransform {
                    casts_shadow: true,
                    ..actor_at(0, CASTER, [0.0, 2.0, 0.0])
                };
                let mut actors = vec![caster];
                if under {
                    actors.push(actor_at(1, UNDER, [0.0, -1.0, 0.0]));
                }
                let scene = FilmScene::new(
                    film([0.0, 10.0, 10.0], actors),
                    HashMap::from([
                        (CASTER, level_square(1.0, ACTOR, false)),
                        (UNDER, level_square(6.0, BEHIND, true)),
                    ]),
                    None,
                );
                let shot = shoot_in(&scene, look)?;
                Some((shot.covering(0).len(), shot.covering(BEHIND).len()))
            };
            let (Some((alone, _)), Some((over, behind))) =
                (shadow_pixels(false), shadow_pixels(true))
            else {
                return;
            };
            assert!(alone > 100, "{look:?}: no shadow to test ({alone})");
            assert!(behind > 100, "{look:?}: the decal under is not drawn");
            assert_eq!(over, 0, "{look:?}: the shadow hid the later decal");
        }
    });
}
