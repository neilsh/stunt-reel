//! Pins the modern look's rotor blur (`rotors.rs`, #2254): a blade turned by bank word `0x14`
//! draws a disc over the ring it sweeps once var 10 runs fast, and the arm alone while var 10
//! holds still; the Mode 13h look draws the arm either way.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use std::collections::HashMap;

use crate::common;
use crate::modern::pixel;

use stunt_core::contracts::{
    ActorTransform, BankVariables, CameraTransform, JointTurn, NodeKind, PaletteControls,
    SodModelIr, SodVertex, TrajectoryRecord, VisibilityCondition,
};
use stunt_core::flm::{FilmTimeline, SliceKeyframe};
use stunt_core::scene::{FilmScene, RelitShapes};
use stunt_core::sod::{
    DecodeMode, OP_COLOR, OP_ID, OP_POLYZ, OP_POPRELMAT, OP_PUSHRELMAT, OP_RETURN, OP_ROTZ,
    OP_VECTORS, ShadeLight, decode_sod_lit,
};
use stunt_render::{Look, Offscreen, RenderOptions, RenderedPage};

/// The rotor's shape id.
const ROTOR: u16 = 12;

/// The tick each page is drawn at: var 10's low byte is 0 there in both films, so the blade
/// lies along raw +x.
const TICK: u32 = 32;

/// A shape whose one blade, raw x 1 to 6 m, turns about raw z on bank word `0x14`, drawn in
/// both windings so it shows from either side.
fn rotor_stream() -> Vec<u8> {
    let mut words = vec![OP_ID, 10, 0, 0, 0, OP_PUSHRELMAT, OP_ROTZ, 0x14];
    let points: [[i16; 3]; 3] = [[1, 0, 0], [6, 1, 0], [6, -1, 0]];
    words.extend([OP_VECTORS, 3, 0]);
    #[expect(
        clippy::cast_sign_loss,
        reason = "a word holds the raw coordinate's bits"
    )]
    words.extend(points.iter().flatten().map(|&c| c as u16));
    words.extend([OP_COLOR, 15, OP_POLYZ, 3, 0, 12, 24]);
    words.extend([OP_COLOR, 15, OP_POLYZ, 3, 0, 24, 12]);
    words.extend([OP_POPRELMAT, OP_RETURN]);
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// A film one slice a tick to tick 40, the rotor at the origin seen head on from 20 m along
/// +z, var 10 climbing `rate` steps a tick.
fn film(rate: u16) -> FilmTimeline {
    let slices = (0..=40u16)
        .map(|tick| SliceKeyframe {
            record: TrajectoryRecord {
                tick: u32::from(tick),
                camera: CameraTransform {
                    eye: [0.0, 0.0, 20.0],
                    target: [0.0, 0.0, 0.0],
                    fov_degrees: 45.0,
                    ..Default::default()
                },
                actors: vec![ActorTransform {
                    actor_id: 1,
                    model_name: "ROTOR".to_string(),
                    shape_id: ROTOR,
                    rotation_quat: [0.0, 0.0, 0.0, 1.0],
                    position_meters: [0.0; 3],
                    state_mask: 0,
                    casts_shadow: false,
                    view: false,
                    joint_angles_bam: Vec::new(),
                }],
                audio_cues: Vec::new(),
                palette: PaletteControls::default(),
                bank: BankVariables {
                    var10: rate.wrapping_mul(tick),
                    var12: 0,
                },
            },
            tick: u32::from(tick),
            tick_duration: 1,
        })
        .collect();
    FilmTimeline::new(slices, Vec::new())
}

/// The rotor film with var 10 climbing `rate` a tick.
fn scene(rate: u16) -> FilmScene {
    let world = ShadeLight::WORLD_0X2D;
    let stream = rotor_stream();
    let shape = decode_sod_lit(&stream, "ROTOR", None, DecodeMode::Lenient, world)
        .expect("decode the rotor");
    let streams = HashMap::from([(ROTOR, ("ROTOR".to_string(), stream))]);
    FilmScene::new(film(rate), HashMap::from([(ROTOR, shape)]), None)
        .with_relit_shapes(RelitShapes::new(streams, world))
}

/// The rotor film with var 10 climbing `rate` a tick, its blade one of ours: a shape with no
/// decode record, 2 cm wide at its tip, turned about raw z by a joint.
fn authored_scene(rate: u16) -> FilmScene {
    let at = |[x, y]: [f32; 2]| SodVertex {
        position: [x, y, 0.0],
        normal: [0.0, 0.0, 1.0],
        palette_index: 15,
        flags: 4,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    };
    let mut ir = SodModelIr::new("ROTOR");
    let tip = [[-1.0, 0.0], [-6.0, 0.01], [-6.0, -0.01]];
    ir.vertices = [tip[0], tip[1], tip[2], tip[0], tip[2], tip[1]]
        .map(at)
        .to_vec();
    ir.indices = (0..6).collect();
    let identity = glam::Mat4::IDENTITY.to_cols_array();
    let mesh = ir.allocate_node(
        "BLADE",
        None,
        identity,
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 6,
            index_offset: 0,
            index_count: 6,
            is_decal: false,
        },
    );
    ir.root_nodes = vec![mesh];
    ir.allocate_node(
        "SPIN",
        None,
        identity,
        VisibilityCondition::Always,
        NodeKind::ArticulatedJoint {
            joint_tag: String::new(),
            rest_matrix: identity,
            turn: Some(JointTurn {
                operand: 0x14,
                pivot: [0.0; 3],
                axis: [0.0, 0.0, 1.0],
                vertex_offset: 0,
                vertex_count: 6,
            }),
        },
    );
    let relit =
        RelitShapes::new(HashMap::new(), ShadeLight::WORLD_0X2D).with_posable([(ROTOR, &ir)]);
    FilmScene::new(film(rate), HashMap::from([(ROTOR, ir)]), None).with_relit_shapes(relit)
}

/// A blade of ours thin enough to keep its outline leaves neither it nor the blade behind in
/// the opaque draw once it blurs.
#[test]
fn a_blurred_blade_of_ours_leaves_no_outline_behind() {
    common::gpu_test(|| {
        let Some(still) = shoot(&authored_scene(0), Look::Modern) else {
            return;
        };
        let fast = shoot(&authored_scene(32), Look::Modern).expect("a GPU drew one page");
        let (background, arm) = (pixel(&still, 5, ARM.1), pixel(&still, ARM.0, ARM.1));
        assert_ne!(arm, background, "the still arm draws at {ARM:?}");
        assert_ne!(pixel(&fast, ARM.0, ARM.1), arm, "no solid line is left");
        for (x, y) in RING {
            assert_ne!(
                pixel(&fast, x, y),
                pixel(&still, x, y),
                "the disc covers the ring at ({x}, {y})"
            );
        }
    });
}

/// `scene`'s page at [`TICK`] in `look`; `None` without a GPU.
fn shoot(scene: &FilmScene, look: Look) -> Option<RenderedPage> {
    let mut test = common::gpu_or_skip_offscreen(
        scene,
        Offscreen::new(320, 240),
        RenderOptions {
            look,
            ..RenderOptions::default()
        },
    )?;
    #[expect(clippy::cast_precision_loss, reason = "a small tick")]
    Some(test.draw(&scene.frame(TICK as f32)))
}

/// Points on the ring the blade sweeps that the blade at rest (along screen x) leaves clear:
/// 3.5 m above and below the hub, about 51 pixels at 20 m.
const RING: [(usize, usize); 2] = [(160, 69), (160, 171)];

/// A point on the blade at rest, raw x about 3.5 m (screen left of the hub).
const ARM: (usize, usize) = (120, 120);

/// How many pixels differ between `a` and `b`.
fn differing(a: &RenderedPage, b: &RenderedPage) -> usize {
    let (w, h) = (a.width() as usize, a.height() as usize);
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| pixel(a, x, y) != pixel(b, x, y))
        .count()
}

#[test]
fn a_fast_rotor_draws_a_disc_and_a_still_one_its_arm() {
    common::gpu_test(|| {
        let Some(still) = shoot(&scene(0), Look::Modern) else {
            return;
        };
        let fast = shoot(&scene(32), Look::Modern).expect("a GPU drew one page");
        // The still page draws the arm and leaves the ring clear.
        let (background, arm) = (pixel(&still, 5, ARM.1), pixel(&still, ARM.0, ARM.1));
        assert_ne!(arm, background, "the still arm draws at {ARM:?}");
        for (x, y) in RING {
            let ring = pixel(&fast, x, y);
            assert_ne!(pixel(&still, x, y), arm, "the still ring is clear");
            // Partly covered: neither the clear ring nor the solid blade.
            assert_ne!(
                ring,
                pixel(&still, x, y),
                "the disc covers the ring at ({x}, {y})"
            );
            assert_ne!(ring, arm, "the disc at ({x}, {y}) is see-through");
        }
        assert!(
            differing(&fast, &still) > 3000,
            "the disc covers the swept ring: {} pixels differ",
            differing(&fast, &still)
        );
        // Off the ring nothing changes.
        assert_eq!(pixel(&fast, 5, 5), pixel(&still, 5, 5));
    });
}

/// The green level of the swept ring 4 m out, a pixel at a time round it, on a 960x720 page
/// where the hub is at the centre.
fn round_the_ring(page: &RenderedPage) -> Vec<i32> {
    // 4 m at 20 m with a 45 degree lens over 720 rows.
    let radius = 174.0_f32;
    (0..1093u16)
        .map(|i| {
            let a = std::f32::consts::TAU * f32::from(i) / 1093.0;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a pixel of the page"
            )]
            let (x, y) = (
                (480.0 + radius * a.cos()).round() as usize,
                (360.0 + radius * a.sin()).round() as usize,
            );
            i32::from(pixel(page, x, y)[1])
        })
        .collect()
}

/// A fast blade smears into one continuous band: no steps from copies of the blade, which a
/// close-up showed as a lattice (#3786).
#[test]
fn a_blurred_blade_smears_without_steps() {
    common::gpu_test(|| {
        let at = |rate: u16| {
            let scene = scene(rate);
            let mut test = common::gpu_or_skip_offscreen(
                &scene,
                Offscreen::new(960, 720),
                RenderOptions {
                    look: Look::Modern,
                    ..RenderOptions::default()
                },
            )?;
            #[expect(clippy::cast_precision_loss, reason = "a small tick")]
            Some(round_the_ring(&test.draw(&scene.frame(TICK as f32))))
        };
        let Some(fast) = at(24) else {
            return;
        };
        let (low, high) = (
            fast.iter().copied().min().unwrap_or(0),
            fast.iter().copied().max().unwrap_or(0),
        );
        assert!(
            high - low > 20,
            "the smear shows on the ring: {low} to {high}"
        );
        let step = fast
            .iter()
            .zip(fast.iter().cycle().skip(1))
            .map(|(a, b)| (a - b).abs())
            .max()
            .unwrap_or(0);
        assert!(step <= 5, "a {step} level step round the ring");
    });
}

#[test]
fn mode13h_draws_the_arm_at_any_speed() {
    common::gpu_test(|| {
        let Some(still) = shoot(&scene(0), Look::Mode13h) else {
            return;
        };
        let fast = shoot(&scene(32), Look::Mode13h).expect("a GPU drew one page");
        assert_eq!(still.rgba(), fast.rgba());
    });
}
