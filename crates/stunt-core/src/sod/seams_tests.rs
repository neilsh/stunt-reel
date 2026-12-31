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

#[test]
fn a_gouraud_neighbour_keeps_every_polygon_as_it_was() {
    let mut polygons = head();
    polygons[0].vertex_shade = vec![0; 3];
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
