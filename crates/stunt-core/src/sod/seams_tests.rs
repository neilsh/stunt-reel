//! Unit tests for the SOD `seams` stage.

use crate::contracts::shape::{NO_CORNER, VisibilityCondition};
use crate::sod::seams::close_seams;
use crate::sod::vm::RawPolygon;

fn polygon(vertices: &[[f32; 3]]) -> RawPolygon {
    RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vertices.to_vec(),
        palette_index: 1,
        normal: [0.0, 0.0, 1.0],
        flags: 0,
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    }
}

const P: [f32; 3] = [0.0, 0.0, 0.0];
const Q: [f32; 3] = [10.0, 10.0, 0.0];
/// A point of the edge `P`→`Q`.
const M: [f32; 3] = [6.0, 6.0, 0.0];

/// Hair above the edge `P`-`Q`, skin below it, and a later piece over the skin whose side
/// runs along the edge from `P` to `M`.
fn head() -> Vec<RawPolygon> {
    vec![
        polygon(&[P, Q, [0.0, 10.0, 0.0]]),
        polygon(&[Q, P, [10.0, 0.0, 0.0]]),
        polygon(&[P, M, [6.0, 2.0, 0.0]]),
    ]
}

fn sealed(mut polygons: Vec<RawPolygon>) -> Vec<RawPolygon> {
    close_seams(&mut polygons);
    polygons
}

/// Whether no triangle of `p`'s fan is empty.
fn fans_whole(p: &RawPolygon) -> bool {
    let Some((&a, rest)) = p.vertices.split_first() else {
        return false;
    };
    rest.iter().zip(rest.iter().skip(1)).all(|(&b, &c)| {
        let [b, c] = [b, c].map(|v| [v[0] - a[0], v[1] - a[1], v[2] - a[2]]);
        let cross = [
            b[1] * c[2] - b[2] * c[1],
            b[2] * c[0] - b[0] * c[2],
            b[0] * c[1] - b[1] * c[0],
        ];
        cross.iter().any(|v| v.abs() > 1e-3)
    })
}

#[test]
fn a_corner_on_a_side_is_added_to_both_polygons_sharing_it() {
    let out = sealed(head());
    for p in &out[..2] {
        assert_eq!(p.vertices.len(), 4, "{:?}", p.vertices);
        assert!(p.vertices.contains(&M));
        assert!(fans_whole(p), "{:?}", p.vertices);
    }
    assert_eq!(out[2], head()[2]);
}

/// Whether every triangle of `p`'s fan turns the same way round +z.
fn fans_one_way(p: &RawPolygon) -> bool {
    let Some((&a, rest)) = p.vertices.split_first() else {
        return false;
    };
    let turns: Vec<f32> = rest
        .iter()
        .zip(rest.iter().skip(1))
        .map(|(&b, &c)| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]))
        .collect();
    turns.iter().all(|&t| t > 1e-3) || turns.iter().all(|&t| t < -1e-3)
}

/// The hair with a corner of its own part-way along its left side.
#[test]
fn a_polygon_with_a_corner_part_way_along_a_side_keeps_it_drawn() {
    let mut polygons = head();
    polygons[0] = polygon(&[P, Q, [0.0, 10.0, 0.0], [0.0, 5.0, 0.0]]);
    let out = sealed(polygons);
    assert!(out[0].vertices.contains(&M));
    assert!(fans_one_way(&out[0]), "{:?}", out[0].vertices);
}

/// A notched outline is fanned only from a corner that sees all of it.
#[test]
fn a_concave_polygon_fans_inside_its_outline() {
    let mut polygons = head();
    polygons[0] = polygon(&[P, Q, [8.0, 14.0, 0.0], [4.0, 8.0, 0.0], [0.0, 14.0, 0.0]]);
    let out = sealed(polygons);
    if out[0].vertices.contains(&M) {
        assert!(fans_one_way(&out[0]), "{:?}", out[0].vertices);
    } else {
        assert_eq!(out[1], head()[1], "the shared edge is left alone in both");
    }
}

#[test]
fn a_neighbour_in_another_plane_gains_the_corner_too() {
    let mut polygons = head();
    polygons[0] = polygon(&[P, Q, [0.0, 0.0, 10.0]]);
    let out = sealed(polygons);
    assert!(out[0].vertices.contains(&M) && out[1].vertices.contains(&M));
}

/// The corner index in `p` whose position is `v`.
fn at(p: &RawPolygon, v: [f32; 3]) -> usize {
    p.vertices
        .iter()
        .position(|&w| w.map(f32::to_bits) == v.map(f32::to_bits))
        .unwrap_or_else(|| panic!("{v:?} is not a corner of {:?}", p.vertices))
}

/// Whether `a` and `b` are equal within `1e-5` in each component.
fn close(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(&x, y)| (x - y).abs() < 1e-5)
}

/// A Gouraud quad whose bottom edge `A`-`B` gains a T-junction corner `M` from a later piece.
fn gouraud_quad() -> (Vec<RawPolygon>, [f32; 3]) {
    let (a, b, m) = ([0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [5.0, 0.0, 0.0]);
    let mut polygons = vec![
        polygon(&[a, b, [10.0, 5.0, 0.0], [0.0, 5.0, 0.0]]),
        polygon(&[a, m, [5.0, 2.0, 0.0]]),
    ];
    polygons[0].vertex_shade = vec![0x1000, 0x1200, 0x1400, 0x1600];
    polygons[0].vertex_normal = vec![
        [0.0, 0.0, 1.0],
        [0.6, 0.0, 0.8],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0],
    ];
    (polygons, m)
}

#[test]
fn a_gouraud_quad_split_by_a_t_junction_interpolates_its_shade_and_normal() {
    let (polygons, m) = gouraud_quad();
    let out = sealed(polygons);
    let quad = &out[0];
    let (a, b, c, d) = (
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [10.0, 5.0, 0.0],
        [0.0, 5.0, 0.0],
    );
    // The fan moves from `A` to `C`, keeping the original diagonal `A`-`C`: its triangles
    // `(C, D, A)`, `(C, A, M)`, `(C, M, B)` refine the original `(A, B, C)` and `(A, C, D)`.
    assert_eq!(
        quad.vertices,
        vec![c, d, a, m, b],
        "the original diagonal's other end fans it"
    );
    assert_eq!(
        quad.vertex_shade,
        vec![0x1400, 0x1600, 0x1000, 0x1100, 0x1200]
    );
    assert!(fans_one_way(quad), "{:?}", quad.vertices);
    let m_at = at(quad, m);
    assert_eq!(quad.vertex_shade[m_at], 0x1100);
    // The midpoint of the two edge normals, normalized.
    let normal = quad.vertex_normal[m_at];
    assert!(
        close(normal, [0.316_227_76, 0.0, 0.948_683_3]),
        "{normal:?}"
    );
    assert!((normal.iter().map(|c| c * c).sum::<f32>().sqrt() - 1.0).abs() < 1e-5);
    // The quad's own corners keep their shades and normals.
    for (v, shade, normal) in [
        ([0.0, 0.0, 0.0], 0x1000, [0.0, 0.0, 1.0]),
        ([10.0, 0.0, 0.0], 0x1200, [0.6, 0.0, 0.8]),
        ([10.0, 5.0, 0.0], 0x1400, [0.0, 0.0, 1.0]),
        ([0.0, 5.0, 0.0], 0x1600, [0.0, 1.0, 0.0]),
    ] {
        let i = at(quad, v);
        assert_eq!(quad.vertex_shade[i], shade, "{v:?}");
        assert!(close(quad.vertex_normal[i], normal), "{v:?}");
    }
}

/// A smooth-shaded face with more than four corners keeps its first corner as fan root, so its
/// diagonals do not change, and each of its corners keeps its shade and normal.
#[test]
fn a_gouraud_face_keeps_its_fan_root_and_each_corners_shade_and_normal() {
    let a = [0.0, 0.0, 0.0];
    let b = [10.0, 0.0, 0.0];
    let m = [5.0, 0.0, 0.0];
    let corners = [
        (a, 0x1300, [0.0, 0.0, 1.0]),
        (b, 0x1700, [1.0, 0.0, 0.0]),
        ([6.0, 4.0, 0.0], 0x1B00, [0.0, 1.0, 0.0]),
        ([2.0, 2.0, 0.0], 0x1F00, [0.0, 0.0, -1.0]),
        ([0.0, 2.0, 0.0], 0x2300, [-1.0, 0.0, 0.0]),
    ];
    let mut face = polygon(&corners.map(|(v, _, _)| v));
    face.vertex_shade = corners.iter().map(|&(_, shade, _)| shade).collect();
    face.vertex_normal = corners.iter().map(|&(_, _, normal)| normal).collect();
    let polygons = vec![face, polygon(&[a, m, [4.0, -2.0, 0.0]])];
    let out = sealed(polygons);
    let face = &out[0];
    assert_eq!(face.vertices.len(), 6, "{:?}", face.vertices);
    assert!(fans_unturned(face), "{:?}", face.vertices);
    assert_eq!(face.vertices[0], a, "the fan keeps its original root");
    for (v, shade, normal) in corners {
        let i = at(face, v);
        assert_eq!(face.vertex_shade[i], shade, "{v:?}");
        assert!(close(face.vertex_normal[i], normal), "{v:?}");
    }
    let m_at = at(face, m);
    assert_eq!(face.vertex_shade[m_at], 0x1500);
    assert!(close(
        face.vertex_normal[m_at],
        [
            std::f32::consts::FRAC_1_SQRT_2,
            0.0,
            std::f32::consts::FRAC_1_SQRT_2
        ]
    ));
}

#[test]
fn a_gouraud_corner_is_interpolated_along_each_sharing_polygons_own_edge() {
    let mut polygons = head();
    polygons[0].vertex_shade = vec![0x1000, 0x2000, 0x3000];
    // The skin's edge runs `Q`->`P`, against the hair's `P`->`Q`.
    polygons[1].vertex_shade = vec![0x3000, 0x4000, 0x5000];
    let out = sealed(polygons);
    let hair = &out[0];
    let skin = &out[1];
    assert_eq!(hair.vertex_shade[at(hair, M)], 0x199A);
    assert_eq!(skin.vertex_shade[at(skin, M)], 0x3666);
}

#[test]
fn a_zero_gouraud_normal_stays_zero_when_split() {
    let (mut polygons, m) = gouraud_quad();
    polygons[0].vertex_normal = vec![[0.0; 3]; 4];
    let out = sealed(polygons);
    let quad = &out[0];
    assert_eq!(quad.vertex_normal[at(quad, m)], [0.0; 3]);
}

/// A quad with a corner added on each of two opposite edges has no corner off both subdivided
/// sides, so its fan has empty triangles along one side but none turned over.
#[test]
fn a_quad_with_corners_on_opposite_edges_is_fanned_without_turning() {
    let (m1, m2, n1, n2) = (
        [2.0, 0.0, 0.0],
        [6.0, 0.0, 0.0],
        [6.0, 10.0, 0.0],
        [2.0, 10.0, 0.0],
    );
    let mut polygons = vec![
        polygon(&[
            [0.0, 0.0, 0.0],
            [8.0, 0.0, 0.0],
            [8.0, 10.0, 0.0],
            [0.0, 10.0, 0.0],
        ]),
        polygon(&[[0.0, 0.0, 0.0], m1, [2.0, 2.0, 0.0]]),
        polygon(&[m1, m2, [4.0, 2.0, 0.0]]),
        polygon(&[[8.0, 10.0, 0.0], n1, [7.0, 8.0, 0.0]]),
        polygon(&[n1, n2, [4.0, 8.0, 0.0]]),
    ];
    polygons[0].vertex_shade = vec![0x1000, 0x1400, 0x1400, 0x1000];
    polygons[0].vertex_normal = vec![[0.0, 0.0, 1.0]; 4];
    let out = sealed(polygons);
    let quad = &out[0];
    assert_eq!(quad.vertices.len(), 8, "{:?}", quad.vertices);
    assert_eq!(at(quad, m1), 1);
    assert!(quad.vertices.contains(&m2));
    assert!(quad.vertices.contains(&n1) && quad.vertices.contains(&n2));
    assert_eq!(quad.vertex_shade[at(quad, m1)], 0x1100);
    assert!(fans_unturned(quad), "{:?}", quad.vertices);
}

/// Whether no triangle of `p`'s fan is turned over, and at least one has area.
fn fans_unturned(p: &RawPolygon) -> bool {
    let Some((&a, rest)) = p.vertices.split_first() else {
        return false;
    };
    let turns: Vec<f32> = rest
        .iter()
        .zip(rest.iter().skip(1))
        .map(|(&b, &c)| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]))
        .collect();
    let scale = turns.iter().fold(0.0f32, |m, t| m.max(t.abs()));
    scale > 1e-3 && turns.iter().all(|&t| t >= -1e-3 * scale)
}

#[test]
fn an_unfannable_concave_gouraud_polygon_keeps_every_polygon_as_it_was() {
    let mut polygons = vec![
        polygon(&[
            [2.0, 2.0, 0.0],
            [0.0, 0.0, 0.0],
            [4.0, 2.0, 0.0],
            [10.0, 4.0, 0.0],
            [12.0, 4.0, 0.0],
            [2.0, 12.0, 0.0],
        ]),
        polygon(&[[4.0, 2.0, 0.0], [7.0, 3.0, 0.0], [7.0, 5.0, 0.0]]),
    ];
    polygons[0].vertex_shade = vec![0x1000, 0x1200, 0x1400, 0x1600, 0x1800, 0x1A00];
    polygons[0].vertex_normal = vec![[0.0, 0.0, 1.0]; 6];
    assert_eq!(sealed(polygons.clone()), polygons);
}

#[test]
fn a_piece_off_the_plane_painted_earlier_or_touching_once_adds_nothing() {
    let mut off = head();
    off[2] = polygon(&[P, M, [6.0, 2.0, 1.0]]);
    let mut earlier = head();
    earlier.rotate_right(1);
    let mut once = head();
    once[2] = polygon(&[M, [6.0, 2.0, 0.0], [7.0, 2.0, 0.0]]);
    for polygons in [off, earlier, once] {
        assert_eq!(sealed(polygons.clone()), polygons);
    }
}

#[test]
fn a_taped_corner_keeps_its_place_and_bias() {
    let mut polygons = head();
    polygons[0].tape_corners = vec![10, 11, 12];
    polygons[2].tape_corners = vec![20, 21, 22];
    polygons[2].floor_bias = vec![1.0, 2.0, 3.0];
    polygons[1].floor_bias = vec![4.0, 5.0, 6.0];
    let out = sealed(polygons);
    let at = |p: &RawPolygon, v: [f32; 3]| {
        p.vertices
            .iter()
            .position(|&w| w.map(f32::to_bits) == v.map(f32::to_bits))
            .unwrap()
    };
    assert_eq!(out[0].tape_corners[at(&out[0], M)], 21);
    assert_eq!(out[0].tape_corners[at(&out[0], Q)], 11);
    assert_eq!(out[1].floor_bias[at(&out[1], M)], 2.0);
    assert_eq!(out[1].floor_bias[at(&out[1], Q)], 4.0);
    let mut untaped = head();
    untaped[0].tape_corners = vec![10, 11, 12];
    let out = sealed(untaped);
    assert_eq!(out[0].tape_corners[at(&out[0], M)], NO_CORNER);
}
