//! The production WGSL edge walk (`walk_shade` and `walk_covers` in `mode13h.wgsl`) against its
//! specification, `stunt_core::sod::gouraud::walk_value` and `walk_covers`, on seeded random
//! polygons.

use crate::common;
use stunt_core::sod::gouraud::{WalkCorner, walk_covers, walk_value};
use wgpu::util::DeviceExt as _;

/// `walk_shade`'s answer for a walk that does not reach the bottom row.
const NO_WALK: u32 = u32::MAX;

/// The corners a polygon's entry holds in the test's buffer, as the shader's arrays do.
const SLOTS: usize = 16;

/// Runs `walk_shade` and `walk_covers` on each `(polygon, pixel)` query and returns their
/// answers, one pair a query.
fn gpu_walks(polygons: &[Vec<WalkCorner>], queries: &[(usize, [i32; 2])]) -> Option<Vec<[u32; 2]>> {
    common::assert_in_gpu_test();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all() - wgpu::Backends::GL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = match pollster::block_on(instance.request_adapter(&Default::default())) {
        Ok(adapter) => adapter,
        Err(error) => {
            assert!(!common::require_gpu(), "GPU required: {error}");
            common::report_skip(&format!("GPU test: {error}"));
            return None;
        }
    };
    if !adapter.features().contains(wgpu::Features::CLIP_DISTANCES) {
        assert!(
            !common::require_gpu(),
            "GPU required: the adapter has no clip distances"
        );
        common::report_skip("GPU test: the adapter has no clip distances");
        return None;
    }
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: wgpu::Features::CLIP_DISTANCES,
        ..Default::default()
    }))
    .unwrap();
    // The production shader, with an entry point that loads each polygon into the arrays
    // `gouraud_index` fills and calls the walk; its inputs take bindings `gouraud_index`'s
    // `@group(3)` leaves free.
    let source = format!(
        "{}\n{}",
        include_str!("../../src/shaders/mode13h.wgsl"),
        "
@group(3) @binding(1) var<storage, read> walk_polygons: array<vec4<i32>>;
@group(3) @binding(2) var<storage, read> walk_queries: array<vec4<i32>>;
@group(3) @binding(3) var<storage, read_write> walk_results: array<vec2<u32>>;

@compute @workgroup_size(64)
fn test_walk(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= arrayLength(&walk_queries)) {
        return;
    }
    let q = walk_queries[id.x];
    let base = q.x * 17;
    let count = walk_polygons[base].x;
    var columns: array<vec2<i32>, 16>;
    var shades: array<vec2<i32>, 16>;
    for (var i = 0; i < count; i++) {
        let c = walk_polygons[base + 1 + i];
        columns[i] = vec2<i32>(c.y, c.x);
        shades[i] = vec2<i32>(c.y, c.z);
    }
    walk_results[id.x] = vec2<u32>(
        walk_shade(&columns, &shades, count, q.yz),
        walk_covers(&columns, count, q.yz),
    );
}
"
    );
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("production walk_shade test"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("walk_shade"),
        layout: None,
        module: &shader,
        entry_point: Some("test_walk"),
        compilation_options: Default::default(),
        cache: None,
    });
    let mut packed: Vec<[i32; 4]> = Vec::new();
    for polygon in polygons {
        packed.push([i32::try_from(polygon.len()).unwrap(), 0, 0, 0]);
        for slot in 0..SLOTS {
            packed.push(
                polygon
                    .get(slot)
                    .map_or([0; 4], |&([x, y], v)| [x, y, i32::from(v), 0]),
            );
        }
    }
    let query_words: Vec<[i32; 4]> = queries
        .iter()
        .map(|&(p, [x, y])| [i32::try_from(p).unwrap(), x, y, 0])
        .collect();
    let polygon_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("polygons"),
        contents: bytemuck::cast_slice(&packed),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let query_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("queries"),
        contents: bytemuck::cast_slice(&query_words),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let size = u64::try_from(queries.len()).unwrap() * 8;
    let output = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("walked shades"),
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("walk readback"),
        size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(3),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 1,
                resource: polygon_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: query_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: output.as_entire_binding(),
            },
        ],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        for group in 0..3 {
            let empty = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(group),
                entries: &[],
            });
            pass.set_bind_group(group, &empty, &[]);
        }
        pass.set_bind_group(3, &bindings, &[]);
        pass.dispatch_workgroups(u32::try_from(queries.len().div_ceil(64)).unwrap(), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, size);
    queue.submit([encoder.finish()]);
    let (sender, receiver) = std::sync::mpsc::channel();
    readback
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            sender.send(result).unwrap();
        });
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    receiver.recv().unwrap().unwrap();
    let mapped = readback.slice(..).get_mapped_range().unwrap();
    let actual: Vec<[u32; 2]> = bytemuck::cast_slice(&mapped).to_vec();
    drop(mapped);
    readback.unmap();
    Some(actual)
}

/// A small linear congruential generator, so the polygons are the same on every run.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, n: u32) -> i32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i32::try_from((self.0 >> 33) % u64::from(n)).unwrap()
    }
}

/// Seeded polygons of three to eight corners round a circle, on integer pixels (so some are
/// degenerate or not convex, which the walk handles too), with shades across the palette.
fn polygons() -> Vec<Vec<WalkCorner>> {
    let mut rng = Lcg(1465);
    std::iter::repeat_with(|| {
        let corners = 3 + rng.below(6);
        let centre = [20 + rng.below(20), 20 + rng.below(20)];
        let radius = 2.0 + f64::from(rng.below(18));
        let mut angles: Vec<f64> =
            std::iter::repeat_with(|| f64::from(rng.below(3600)) / 3600.0 * std::f64::consts::TAU)
                .take(usize::try_from(corners).unwrap_or(3))
                .collect();
        angles.sort_by(f64::total_cmp);
        angles
            .iter()
            .map(|a| {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "a pixel within a few dozen of the centre"
                )]
                let at = |c: i32, d: f64| c + (radius * d).round() as i32;
                let shade = u16::try_from(0x0800 + rng.below(0xE800)).unwrap();
                ([at(centre[0], a.cos()), at(centre[1], a.sin())], shade)
            })
            .collect()
    })
    .take(300)
    .collect()
}

#[test]
fn the_wgsl_walk_and_coverage_match_their_specification_at_every_pixel() {
    common::gpu_test(|| {
        let polygons = polygons();
        let mut queries = Vec::new();
        for (p, polygon) in polygons.iter().enumerate() {
            let xs = polygon.iter().map(|&([x, _], _)| x);
            let ys = polygon.iter().map(|&([_, y], _)| y);
            let (x0, x1) = (xs.clone().min().unwrap(), xs.max().unwrap());
            let (y0, y1) = (ys.clone().min().unwrap(), ys.max().unwrap());
            for y in y0 - 1..=y1 + 1 {
                for x in x0 - 1..=x1 + 1 {
                    queries.push((p, [x, y]));
                }
            }
        }
        let Some(actual) = gpu_walks(&polygons, &queries) else {
            return;
        };
        let mut walked = 0usize;
        for (&(p, pixel), &[got, got_covers]) in queries.iter().zip(&actual) {
            let want = walk_value(&polygons[p], pixel).map_or(NO_WALK, u32::from);
            let want_covers = walk_covers(&polygons[p], pixel).map_or(NO_WALK, u32::from);
            walked += usize::from(want != NO_WALK);
            assert_eq!(
                [got, got_covers],
                [want, want_covers],
                "polygon {p} {:?} at pixel {pixel:?}",
                polygons[p]
            );
        }
        assert!(walked > queries.len() / 2, "most queries walk");
    });
}

/// The pentagon of [`a_pentagon_actor_is_filled_by_the_walk_at_every_pixel`]: corners in
/// metres on the `z = 0` plane, in stream order, and their 8.8 shades.
const PENTAGON: [([f32; 2], u16); 5] = [
    ([0.0, 3.0], 0x2000),
    ([3.0, 1.0], 0x3480),
    ([2.0, -3.0], 0x2A40),
    ([-2.0, -3.0], 0x4010),
    ([-3.0, 1.0], 0x2C00),
];

/// The pentagon as a shape with one Gouraud polygon, fanned from its first corner.
fn pentagon_shape() -> stunt_core::contracts::SodModelIr {
    pentagon_at(0.05, true)
}

/// The pentagon with each corner `nudge` metres off its whole metres, away from the centre, as
/// one Gouraud polygon when `walked`, else as the same fan without one (drawn flat).
fn pentagon_at(nudge: f32, walked: bool) -> stunt_core::contracts::SodModelIr {
    use stunt_core::contracts::{GouraudPolygon, NodeKind, SodModelIr, VisibilityCondition};
    let mut ir = SodModelIr::new("PENTA");
    // A twentieth of a metre off each whole metre, so each corner's truncated pixel offset
    // is ten pixels a metre exactly.
    let off = |m: f32| m + nudge * m.signum();
    ir.vertices = PENTAGON
        .iter()
        .map(|&([x, y], shade)| {
            crate::draw_order::vertex(
                [off(x), off(y), 0.0],
                [0.0, 0.0, 1.0],
                shade.to_be_bytes()[0],
                0,
            )
        })
        .collect();
    ir.indices = vec![0, 1, 2, 0, 2, 3, 0, 3, 4];
    ir.allocate_node(
        "BASE",
        None,
        [0.0; 16],
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 5,
            index_offset: 0,
            index_count: 9,
            is_decal: false,
        },
    );
    if walked {
        ir.gouraud.push(GouraudPolygon {
            corners: vec![0, 1, 2, 3, 4],
            values: PENTAGON.iter().map(|&(_, shade)| shade).collect(),
            normals: Vec::new(),
            flat: None,
            indices: 0..9,
        });
    }
    ir
}

/// A Gouraud polygon of a per-frame shape goes through the whole renderer (its corners
/// copied and numbered, the corner buffer, the pixel varying, the fragment walk): every pixel
/// it covers, outline quads' included, is one `walk_covers` gives and carries the index
/// `walk_value` gives.
#[test]
fn a_pentagon_actor_is_filled_by_the_walk_at_every_pixel() {
    use std::collections::HashMap;
    use stunt_core::contracts::ActorTransform;
    use stunt_core::scene::FilmScene;
    use stunt_render::{LAYER_FIRST_ACTOR, Offscreen, RenderOptions};
    common::gpu_test(|| {
        // Ten pixels a metre: the 45-degree lens's focal length over ten.
        let distance = 100.0 / 22.5f32.to_radians().tan() / 10.0;
        let actor = ActorTransform {
            actor_id: 0,
            model_name: "PENTA".to_string(),
            shape_id: 1,
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            position_meters: [0.0, 0.0, 0.0],
            state_mask: 0,
            casts_shadow: false,
            view: false,
            joint_angles_bam: Vec::new(),
        };
        let film =
            crate::draw_order::film_looking_at([0.0, 0.0, distance], [0.0; 3], vec![actor], 0x2D);
        let scene = FilmScene::new(
            film,
            HashMap::from([(1, common::as_decoded(pentagon_shape()))]),
            None,
        );
        let target = Offscreen::new(320, 200).with_viewport_rows(185);
        let Some(mut test) =
            common::gpu_or_skip_offscreen(&scene, target, RenderOptions::default())
        else {
            return;
        };
        let page = test.draw(&scene.frame(0.0));
        // The view's centre pixel is (160, 92); x runs right and y up.
        let corners: Vec<WalkCorner> = PENTAGON
            .iter()
            .map(|&([x, y], shade)| {
                #[expect(clippy::cast_possible_truncation, reason = "whole metres")]
                let pixel = [160 + 10 * x as i32, 92 - 10 * y as i32];
                (pixel, shade)
            })
            .collect();
        let width = page.width() as usize;
        let mut covered = 0;
        let mut spanned = 0;
        for (at, (&layer, &index)) in page.layers().iter().zip(page.indices()).enumerate() {
            let pixel = [
                i32::try_from(at % width).unwrap(),
                i32::try_from(at / width).unwrap(),
            ];
            let covers = walk_covers(&corners, pixel).expect("the pentagon's walk");
            spanned += usize::from(covers);
            if layer != LAYER_FIRST_ACTOR {
                continue;
            }
            assert!(covers, "pixel {pixel:?} lies outside the walk's span");
            covered += 1;
            let expected = walk_value(&corners, pixel)
                .expect("the pentagon's walk")
                .to_be_bytes()[0];
            assert_eq!(index, expected, "pixel {pixel:?}");
        }
        assert!(covered > 1000, "the pentagon covers {covered} pixels");
        // The rasteriser and the outline quads can leave a few span pixels uncovered, which
        // the clip cannot give back.
        assert!(
            covered * 20 >= spanned * 19,
            "the pentagon covers {covered} of its {spanned} span pixels"
        );
    });
}

/// The actor pixels of the pentagon drawn whole through the renderer, as in
/// [`a_pentagon_actor_is_filled_by_the_walk_at_every_pixel`]; `None` without a GPU.
fn pentagon_pixels(walked: bool) -> Option<Vec<bool>> {
    use std::collections::HashMap;
    use stunt_core::contracts::ActorTransform;
    use stunt_core::scene::FilmScene;
    use stunt_render::{LAYER_FIRST_ACTOR, Offscreen, RenderOptions};
    let distance = 100.0 / 22.5f32.to_radians().tan() / 10.0;
    let actor = ActorTransform {
        actor_id: 0,
        model_name: "PENTA".to_string(),
        shape_id: 1,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0, 0.0, 0.0],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let film =
        crate::draw_order::film_looking_at([0.0, 0.0, distance], [0.0; 3], vec![actor], 0x2D);
    let scene = FilmScene::new(
        film,
        HashMap::from([(1, common::as_decoded(pentagon_at(0.05, walked)))]),
        None,
    );
    let target = Offscreen::new(320, 200).with_viewport_rows(185);
    let mut test = common::gpu_or_skip_offscreen(&scene, target, RenderOptions::default())?;
    let page = test.draw(&scene.frame(0.0));
    Some(
        page.layers()
            .iter()
            .map(|&l| l == LAYER_FIRST_ACTOR)
            .collect(),
    )
}

/// The walk clips the coverage the rasteriser and outline quads give the same polygon drawn
/// flat: the walked pentagon draws a strict subset of the flat one's pixels.
#[test]
fn a_walked_polygon_is_clipped_to_its_span() {
    common::gpu_test(|| {
        let (Some(flat), Some(walked)) = (pentagon_pixels(false), pentagon_pixels(true)) else {
            return;
        };
        let only_flat = flat.iter().zip(&walked).filter(|&(&f, &w)| f && !w).count();
        let only_walked = flat.iter().zip(&walked).filter(|&(&f, &w)| w && !f).count();
        assert_eq!(
            only_walked, 0,
            "the walked pentagon draws pixels the flat one does not"
        );
        assert!(
            only_flat > 0,
            "the clip drops none of the flat pentagon's pixels"
        );
    });
}

/// The actor pixels, by row, of a horizontal triangle 0.09 m below the eye: its far edge
/// at the 10-pixels-a-metre depth, its apex at half that depth; `None` without a GPU.
fn rows_of_a_triangle_just_below_the_eye() -> Option<Vec<usize>> {
    use std::collections::HashMap;
    use stunt_core::contracts::{ActorTransform, NodeKind, SodModelIr, VisibilityCondition};
    use stunt_core::scene::FilmScene;
    use stunt_render::{LAYER_FIRST_ACTOR, Offscreen, RenderOptions};
    let distance = 100.0 / 22.5f32.to_radians().tan() / 10.0;
    let below = -0.09;
    let mut ir = SodModelIr::new("FLOOR");
    ir.vertices = [
        [-3.05, below, 0.0],
        [0.0, below, distance / 2.0],
        [3.05, below, 0.0],
    ]
    .into_iter()
    .map(|p| crate::draw_order::vertex(p, [0.0, 1.0, 0.0], 40, 0))
    .collect();
    ir.indices = vec![0, 2, 1];
    ir.allocate_node(
        "BASE",
        None,
        [0.0; 16],
        VisibilityCondition::Always,
        NodeKind::Mesh {
            vertex_offset: 0,
            vertex_count: 3,
            index_offset: 0,
            index_count: 3,
            is_decal: false,
        },
    );
    let actor = ActorTransform {
        actor_id: 0,
        model_name: "FLOOR".to_string(),
        shape_id: 1,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0, 0.0, 0.0],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let film =
        crate::draw_order::film_looking_at([0.0, 0.0, distance], [0.0; 3], vec![actor], 0x2D);
    let scene = FilmScene::new(film, HashMap::from([(1, common::as_decoded(ir))]), None);
    let target = Offscreen::new(320, 200).with_viewport_rows(185);
    let mut test = common::gpu_or_skip_offscreen(&scene, target, RenderOptions::default())?;
    let page = test.draw(&scene.frame(0.0));
    let width = page.width() as usize;
    let mut rows: Vec<usize> = page
        .layers()
        .iter()
        .enumerate()
        .filter(|&(_, &l)| l == LAYER_FIRST_ACTOR)
        .map(|(at, _)| at / width)
        .collect();
    rows.dedup();
    Some(rows)
}

/// A corner 0.9 pixels below the centre row truncates onto it, and the ray through that row's
/// centre runs level, missing the horizontal plane the corner slides in: an actor's corner is
/// then still drawn on that pixel, as `PLAYONE` puts it there, so the triangle's far edge lies
/// on the centre row (92) and its apex, 1.8 pixels below, on the next.
#[test]
fn an_actor_corner_whose_slide_misses_its_plane_is_drawn_on_its_pixel() {
    common::gpu_test(|| {
        let Some(rows) = rows_of_a_triangle_just_below_the_eye() else {
            return;
        };
        assert_eq!(rows, vec![92, 93]);
    });
}

/// The flat colour of the clipped pentagons below, outside its own shades' range.
const FLAT: u8 = 0x55;

/// The actor palette indices of the pentagon drawn through the whole renderer with corner `k`
/// moved to `moved` (metres; the eye is at `z` = the lens distance, ten pixels a metre at
/// `z` = 0) and the flat colour `flat`; `None` without a GPU.
fn pentagon_indices(k: usize, moved: [f32; 3], flat: Option<u8>) -> Option<Vec<u8>> {
    use std::collections::HashMap;
    use stunt_core::contracts::ActorTransform;
    use stunt_core::scene::FilmScene;
    use stunt_render::{LAYER_FIRST_ACTOR, Offscreen, RenderOptions};
    let distance = 100.0 / 22.5f32.to_radians().tan() / 10.0;
    let mut ir = pentagon_shape();
    ir.vertices[k].position = moved;
    ir.gouraud[0].flat = flat;
    let actor = ActorTransform {
        actor_id: 0,
        model_name: "PENTA".to_string(),
        shape_id: 1,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: [0.0, 0.0, 0.0],
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let film =
        crate::draw_order::film_looking_at([0.0, 0.0, distance], [0.0; 3], vec![actor], 0x2D);
    let scene = FilmScene::new(film, HashMap::from([(1, common::as_decoded(ir))]), None);
    let target = Offscreen::new(320, 200).with_viewport_rows(185);
    let mut test = common::gpu_or_skip_offscreen(&scene, target, RenderOptions::default())?;
    let page = test.draw(&scene.frame(0.0));
    Some(
        page.layers()
            .iter()
            .zip(page.indices())
            .filter(|&(&l, _)| l == LAYER_FIRST_ACTOR)
            .map(|(_, &i)| i)
            .collect(),
    )
}

/// The distinct values of `indices`.
fn distinct(indices: &[u8]) -> std::collections::BTreeSet<u8> {
    indices.iter().copied().collect()
}

/// A corner behind the eye, or 256 or more pixels from the view's centre, makes `PLAYONE` fill
/// the whole polygon flat.
#[test]
fn a_clipped_actor_polygon_is_filled_with_its_flat_colour() {
    common::gpu_test(|| {
        let behind_the_eye = [-3.0, 1.0, 100.0];
        let off_centre = [-26.1, 1.0, 0.0];
        for moved in [behind_the_eye, off_centre] {
            let Some(indices) = pentagon_indices(4, moved, Some(FLAT)) else {
                return;
            };
            assert!(
                indices.len() > 500,
                "corner at {moved:?}: {}",
                indices.len()
            );
            assert_eq!(
                distinct(&indices),
                [FLAT].into(),
                "corner at {moved:?} is clipped"
            );
        }
    });
}

/// A polygon in full view, one with a corner off the view but within 256 pixels of its centre,
/// and a clipped one with no flat colour keep their gradient.
#[test]
fn an_unclipped_or_ruleless_polygon_keeps_its_gradient() {
    common::gpu_test(|| {
        for (moved, flat) in [
            ([-3.0, 1.0, 0.0], Some(FLAT)),
            ([-25.0, 1.0, 0.0], Some(FLAT)),
            ([-26.1, 1.0, 0.0], None),
        ] {
            let Some(indices) = pentagon_indices(4, moved, flat) else {
                return;
            };
            let got = distinct(&indices);
            assert!(
                got.len() > 4 && !got.contains(&FLAT),
                "corner at {moved:?}, flat {flat:?}: {got:?}"
            );
        }
    });
}
