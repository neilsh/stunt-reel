//! Unit tests for the SOD `decal` stage, relocated from integration tests so the stage can stay crate-private.

use crate::contracts::shape::VisibilityCondition;
use crate::sod::DECAL_FLAG_BIT;
use crate::sod::decal::{
    BoundsIndex, bounds_overlap, decal_ties, front_normal, identify_coplanar_decals,
    is_coplanar_facet, polygon_bounds, set_line_host_normals,
};
use crate::sod::vm::RawPolygon;

/// A decal on each of six planes is flagged where it lies, unmoved (`[I5]`).
#[test]
fn test_challenge_i5_decal_on_each_plane_is_flagged_in_place() {
    // Decals on 6 canonical and oblique planes:
    // 1. Horizontal ground (normal [0, 1, 0])
    // 2. Ceiling facing down (normal [0, -1, 0])
    // 3. Vertical wall facing +Z (normal [0, 0, 1])
    // 4. Vertical wall facing +X (normal [1, 0, 0])
    // 5. 45-degree ramp (normal [0, 1/sqrt(2), 1/sqrt(2)])
    // 6. 3D diagonal plane (normal [1/sqrt(3), 1/sqrt(3), 1/sqrt(3)])
    // Each facet winds clockwise seen from its normal's side, so that side is its front
    // under `FrontFace::Cw`.

    let test_cases: Vec<([f32; 3], Vec<[f32; 3]>)> = vec![
        // Normal [0, 1, 0]
        (
            [0.0, 1.0, 0.0],
            vec![
                [-5.0, 0.0, -5.0],
                [5.0, 0.0, -5.0],
                [5.0, 0.0, 5.0],
                [-5.0, 0.0, 5.0],
            ],
        ),
        // Normal [0, -1, 0]
        (
            [0.0, -1.0, 0.0],
            vec![
                [-5.0, 10.0, 5.0],
                [5.0, 10.0, 5.0],
                [5.0, 10.0, -5.0],
                [-5.0, 10.0, -5.0],
            ],
        ),
        // Normal [0, 0, 1]
        (
            [0.0, 0.0, 1.0],
            vec![
                [-5.0, 5.0, 2.0],
                [5.0, 5.0, 2.0],
                [5.0, -5.0, 2.0],
                [-5.0, -5.0, 2.0],
            ],
        ),
        // Normal [1, 0, 0]
        (
            [1.0, 0.0, 0.0],
            vec![
                [3.0, -5.0, 5.0],
                [3.0, 5.0, 5.0],
                [3.0, 5.0, -5.0],
                [3.0, -5.0, -5.0],
            ],
        ),
        // Oblique 45-degree ramp: normal [0, 1/sqrt(2), 1/sqrt(2)]
        {
            let inv_sqrt2 = 1.0 / 2.0f32.sqrt();
            (
                [0.0, inv_sqrt2, inv_sqrt2],
                vec![
                    [-2.0, 2.0, -2.0],
                    [2.0, 2.0, -2.0],
                    [2.0, 0.0, 0.0],
                    [-2.0, 0.0, 0.0],
                ],
            )
        },
        // General 3D diagonal plane: normal [1/sqrt(3), 1/sqrt(3), 1/sqrt(3)]
        {
            let inv_sqrt3 = 1.0 / 3.0f32.sqrt();
            (
                [inv_sqrt3, inv_sqrt3, inv_sqrt3],
                vec![[0.0, 0.0, 3.0], [0.0, 3.0, 0.0], [3.0, 0.0, 0.0]],
            )
        },
    ];

    for (case_idx, (expected_normal, base_verts)) in test_cases.into_iter().enumerate() {
        let base_poly = RawPolygon {
            vertex_shade: Vec::new(),
            vertex_normal: Vec::new(),
            ramp: None,
            flat: None,
            floor_bias: Vec::new(),
            tape_corners: Vec::new(),
            vertices: base_verts.clone(),
            palette_index: 30,
            normal: expected_normal,
            flags: 0,
            is_decal: false,
            visibility: VisibilityCondition::Always,
            sphere: false,
        };

        // Decal facet scaled 0.5x toward centroid of base facet
        let mut centroid = [0.0f32; 3];
        for v in &base_verts {
            centroid[0] += v[0];
            centroid[1] += v[1];
            centroid[2] += v[2];
        }
        let n = base_verts.len() as f32;
        centroid = [centroid[0] / n, centroid[1] / n, centroid[2] / n];

        let decal_verts: Vec<[f32; 3]> = base_verts
            .iter()
            .map(|v| {
                [
                    centroid[0] + 0.5 * (v[0] - centroid[0]),
                    centroid[1] + 0.5 * (v[1] - centroid[1]),
                    centroid[2] + 0.5 * (v[2] - centroid[2]),
                ]
            })
            .collect();

        let decal_poly = RawPolygon {
            vertex_shade: Vec::new(),
            vertex_normal: Vec::new(),
            ramp: None,
            flat: None,
            floor_bias: Vec::new(),
            tape_corners: Vec::new(),
            vertices: decal_verts.clone(),
            palette_index: 15,
            normal: expected_normal,
            flags: 0,
            is_decal: false,
            visibility: VisibilityCondition::Always,
            sphere: false,
        };

        // Check coplanar detection
        assert!(
            is_coplanar_facet(&decal_poly, &base_poly, 1e-4, 1e-4),
            "Case {case_idx}: decal must be detected as coplanar with base facet"
        );

        // Run identification
        let processed = identify_coplanar_decals(&[base_poly, decal_poly], 1e-4, 1e-4);

        assert_eq!(processed.len(), 2);
        assert!(
            !processed[0].is_decal,
            "Case {case_idx}: base facet must not be decal"
        );
        assert!(
            processed[1].is_decal,
            "Case {case_idx}: decal facet must be flagged as decal"
        );
        assert_eq!(
            processed[1].flags & DECAL_FLAG_BIT,
            DECAL_FLAG_BIT,
            "Case {case_idx}: decal facet must have DECAL_FLAG_BIT set"
        );

        assert_eq!(
            processed[1].vertices, decal_verts,
            "Case {case_idx}: a decal keeps its position"
        );
    }
}

/// A polygon that is disjoint from or not coplanar with an earlier one is not a decal (`[I5]`).
#[test]
fn test_challenge_i5_rejection_of_disjoint_and_noncoplanar_facets() {
    let base = RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 0.0, 10.0],
            [0.0, 0.0, 10.0],
        ],
        palette_index: 20,
        normal: [0.0, 1.0, 0.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };

    // 1. Same plane y=0, but spatially disjoint (x in [50, 60], z in [50, 60])
    let disjoint = RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![
            [50.0, 0.0, 50.0],
            [60.0, 0.0, 50.0],
            [60.0, 0.0, 60.0],
            [50.0, 0.0, 60.0],
        ],
        palette_index: 20,
        normal: [0.0, 1.0, 0.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };
    assert!(
        !is_coplanar_facet(&disjoint, &base, 1e-4, 1e-4),
        "Disjoint facets must not be flagged as coplanar decals"
    );

    // 2. Parallel normal [0, 1, 0], overlapping in x-z, but offset in y by 0.01m (> plane_tol 1e-4)
    let parallel_offset = RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![
            [2.0, 0.01, 2.0],
            [4.0, 0.01, 2.0],
            [4.0, 0.01, 4.0],
            [2.0, 0.01, 4.0],
        ],
        palette_index: 20,
        normal: [0.0, 1.0, 0.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };
    assert!(
        !is_coplanar_facet(&parallel_offset, &base, 1e-4, 1e-4),
        "Parallel facets offset in plane constant must not be flagged as coplanar decals"
    );

    // 3. Tilted by 5 degrees about z through x = 3 (tan 5 deg ~ 0.0875); matching reads
    // the winding, not the stored normal
    let tilted = RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![
            [2.0, 0.0875, 2.0],
            [4.0, -0.0875, 2.0],
            [4.0, -0.0875, 4.0],
            [2.0, 0.0875, 4.0],
        ],
        palette_index: 20,
        normal: [0.087_155, 0.996_195, 0.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };
    assert!(
        !is_coplanar_facet(&tilted, &base, 1e-4, 1e-4),
        "Non-parallel facets must not be flagged as coplanar decals"
    );
}

/// A later polygon coplanar with and overlapping an earlier one becomes a decal, unmoved.
#[test]
fn test_coplanar_decal_geometry_resolution() {
    let base = RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![
            [-10.0, 0.0, -10.0],
            [10.0, 0.0, -10.0],
            [10.0, 0.0, 10.0],
            [-10.0, 0.0, 10.0],
        ],
        palette_index: 20,
        normal: [0.0, 1.0, 0.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };

    // Overlapping decal on y=0 plane
    let decal = RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![
            [-2.0, 0.0, -2.0],
            [2.0, 0.0, -2.0],
            [2.0, 0.0, 2.0],
            [-2.0, 0.0, 2.0],
        ],
        palette_index: 15,
        normal: [0.0, 1.0, 0.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };

    // Disjoint polygon outside base bounds
    let disjoint = RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![
            [50.0, 0.0, 50.0],
            [60.0, 0.0, 50.0],
            [60.0, 0.0, 60.0],
            [50.0, 0.0, 60.0],
        ],
        palette_index: 30,
        normal: [0.0, 1.0, 0.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };

    // Skewed polygon, tilted about z through the origin
    let skewed = RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![
            [-2.0, 0.2, -2.0],
            [2.0, -0.2, -2.0],
            [2.0, -0.2, 2.0],
            [-2.0, 0.2, 2.0],
        ],
        palette_index: 40,
        normal: [0.1, 0.99, 0.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };

    assert!(is_coplanar_facet(&decal, &base, 1e-4, 1e-4));
    assert!(!is_coplanar_facet(&disjoint, &base, 1e-4, 1e-4));
    assert!(!is_coplanar_facet(&skewed, &base, 1e-4, 1e-4));

    let processed = identify_coplanar_decals(&[base, decal, disjoint, skewed], 1e-4, 1e-4);

    assert_eq!(processed.len(), 4);
    assert!(!processed[0].is_decal);
    assert!(
        processed[1].is_decal,
        "overlapping facet must be tagged as decal"
    );
    assert_eq!(processed[1].flags & DECAL_FLAG_BIT, DECAL_FLAG_BIT);
    for v in &processed[1].vertices {
        assert_eq!(v[1], 0.0, "a decal keeps its position");
    }
    assert!(!processed[2].is_decal, "disjoint facet is not a decal");
    assert!(!processed[3].is_decal, "skewed normal facet is not a decal");
}

/// Polygon bounds are the per-axis extremes, and overlap is their intersection.
#[test]
fn test_polygon_bounds_and_overlap() {
    let p = RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![[1.0, -2.0, 3.0], [5.0, 10.0, -1.0], [-4.0, 2.0, 8.0]],
        palette_index: 0,
        normal: [0.0, 1.0, 0.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };
    let (min_b, max_b) = polygon_bounds(&p);
    assert_eq!(min_b, [-4.0, -2.0, -1.0]);
    assert_eq!(max_b, [5.0, 10.0, 8.0]);

    assert!(bounds_overlap(
        &min_b,
        &max_b,
        &[0.0, 0.0, 0.0],
        &[1.0, 1.0, 1.0],
        1e-4
    ));
    assert!(!bounds_overlap(
        &min_b,
        &max_b,
        &[20.0, 20.0, 20.0],
        &[25.0, 25.0, 25.0],
        1e-4
    ));
}

/// A flat ground decal matches a base that winds the same way, clockwise or not, whatever
/// their shading normals say, and stays where it lies (`[I5]`, `FrontFace::Cw`).
#[test]
fn ground_decal_matches_its_base_by_winding() {
    let poly = |vertices: Vec<[f32; 3]>| RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        normal: crate::sod::vm::compute_polygon_normal(&vertices),
        vertices,
        palette_index: 15,
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };
    // Clockwise seen from above (+X right, -Z away): the edge cross product points down.
    let cw = |s: f32| vec![[0.0, 0.0, 0.0], [s, 0.0, 0.0], [0.0, 0.0, s]];
    let ccw = |s: f32| vec![[0.0, 0.0, 0.0], [0.0, 0.0, s], [s, 0.0, 0.0]];
    for (base, decal) in [(cw(10.0), cw(2.0)), (ccw(10.0), ccw(2.0))] {
        let processed = identify_coplanar_decals(&[poly(base), poly(decal)], 1e-4, 1e-4);
        let [base, decal] = processed.as_slice() else {
            panic!("two polygons");
        };
        assert!(decal.is_decal && !base.is_decal);
        assert_eq!(decal.normal, base.normal, "shading normal is kept");
        assert!(
            decal
                .vertices
                .iter()
                .chain(&base.vertices)
                .all(|v| v[1] == 0.0)
        );
    }
}

/// A clockwise-from-above ground square `[x0, x0 + s] x [z0, z0 + s]` at height 0.
fn ground_square(x0: f32, z0: f32, s: f32, palette_index: u8) -> RawPolygon {
    let vertices = vec![
        [x0, 0.0, z0],
        [x0 + s, 0.0, z0],
        [x0 + s, 0.0, z0 + s],
        [x0, 0.0, z0 + s],
    ];
    RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        normal: crate::sod::vm::compute_polygon_normal(&vertices),
        vertices,
        palette_index,
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    }
}

/// Decals painted over decals are flagged in stream order and stay in the base's plane: the
/// renderer's decal pass, not their position, puts the later one on top (`[I5]`).
#[test]
fn stacked_decals_stay_in_the_plane_in_stream_order() {
    let polygons = [
        ground_square(0.0, 0.0, 10.0, 137),
        ground_square(1.0, 1.0, 4.0, 59),
        ground_square(2.0, 2.0, 2.0, 224),
        ground_square(5.0, 1.0, 4.0, 59),
    ];
    let processed = identify_coplanar_decals(&polygons, 1e-4, 1e-4);
    let colours: Vec<u8> = processed.iter().map(|p| p.palette_index).collect();
    assert_eq!(colours, [137, 59, 224, 59]);
    assert!(
        processed
            .iter()
            .flat_map(|p| &p.vertices)
            .all(|v| v[1] == 0.0)
    );
    assert!(!processed[0].is_decal);
    assert!(processed.iter().skip(1).all(|p| p.is_decal));
}

/// A `MOVETO`/`ZLINETO` segment from `a` to `b` in colour 50.
fn line(a: [f32; 3], b: [f32; 3]) -> RawPolygon {
    RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![a, b],
        palette_index: 50,
        normal: [0.0; 3],
        flags: crate::contracts::shape::VERTEX_FLAG_LINE,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    }
}

/// A line on a base facet, with no decal under it, stays in the base pass.
#[test]
fn a_line_on_a_facet_is_no_decal() {
    let line = line([1.0, 0.0, 1.0], [5.0, 0.0, 1.0]);
    let processed = identify_coplanar_decals(
        &[ground_square(0.0, 0.0, 10.0, 162), line.clone()],
        1e-4,
        1e-4,
    );
    assert!(!processed[1].is_decal);
    assert_eq!(processed[1].vertices, line.vertices);
}

/// A `ZLINETO` on a lit face takes that face's front normal, the latest such face's, and is
/// no decal for it; a pre-shaded face or line, a dot and a freestanding line give none (`[I5]`).
#[test]
fn a_line_takes_the_normal_of_the_lit_face_it_lies_on() {
    let preshaded = |mut p: RawPolygon| {
        p.flags |= crate::contracts::shape::VERTEX_FLAG_PRESHADED;
        p
    };
    let face = wall_facet([0.0, 0.0], [10.0, 10.0], 162);
    let on = line([1.0, 1.0, 2.0], [5.0, 1.0, 2.0]);
    let off = line([1.0, 1.0, 3.0], [5.0, 1.0, 3.0]);
    let dot = line([2.0, 2.0, 2.0], [2.0, 2.0, 2.0]);
    // In the face's plane, from its lower edge down.
    let leg = line([1.0, 0.0, 2.0], [1.0, -5.0, 2.0]);
    let mut polygons = [
        face.clone(),
        on.clone(),
        off,
        dot,
        preshaded(on.clone()),
        leg,
    ];
    set_line_host_normals(&mut polygons, 1e-4);
    assert_eq!(polygons[1].normal, front_normal(&face));
    assert!(!polygons[1].is_decal);
    for at in [2, 3, 4, 5] {
        assert_eq!(polygons[at].normal, [0.0; 3], "polygon {at}");
    }

    let mut polygons = [preshaded(face.clone()), on.clone()];
    set_line_host_normals(&mut polygons, 1e-4);
    assert_eq!(polygons[1].normal, [0.0; 3]);

    // Only an earlier face counts, and of two the later one.
    let mut back = face.clone();
    back.vertices.reverse();
    let mut polygons = [on.clone(), face, back.clone(), on];
    set_line_host_normals(&mut polygons, 1e-4);
    assert_eq!(polygons[0].normal, [0.0; 3]);
    assert_eq!(polygons[3].normal, front_normal(&back));
}

/// `BOMB`'s truck `0x4142` in miniature, on a side wall `x = 0` facing `-x`: a `PERFDISK`
/// wheel disc emitted in both windings, a `POLYZ` panel (`137`) overlapping only the disc,
/// then a `POLYZ` panel (`59`) overlapping only `137`. Both panels are decals of the wall's
/// front, `137` before `59` in stream order, and nothing moves; the disc's inward copy
/// matches nothing, and every shading normal is kept (`[I5]`).
#[test]
fn a_panel_on_a_panel_on_a_wheel_disc_stacks_in_stream_order() {
    // Wound (y, then z) seen from -x, so the edge cross product is +x and the front -x.
    let wall = |palette_index: u8, y: [f32; 2], z: [f32; 2]| {
        let vertices = vec![
            [0.0, y[0], z[0]],
            [0.0, y[1], z[0]],
            [0.0, y[1], z[1]],
            [0.0, y[0], z[1]],
        ];
        RawPolygon {
            vertex_shade: Vec::new(),
            vertex_normal: Vec::new(),
            ramp: None,
            flat: None,
            floor_bias: Vec::new(),
            tape_corners: Vec::new(),
            normal: crate::sod::vm::compute_polygon_normal(&vertices),
            vertices,
            palette_index,
            flags: 0,
            is_decal: false,
            visibility: VisibilityCondition::Always,
            sphere: false,
        }
    };
    // `disc_polygons`: an octagon about (0, 1, 1), the copy facing -x first with its front
    // as the stored normal, then the reversed copy storing +x.
    let outward: Vec<[f32; 3]> = (0..8)
        .map(|i| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / 8.0).sin_cos();
            [0.0, 1.0 + c, 1.0 + s]
        })
        .collect();
    let mut inward = outward.clone();
    inward.reverse();
    let disc = |vertices: Vec<[f32; 3]>, normal: [f32; 3]| RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices,
        palette_index: 7,
        normal,
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };
    let disc_out = disc(outward, [-1.0, 0.0, 0.0]);
    let disc_in = disc(inward, [1.0, 0.0, 0.0]);
    let panel_137 = wall(137, [1.5, 3.0], [0.0, 2.0]);
    let panel_59 = wall(59, [2.5, 3.0], [0.5, 1.5]);
    assert_eq!(panel_137.normal, [1.0, 0.0, 0.0], "POLYZ stores the back");

    let input = [disc_out, disc_in, panel_137, panel_59];
    let processed = identify_coplanar_decals(&input, 1e-4, 1e-4);

    for (before, after) in input.iter().zip(&processed) {
        assert_eq!(after.normal, before.normal, "shading normal is kept");
    }
    for disc in &processed[..2] {
        assert!(!disc.is_decal);
    }
    for (before, after) in input.iter().zip(&processed) {
        assert_eq!(after.vertices, before.vertices, "nothing moves");
    }
    assert!(processed[2].is_decal && processed[3].is_decal);
    let colours: Vec<u8> = processed.iter().map(|p| p.palette_index).collect();
    assert_eq!(
        colours,
        [7, 7, 137, 59],
        "137 before 59, as the stream paints them"
    );
}

/// `LOCATION`'s stadium `0x037C` in miniature: a field (`162`), a coplanar decal on it
/// (`169`), then a yard line on the decal. The line is a decal of it, after it in stream
/// order, so the decal pass draws it on top; a line above the plane, or one drawn before
/// the decal, is not (`[I5]`, #448).
#[test]
fn a_line_on_an_earlier_decal_is_a_decal() {
    let on = line([3.0, 0.0, 2.0], [3.0, 0.0, 4.0]);
    let above = line([3.0, 0.01, 2.0], [3.0, 0.01, 4.0]);
    let processed = identify_coplanar_decals(
        &[
            ground_square(0.0, 0.0, 10.0, 162),
            on.clone(),
            ground_square(1.0, 1.0, 6.0, 169),
            on.clone(),
            above,
        ],
        1e-4,
        1e-4,
    );
    let decals: Vec<bool> = processed.iter().map(|p| p.is_decal).collect();
    assert_eq!(decals, [false, false, true, true, false]);
    assert_eq!(processed[3].vertices, on.vertices);
    assert_ne!(processed[3].flags & DECAL_FLAG_BIT, 0);
}

/// A filled facet in the plane `z = 2`, facing +Z (clockwise seen from +Z), spanning `x` and
/// `y` from `lo` to `hi`.
fn wall_facet(lo: [f32; 2], hi: [f32; 2], palette_index: u8) -> RawPolygon {
    RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![
            [lo[0], hi[1], 2.0],
            [hi[0], hi[1], 2.0],
            [hi[0], lo[1], 2.0],
            [lo[0], lo[1], 2.0],
        ],
        palette_index,
        normal: [0.0, 0.0, 1.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    }
}

/// A decal overlapping its wall puts both in a decal tie; one that only touches its wall
/// along an edge is still a decal but ties neither, and a facet off the plane is in none.
#[test]
fn a_decal_and_the_wall_it_overlaps_are_in_a_decal_tie() {
    use crate::sod::decal::{decal_ties, identify_coplanar_decals};
    let wall = wall_facet([-5.0, -5.0], [5.0, 5.0], 10);
    let floor = RawPolygon {
        vertices: vec![
            [-5.0, -5.0, -5.0],
            [5.0, -5.0, -5.0],
            [5.0, -5.0, 5.0],
            [-5.0, -5.0, 5.0],
        ],
        normal: [0.0, 1.0, 0.0],
        ..wall_facet([0.0, 0.0], [0.0, 0.0], 30)
    };
    let stripe = wall_facet([-1.0, -1.0], [1.0, 1.0], 20);
    let above = wall_facet([-1.0, 5.0], [1.0, 7.0], 20);

    let tied = identify_coplanar_decals(&[floor.clone(), wall.clone(), stripe], 1e-4, 1e-4);
    assert!(tied[2].is_decal);
    assert_eq!(decal_ties(&tied, 1e-4, 1e-4), [false, true, true]);

    let touching = identify_coplanar_decals(&[floor, wall, above], 1e-4, 1e-4);
    assert!(
        touching[2].is_decal,
        "a decal touching its wall is still a decal"
    );
    assert_eq!(decal_ties(&touching, 1e-4, 1e-4), [false, false, false]);
}

/// Spheres are never decals nor the facets decals lie on: two at one place, or one over a
/// facet through its centre, stay base geometry.
#[test]
fn spheres_are_never_decals() {
    let ball = |x: f32| {
        crate::sod::vm::sphere_polygon([x, 0.0, 0.0], 1.0, 0.0, 1.0, 7, VisibilityCondition::Always)
    };
    let floor = RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![
            [-2.0, 0.0, -2.0],
            [2.0, 0.0, -2.0],
            [2.0, 0.0, 2.0],
            [-2.0, 0.0, 2.0],
        ],
        palette_index: 3,
        normal: [0.0, 1.0, 0.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };
    let polygons = [ball(0.0), ball(0.0), floor, ball(0.5)];
    let out = identify_coplanar_decals(&polygons, 0.01, 0.01);
    assert!(out.iter().all(|p| !p.is_decal), "{out:?}");
}

/// The pairwise `[I5]` test as the decal pass ran it before the plane index: the oracle the
/// indexed pass must reproduce.
fn reference_is_coplanar(
    poly_a: &RawPolygon,
    poly_b: &RawPolygon,
    normal_tol: f32,
    plane_tol: f32,
) -> bool {
    use crate::sod::decal::front_normal;
    let (Some(a0), Some(b0)) = (poly_a.vertices.first(), poly_b.vertices.first()) else {
        return false;
    };
    let (n_a, n_b) = (front_normal(poly_a), front_normal(poly_b));
    let dot_n = n_a[0] * n_b[0] + n_a[1] * n_b[1] + n_a[2] * n_b[2];
    if dot_n < 1.0 - normal_tol {
        return false;
    }
    let d_a = n_a[0] * a0[0] + n_a[1] * a0[1] + n_a[2] * a0[2];
    let d_b = n_b[0] * b0[0] + n_b[1] * b0[1] + n_b[2] * b0[2];
    if (d_a - d_b).abs() > plane_tol {
        return false;
    }
    let (min_a, max_a) = polygon_bounds(poly_a);
    let (min_b, max_b) = polygon_bounds(poly_b);
    bounds_overlap(&min_a, &max_a, &min_b, &max_b, plane_tol)
}

/// [`crate::sod::decal::identify_coplanar_decals`] as the all-pairs scan first ran it.
fn reference_identify(polygons: &[RawPolygon], normal_tol: f32, plane_tol: f32) -> Vec<RawPolygon> {
    use crate::sod::decal::{line_lies_on_facet, mark_decal};
    let mut out: Vec<RawPolygon> = Vec::with_capacity(polygons.len());
    for curr in polygons {
        let is_decal = if curr.flags & crate::contracts::shape::VERTEX_FLAG_LINE != 0 {
            out.iter()
                .any(|prev| prev.is_decal && line_lies_on_facet(curr, prev, plane_tol))
        } else {
            out.iter()
                .any(|prev| reference_is_coplanar(curr, prev, normal_tol, plane_tol))
        };
        out.push(if is_decal {
            mark_decal(curr)
        } else {
            curr.clone()
        });
    }
    out
}

/// [`crate::sod::decal::decal_ties`] as the all-pairs scan first ran it.
fn reference_ties(polygons: &[RawPolygon], normal_tol: f32, plane_tol: f32) -> Vec<bool> {
    use crate::sod::decal::overlaps_in_plane;
    let filled = |p: &RawPolygon| p.flags & crate::contracts::shape::VERTEX_FLAG_LINE == 0;
    let mut ties = vec![false; polygons.len()];
    for (at, decal) in polygons.iter().enumerate() {
        if !decal.is_decal || !filled(decal) {
            continue;
        }
        let mut tied = false;
        for (base, tie) in polygons.iter().zip(ties.iter_mut()).take(at) {
            if filled(base)
                && reference_is_coplanar(decal, base, normal_tol, plane_tol)
                && overlaps_in_plane(decal, base, plane_tol)
            {
                *tie = true;
                tied = true;
            }
        }
        if let Some(tie) = ties.get_mut(at) {
            *tie |= tied;
        }
    }
    ties
}

/// A fixed-seed generator for the synthetic streams of the identity test.
struct Lcg(u64);

impl Lcg {
    fn next_unit(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::arithmetic_side_effects,
        reason = "next_unit is in [0, 1), so the scaled index is a non-negative value below len"
    )]
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        let len = xs.len();
        xs[(self.next_unit() * len as f32) as usize % len]
    }
}

/// A random triangle, quad or line on one of a few planes, at offsets straddling the 1e-4
/// tolerance, wound either way, so a stream holds coplanar, opposing and parallel pairs. Some
/// are the shapes the index treats apart: a sphere or block (zero normal), a polygon of zero or
/// one vertex, and a polygon with a non-finite coordinate.
fn synthetic_polygon(rng: &mut Lcg) -> RawPolygon {
    const PLANES: [([f32; 3], [f32; 3], [f32; 3]); 4] = [
        ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.6, 0.8], [1.0, 0.0, 0.0], [0.0, 0.8, -0.6]),
    ];
    const OFFSETS: [f32; 6] = [0.0, 1.0, 1.00005, 1.0003, -2.0, 0.99995];
    let (n, u, v) = rng.pick(&PLANES);
    let d = rng.pick(&OFFSETS);
    let at =
        |a: f32, b: f32| -> [f32; 3] { std::array::from_fn(|i| n[i] * d + a * u[i] + b * v[i]) };
    let poly = |vertices: Vec<[f32; 3]>, flags: u8| RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices,
        palette_index: 0,
        normal: n,
        flags,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };
    let kind = rng.next_unit();
    if kind < 0.04 {
        let centre = at(
            rng.pick(&[-1.0f32, 0.0, 2.0]),
            rng.pick(&[-1.0f32, 0.0, 2.0]),
        );
        return if rng.next_unit() < 0.5 {
            crate::sod::vm::sphere_polygon(centre, 1.0, 0.0, 1.0, 7, VisibilityCondition::Always)
        } else {
            crate::sod::vm::block_polygon(centre, 1.0, 0.0, 1.0, 7, VisibilityCondition::Always)
        };
    }
    if kind < 0.06 {
        let vertices = if rng.next_unit() < 0.5 {
            Vec::new()
        } else {
            vec![at(0.0, 0.0)]
        };
        return poly(vertices, 0);
    }
    if kind < 0.08 {
        let bad = rng.pick(&[f32::NAN, f32::INFINITY, f32::NEG_INFINITY]);
        let mut c = [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)];
        c[rng.pick(&[0usize, 1, 2, 3])][rng.pick(&[0usize, 1, 2])] = bad;
        return poly(c.to_vec(), 0);
    }
    let (vertices, flags) = if kind < 0.18 {
        let a = rng.pick(&[-3.0f32, -1.0, 0.0, 2.0]);
        let b = rng.pick(&[-3.0f32, -1.0, 0.0, 2.0]);
        (
            vec![at(a, b), at(a + 1.0, b + 1.0)],
            crate::contracts::shape::VERTEX_FLAG_LINE,
        )
    } else {
        let a0 = rng.pick(&[-3.0f32, -2.0, 0.0]);
        let b0 = rng.pick(&[-3.0f32, -2.0, 0.0]);
        let a1 = a0 + rng.pick(&[1.0f32, 2.0, 3.0]);
        let b1 = b0 + rng.pick(&[1.0f32, 2.0, 3.0]);
        let mut corners = vec![at(a0, b0), at(a1, b0), at(a1, b1), at(a0, b1)];
        if rng.next_unit() < 0.3 {
            corners.pop();
        }
        if rng.next_unit() < 0.5 {
            corners.reverse();
        }
        (corners, 0)
    };
    poly(vertices, flags)
}

/// The plane-indexed decal pass returns the same decal flags and ties as the all-pairs
/// reference on synthetic streams (`[I5]`: output unchanged, not just the tests' cases).
#[test]
fn indexed_decal_pass_matches_the_all_pairs_reference() {
    use crate::sod::decal::{decal_ties, identify_coplanar_decals};
    let (mut decals, mut ties) = (0usize, 0usize);
    for seed in 1..=300u64 {
        let mut rng = Lcg(seed);
        let stream: Vec<RawPolygon> = std::iter::repeat_with(|| synthetic_polygon(&mut rng))
            .take(60)
            .collect();
        for (normal_tol, plane_tol) in REFERENCE_TOLERANCES {
            let indexed = identify_coplanar_decals(&stream, normal_tol, plane_tol);
            let reference = reference_identify(&stream, normal_tol, plane_tol);
            let flags =
                |ps: &[RawPolygon]| ps.iter().map(|p| (p.is_decal, p.flags)).collect::<Vec<_>>();
            assert_eq!(
                flags(&indexed),
                flags(&reference),
                "seed {seed} tol {normal_tol}/{plane_tol}"
            );
            let indexed_ties = decal_ties(&indexed, normal_tol, plane_tol);
            assert_eq!(
                indexed_ties,
                reference_ties(&reference, normal_tol, plane_tol),
                "seed {seed} tol {normal_tol}/{plane_tol}"
            );
            decals += indexed.iter().filter(|p| p.is_decal).count();
            ties += indexed_ties.iter().filter(|&&t| t).count();
        }
    }
    assert!(
        decals > 1000 && ties > 100,
        "the streams exercise decals ({decals}) and ties ({ties})"
    );
}

/// Blocks are never decals nor the facets decals lie on, though their polygon is not flagged
/// `sphere`: its corners carry the sphere flag bits, so [`front_normal`] yields no side.
#[test]
fn blocks_are_never_decals() {
    let block = |x: f32| {
        crate::sod::vm::block_polygon([x, 0.0, 0.0], 1.0, 0.0, 1.0, 7, VisibilityCondition::Always)
    };
    let floor = RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![
            [-2.0, 0.0, -2.0],
            [2.0, 0.0, -2.0],
            [2.0, 0.0, 2.0],
            [-2.0, 0.0, 2.0],
        ],
        palette_index: 3,
        normal: [0.0, 1.0, 0.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };
    assert_eq!(front_normal(&block(0.0)), [0.0; 3]);
    let polygons = [block(0.0), block(0.0), floor, block(0.5)];
    let out = identify_coplanar_decals(&polygons, 0.01, 0.01);
    assert!(out.iter().all(|p| !p.is_decal), "{out:?}");
}

/// The tolerance pairs the index-against-reference tests run: the defaults, a loose and a zero
/// pair, and a normal tolerance of 1 or more, which admits a zero normal against any facet.
/// A NaN normal tolerance passes every pair's normal test.
const REFERENCE_TOLERANCES: [(f32, f32); 6] = [
    (1e-4, 1e-4),
    (1e-3, 2e-4),
    (0.0, 0.0),
    (1.0, 1e-4),
    (1.5, 0.5),
    (f32::NAN, 1e-4),
];

/// A quad on the plane `y`, wound like the floor quads of this file, with corner `(x0, z0)`
/// and side `s`; `reversed` winds it the other way.
fn plane_quad(y: f32, x0: f32, z0: f32, s: f32, reversed: bool) -> RawPolygon {
    let mut vertices = vec![
        [x0, y, z0],
        [x0 + s, y, z0],
        [x0 + s, y, z0 + s],
        [x0, y, z0 + s],
    ];
    if reversed {
        vertices.reverse();
    }
    RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices,
        palette_index: 3,
        normal: [0.0, 1.0, 0.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    }
}

/// Asserts the indexed pass and its ties equal the all-pairs reference on `stream` for each
/// tolerance pair, and returns the decal count summed over the pairs.
fn assert_matches_reference(stream: &[RawPolygon], label: &str) -> usize {
    use crate::sod::decal::{decal_ties, identify_coplanar_decals};
    let mut decals: usize = 0;
    for (normal_tol, plane_tol) in REFERENCE_TOLERANCES {
        let indexed = identify_coplanar_decals(stream, normal_tol, plane_tol);
        let reference = reference_identify(stream, normal_tol, plane_tol);
        let flags =
            |ps: &[RawPolygon]| ps.iter().map(|p| (p.is_decal, p.flags)).collect::<Vec<_>>();
        assert_eq!(
            flags(&indexed),
            flags(&reference),
            "{label} tol {normal_tol}/{plane_tol}"
        );
        assert_eq!(
            decal_ties(&indexed, normal_tol, plane_tol),
            reference_ties(&reference, normal_tol, plane_tol),
            "{label} ties tol {normal_tol}/{plane_tol}"
        );
        decals = decals.saturating_add(indexed.iter().filter(|p| p.is_decal).count());
    }
    decals
}

/// Several hundred facets on one plane, half spread over a wide area and half clustered in a
/// small one, with offsets straddling the tolerance and some lines: the dense single-plane
/// case that a plane bucket grows large in.
#[test]
fn a_dense_single_plane_stream_matches_the_reference() {
    let mut rng = Lcg(7);
    let mut stream = Vec::new();
    for i in 0..400 {
        let scale = if i % 2 == 0 { 200.0 } else { 3.0 };
        let x0 = rng.next_unit() * scale - scale / 2.0;
        let z0 = rng.next_unit() * scale - scale / 2.0;
        let s = 0.25 + rng.next_unit() * 2.0;
        let y = rng.pick(&[0.0f32, 0.00005, 0.0001, 0.00012]);
        if i % 10 == 9 {
            stream.push(line([x0, y, z0], [x0 + s, y, z0 + s]));
        } else {
            stream.push(plane_quad(y, x0, z0, s, rng.next_unit() < 0.5));
        }
    }
    let decals = assert_matches_reference(&stream, "dense plane");
    assert!(decals > 100, "the stream exercises decals ({decals})");
}

/// A facet spanning far more grid cells than a bucket covers, with decals scattered over it
/// and lines across it, matches the reference.
#[test]
fn a_facet_wider_than_the_grid_cells_matches_the_reference() {
    let mut rng = Lcg(11);
    let mut stream = vec![plane_quad(0.0, -100.0, -100.0, 200.0, false)];
    for _ in 0..120 {
        let x0 = rng.next_unit() * 200.0 - 100.0;
        let z0 = rng.next_unit() * 200.0 - 100.0;
        let s = 0.5 + rng.next_unit() * 3.0;
        let y = rng.pick(&[0.0f32, 0.5, 0.00005]);
        stream.push(plane_quad(y, x0, z0, s, rng.next_unit() < 0.5));
    }
    stream.push(line([-100.0, 0.0, 0.0], [100.0, 0.0, 0.0]));
    stream.push(line([-100.0, 0.0, 5.0], [-99.0, 0.0, 5.0]));
    let decals = assert_matches_reference(&stream, "wide facet");
    assert!(decals > 50, "the stream exercises decals ({decals})");
}

/// A polygon with a NaN or infinite coordinate is tested as the all-pairs scan tests it, both
/// as a facet and as a query, against finite and non-finite partners.
#[test]
fn non_finite_vertices_match_the_reference() {
    let mut nan_corner = plane_quad(0.0, -1.0, -1.0, 1.0, false);
    nan_corner.vertices[2][0] = f32::NAN;
    let mut inf_corner = plane_quad(0.0, 0.0, 0.0, 1.0, true);
    inf_corner.vertices[0][1] = f32::INFINITY;
    let stream = [
        plane_quad(0.0, -2.0, -2.0, 4.0, false),
        nan_corner,
        inf_corner,
        plane_quad(0.0, -1.0, -1.0, 1.0, false),
        plane_quad(0.00005, -0.5, -0.5, 1.0, true),
        line([-2.0, 0.0, 0.0], [2.0, 0.0, 0.0]),
        line([f32::NAN, 0.0, 0.0], [1.0, 0.0, 1.0]),
    ];
    assert_matches_reference(&stream, "non-finite");
}

/// A line is a decal only when it lies on an earlier decal, in a stream of many decals: an
/// edge of a decal is one, a line beside or above the decals and a line on the base alone are
/// not.
#[test]
fn a_line_is_a_decal_only_when_it_lies_on_an_earlier_decal() {
    let mut stream = vec![plane_quad(0.0, -50.0, -50.0, 100.0, false)];
    let mut corners = Vec::new();
    for i in 0..300usize {
        let (x, z) = ((i % 20) as f32 * 2.0 - 20.0, (i / 20) as f32 * 2.0 - 20.0);
        stream.push(plane_quad(0.0, x, z, 0.5, false));
        corners.push((x, z));
    }
    let (x, z) = corners[137];
    let on_decal = stream.len();
    stream.push(line([x, 0.0, z], [x + 0.5, 0.0, z]));
    let above = stream.len();
    stream.push(line([x, 0.5, z], [x + 0.5, 0.5, z]));
    let beside = stream.len();
    stream.push(line([x + 1.0, 0.0, z + 0.25], [x + 1.0, 0.0, z + 0.4]));
    let on_base = stream.len();
    stream.push(line([45.0, 0.0, 0.0], [46.0, 0.0, 0.0]));
    let off_by_tol = stream.len();
    stream.push(line([x, 0.01, z], [x + 0.5, 0.01, z]));

    let out = identify_coplanar_decals(&stream, 1e-4, 1e-4);
    assert!(out[on_decal].is_decal, "a line on a decal edge");
    assert!(!out[above].is_decal, "a line above the decals");
    assert!(!out[beside].is_decal, "a line beside a decal");
    assert!(!out[on_base].is_decal, "a line on the base alone");
    assert!(
        !out[off_by_tol].is_decal,
        "a line off the decal plane by more than the tolerance"
    );
    assert_matches_reference(&stream, "line lookup");
}

/// A box with corners on a few scales, now and then degenerate, huge or non-finite, for the
/// bounds-index property test.
fn random_box(rng: &mut Lcg) -> ([f32; 3], [f32; 3]) {
    let (mut min, mut max) = ([0.0f32; 3], [0.0f32; 3]);
    for k in 0..3 {
        let centre = (rng.next_unit() - 0.5) * rng.pick(&[1.0f32, 10.0, 200.0]);
        let extent = rng.pick(&[0.0f32, 1e-5, 0.5, 4.0, 300.0]);
        min[k] = centre - extent * rng.next_unit();
        max[k] = min[k] + extent;
        if rng.next_unit() < 0.03 {
            min[k] = rng.pick(&[f32::NAN, f32::NEG_INFINITY]);
        }
    }
    (min, max)
}

/// Every member whose bounds meet a query box is among the candidates the bounds index returns
/// for it, past its grid threshold, with boxes of every scale and some non-finite.
#[test]
fn bounds_index_candidates_contain_every_overlapping_member() {
    let tol = 1e-4;
    for seed in 1..=40u64 {
        let mut rng = Lcg(seed);
        let mut index = BoundsIndex::new(tol);
        let mut members: Vec<([f32; 3], [f32; 3])> = Vec::new();
        let mut out = Vec::new();
        for at in 0..300usize {
            let (min, max) = random_box(&mut rng);
            index.insert(at, min, max);
            members.push((min, max));
            let (qmin, qmax) = random_box(&mut rng);
            index.candidates(&qmin, &qmax, &mut out);
            let mut sorted = out.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), out.len(), "seed {seed}: a candidate twice");
            for (member, (min, max)) in members.iter().enumerate() {
                if bounds_overlap(&qmin, &qmax, min, max, tol) {
                    assert!(
                        out.contains(&member),
                        "seed {seed}, after {at} inserts: member {member} meets the query but is not a candidate"
                    );
                }
            }
        }
    }
}

/// Hundreds of facets on a few nearby planes, each plane's facets spread over a wide area or
/// clustered in a small one, some slightly tilted, some pre-flagged as decals, so a plane cell
/// passes the bounds-grid threshold with members in many grid cells, in several, and wide.
#[test]
fn plane_cells_past_the_grid_threshold_match_the_reference() {
    for seed in 1..=12u64 {
        let mut rng = Lcg(seed);
        let mut stream = Vec::new();
        for i in 0..500usize {
            let scale = rng.pick(&[400.0f32, 40.0, 2.0]);
            let x0 = rng.next_unit() * scale - scale / 2.0;
            let z0 = rng.next_unit() * scale - scale / 2.0;
            let s = rng.pick(&[0.0f32, 1e-5, 0.3, 1.5, 6.0, 150.0]);
            let y = rng.pick(&[0.0f32, 0.00005, 0.0001, 0.00012, 0.0003, 2.0]);
            let mut poly = if i % 13 == 12 {
                line([x0, y, z0], [x0 + s, y, z0 + s / 2.0])
            } else {
                plane_quad(y, x0, z0, s, rng.next_unit() < 0.5)
            };
            if rng.next_unit() < 0.1 {
                // Tilt the last corners by about the tolerance.
                for v in poly.vertices.iter_mut().skip(2) {
                    v[1] += rng.pick(&[1e-5f32, 1e-4, 1e-3]);
                }
            }
            poly.is_decal = rng.next_unit() < 0.03;
            stream.push(poly);
        }
        let decals = assert_matches_reference(&stream, &format!("grid seed {seed}"));
        assert!(decals > 300, "the stream exercises decals ({decals})");
    }
}

/// A line on an input already flagged as a decal is a decal, as in the all-pairs scan, which
/// reads an earlier polygon's flag as output.
#[test]
fn a_line_on_a_pre_flagged_decal_is_a_decal() {
    let mut stream = vec![plane_quad(0.0, 0.0, 0.0, 1.0, false)];
    for i in 0..100u16 {
        stream.push(plane_quad(0.0, 10.0 + f32::from(i) * 2.0, 0.0, 1.0, false));
    }
    if let Some(base) = stream.first_mut() {
        base.is_decal = true;
    }
    stream.push(line([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]));
    let out = identify_coplanar_decals(&stream, 1e-4, 1e-4);
    assert!(
        out.last().is_some_and(|p| p.is_decal),
        "the line on the flagged quad"
    );
    assert_matches_reference(&stream, "pre-flagged");
}

/// A looping stream can stack thousands of overlapping coplanar polygons: both decal passes stop
/// at their comparison ceiling instead of comparing every pair.
#[test]
fn test_decal_passes_stop_at_the_comparison_ceiling() {
    const N: usize = 4000;
    let mut triangle = RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
        palette_index: 1,
        normal: [0.0, 1.0, 0.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    };

    let flagged = identify_coplanar_decals(&vec![triangle.clone(); N], 1e-4, 1e-4);
    assert!(flagged[1].is_decal);
    assert!(!flagged[N - 1].is_decal);

    triangle.is_decal = true;
    let ties = decal_ties(&vec![triangle; N], 1e-4, 1e-4);
    assert!(ties[0] && ties[1]);
    assert!(!ties[N - 1]);
}
