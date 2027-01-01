//! The modern look closes the gap a piece leaves where its side ends part-way along an edge
//! (#3893), for flat and Gouraud polygons alike (#3919).

use std::collections::HashMap;

use stunt_core::scene::FilmScene;
use stunt_core::sod::{
    AngleBank, DecodeMode, OP_COLOR, OP_GVPOLY, OP_GVPOLY16, OP_ID, OP_POLYZ, OP_RETURN,
    OP_VECTORS, ShadeLight, decode_sod_painted, decode_sod_sealed,
};
use stunt_render::Look;

use crate::common;
use crate::draw_order::{actor_at, film, shoot_in};

const HEAD: u16 = 12;
const HAIR: u16 = 1;
const SKIN: u16 = 14;

/// The edge the hair and the skin share, and the part of it the small piece's side covers.
const P: [i16; 2] = [-300, -200];
const Q: [i16; 2] = [300, 220];
const K: [i16; 2] = [-180, -116];
const M: [i16; 2] = [60, 52];

/// How the head fixture's polygons are shaded: flat `POLYZ`, or Gouraud as in `twars-tw1-2`
/// 10418's coplanar pieces.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shading {
    Flat,
    Gouraud,
}

/// Hair on one side of `P`-`Q`, skin on the other, and a hair piece over the skin along `K`-`M`,
/// each wound both ways so either side faces the eye.
fn head_stream(shading: Shading) -> Vec<u8> {
    let points = [P, Q, [-300, 220], [300, -200], K, M, [60, -116]];
    let mut words = vec![OP_ID, 10, 0, 0, 0, OP_VECTORS, 7, 0];
    #[expect(
        clippy::cast_sign_loss,
        reason = "a word holds the raw coordinate's bits"
    )]
    words.extend(points.iter().flat_map(|&[x, y]| [x as u16, y as u16, 0]));
    for (colour, opcode, [a, b, c]) in [
        (HAIR, OP_GVPOLY16, [0, 1, 2]),
        (SKIN, OP_GVPOLY, [1, 0, 3]),
        (HAIR, OP_GVPOLY16, [4, 5, 6]),
    ] {
        for [i, j, k] in [[a, b, c], [c, b, a]] {
            if shading == Shading::Flat {
                words.extend([OP_COLOR, colour, OP_POLYZ, 3, i * 12, j * 12, k * 12]);
            } else {
                words.extend([
                    opcode,
                    3,
                    i * 12,
                    j * 12,
                    k * 12,
                    (colour << 8) | 3,
                    0,
                    0,
                    0,
                ]);
            }
        }
    }
    words.push(OP_RETURN);
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// The skin pixels within a pixel of the side `K`-`M`, summed over views from several
/// distances, with the shape's seams closed or not; `None` without a GPU adapter.
fn skin_on_the_side(shading: Shading, sealed: bool) -> Option<usize> {
    let decode = if sealed {
        decode_sod_sealed
    } else {
        decode_sod_painted
    };
    let shape = decode(
        &head_stream(shading),
        "HEAD",
        None,
        DecodeMode::Strict,
        ShadeLight::default(),
        AngleBank::REST,
    )
    .expect("decode the head");
    let mut total = 0;
    for distance in [700.0, 730.0, 770.0, 820.0, 880.0, 950.0] {
        let scene = FilmScene::new(
            film([0.0, 0.0, distance], vec![actor_at(1, HEAD, [0.0; 3])]),
            HashMap::from([(HEAD, shape.clone())]),
            None,
        );
        let shot = shoot_in(&scene, Look::Modern)?;
        // A decoded shape's x and y are its stream's negated.
        let [k, m] = [K, M].map(|[x, y]| shot.screen([-f32::from(x), -f32::from(y), 0.0]));
        let (dx, dy) = (m.0 - k.0, m.1 - k.1);
        let length = dx.hypot(dy);
        assert!(length > 40.0, "the side is on the page: {k:?} to {m:?}");
        total += shot
            .covering(u8::try_from(SKIN).expect("a palette index"))
            .into_iter()
            .filter(|&(col, row)| {
                #[expect(clippy::cast_precision_loss, reason = "page coordinates are small")]
                let (x, y) = (col as f32 + 0.5 - k.0, row as f32 + 0.5 - k.1);
                let along = (x * dx + y * dy) / length;
                let off = (x * dy - y * dx).abs() / length;
                off < 1.0 && along > 3.0 && along < length - 3.0
            })
            .count();
    }
    Some(total)
}

fn check_no_skin(shading: Shading) {
    let (Some(open), Some(closed)) = (
        skin_on_the_side(shading, false),
        skin_on_the_side(shading, true),
    ) else {
        return;
    };
    assert!(open > 0, "the unsealed shape leaves no gap to close");
    assert_eq!(
        closed, 0,
        "skin shows through; unsealed it is {open} pixels"
    );
}

fn no_skin_shows() {
    check_no_skin(Shading::Flat);
}

#[test]
fn no_skin_shows_along_a_side_that_ends_part_way_along_an_edge() {
    common::gpu_test(no_skin_shows);
}

fn no_skin_shows_on_gouraud() {
    check_no_skin(Shading::Gouraud);
}

#[test]
fn no_skin_shows_along_a_gouraud_side_that_ends_part_way_along_an_edge() {
    common::gpu_test(no_skin_shows_on_gouraud);
}
