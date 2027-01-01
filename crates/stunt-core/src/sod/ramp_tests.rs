//! Unit tests for [`crate::sod::ramp`].

use crate::contracts::shape::{VERTEX_FLAG_PRESHADED, VisibilityCondition};
use crate::sod::ramp::join_neighbours_ramps;
use crate::sod::vm::RawPolygon;

const RED: [u8; 2] = [16, 47];

fn face(vertices: &[[f32; 3]], palette_index: u8, ramp: Option<[u8; 2]>) -> RawPolygon {
    RawPolygon {
        vertices: vertices.to_vec(),
        palette_index,
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        ramp,
        flat: None,
        normal: [0.0, 0.0, 1.0],
        flags: ramp.map_or(0, |_| VERTEX_FLAG_PRESHADED),
        is_decal: false,
        visibility: VisibilityCondition::Always,
        sphere: false,
    }
}

/// A pre-shaded triangle in `ramp`, and a flat one of `colour` on the other side of its edge
/// from the origin to `(1, 0)`, in another plane so the two cannot weld.
fn neighbours(ramp: [u8; 2], colour: u8) -> Vec<RawPolygon> {
    let shaded = face(
        &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        ramp[0],
        Some(ramp),
    );
    let mut flat = face(
        &[[1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
        colour,
        None,
    );
    flat.normal = [0.0, 1.0, 0.0];
    vec![shaded, flat]
}

fn joined(mut polygons: Vec<RawPolygon>) -> Option<[u8; 2]> {
    join_neighbours_ramps(&mut polygons);
    let flat = &polygons[1];
    assert_eq!(flat.ramp.is_some(), flat.flags & VERTEX_FLAG_PRESHADED != 0);
    flat.ramp
}

#[test]
fn a_colour_in_its_neighbours_ramp_joins_it() {
    assert_eq!(joined(neighbours(RED, 20)), Some(RED));
}

#[test]
fn a_ramps_run_on_into_the_next_colour_is_not_joined() {
    // Entry 40 is on the ramp but grey, past the run the ramp starts in.
    assert_eq!(joined(neighbours(RED, 40)), None);
    assert_eq!(joined(neighbours(RED, 70)), None);
}

#[test]
fn one_shared_corner_is_no_edge() {
    let mut polygons = neighbours(RED, 20);
    polygons[1].vertices = vec![[0.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    assert_eq!(joined(polygons), None);
}

#[test]
fn a_repeated_corner_is_no_edge() {
    let mut polygons = neighbours(RED, 20);
    let corner = [0.0, 0.0, 0.0];
    polygons[0].vertices = vec![corner, corner, [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]];
    polygons[1].vertices = vec![corner, corner, [0.0, 0.0, 1.0]];
    assert_eq!(joined(polygons), None);
}

#[test]
fn the_shortest_ramp_on_the_edges_is_taken() {
    let mut polygons = neighbours(RED, 20);
    let mut other = polygons[0].clone();
    other.ramp = Some([16, 29]);
    polygons.push(other);
    assert_eq!(joined(polygons), Some([16, 29]));
}

#[test]
fn a_face_that_would_weld_to_a_flat_one_is_left_alone() {
    let mut polygons = neighbours(RED, 20);
    // Two more flat faces of the same colour in the flat one's plane, in a row from it: the far
    // one shares no corner with it.
    for corners in [
        [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 1.0]],
        [[1.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 2.0]],
    ] {
        let mut next = polygons[1].clone();
        next.vertices = corners.to_vec();
        polygons.push(next);
    }
    assert_eq!(joined(polygons), None);
}

#[test]
fn two_flat_faces_of_one_plane_join_together() {
    let mut polygons = neighbours(RED, 20);
    let mut other = polygons[0].clone();
    other.vertices = vec![[1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [2.0, 0.0, 0.0]];
    polygons.push(other);
    let mut next = polygons[1].clone();
    next.vertices = vec![[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 1.0]];
    polygons.push(next);
    join_neighbours_ramps(&mut polygons);
    assert_eq!([polygons[1].ramp, polygons[3].ramp], [Some(RED); 2]);
}
