//! Pins cel shading (`ModernEffects::cel`): an ink line runs round a facet's silhouette,
//! flat surfaces away from an edge get none, the planes are untouched and the other looks ignore
//! it.
//!
//! Skips when no GPU adapter is available (see common); fails instead of skipping under
//! `STUNT_REQUIRE_GPU=1` (ADR 0006).

use crate::common;
use crate::modern::{FACET_INDEX, pixel, preshaded, shoot_page};

use stunt_core::contracts::NodeKind;
use stunt_render::{Look, ModernEffects, Offscreen, RenderedPage};

/// The sum of a pixel's channels.
fn brightness(rgb: [u8; 3]) -> u32 {
    rgb.iter().map(|&c| u32::from(c)).sum()
}

/// The darkest pixel along the middle row, as its brightness.
fn darkest_in_middle_row(page: &RenderedPage) -> u32 {
    let y = page.height() as usize / 2;
    (0..page.width() as usize)
        .map(|x| brightness(pixel(page, x, y)))
        .min()
        .expect("a row")
}

#[test]
fn cel_shading_inks_a_silhouette_and_leaves_flat_surfaces() {
    common::gpu_test(|| {
        let page = Offscreen::new(640, 480);
        let cel = ModernEffects {
            cel: true,
            ..ModernEffects::default()
        };
        let (Some(plain), Some(inked)) = (
            shoot_page(preshaded(FACET_INDEX), 10.0, ModernEffects::default(), page),
            shoot_page(preshaded(FACET_INDEX), 10.0, cel, page),
        ) else {
            return;
        };
        assert!(
            darkest_in_middle_row(&inked) * 5 < darkest_in_middle_row(&plain) * 4,
            "no line round the facet"
        );
        // The facet's centre and the sky's top row are far from any edge.
        for (x, y) in [(320, 240), (10, 10)] {
            let (a, b) = (pixel(&plain, x, y), pixel(&inked, x, y));
            assert!(
                brightness(b) * 10 >= brightness(a) * 9,
                "({x}, {y}) went from {a:?} to {b:?}"
            );
        }
        assert_eq!(plain.indices(), inked.indices(), "the index plane changed");
        assert_eq!(plain.layers(), inked.layers(), "the layer plane changed");
        assert_eq!(plain.shapes(), inked.shapes(), "the shape plane changed");
    });
}

#[test]
fn cel_shading_inks_a_facet_that_is_all_decal() {
    common::gpu_test(|| {
        // The colour passes write a decal's depth only behind it: the ink depth pass writes it at
        // the decal for the lines.
        let page = Offscreen::new(640, 480);
        let mut decal = preshaded(FACET_INDEX);
        for node in &mut decal.nodes {
            if let NodeKind::Mesh { is_decal, .. } = &mut node.kind {
                *is_decal = true;
            }
        }
        let cel = ModernEffects {
            cel: true,
            ..ModernEffects::default()
        };
        let (Some(plain), Some(inked)) = (
            shoot_page(decal.clone(), 10.0, ModernEffects::default(), page),
            shoot_page(decal, 10.0, cel, page),
        ) else {
            return;
        };
        assert!(
            darkest_in_middle_row(&inked) * 5 < darkest_in_middle_row(&plain) * 4,
            "no line round the decal"
        );
    });
}

#[test]
fn the_other_looks_ignore_cel_shading() {
    common::gpu_test(|| {
        let page = Offscreen::new(320, 200);
        let cel = ModernEffects {
            cel: true,
            ..ModernEffects::default()
        };
        for look in [Look::Mode13h, Look::Diagnostic] {
            let (Some(plain), Some(with)) = (
                crate::modern::shoot_sky_with(
                    [0.0, 0.0, -1.0],
                    look,
                    0x4000,
                    ModernEffects::default(),
                    page,
                ),
                crate::modern::shoot_sky_with([0.0, 0.0, -1.0], look, 0x4000, cel, page),
            ) else {
                return;
            };
            assert!(plain.rgba() == with.rgba(), "{look:?} changed");
        }
    });
}
