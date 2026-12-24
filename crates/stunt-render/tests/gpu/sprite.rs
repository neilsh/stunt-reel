//! Pins an `OP_ANIMATE` sprite's width and sampling in the parity look against `PLAYONE`'s blit:
//! as many columns as the floor of the projected size, column `j` and row `i` of the drawn box
//! showing texel `trunc(j × width / side)` and `trunc(i × height / rows)`
//! (`research/playone-exe/sod-animate.md` § 3). The corner comes from the box drawn, so its
//! placement is not checked here. The blit projects no vertex, so the polygon vertex snap must
//! not move the square's run quads.
//! Also pins that a sprite whose centre the game's clip flag rejects is not drawn (§ 1).
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::draw_order::{Shot, film_with_sky, shoot, shoot_in};

use std::collections::HashMap;

use stunt_core::contracts::{
    ActorTransform, PaletteControls, ShapeSprite, SodModelIr, VisibilityCondition,
};
use stunt_core::scene::FilmScene;
use stunt_core::sprite::SpriteImage;
use stunt_render::Look;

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
    sprite_scene_of(
        position,
        size,
        Some(SpriteImage {
            width: 4,
            height: 2,
            pixels: IMAGE.to_vec(),
        }),
    )
}

/// [`sprite_scene`] with `image` as the sprite's one cel; with `None` the scene holds no image,
/// so the sprite is not drawn.
pub(crate) fn sprite_scene_of(
    position: [f32; 3],
    size: f32,
    image: Option<SpriteImage>,
) -> FilmScene {
    sprite_scene_among(
        position,
        size,
        image,
        Vec::new(),
        PaletteControls::default().sky,
    )
}

/// [`sprite_scene_of`] beside `others`, each a shape id, its shape and the position of an actor
/// drawing it, under the sun of variable 13 `sky`.
pub(crate) fn sprite_scene_among(
    position: [f32; 3],
    size: f32,
    image: Option<SpriteImage>,
    others: Vec<(u16, SodModelIr, [f32; 3])>,
    sky: u16,
) -> FilmScene {
    let sprite = ShapeSprite {
        anchor: [0.0, 0.0, 0.0],
        size,
        selector: SELECTOR,
        frames: vec![IMAGE_ID],
        visibility: VisibilityCondition::Always,
    };
    let images = image.map(|image| (IMAGE_ID, image)).into_iter().collect();
    scene_drawing(position, sprite, images, others, sky)
}

/// A film of one actor at `position` whose shape draws only `sprite`, with `images` the scene's
/// images, beside `others` (as [`sprite_scene_among`]), under the sun of variable 13 `sky`.
pub(crate) fn scene_drawing(
    position: [f32; 3],
    sprite: ShapeSprite,
    images: HashMap<u16, SpriteImage>,
    others: Vec<(u16, SodModelIr, [f32; 3])>,
    sky: u16,
) -> FilmScene {
    let mut shape = SodModelIr::new("SPRITE");
    shape.sprites.push(sprite);
    let actor = |actor_id: u32, shape_id: u16, position_meters: [f32; 3]| ActorTransform {
        actor_id,
        model_name: String::new(),
        shape_id,
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        position_meters,
        state_mask: 0,
        casts_shadow: false,
        view: false,
        joint_angles_bam: Vec::new(),
    };
    let mut actors = vec![actor(0, SHAPE_ID, position)];
    let mut shapes = HashMap::from([(SHAPE_ID, shape)]);
    for (id, (shape_id, ir, at)) in (1..).zip(others) {
        actors.push(actor(id, shape_id, at));
        shapes.insert(shape_id, ir);
    }
    FilmScene::new(film_with_sky([0.0, 0.0, 8.0], actors, sky), shapes, None).with_images(images)
}

/// A pixel (column, row), the index the blit puts there and the index drawn there.
type Miss = ((usize, usize), Option<u8>, Option<u8>);

/// Texels across and down [`IMAGE`].
const TEXELS: [usize; 2] = [4, 2];

/// The drawn sprite in `shot`: its top-left pixel and its columns and rows, from the box of the
/// pixels drawn.
fn drawn_box(shot: &Shot) -> ((usize, usize), usize, usize) {
    let drawn: Vec<(usize, usize)> = (0..shot.height)
        .flat_map(|row| (0..shot.width).map(move |col| (col, row)))
        .filter(|&pixel| shot.at(pixel).is_some())
        .collect();
    let min = |f: fn(&(usize, usize)) -> usize| drawn.iter().map(f).min().expect("a drawn sprite");
    let max = |f: fn(&(usize, usize)) -> usize| drawn.iter().map(f).max().expect("a drawn sprite");
    let (left, top) = (min(|p| p.0), min(|p| p.1));
    ((left, top), max(|p| p.0) + 1 - left, max(|p| p.1) + 1 - top)
}

/// The pixels, as (column, row) with the index expected and the one drawn, where `shot`
/// differs from the blit of [`IMAGE`] at `corner`, `columns` by `rows` pixels.
#[expect(
    clippy::indexing_slicing,
    reason = "test helper: a texel inside the image indexes it"
)]
fn off_blit(shot: &Shot, corner: (usize, usize), columns: usize, rows: usize) -> Vec<Miss> {
    let mut wrong = Vec::new();
    for row in 0..shot.height {
        for col in 0..shot.width {
            let (j, i) = (col.wrapping_sub(corner.0), row.wrapping_sub(corner.1));
            let want = (j < columns && i < rows)
                .then(|| IMAGE[i * TEXELS[1] / rows * TEXELS[0] + j * TEXELS[0] / columns])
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
fn a_sprite_draws_playones_blit_of_whole_pixels() {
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
            let half = size / 2.0;
            let (left, _) = shot.screen([position[0] - half, position[1], position[2]]);
            let (right, _) = shot.screen([position[0] + half, position[1], position[2]]);
            let (corner, columns, rows) = drawn_box(&shot);
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a sprite on the page is a few hundred pixels across"
            )]
            let side = (right - left).floor() as usize;
            assert_eq!(
                columns,
                side,
                "sprite at {position:?}, {size} m: {columns} columns drawn, the floor of its {} px",
                right - left
            );
            let wrong = off_blit(&shot, corner, columns, rows);
            assert!(
                wrong.is_empty(),
                "sprite at {position:?}, {size} m: {} pixels off the blit, first {:?}",
                wrong.len(),
                wrong.first()
            );
        }
    });
}

/// Whether any pixel of a 12 m sprite at `position` is drawn in `look`.
fn draws_in(position: [f32; 3], look: Look) -> Option<bool> {
    let shot = shoot_in(&sprite_scene(position, 12.0), look)?;
    Some(
        IMAGE
            .iter()
            .any(|&index| index != 0 && !shot.covering(index).is_empty()),
    )
}

#[test]
fn a_sprite_256_pixels_off_centre_draws_nothing() {
    common::gpu_test(|| {
        // From 8 m up, the sprite is 362 px wide, so it reaches into the view from 261 px off
        // the centre. The focal length is the tests' 45° lens on the 200-row raster.
        let focal = 100.0 / 22.5f32.to_radians().tan();
        let metres = |pixels: f32| pixels * 8.0 / focal;
        let at = |off: f32| {
            let m = metres(off);
            [[m, 0.0, 0.0], [-m, 0.0, 0.0], [0.0, m, 0.0], [0.0, -m, 0.0]]
        };
        for position in at(251.0) {
            let Some(drawn) = draws_in(position, Look::Mode13h) else {
                return;
            };
            assert!(drawn, "sprite at {position:?}, 251 px off centre");
        }
        // Then one 0.33 m in front of the eye and over 256 px off centre, and one behind it.
        for position in at(261.0)
            .into_iter()
            .chain([[0.5, -0.5, 7.67], [0.0, 0.0, 9.0]])
        {
            let Some(drawn) = draws_in(position, Look::Mode13h) else {
                return;
            };
            assert!(!drawn, "sprite at {position:?}");
        }
        // The modern look, which a free camera uses, keeps it.
        let Some(drawn) = draws_in([metres(261.0), 0.0, 0.0], Look::Modern) else {
            return;
        };
        assert!(drawn, "the modern look draws a sprite 261 px off centre");
    });
}
