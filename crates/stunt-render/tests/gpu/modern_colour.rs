//! An open model's own colour in the modern look.

use crate::common;
use crate::draw_order::{film_in_palette, film_with_sky};
use crate::modern::{
    FACET_INDEX, LEVEL_FACES, LevelFace, UNSHADED, centre, facet, green_index, grey_index,
    level_ir, level_scene, preshaded, shoot, shoot_scene,
};
use stunt_core::contracts::{MaterialTable, PaletteControls, SodModelIr};
use stunt_core::island_palette::IslandPalette;
use stunt_core::scene::FilmScene;
use stunt_render::{Look, ModernEffects, Offscreen, RenderOptions};

/// `facet` with every corner in `rgb`, an open model's own colour (#1950).
fn true_colour_facet(rgb: [u8; 3]) -> SodModelIr {
    let mut ir = facet(2.0, FACET_INDEX, UNSHADED);
    for v in &mut ir.vertices {
        v.true_colour = [rgb[0], rgb[1], rgb[2], 255];
    }
    ir
}

#[test]
fn the_modern_look_draws_a_true_colour_and_the_parity_look_its_index() {
    common::gpu_test(|| {
        let (Some(parity), Some(plain), Some(green), Some(modern)) = (
            shoot(true_colour_facet([0, 200, 0]), 10.0, Look::Mode13h),
            shoot(facet(2.0, FACET_INDEX, UNSHADED), 10.0, Look::Mode13h),
            shoot(true_colour_facet([0, 200, 0]), 10.0, Look::Modern),
            shoot(facet(2.0, FACET_INDEX, UNSHADED), 10.0, Look::Modern),
        ) else {
            return;
        };
        assert_eq!(
            parity.rgba(),
            plain.rgba(),
            "the parity look ignores the true colour"
        );
        let [r, g, b] = centre(&green);
        assert!(g > 2 * r.max(b), "{:?} is not green", [r, g, b]);
        assert_ne!(centre(&modern), centre(&green));
        common::assert_planes_match_off_edges(&parity, &green);
    });
}

/// The draw paths an own colour reaches the modern look by.
#[derive(Clone, Copy, Debug)]
enum ColouredFace {
    Actor,
    Prop(LevelFace),
}

/// The centre colour of a face drawn by `path` in palette `index`, with `own`, where given, as an
/// open model's own colour over it, in a film whose variables 13 to 15 are `palette`.
fn faded_face(
    path: ColouredFace,
    index: u8,
    own: Option<[u8; 3]>,
    palette: PaletteControls,
) -> Option<[u8; 3]> {
    let true_colour = own.map_or([0; 4], |[r, g, b]| [r, g, b, 255]);
    let scene = match path {
        ColouredFace::Actor => {
            let mut ir = facet(2.0, index, UNSHADED);
            for v in &mut ir.vertices {
                v.true_colour = true_colour;
            }
            let film = film_in_palette([0.0, 0.0, 10.0], [0.0; 3], Vec::new(), palette);
            FilmScene::with_single_model(film, ir)
        }
        ColouredFace::Prop(level) => {
            let film = film_in_palette([0.0, 30.0, 30.0], [0.0; 3], Vec::new(), palette);
            let ir = level_ir(level, index, 0);
            level_scene(level, ir, &MaterialTable::default(), true_colour, film)
        }
    };
    let page = shoot_scene(&scene, Look::Modern, ModernEffects::default())?;
    Some(centre(&page))
}

#[test]
fn an_own_colour_takes_the_films_night_brightness_and_saturation() {
    common::gpu_test(|| {
        // A saturated red entry, below the night lights and the sky's, and a grey under the own
        // colour, so a path that drops the own colour shows.
        let index = 28;
        let under = grey_index();
        let (r, g, b) = PaletteControls::default().film_palette()[usize::from(index)];
        let day = PaletteControls::default();
        let half = PaletteControls {
            brightness: 0x4000,
            ..day
        };
        let night = PaletteControls { sky: 0x6000, ..day };
        let black = PaletteControls {
            brightness: 0,
            ..day
        };
        let grey = PaletteControls {
            saturation: 0,
            ..day
        };
        let paths = [ColouredFace::Actor]
            .into_iter()
            .chain(LEVEL_FACES.map(ColouredFace::Prop));
        for path in paths {
            for (name, palette) in [
                ("day", day),
                ("half", half),
                ("night", night),
                ("black", black),
                ("grey", grey),
            ] {
                let (Some(own), Some(game)) = (
                    faded_face(path, under, Some([r, g, b]), palette),
                    faded_face(path, index, None, palette),
                ) else {
                    return;
                };
                let label = format!("{path:?} {name}: own {own:?}, palette {game:?}");
                // The game floors the faded entry to 6-bit levels, twice over.
                let apart = own.into_iter().zip(game).map(|(a, b)| a.abs_diff(b)).max();
                let slack = if name == "day" { 0 } else { 12 };
                assert!(apart <= Some(slack), "{label}");
                let spread = own.into_iter().max().zip(own.into_iter().min());
                let (most, least) = spread.expect("three channels");
                match name {
                    "black" => assert_eq!(own, [0; 3], "{label}"),
                    "grey" => assert!(most - least <= 12, "{label}"),
                    _ => assert!(most - least > 30, "{label}"),
                }
            }
        }
    });
}

#[test]
fn an_island_palette_loses_its_colour_with_the_film() {
    common::gpu_test(|| {
        let island = IslandPalette::new(&[(96, 178, 80)]).expect("an anchor");
        let grey = PaletteControls {
            saturation: 0,
            ..PaletteControls::default()
        };
        let film = film_in_palette([0.0, 30.0, 30.0], [0.0; 3], Vec::new(), grey);
        let ir = level_ir(LevelFace::Flat, green_index(), 0);
        let scene = level_scene(LevelFace::Flat, ir, &MaterialTable::default(), [0; 4], film)
            .with_island_palette(island);
        let Some(page) = shoot_scene(&scene, Look::Mode13h, ModernEffects::default()) else {
            return;
        };
        let [r, g, b] = centre(&page);
        assert!(r > 0 && r == g && g == b, "{:?} is not grey", [r, g, b]);
    });
}

/// The viewer looks read the palette from a buffer, which a change of palette must rewrite too.
#[test]
fn a_renderer_that_has_drawn_follows_a_palette_fade() {
    common::gpu_test(|| {
        let scene = FilmScene::with_single_model(
            film_with_sky([0.0, 0.0, 10.0], Vec::new(), PaletteControls::default().sky),
            preshaded(green_index()),
        );
        let modern = RenderOptions {
            look: Look::Modern,
            ..RenderOptions::default()
        };
        let (Some(mut used), Some(mut fresh)) = (
            common::gpu_or_skip_offscreen(&scene, Offscreen::default(), modern),
            common::gpu_or_skip_offscreen(&scene, Offscreen::default(), modern),
        ) else {
            return;
        };
        let lit = scene.frame(0.0);
        let mut dark = lit.clone();
        dark.palette.brightness /= 2;
        let before = centre(&used.draw(&lit));
        let after = centre(&used.draw(&dark));
        assert_ne!(before, after, "the fade changes the face");
        assert_eq!(after, centre(&fresh.draw(&dark)));
    });
}
