//! The scenes, renders and pixel reads shared by the tests of the viewer-only modern look, which
//! sit in the `modern_*` files beside this one.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{film_looking_at, film_with_sky, push_mesh, terrain_world, tile, vertex};
use crate::scene_renderer::world_of;
use std::collections::HashMap;
use stunt_core::contracts::{
    ActorTransform, EmissiveMaterial, MaterialTable, NodeKind, PaletteControls, SCENERY_OCEAN,
    SCENERY_PROP, SCENERY_TERRAIN, SodModelIr, SodVertex, VERTEX_FLAG_PRESHADED,
    VisibilityCondition, WindowMode,
};
use stunt_core::flm::FilmTimeline;
use stunt_core::scene::FilmScene;
use stunt_core::sod::ShadeLight;
use stunt_core::world::GROUND_NODE;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions, RenderedPage};

/// `SodVertex::flags` of an unshaded face, which the modern look lights by its normal.
pub(crate) const UNSHADED: u8 = 4;

/// The horizon sky band the modern fog fades to (`FOG_INDEX` in `mode13h.wgsl`).
pub(crate) const FOG_INDEX: u8 = 238;

/// The index the probe facet is drawn in.
pub(crate) const FACET_INDEX: u8 = 40;

/// The ocean's palette index (`OCEAN_COLOR` in stunt-core world/mesh.rs).
pub(crate) const OCEAN: u8 = 208;

/// A square facing the camera at `+z`, of half-width `s`, in palette index `index`.
pub(crate) fn facet(s: f32, index: u8, flags: u8) -> SodModelIr {
    tilted_facet(s, index, flags, [0.0, 1.0, 0.0])
}

/// A square of half-width `s` spanned by the `x` axis and `up` (in the `y`-`z` plane), whose
/// normal is `x × up`: `[0, 1, 0]` is upright, facing the camera at `+z`. The film's sun is
/// nearly straight up, so `[0, 0.7071, -0.7071]` (normal toward the sun and the camera) is lit
/// and `[0, 0.7071, 0.7071]` (normal away from the sun, still toward the camera) is not.
pub(crate) fn tilted_facet(s: f32, index: u8, flags: u8, up: [f32; 3]) -> SodModelIr {
    let normal = [0.0, -up[2], up[1]];
    let at = |x: f32, y: f32| SodVertex {
        position: [x, y * up[1], y * up[2]],
        normal,
        palette_index: index,
        flags,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    let mut ir = SodModelIr::new("FACET");
    // Clockwise from the camera, like the SOD models.
    ir.vertices = vec![at(-s, -s), at(-s, s), at(s, s), at(s, -s)];
    push_mesh(&mut ir, "FACET", 4, &[0, 1, 2, 0, 2, 3], false);
    ir
}

/// Renders `ir` seen from `distance` metres in `look`, or `None` without a GPU adapter.
pub(crate) fn shoot(ir: SodModelIr, distance: f32, look: Look) -> Option<RenderedPage> {
    shoot_with_sky(ir, distance, look, PaletteControls::default().sky)
}

/// [`shoot`] in a film whose variable 13 is `sky`, which sets the sun.
pub(crate) fn shoot_with_sky(
    ir: SodModelIr,
    distance: f32,
    look: Look,
    sky: u16,
) -> Option<RenderedPage> {
    let scene =
        FilmScene::with_single_model(film_with_sky([0.0, 0.0, distance], Vec::new(), sky), ir);
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        Offscreen::default(),
        RenderOptions {
            look,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The page's colour at its centre pixel.
pub(crate) fn centre(page: &RenderedPage) -> [u8; 3] {
    let at = (page.height() / 2 * page.width() + page.width() / 2) as usize * 4;
    let pixel = page
        .rgba()
        .get(at..at + 3)
        .expect("the centre is on the page");
    pixel.try_into().expect("three bytes")
}

pub(crate) fn brightness(rgb: [u8; 3]) -> u32 {
    rgb.iter().map(|&c| u32::from(c)).sum()
}

/// The horizon sky and a sub-pixel facet the sky tests aim away from: the scene they shoot has
/// no geometry in view, so only the sky's pixels are read.
pub(crate) fn nothing() -> SodModelIr {
    facet(0.001, FACET_INDEX, UNSHADED)
}

/// Renders the sky seen from the origin looking toward `target` (the facet is at the origin,
/// out of view), in a film whose variable 13 is `sky`, or `None` without a GPU adapter.
pub(crate) fn shoot_sky(target: [f32; 3], look: Look, sky: u16) -> Option<RenderedPage> {
    shoot_sky_with(
        target,
        look,
        sky,
        ModernEffects::default(),
        Offscreen::default(),
    )
}

/// [`shoot_sky`] with the modern `effects` on, into `target`.
pub(crate) fn shoot_sky_with(
    target: [f32; 3],
    look: Look,
    sky: u16,
    effects: ModernEffects,
    page: Offscreen,
) -> Option<RenderedPage> {
    let scene = FilmScene::with_single_model(
        film_looking_at([0.0, 0.0, 0.0], target, Vec::new(), sky),
        nothing(),
    );
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        page,
        RenderOptions {
            look,
            effects,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The colour at column `x`, row `y`.
pub(crate) fn pixel(page: &RenderedPage, x: usize, y: usize) -> [u8; 3] {
    let at = (y * page.width() as usize + x) * 4;
    page.rgba()
        .get(at..at + 3)
        .and_then(|rgb| rgb.try_into().ok())
        .expect("the pixel is on the page")
}

/// The colours down column `x`, top row first.
pub(crate) fn column(page: &RenderedPage, x: usize) -> Vec<[u8; 3]> {
    (0..page.height() as usize)
        .map(|y| pixel(page, x, y))
        .collect()
}

/// The colour of palette index `index` as the modern look draws a pre-shaded facet in it (full
/// brightness, no light, near) in a film whose variable 13 is `sky`.
pub(crate) fn palette_colour(index: u8, sky: u16) -> Option<[u8; 3]> {
    shoot_with_sky(
        facet(2.0, index, VERTEX_FLAG_PRESHADED),
        10.0,
        Look::Modern,
        sky,
    )
    .map(|page| centre(&page))
}

/// A film variable 13 whose sun is at least `0.5` below the horizon, so no glow reaches the
/// views that look up or level; the one darkening the palette least.
pub(crate) fn sky_with_the_sun_below() -> u16 {
    let night = |sky: u16| (i32::from(sky.cast_signed()).abs() - 0x2000).clamp(0, 0x4000);
    (0..=u16::MAX)
        .filter(|&sky| ShadeLight::world(sky).sun_direction()[1] <= -0.5)
        .min_by_key(|&sky| night(sky))
        .expect("some sun lies below the horizon")
}

/// A target 100 m away at `degrees` above the horizon, heading `+z`.
pub(crate) fn pitched(degrees: f32) -> [f32; 3] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [0.0, 100.0 * sin, 100.0 * cos]
}

/// The largest per-channel jump between adjacent pixels of `row`.
pub(crate) fn largest_step(row: &[[u8; 3]]) -> u8 {
    row.iter()
        .zip(row.iter().skip(1))
        .flat_map(|(a, b)| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)))
        .max()
        .unwrap_or(0)
}

/// A pre-shaded facet in palette `index`, which the modern look draws in that index's colour
/// untouched, filling the page's centre.
pub(crate) fn preshaded(index: u8) -> SodModelIr {
    facet(2.0, index, VERTEX_FLAG_PRESHADED)
}

/// Whether `got` is within `tolerance` of `want` on each channel.
pub(crate) fn near(got: [u8; 3], want: [f32; 3], tolerance: f32) -> bool {
    got.iter()
        .zip(want)
        .all(|(&got, want)| (f32::from(got) - want).abs() <= tolerance)
}

/// A palette index (`0..224`) whose entry is the greenest of middling brightness, for ground the
/// grain takes.
pub(crate) fn green_index() -> u8 {
    let palette = PaletteControls::default().film_palette();
    (0..224u8)
        .zip(palette)
        .filter(|&(_, (r, g, b))| {
            (60..200).contains(&((u32::from(r) + u32::from(g) + u32::from(b)) / 3))
        })
        .max_by_key(|&(_, (r, g, b))| i32::from(g) - i32::from(r.max(b)))
        .map(|(i, _)| i)
        .expect("a green in the palette")
}

/// A flat world of one ground quad at height 0 over `corners` (`[x, z]`), in palette `index` and
/// scenery `class`.
pub(crate) fn flat_world(corners: [[f32; 2]; 4], index: u8, class: u8) -> SodModelIr {
    let mut ir = SodModelIr::new("WORLD_SCENERY");
    let root = ir.allocate_node(
        "WORLD_BASE",
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::TransformGroup,
    );
    ir.vertices = corners
        .map(|[x, z]| vertex([x, 0.0, z], [0.0, 1.0, 0.0], index, class))
        .to_vec();
    ir.indices = vec![0, 1, 2, 0, 2, 3];
    ir.allocate_node(
        GROUND_NODE,
        Some(root),
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 4,
            index_offset: 0,
            index_count: 6,
            is_decal: false,
        },
    );
    ir.root_nodes = vec![root];
    ir
}

/// A 600 m wide, 2 km long terrain quad in `index` under a camera at `eye` looking at `target`,
/// with a 6 m triangle actor 30 m ahead when `actor`.
pub(crate) fn ground_scene(eye: [f32; 3], target: [f32; 3], index: u8, actor: bool) -> FilmScene {
    let ir = flat_world(
        [
            [-300.0, -2000.0],
            [300.0, -2000.0],
            [300.0, 300.0],
            [-300.0, 300.0],
        ],
        index,
        SCENERY_TERRAIN,
    );
    let mut shapes = HashMap::new();
    let mut actors = Vec::new();
    if actor {
        let at = |x: f32, y: f32| SodVertex {
            palette_index: 45,
            ..vertex([x, y, 0.0], [0.0, 0.0, 1.0], 45, 0)
        };
        let mut model = SodModelIr::new("TRIANGLE");
        model.vertices = vec![at(-3.0, -3.0), at(0.0, 3.0), at(3.0, -3.0)];
        push_mesh(&mut model, "TRIANGLE", 3, &[0, 1, 2], false);
        shapes.insert(1, model);
        actors.push(ActorTransform {
            actor_id: 0,
            model_name: "TRIANGLE".to_string(),
            shape_id: 1,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [0.0, 4.0, -30.0],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        });
    }
    FilmScene::new(
        film_looking_at(eye, target, actors, 0x002D),
        shapes,
        Some(world_of(ir)),
    )
}

/// The page of `scene` in `look` with `effects`, or `None` without an adapter.
pub(crate) fn shoot_scene(
    scene: &FilmScene,
    look: Look,
    effects: ModernEffects,
) -> Option<RenderedPage> {
    shoot_scene_at(scene, look, effects, 0.0)
}

/// [`shoot_scene`] at film tick `tick`.
pub(crate) fn shoot_scene_at(
    scene: &FilmScene,
    look: Look,
    effects: ModernEffects,
    tick: f32,
) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::default(),
        RenderOptions {
            look,
            effects,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(tick)))
}

/// The detail on switch, nothing else.
pub(crate) const DETAIL: ModernEffects = ModernEffects {
    grade: false,
    vignette: false,
    detail: true,
    antialias: false,
    cel: false,
    bloom: false,
    sun_shadows: false,
    ambient_occlusion: false,
    lamp_lights: false,
    atmosphere: stunt_render::Atmosphere::Fade,
    clouds: false,
    smoke: stunt_render::Smoke::Cels,
    explosions: stunt_render::Explosions::Cels,
    sparks: stunt_render::Sparks::ADDED,
    dust: false,
    sun: stunt_render::SunPreset::Film,
};

/// Ground and an actor under a level camera, over the sky.
pub(crate) fn ground_and_actor() -> FilmScene {
    ground_scene([0.0, 12.0, 0.0], [0.0, 0.0, -85.0], green_index(), true)
}

/// The first palette index (`0..224`) of middling brightness whose entry `pick` accepts, as
/// `(r, g, b)` in 0..255.
pub(crate) fn index_where(pick: impl Fn(i32, i32, i32) -> bool) -> u8 {
    let palette = PaletteControls::default().film_palette();
    (0..224u8)
        .zip(palette)
        .find(|&(_, (r, g, b))| {
            let (r, g, b) = (i32::from(r), i32::from(g), i32::from(b));
            (60..200).contains(&((r + g + b) / 3)) && pick(r, g, b)
        })
        .map(|(i, _)| i)
        .expect("a matching palette entry")
}

/// A grey palette index of middling brightness, for tarmac-like ground.
pub(crate) fn grey_index() -> u8 {
    index_where(|r, g, b| r.max(g).max(b) - r.min(g).min(b) < 6)
}

/// A model with every vertex scaled by `factor` about the origin.
pub(crate) trait Scaled {
    fn scaled(self, factor: f32) -> Self;
}

impl Scaled for SodModelIr {
    fn scaled(mut self, factor: f32) -> Self {
        for vertex in &mut self.vertices {
            vertex.position = vertex.position.map(|c| c * factor);
        }
        self
    }
}

/// An ocean quad of half-width `half_width` under a level camera 22 m up (as on `LOCATION` tick
/// 6500), no actors.
pub(crate) fn ocean_scene(half_width: f32) -> FilmScene {
    ocean_scene_from(half_width, [0.0, 22.0, 0.0], [0.0, 22.0, -1000.0])
}

/// [`ocean_scene`] seen from `eye` toward `target`.
pub(crate) fn ocean_scene_from(half_width: f32, eye: [f32; 3], target: [f32; 3]) -> FilmScene {
    let h = half_width;
    let ir = flat_world([[-h, -h], [h, -h], [h, h], [-h, h]], OCEAN, SCENERY_OCEAN);
    FilmScene::new(
        film_looking_at(eye, target, Vec::new(), 0x002D),
        HashMap::new(),
        Some(world_of(ir)),
    )
}

/// The channel-sum distance between two colours.
pub(crate) fn distance(a: [u8; 3], b: [u8; 3]) -> i32 {
    a.iter()
        .zip(b)
        .map(|(&p, q)| (i32::from(p) - i32::from(q)).abs())
        .sum()
}

/// `ir` at `distance` in the modern look with `effects`, onto `page`.
pub(crate) fn shoot_page(
    ir: SodModelIr,
    distance: f32,
    effects: ModernEffects,
    page: Offscreen,
) -> Option<RenderedPage> {
    let scene = FilmScene::with_single_model(
        film_with_sky(
            [0.0, 0.0, distance],
            Vec::new(),
            PaletteControls::default().sky,
        ),
        ir,
    );
    let mut test = common::gpu_or_skip_offscreen(
        &scene,
        page,
        RenderOptions {
            look: Look::Modern,
            effects,
            ..RenderOptions::default()
        },
    )?;
    Some(test.draw(&scene.frame(0.0)))
}

/// The sky seen from 12 m up looking toward `target` at film tick `tick`, with `effects`.
pub(crate) fn shoot_cloud_sky(
    target: [f32; 3],
    effects: ModernEffects,
    tick: f32,
) -> Option<RenderedPage> {
    let scene = FilmScene::with_single_model(
        film_looking_at(
            [0.0, 0.0, 0.0],
            target,
            Vec::new(),
            PaletteControls::default().sky,
        ),
        nothing(),
    );
    shoot_scene_at(&scene, Look::Modern, effects, tick)
}

/// [`wall_scene`] in a film whose variable 13 is `sky`.
pub(crate) fn wall_scene_under(index: u8, height: f32, sky: u16) -> FilmScene {
    wall_scene_with(index, height, sky, 0)
}

/// [`wall_scene_under`] with the wall's face naming material `slot`.
fn wall_scene_with(index: u8, height: f32, sky: u16, slot: u8) -> FilmScene {
    let mut ir = flat_world([[0.0; 2]; 4], index, SCENERY_PROP);
    ir.vertices = [[-40.0, 0.0], [-40.0, height], [40.0, height], [40.0, 0.0]]
        .map(|[x, y]| {
            let mut v = vertex([x, y, -60.0], [0.0, 0.0, 1.0], index, SCENERY_PROP);
            v.set_surface(slot);
            v
        })
        .to_vec();
    FilmScene::new(
        film_looking_at([0.0, 10.0, 0.0], [0.0, 10.0, -60.0], Vec::new(), sky),
        HashMap::new(),
        Some(world_of(ir)),
    )
}

/// [`wall_scene_under`] with the wall's face asking for `mode` windows.
pub(crate) fn windowed_wall(index: u8, height: f32, sky: u16, mode: WindowMode) -> FilmScene {
    let slot = MaterialTable::default()
        .intern(EmissiveMaterial {
            window: mode,
            ..EmissiveMaterial::default()
        })
        .expect("a built-in slot");
    wall_scene_with(index, height, sky, slot)
}

/// Which path draws a level prop face: the world's standing geometry, or the terrain pipeline
/// that paints a face lying flat on the ground.
#[derive(Clone, Copy, Debug)]
pub(crate) enum LevelFace {
    Standing,
    Flat,
}

pub(crate) const LEVEL_FACES: [LevelFace; 2] = [LevelFace::Standing, LevelFace::Flat];

/// The mesh of a [`level_face`].
pub(crate) fn level_ir(path: LevelFace, index: u8, slot: u8) -> SodModelIr {
    let mut ir = match path {
        LevelFace::Standing => flat_world(
            [[-40.0, -40.0], [40.0, -40.0], [40.0, 40.0], [-40.0, 40.0]],
            index,
            SCENERY_PROP,
        ),
        LevelFace::Flat => tile(40.0, 0.0),
    };
    for v in &mut ir.vertices {
        v.palette_index = index;
        v.set_surface(slot);
    }
    ir
}

/// `ir`, a [`level_ir`], standing in the world of `film`, its corners in `true_colour`.
pub(crate) fn level_scene(
    path: LevelFace,
    ir: SodModelIr,
    materials: &MaterialTable,
    true_colour: [u8; 4],
    film: FilmTimeline,
) -> FilmScene {
    let mut world = match path {
        LevelFace::Standing => world_of(ir),
        LevelFace::Flat => terrain_world(ir),
    };
    // The world builders leave the shape's own table behind.
    world.ir.materials = materials.clone();
    // Nor do they keep an own colour, which the open-model build writes on the finished world.
    for v in &mut world.ir.vertices {
        if v.scenery_class == SCENERY_PROP {
            v.true_colour = true_colour;
        }
    }
    FilmScene::new(film, HashMap::new(), Some(world))
}
