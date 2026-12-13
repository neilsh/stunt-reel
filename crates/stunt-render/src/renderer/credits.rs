//! CPU credit painting over a read-back page.

use stunt_core::credits::{ClipRect, CreditLines, draw_credits};
use stunt_core::font::PFont;

use super::{MODE13H_HEIGHT, MODE13H_WIDTH, RenderedPage};
use crate::pipeline::LAYER_OVERLAY;

/// Draws `lines` over `page` as `PLAYONE.EXE` draws them over its 320x200 page, centred in the
/// view: the `frame` (`[x, y, width, height]` page pixels, the 4:3 frame of [I6]) stands for the
/// whole 320x200 raster, and the view is its top `viewport_rows` rows when set, else all of it.
/// Each Mode 13h pixel covers the page pixels it scales to; they take the palette index, its
/// unlit `palette` colour and [`LAYER_OVERLAY`].
pub(super) fn paint_credits(
    page: &mut RenderedPage,
    font: &PFont,
    lines: &CreditLines,
    frame: [u32; 4],
    viewport_rows: Option<u32>,
    palette: &[(u8, u8, u8); 256],
) {
    #[expect(
        clippy::cast_possible_wrap,
        reason = "page sizes are bounded by the GPU texture limit, far inside i32"
    )]
    let width = page.width() as i32;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "the 320x200 Mode 13h constants"
    )]
    let (mode_w, mode_h) = (MODE13H_WIDTH as i32, MODE13H_HEIGHT as i32);
    let [frame_x, frame_y, frame_w, frame_h] = frame.map(u32::cast_signed);
    let view_rows = viewport_rows.map_or(frame_h, u32::cast_signed).min(frame_h);
    let bottom = view_rows
        .checked_mul(mode_h)
        .and_then(|rows| rows.checked_div(frame_h))
        .and_then(|rows| rows.checked_sub(1))
        .unwrap_or(-1);
    let rect = ClipRect {
        left: 0,
        top: 0,
        // mode_w is the 320-pixel Mode 13h width.
        right: mode_w - 1,
        bottom,
    };
    draw_credits(font, lines, rect, &mut |x, y, index| {
        if !(0..mode_w).contains(&x) || !(0..mode_h).contains(&y) {
            return;
        }
        #[expect(
            clippy::indexing_slicing,
            reason = "a u8 index cannot leave the 256-entry palette"
        )]
        let (r, g, b) = palette[usize::from(index)];
        for py in scaled_span(y, mode_h, frame_h).map(|row| frame_y.saturating_add(row)) {
            for px in scaled_span(x, mode_w, frame_w).map(|column| frame_x.saturating_add(column)) {
                let Some(at) = py
                    .checked_mul(width)
                    .and_then(|at| at.checked_add(px))
                    .and_then(|at| usize::try_from(at).ok())
                else {
                    continue;
                };
                let Some(start) = at.checked_mul(4) else {
                    continue;
                };
                let Some(end) = start.checked_add(3) else {
                    continue;
                };
                // A pixel outside the page is clipped, like a glyph outside the mode raster.
                if let (Some(slot), Some(layer), Some(rgb)) = (
                    page.indices.get_mut(at),
                    page.layers.get_mut(at),
                    page.rgba.get_mut(start..end),
                ) {
                    *slot = index;
                    *layer = LAYER_OVERLAY;
                    rgb.copy_from_slice(&[r, g, b]);
                }
            }
        }
    });
}

/// The 320x200 RGBA raster `paint_credits` paints from, unclipped by any viewport: palette
/// colour and alpha 255 where `draw_credits` puts a pixel, all zero elsewhere.
#[expect(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    reason = "the checked pixel is inside the 320x200 raster and its constants fit i32"
)]
pub(super) fn credits_rgba(
    font: &PFont,
    lines: &CreditLines,
    palette: &[(u8, u8, u8); 256],
) -> Vec<u8> {
    let mut rgba = vec![0; MODE13H_WIDTH * MODE13H_HEIGHT * 4];
    draw_credits(
        font,
        lines,
        ClipRect {
            left: 0,
            top: 0,
            right: MODE13H_WIDTH as i32 - 1,
            bottom: MODE13H_HEIGHT as i32 - 1,
        },
        &mut |x, y, index| {
            let (Ok(px), Ok(py)) = (usize::try_from(x), usize::try_from(y)) else {
                return;
            };
            if px >= MODE13H_WIDTH || py >= MODE13H_HEIGHT {
                return;
            }
            let Some(&(r, g, b)) = palette.get(usize::from(index)) else {
                return;
            };
            let at = (py * MODE13H_WIDTH + px) * 4;
            if let Some(texel) = rgba.get_mut(at..at + 4) {
                texel.copy_from_slice(&[r, g, b, 255]);
            }
        },
    );
    rgba
}

/// The Mode 13h texel, along one axis, whose `scaled_span` on an `extent`-pixel axis starting at
/// `origin` contains page pixel `p`, or `None` when `p` is outside `origin..origin + extent`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the CPU mirror of credits.wgsl's texel lookup; only tests call it"
    )
)]
#[expect(
    clippy::arithmetic_side_effects,
    reason = "u64 holds origin + extent and (p - origin + 1) * mode for u32 inputs"
)]
pub(super) fn overlay_texel(p: u32, origin: u32, extent: u32, mode: u32) -> Option<u32> {
    if extent == 0 {
        return None;
    }
    let (p, origin) = (u64::from(p), u64::from(origin));
    let end = origin + u64::from(extent);
    if p < origin || p >= end {
        return None;
    }
    let texel = ((p - origin + 1) * u64::from(mode) - 1) / u64::from(extent);
    u32::try_from(texel).ok()
}

/// The page pixels, along one axis, that Mode 13h pixel `at` of `from` covers on a page `to`
/// pixels long.
fn scaled_span(at: i32, from: i32, to: i32) -> std::ops::Range<i32> {
    let scale = |at: i32| at.saturating_mul(to).checked_div(from).unwrap_or(0);
    scale(at)..scale(at.saturating_add(1))
}

#[cfg(test)]
mod tests {
    use super::super::PageSize;
    use super::*;

    #[test]
    fn on_a_640x480_page_each_mode13h_credits_pixel_covers_2_columns_and_2_or_3_rows() {
        use stunt_core::contracts::PaletteControls;
        use stunt_core::credits::CreditLines;
        use stunt_core::font::PFont;

        let font = PFont::parse(include_bytes!(
            "../../../../tests/fixtures/synthetic_pfont.bin"
        ))
        .expect("synthetic font");
        let lines = CreditLines::new("I", "");
        let palette = PaletteControls::default().film_palette();
        let painted = |width: u32, height: u32, rows: u32| {
            let mut page = RenderedPage::new(
                PageSize::new(width, height),
                vec![9; (width * height * 4) as usize],
                &vec![0; (width * height) as usize],
                &vec![0; (width * height) as usize],
            )
            .expect("page");
            paint_credits(
                &mut page,
                &font,
                &lines,
                [0, 0, width, height],
                Some(rows),
                &palette,
            );
            page
        };
        // PLAYONE's 185-row view on each page: 185 * 480 / 200 = 444.
        let (mode, large) = (painted(320, 200, 185), painted(640, 480, 444));
        let mut covered = 0;
        for y in 0..200 {
            for x in 0..320 {
                let at = usize::try_from(y * 320 + x).expect("on the page");
                if mode.layers()[at] != LAYER_OVERLAY {
                    continue;
                }
                let (cols, rows) = (scaled_span(x, 320, 640), scaled_span(y, 200, 480));
                assert_eq!(cols.len(), 2, "({x}, {y}): columns {cols:?}");
                assert!((2..=3).contains(&rows.len()), "({x}, {y}): rows {rows:?}");
                for py in rows {
                    for px in cols.clone() {
                        let on = usize::try_from(py * 640 + px).expect("on the page");
                        assert_eq!(large.layers()[on], LAYER_OVERLAY, "({px}, {py})");
                        assert_eq!(large.indices()[on], mode.indices()[at], "({px}, {py})");
                        covered += 1;
                    }
                }
            }
        }
        assert!(covered > 0, "the credits paint nothing");
        let overlay = large
            .layers()
            .iter()
            .filter(|&&layer| layer == LAYER_OVERLAY)
            .count();
        assert_eq!(
            overlay, covered,
            "the 640x480 credits paint outside their spans"
        );
    }

    #[test]
    fn credits_paint_index_layer_and_colour_in_mode13h_pixels() {
        use stunt_core::contracts::PaletteControls;
        use stunt_core::credits::CreditLines;
        use stunt_core::font::PFont;

        let font = PFont::parse(include_bytes!(
            "../../../../tests/fixtures/synthetic_pfont.bin"
        ))
        .expect("synthetic font");
        let lines = CreditLines::new("I", "");
        let palette = PaletteControls::default().film_palette();
        let white = palette[255];
        let rgb_at = |page: &RenderedPage, x: u32, y: u32| {
            let at = ((y * page.width() + x) * 4) as usize;
            (page.rgba()[at], page.rgba()[at + 1], page.rgba()[at + 2])
        };

        // 320x200 with the scene in 185 rows: ink at (158, 78), shadow at (159, 78).
        let mut page = RenderedPage::new(
            PageSize::new(320, 200),
            vec![9; 320 * 200 * 4],
            &vec![0; 320 * 200],
            &vec![0; 320 * 200],
        )
        .expect("page");
        paint_credits(
            &mut page,
            &font,
            &lines,
            [0, 0, 320, 200],
            Some(185),
            &palette,
        );
        let at = |x: u32, y: u32| (y * 320 + x) as usize;
        assert_eq!(page.indices()[at(158, 78)], 255);
        assert_eq!(page.layers()[at(158, 78)], LAYER_OVERLAY);
        assert_eq!(rgb_at(&page, 158, 78), white);
        assert_eq!(page.indices()[at(159, 78)], 0);
        assert_eq!(page.layers()[at(159, 78)], LAYER_OVERLAY);
        assert_eq!(page.layers()[at(157, 78)], crate::pipeline::LAYER_NONE);
        assert_eq!(rgb_at(&page, 157, 78), (9, 9, 9));

        // 320x240 without a viewport: y = (199 - 28) >> 1 = 85, rows 85..92 map to 102..110.
        let mut page = RenderedPage::new(
            PageSize::new(320, 240),
            vec![0; 320 * 240 * 4],
            &vec![0; 320 * 240],
            &vec![0; 320 * 240],
        )
        .expect("page");
        paint_credits(&mut page, &font, &lines, [0, 0, 320, 240], None, &palette);
        let ink: Vec<u32> = (0..240)
            .filter(|&y| page.indices()[(y * 320 + 158) as usize] == 255)
            .collect();
        assert_eq!(ink, (102..110).collect::<Vec<_>>());
    }

    #[test]
    fn overlay_texel_inverts_scaled_span() {
        let frames = [
            [0u32, 0, 320, 200],
            [0, 0, 640, 480],
            [0, 0, 960, 720],
            [0, 0, 1280, 960],
            [160, 0, 960, 720],
        ];
        for [x, y, width, height] in frames {
            for (origin, extent, mode) in [(x, width, 320u32), (y, height, 200u32)] {
                for p in 0..origin + extent + 3 {
                    let texel = overlay_texel(p, origin, extent, mode);
                    if p < origin || p >= origin + extent {
                        assert_eq!(
                            texel,
                            None,
                            "pixel {p} outside {origin}..{}",
                            origin + extent
                        );
                        continue;
                    }
                    let texel = texel.expect("a pixel inside the axis has a texel");
                    let span = scaled_span(
                        i32::try_from(texel).expect("a texel fits i32"),
                        i32::try_from(mode).expect("mode fits i32"),
                        i32::try_from(extent).expect("extent fits i32"),
                    );
                    let offset = i32::try_from(p - origin).expect("offset fits i32");
                    assert!(
                        span.contains(&offset),
                        "pixel {p} - {origin} not in {span:?} of texel {texel}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_overlay_composite_matches_paint_credits() {
        use stunt_core::contracts::PaletteControls;
        use stunt_core::credits::CreditLines;
        use stunt_core::font::PFont;

        let font = PFont::parse(include_bytes!(
            "../../../../tests/fixtures/synthetic_pfont.bin"
        ))
        .expect("synthetic font");
        let lines = CreditLines::new("I", "");
        let palette = PaletteControls::default().film_palette();
        let overlay = credits_rgba(&font, &lines, &palette);
        assert_eq!(
            overlay.len(),
            MODE13H_WIDTH * MODE13H_HEIGHT * 4,
            "credits_rgba size"
        );

        for (width, height, frame) in [
            (640u32, 480u32, [0u32, 0, 640, 480]),
            (1280, 720, [160, 0, 960, 720]),
        ] {
            let blank = vec![0u8; (width * height * 4) as usize];
            let plane = vec![0u32; (width * height) as usize];
            let shapes = vec![0u32; (width * height) as usize];
            let mut painted =
                RenderedPage::new(PageSize::new(width, height), blank.clone(), &plane, &shapes)
                    .expect("page");
            paint_credits(&mut painted, &font, &lines, frame, None, &palette);

            let mut composited = blank;
            for py in 0..height {
                for px in 0..width {
                    let (Some(tx), Some(ty)) = (
                        overlay_texel(px, frame[0], frame[2], 320),
                        overlay_texel(py, frame[1], frame[3], 200),
                    ) else {
                        continue;
                    };
                    let texel = (ty * 320 + tx) as usize * 4;
                    if overlay[texel + 3] != 255 {
                        continue;
                    }
                    let at = ((py * width + px) * 4) as usize;
                    composited[at..at + 3].copy_from_slice(&overlay[texel..texel + 3]);
                }
            }

            let mut painted_pixels = 0;
            for (a, b) in painted
                .rgba()
                .as_chunks::<4>()
                .0
                .iter()
                .zip(composited.as_chunks::<4>().0)
            {
                assert_eq!(
                    &a[..3],
                    &b[..3],
                    "painted page differs from the hand composite"
                );
                if a[..3] != [0, 0, 0] {
                    painted_pixels += 1;
                }
            }
            assert!(painted_pixels > 0, "paint_credits painted nothing");
        }
    }

    #[test]
    fn no_lines_make_a_clear_overlay() {
        use stunt_core::contracts::PaletteControls;
        use stunt_core::credits::CreditLines;
        use stunt_core::font::PFont;

        let font = PFont::parse(include_bytes!(
            "../../../../tests/fixtures/synthetic_pfont.bin"
        ))
        .expect("synthetic font");
        let palette = PaletteControls::default().film_palette();
        let overlay = credits_rgba(&font, &CreditLines::new("", ""), &palette);
        assert_eq!(
            overlay.len(),
            256_000,
            "a 320x200 RGBA overlay is 256000 bytes"
        );
        assert!(
            overlay.iter().all(|&byte| byte == 0),
            "empty credits do not clear the overlay"
        );
    }
}
