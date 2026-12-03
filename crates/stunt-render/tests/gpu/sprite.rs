//! Pins the pixels an `OP_ANIMATE` sprite covers in the parity look: each pixel whose centre
//! falls on an opaque texel of the image stretched over the sprite's square, and no other.
//! `PLAYONE` blits the square from its corner and projects no vertex
//! (`research/playone-exe/sod-animate.md` § 3), so the polygon vertex snap must not move the
//! square's run quads.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{Shot, film, shoot};

use std::collections::HashMap;

use stunt_core::contracts::{ActorTransform, ShapeSprite, SodModelIr, VisibilityCondition};
use stunt_core::scene::FilmScene;
use stunt_core::sprite::SpriteImage;

const SHAPE_ID: u16 = 3;
const IMAGE_ID: u16 = 0x1F00;
/// Bank selector `0x10`, the film clock: the one frame is drawn at every phase.
const SELECTOR: u16 = 0x10;
/// A 4 by 2 image with a transparent texel and three indices, so a run boundary lies inside
/// the square on both axes.
const IMAGE: [u8; 8] = [5, 5, 6, 0, 6, 6, 6, 7];

/// A film of one actor at `position` whose shape draws only a sprite `size` metres across,
/// seen from 8 m up the Z axis.
fn sprite_scene(position: [f32; 3], size: f32) -> FilmScene {
    let mut shape = SodModelIr::new("SPRITE");
    shape.sprites.push(ShapeSprite {
        anchor: [0.0, 0.0, 0.0],
        size,
        selector: SELECTOR,
        frames: vec![IMAGE_ID],
        visibility: VisibilityCondition::Always,
    });
    let actor = ActorTransform {
        actor_id: 0,
        model_name: "SPRITE".to_string(),
        shape_id: SHAPE_ID,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters: position,
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let image = SpriteImage {
        width: 4,
        height: 2,
        pixels: IMAGE.to_vec(),
    };
    FilmScene::new(
        film([0.0, 0.0, 8.0], vec![actor]),
        HashMap::from([(SHAPE_ID, shape)]),
        None,
    )
    .with_images(HashMap::from([(IMAGE_ID, image)]))
}

/// A pixel (column, row), the index its coverage expects and the index drawn there.
type Miss = ((usize, usize), Option<u8>, Option<u8>);

/// Texels across and down [`IMAGE`].
const TEXELS: [f32; 2] = [4.0, 2.0];

/// The pixels, with the index expected and the one drawn, where `shot` differs from the
/// pixel-centre coverage of a sprite `size` metres across at `centre`, facing the eye on the Z
/// axis. A pixel whose centre lies within a thousandth of a pixel of a texel edge is skipped,
/// as float rounding decides it.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    reason = "test helper: a page is far smaller than 2^24 pixels, and a texel inside the image indexes it"
)]
fn off_coverage(shot: &Shot, centre: [f32; 3], size: f32) -> Vec<Miss> {
    let half = size / 2.0;
    let (left, top) = shot.screen([centre[0] - half, centre[1] + half, centre[2]]);
    let (right, bottom) = shot.screen([centre[0] + half, centre[1] - half, centre[2]]);
    let texel_px = [(right - left) / TEXELS[0], (bottom - top) / TEXELS[1]];
    let on_edge = |t: f32, axis: usize| (t - t.round()).abs() * texel_px[axis] < 1e-3;
    let mut wrong = Vec::new();
    for row in 0..shot.height {
        for col in 0..shot.width {
            let u = (col as f32 + 0.5 - left) / texel_px[0];
            let v = (row as f32 + 0.5 - top) / texel_px[1];
            if on_edge(u, 0) || on_edge(v, 1) {
                continue;
            }
            let inside = (0.0..TEXELS[0]).contains(&u) && (0.0..TEXELS[1]).contains(&v);
            let want = inside
                .then(|| IMAGE[v as usize * 4 + u as usize])
                .filter(|&index| index != 0);
            let got = shot.at((col, row));
            if got != want {
                wrong.push(((col, row), want, got));
            }
        }
    }
    wrong
}

#[test]
fn a_sprite_draws_exactly_the_pixels_its_square_covers() {
    common::gpu_test(|| {
        // Off the view centre, at sizes whose edges fall at several pixel fractions, so a
        // vertex snap toward the centre would move some edge inward by a pixel.
        for (position, size) in [
            ([-1.3, 0.7, 0.0], 2.37),
            ([1.11, -0.43, 0.0], 3.05),
            ([0.2, 0.9, 0.0], 1.618),
        ] {
            let Some(shot) = shoot(&sprite_scene(position, size)) else {
                return;
            };
            let wrong = off_coverage(&shot, position, size);
            assert!(
                wrong.is_empty(),
                "sprite at {position:?}, {size} m: {} pixels off its coverage, first {:?}",
                wrong.len(),
                wrong.first()
            );
        }
    });
}
