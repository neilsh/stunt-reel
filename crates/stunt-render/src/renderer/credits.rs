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
    // A row count past i32::MAX wraps negative and draws nothing, as it always has.
    let view_rows = viewport_rows.map_or(frame_h, u32::cast_signed).min(frame_h);
    let rect = ClipRect {
        left: 0,
        top: 0,
        right: mode_w - 1,
        bottom: view_rows * mode_h / frame_h - 1,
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
        for py in scaled_span(y, mode_h, frame_h).map(|row| frame_y + row) {
            for px in scaled_span(x, mode_w, frame_w).map(|column| frame_x + column) {
                // Glyph coordinates are not negative, so neither is the index; skip one if so.
                let Ok(at) = usize::try_from(py * width + px) else {
                    continue;
                };
                // A pixel outside the page is clipped, like a glyph outside the mode raster.
                if let (Some(slot), Some(layer), Some(rgb)) = (
                    page.indices.get_mut(at),
                    page.layers.get_mut(at),
                    page.rgba.get_mut(at * 4..at * 4 + 3),
                ) {
                    *slot = index;
                    *layer = LAYER_OVERLAY;
                    rgb.copy_from_slice(&[r, g, b]);
                }
            }
        }
    });
}

/// The page pixels, along one axis, that Mode 13h pixel `at` of `from` covers on a page `to`
/// pixels long.
fn scaled_span(at: i32, from: i32, to: i32) -> std::ops::Range<i32> {
    at * to / from..(at + 1) * to / from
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
}
