//! The Modern look's space backdrop, blackout shadow and night lamp paths rendered offscreen
//! without the plane target, through the no-plane pipeline set the window surface uses.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use stunt_core::contracts::{
    ActorTransform, BankVariables, CameraTransform, NodeKind, PaletteControls, SCENERY_PROP,
    SCENERY_TERRAIN, ShapeExtent, SodModelIr, SodVertex, TrajectoryRecord, VisibilityCondition,
};
use stunt_core::flm::{FilmTimeline, SliceKeyframe};
use stunt_core::scene::{FilmScene, GiantShadow, SceneFrame};
use stunt_core::sod::{DecodeMode, OP_DOT, OP_ID, OP_LINECOL, OP_RETURN, OP_VECTORS, decode_sod};
use stunt_core::world::{
    ArenaSpan, GroundOrder, MeshSpans, PlacementRecord, PlacementRecords, ScnNode, SharedMesh,
    TerrainSurface, UnbakedNode, UnbakedProps, World,
};

use super::{
    Atmosphere, COLOR_FORMAT, Destination, Explosions, GpuContext, Look, ModernEffects, Offscreen,
    PageSink, PipelineKey, RenderError, RenderOptions, RenderPipelines, RenderedPage, Renderer,
    SinkError, Smoke, Sparks, SunPreset, depth_format,
};

const UNSHADED: u8 = 4;

#[derive(Clone, Default)]
struct Capture(Rc<RefCell<Option<RenderedPage>>>);

impl PageSink for Capture {
    fn accept(&mut self, page: RenderedPage) -> Result<(), SinkError> {
        *self.0.borrow_mut() = Some(page);
        Ok(())
    }
}

/// The Modern look with every finish off, as the synthetic lamp tests set it.
const PLAIN: ModernEffects = ModernEffects {
    grade: false,
    vignette: false,
    detail: false,
    antialias: false,
    bloom: false,
    cel: false,
    sun_shadows: false,
    ambient_occlusion: false,
    clouds: false,
    smoke: Smoke::Cels,
    explosions: Explosions::Cels,
    sparks: Sparks::ADDED,
    dust: false,
    sun: SunPreset::Film,
    lamp_lights: false,
    atmosphere: Atmosphere::Fade,
};

fn vertex(position: [f32; 3], normal: [f32; 3], palette_index: u8, class: u8) -> SodVertex {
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

fn push_mesh(
    ir: &mut SodModelIr,
    name: &str,
    vertex_count: usize,
    indices: &[u32],
    is_decal: bool,
) {
    let index_offset = u32::try_from(ir.indices.len()).expect("few indices");
    let vertex_offset = u32::try_from(ir.vertices.len() - vertex_count).expect("few vertices");
    ir.indices.extend_from_slice(indices);
    ir.allocate_node(
        name,
        None,
        glam::Mat4::IDENTITY.to_cols_array(),
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset,
            vertex_count: u32::try_from(vertex_count).expect("few vertices"),
            index_offset,
            index_count: u32::try_from(indices.len()).expect("few indices"),
            is_decal,
        },
    );
}

/// A square of half-width `s` spanned by the `x` axis and `up` (in the `y`-`z` plane), whose
/// normal is `x` cross `up`: `[0, 1, 0]` is upright, facing a camera at `+z`.
fn tilted_facet(s: f32, index: u8, flags: u8, up: [f32; 3]) -> SodModelIr {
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
    ir.vertices = vec![at(-s, -s), at(-s, s), at(s, s), at(s, -s)];
    push_mesh(&mut ir, "FACET", 4, &[0, 1, 2, 0, 2, 3], false);
    ir
}

fn facet(s: f32, index: u8, flags: u8) -> SodModelIr {
    tilted_facet(s, index, flags, [0.0, 1.0, 0.0])
}

/// A world holding `ir` alone.
fn world_of(ir: SodModelIr) -> World {
    World {
        face_replays: stunt_core::world::WorldFaceReplays::default(),
        terrain_runs: Vec::new(),
        ground_order: GroundOrder::default(),
        unbaked: UnbakedProps::default(),
        ir,
        terrain_patches: 0,
        props_placed: 0,
        bounds: ShapeExtent {
            min: [-1.0, -1.0, 0.0],
            max: [1.0, 1.0, 0.0],
            radius: 1.0,
        },
        scenery_stop: None,
        terrain: TerrainSurface::default(),
        tap_failures: Vec::new(),
        view_facing: Vec::new(),
        gate_nodes: Vec::new(),
        prop_runs: Vec::new(),
        placements: PlacementRecords::default(),
    }
}

fn film_looking_at(
    eye: [f32; 3],
    target: [f32; 3],
    actors: Vec<ActorTransform>,
    sky: u16,
) -> FilmTimeline {
    let record = TrajectoryRecord {
        tick: 0,
        camera: CameraTransform {
            eye,
            target,
            fov_degrees: 45.0,
            roll_radians: 0.0,
            cut_from_previous: false,
            ..CameraTransform::default()
        },
        actors,
        audio_cues: Vec::new(),
        palette: PaletteControls {
            sky,
            ..PaletteControls::default()
        },
        bank: BankVariables::default(),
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

fn actor(position_meters: [f32; 3], casts_shadow: bool) -> ActorTransform {
    ActorTransform {
        actor_id: 0,
        model_name: String::new(),
        shape_id: 1,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters,
        state_mask: 0,
        casts_shadow,
        view: false,
        joint_angles_bam: Vec::new(),
    }
}

/// A world lamp at each point of `at`: an `OP_DOT` quad in palette index 218, as the GPU lamp
/// tests place in the world.
fn push_dots(ir: &mut SodModelIr, at: &[[f32; 3]]) {
    let words: Vec<u16> = vec![
        OP_ID, 100, 0, 0, 0, OP_VECTORS, 1, 0, 0, 0, 0, OP_LINECOL, 218, OP_DOT, 0, OP_RETURN,
    ];
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let dot = decode_sod(&bytes, "DOT", None, DecodeMode::Strict).expect("the dot decodes");
    for &[x, y, z] in at {
        let first = u32::try_from(ir.vertices.len()).expect("few vertices");
        ir.vertices.extend(dot.vertices.iter().map(|v| SodVertex {
            position: [v.position[0] + x, v.position[1] + y, v.position[2] + z],
            scenery_class: SCENERY_PROP,
            ..*v
        }));
        let indices: Vec<u32> = dot.indices.iter().map(|i| i + first).collect();
        push_mesh(ir, "LAMP", dot.vertices.len(), &indices, false);
    }
}

fn rgb(page: &RenderedPage, x: usize, y: usize) -> [u8; 3] {
    let at = (y * page.width() as usize + x) * 4;
    page.rgba()
        .get(at..at + 3)
        .and_then(|rgb| rgb.try_into().ok())
        .expect("three RGB bytes on the page")
}

fn centre(page: &RenderedPage) -> [u8; 3] {
    rgb(page, page.width() as usize / 2, page.height() as usize / 2)
}

/// Opens offscreen renderers on one device and replaces their plane pipeline set with the
/// surface's no-plane set, dropping the plane colour attachment from the main pass.
struct NoPlane {
    context: GpuContext,
    pipelines: RefCell<Vec<(Look, ModernEffects, Arc<RenderPipelines>)>>,
}

impl NoPlane {
    fn open(options: RenderOptions) -> Option<Self> {
        match GpuContext::offscreen(options) {
            Ok(context) => Some(Self {
                context,
                pipelines: RefCell::new(Vec::new()),
            }),
            Err(RenderError::NoGpuAdapter)
                if std::env::var("STUNT_REQUIRE_GPU").as_deref() != Ok("1") =>
            {
                None
            }
            Err(err) => panic!("offscreen GPU: {err}"),
        }
    }

    fn draw(
        &self,
        scene: &FilmScene,
        size: Offscreen,
        options: RenderOptions,
        frame: &SceneFrame,
    ) -> RenderedPage {
        let capture = Capture::default();
        let mut renderer = Renderer::offscreen_on(
            &self.context,
            scene,
            size,
            Box::new(capture.clone()),
            options,
        );
        let pipelines = {
            let mut cache = self.pipelines.borrow_mut();
            if let Some((_, _, pipelines)) = cache
                .iter()
                .find(|(look, effects, _)| *look == options.look && *effects == options.effects)
            {
                Arc::clone(pipelines)
            } else {
                let pipelines = Arc::new(RenderPipelines::new(
                    &renderer.device,
                    COLOR_FORMAT,
                    depth_format(options.look),
                    &renderer.camera_resources.bind_group_layout,
                    &renderer.palette_lut.bind_group_layout,
                    PipelineKey::new(options.look, options.effects),
                ));
                cache.push((options.look, options.effects, Arc::clone(&pipelines)));
                pipelines
            }
        };
        renderer.pipelines = pipelines;
        let Destination::Offscreen(target) = &mut renderer.destination else {
            panic!("offscreen test destination");
        };
        target.attach_plane = false;
        renderer
            .draw(frame, None)
            .expect("draw no-plane test frame");
        capture.0.take().expect("rendered page")
    }
}

/// A 2 km square black wall 9 km off, beyond the fog's end, faced by a camera at the origin.
fn backdrop() -> FilmScene {
    let mut shape = SodModelIr::new("BACKDROP");
    // A black wall beyond the fog, facing the camera.
    shape.vertices = [
        (-1_000.0, -1_000.0),
        (-1_000.0, 1_000.0),
        (1_000.0, 1_000.0),
        (1_000.0, -1_000.0),
    ]
    .into_iter()
    .map(|(x, y)| vertex([x, y, 0.0], [0.0, 0.0, 1.0], 0, 0))
    .collect();
    push_mesh(&mut shape, "WALL", 4, &[0, 1, 2, 0, 2, 3], false);
    let record = TrajectoryRecord {
        tick: 0,
        camera: CameraTransform {
            eye: [0.0, 0.0, 0.0],
            target: [0.0, 0.0, -1.0],
            ..CameraTransform::default()
        },
        actors: vec![actor([0.0, 0.0, -9_000.0], false)],
        audio_cues: Vec::new(),
        palette: PaletteControls::default(),
        bank: BankVariables::default(),
    };
    let film = FilmTimeline::new(
        vec![SliceKeyframe {
            record,
            tick: 0,
            tick_duration: 1,
        }],
        Vec::new(),
    );
    FilmScene::new(film, HashMap::from([(1, shape)]), None)
}

/// A flat ground with a nearer wall on its left, and a 2,000 m caster casting a blackout shadow
/// over it.
fn blackout_shadow_scene() -> FilmScene {
    let mut world = SodModelIr::new("WORLD");
    let g = |x: f32, z: f32| vertex([x, 0.0, z], [0.0, 1.0, 0.0], 40, SCENERY_TERRAIN);
    world.vertices = vec![
        g(-200.0, 200.0),
        g(-200.0, -200.0),
        g(200.0, -200.0),
        g(200.0, 200.0),
    ];
    push_mesh(&mut world, "GROUND", 4, &[0, 1, 2, 0, 2, 3], false);
    // A vertical wall right between the eye (z=20) and the origin (z=0), on the left half.
    let w = |x: f32, y: f32| vertex([x, y, 10.0], [0.0, 0.0, 1.0], 45, SCENERY_PROP);
    world
        .vertices
        .extend([w(-12.0, -2.0), w(-12.0, 12.0), w(-2.0, 12.0), w(-2.0, -2.0)]);
    push_mesh(&mut world, "WALL", 4, &[4, 5, 6, 4, 6, 7], false);

    let mut caster = SodModelIr::new("GIANT");
    let p = |x: f32, z: f32| vertex([x, 0.0, z], [0.0, 1.0, 0.0], 31, 0);
    caster.vertices = vec![
        p(-1_000.0, 1_000.0),
        p(-1_000.0, -1_000.0),
        p(1_000.0, -1_000.0),
        p(1_000.0, 1_000.0),
    ];
    push_mesh(&mut caster, "GIANT", 4, &[0, 1, 2, 0, 2, 3], false);
    let film = film_looking_at(
        [0.0, 10.0, 20.0],
        [0.0, 0.0, 0.0],
        vec![actor([0.0, 40.0, 0.0], true)],
        0x002D,
    );
    FilmScene::new(film, HashMap::from([(1, caster)]), Some(world_of(world)))
}

#[derive(Clone, Copy)]
enum Cover {
    Exposed,
    Backdrop,
    Shadow,
}

/// A floor, with a world lamp just under it when `lamp`.
fn night_world(lamp: bool) -> World {
    let mut world = SodModelIr::new("FLOOR");
    let floor = |x: f32, z: f32| vertex([x, 0.0, z], [0.0, 1.0, 0.0], 40, SCENERY_TERRAIN);
    world.vertices = vec![
        floor(-200.0, 200.0),
        floor(-200.0, -200.0),
        floor(200.0, -200.0),
        floor(200.0, 200.0),
    ];
    push_mesh(&mut world, "FLOOR", 4, &[0, 1, 2, 0, 2, 3], false);
    if lamp {
        // The floor hides the lamp's core. Its light alone can brighten exposed ground.
        push_dots(&mut world, &[[0.0, -0.3, 0.0]]);
    }
    world_of(world)
}

/// `world` under one backdrop or blackout shadow, which [`night_world`]'s lamp also lies behind.
fn night_scene(cover: Cover, world: World) -> FilmScene {
    let mut shapes = HashMap::new();
    let actors = match cover {
        Cover::Exposed => Vec::new(),
        Cover::Backdrop => {
            shapes.insert(1, facet(1_000.0, 0, UNSHADED));
            // The lamp is behind the backdrop and close enough for its pool to reach it.
            vec![actor([0.0, 0.0, 0.1], false)]
        }
        Cover::Shadow => {
            shapes.insert(1, tilted_facet(1_000.0, 45, UNSHADED, [0.0, 0.0, -1.0]));
            vec![actor([0.0, 40.0, 0.0], true)]
        }
    };
    let film = film_looking_at([0.0, 9.0, 14.0], [0.0, 0.0, 0.0], actors, 0x002D);
    FilmScene::new(film, shapes, Some(world))
}

#[test]
fn backdrops_blackout_shadows_and_night_lamps_render_without_a_plane_attachment() {
    let options = RenderOptions {
        look: Look::Modern,
        ..RenderOptions::default()
    };
    let Some(no_plane) = NoPlane::open(options) else {
        return;
    };

    // The space backdrop and the sky around it.
    let scene = backdrop();
    let size = Offscreen::new(64, 48);
    let mut frame = scene.frame(0.0);
    let first = no_plane.draw(&scene, size, options, &frame);
    assert_eq!(centre(&first), [0; 3], "the space backdrop stays black");
    frame.actors.clear();
    let sky = no_plane.draw(&scene, size, options, &frame);
    assert_ne!(centre(&sky), [0; 3], "uncovered sky is visible");

    // A blackout shadow over flat ground, and a nearer wall over the shadow.
    let scene = blackout_shadow_scene();
    let size = Offscreen::new(640, 480);
    let frame = scene.frame(0.0);
    let page = no_plane.draw(&scene, size, options, &frame);
    let (w, h) = (page.width() as usize, page.height() as usize);
    assert_eq!(
        rgb(&page, 3 * w / 4, h / 2),
        [0, 0, 0],
        "blackout shadow covers flat ground"
    );
    assert_ne!(
        rgb(&page, w / 4, h / 2),
        [0, 0, 0],
        "nearer wall hides the blackout shadow"
    );

    // A world lamp at dusk lights exposed ground, while the backdrop and blackout shadow over
    // the lamp stay black in both the legacy pool and summed-light modes.
    for lamp_lights in [false, true] {
        let options = RenderOptions {
            look: Look::Modern,
            effects: ModernEffects {
                sun: SunPreset::Dusk,
                lamp_lights,
                ..PLAIN
            },
            ..RenderOptions::default()
        };
        let render = |cover: Cover, lamp: bool| {
            let scene = night_scene(cover, night_world(lamp));
            let frame = scene.frame(0.0);
            no_plane.draw(&scene, Offscreen::new(640, 480), options, &frame)
        };
        let unlit = centre(&render(Cover::Exposed, false));
        let lit = centre(&render(Cover::Exposed, true));
        let backdrop = centre(&render(Cover::Backdrop, true));
        let shadow = centre(&render(Cover::Shadow, true));
        eprintln!(
            "lamp_lights={lamp_lights}, exposed={unlit:?} -> {lit:?}, backdrop={backdrop:?}, shadow={shadow:?}"
        );
        assert!(
            lit != unlit && lit.iter().zip(unlit).all(|(&lit, unlit)| lit >= unlit),
            "the lamp brightens the exposed floor"
        );
        assert_eq!(backdrop, [0, 0, 0], "the backdrop stays black");
        assert_eq!(shadow, [0, 0, 0], "the blackout shadow stays black");
    }
}

/// Turns `world`'s last mesh node, one record's wall, into a shared mesh placed at the origin,
/// which the modern look draws instanced.
fn unbake_wall(world: &mut World) {
    let node = world.ir.nodes.last_mut().expect("the wall's node");
    "WORLD_PROP".clone_into(&mut node.name);
    let NodeKind::Mesh {
        index_offset,
        index_count,
        ..
    } = &mut node.kind
    else {
        panic!("the wall is a mesh");
    };
    let at = *index_offset as usize;
    let (id, base) = (node.id, u32::try_from(world.ir.vertices.len()).unwrap() - 4);
    *index_count = 0;
    let mesh = SharedMesh {
        shape: 2,
        vertices: world.ir.vertices[base as usize..].to_vec(),
        indices: world.ir.indices[at..at + 6]
            .iter()
            .map(|i| i - base)
            .collect(),
        ..SharedMesh::default()
    };
    world.unbaked = UnbakedProps {
        meshes: vec![mesh],
        nodes: vec![UnbakedNode {
            node: id,
            mesh: 0,
            pos: [0.0; 3],
            base_y: 0.0,
            rank_sphere_at: 0,
        }],
    };
    world.placements.records[0].mesh = Some(MeshSpans {
        base: ArenaSpan::default(),
        decal: ArenaSpan::default(),
        nodes: ArenaSpan {
            start: id.0,
            end: id.0 + 1,
        },
    });
}

/// A giant shadow drawn in the scenery walk hides the lamp under it as one drawn by depth does,
/// and a wall drawn over it takes the lamp's light as it does with no shadow there.
#[test]
fn a_giant_shadow_in_the_walk_hides_lamps_from_the_ground_alone() {
    let size = Offscreen::new(640, 480);
    for lamp_lights in [false, true] {
        let options = RenderOptions {
            look: Look::Modern,
            effects: ModernEffects {
                sun: SunPreset::Dusk,
                lamp_lights,
                ..PLAIN
            },
            ..RenderOptions::default()
        };
        let Some(no_plane) = NoPlane::open(options) else {
            return;
        };
        let render = |cover: Cover, lamp: bool, baked: bool| {
            let mut world = night_world(lamp);
            // The wall stands 1 m behind the lamp, its foot just above the page centre.
            let at = |x: f32, y: f32| vertex([x, y, -1.0], [0.0, 0.0, 1.0], 45, SCENERY_PROP);
            (world.ir.vertices).extend([at(-4.0, 0.0), at(-4.0, 4.0), at(4.0, 4.0), at(4.0, 0.0)]);
            let start = u32::try_from(world.ir.indices.len()).unwrap();
            let base = u32::try_from(world.ir.vertices.len()).unwrap() - 4;
            let wall = [0, 1, 2, 0, 2, 3].map(|i| base + i);
            push_mesh(&mut world.ir, "WORLD_BASE", 4, &wall, false);
            world.placements.records = vec![PlacementRecord {
                shape: 2,
                position: [0.0, 2.0, -1.0],
                raw: [0; 3],
                node: ScnNode(1),
                stand_in: false,
                path: None,
                collision: None,
                drawn: true,
                mesh: Some(MeshSpans {
                    base: ArenaSpan {
                        start,
                        end: start + 6,
                    },
                    decal: ArenaSpan::default(),
                    nodes: ArenaSpan::default(),
                }),
            }];
            if !baked {
                unbake_wall(&mut world);
            }
            let scene = night_scene(cover, world);
            let mut frame = scene.frame(0.0);
            if matches!(cover, Cover::Shadow) {
                frame.giant_shadows = vec![GiantShadow {
                    actor: 0,
                    after: vec![0],
                    facing_after: Vec::new(),
                    terrain_after: Vec::new(),
                }];
            }
            let page = no_plane.draw(&scene, size, options, &frame);
            [rgb(&page, 320, 250), rgb(&page, 320, 220)]
        };
        for baked in [true, false] {
            let label = format!("lamp_lights={lamp_lights}, baked={baked}");
            let [_, dark_wall] = render(Cover::Exposed, false, baked);
            let [_, lit_wall] = render(Cover::Exposed, true, baked);
            assert_ne!(lit_wall, dark_wall, "{label}: the wall is lit");
            let [ground, wall] = render(Cover::Shadow, true, baked);
            assert_eq!(ground, [0; 3], "{label}: the shadow stays black");
            assert_eq!(wall, lit_wall, "{label}: the wall over it");
        }
    }
}
