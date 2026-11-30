//! The `[I6]` 4:3 frame: the largest centred 4:3 rectangle of a page or window, and the bars
//! that make up the rest of it; the caller chooses what fills them.

use std::cmp::Ordering;

/// The largest centred 4:3 rectangle of a `width` x `height` target, `[x, y, width, height]` in
/// its pixels: the whole target when it is 4:3, side bars when it is wider, top and bottom bars
/// when it is taller. A zero dimension is treated as one.
pub(super) fn four_by_three(width: u32, height: u32) -> [u32; 4] {
    let (width, height) = (width.max(1), height.max(1));
    // width / height > 4 / 3 exactly when 3 * width > 4 * height.
    match (u64::from(width) * 3).cmp(&(u64::from(height) * 4)) {
        Ordering::Greater => {
            let frame_width = (height.saturating_mul(4) / 3).max(1);
            [(width - frame_width) / 2, 0, frame_width, height]
        }
        Ordering::Less => {
            let frame_height = (width.saturating_mul(3) / 4).max(1);
            [0, (height - frame_height) / 2, width, frame_height]
        }
        Ordering::Equal => [0, 0, width, height],
    }
}

/// The rectangle a page's picture fills: the whole page when it has the 16:10 shape of the
/// Mode 13h raster, whose pixels a 4:3 display stretches by 1.2 per `[I6]`, else
/// [`four_by_three`]. A zero dimension is treated as one.
pub(super) fn page_frame(width: u32, height: u32) -> [u32; 4] {
    let (width, height) = (width.max(1), height.max(1));
    if u64::from(width) * 10 == u64::from(height) * 16 {
        [0, 0, width, height]
    } else {
        four_by_three(width, height)
    }
}

/// The two bars around `frame` in a `width` x `height` target, each `[x, y, width, height]`:
/// left and right of a pillarboxed frame, above and below a letterboxed one. A frame that fills
/// the target gives two empty bars.
pub(super) fn bars(width: u32, height: u32, frame: [u32; 4]) -> [[u32; 4]; 2] {
    let [x, y, frame_width, frame_height] = frame;
    if x > 0 || frame_width < width {
        let right = x + frame_width;
        [
            [0, 0, x, height],
            [right, 0, width.saturating_sub(right), height],
        ]
    } else {
        let bottom = y + frame_height;
        [
            [0, 0, width, y],
            [0, bottom, width, height.saturating_sub(bottom)],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_four_by_three_target_is_its_own_frame() {
        assert_eq!(four_by_three(320, 240), [0, 0, 320, 240]);
        assert_eq!(four_by_three(640, 480), [0, 0, 640, 480]);
        assert_eq!(four_by_three(1280, 960), [0, 0, 1280, 960]);
        assert_eq!(
            bars(320, 240, [0, 0, 320, 240]),
            [[0, 0, 320, 0], [0, 240, 320, 0]]
        );
    }

    #[test]
    fn a_wide_target_is_pillarboxed_at_full_height() {
        // 1920x1080 -> 1440x1080 centred: 240 columns of bar each side.
        assert_eq!(four_by_three(1920, 1080), [240, 0, 1440, 1080]);
        assert_eq!(
            bars(1920, 1080, [240, 0, 1440, 1080]),
            [[0, 0, 240, 1080], [1680, 0, 240, 1080]]
        );
        // An odd surplus leaves one more column on the right.
        assert_eq!(four_by_three(101, 60), [10, 0, 80, 60]);
    }

    #[test]
    fn a_tall_target_is_letterboxed_at_full_width() {
        // 1080x1920 -> 1080x810 centred: 555 rows of bar above and below.
        assert_eq!(four_by_three(1080, 1920), [0, 555, 1080, 810]);
        assert_eq!(
            bars(1080, 1920, [0, 555, 1080, 810]),
            [[0, 0, 1080, 555], [0, 1365, 1080, 555]]
        );
    }

    #[test]
    fn a_mode_13h_raster_page_is_its_own_frame() {
        assert_eq!(page_frame(320, 200), [0, 0, 320, 200]);
        assert_eq!(page_frame(1280, 800), [0, 0, 1280, 800]);
        assert_eq!(page_frame(320, 240), [0, 0, 320, 240]);
        assert_eq!(page_frame(1920, 1080), [240, 0, 1440, 1080]);
        assert_eq!(page_frame(1080, 1920), [0, 555, 1080, 810]);
    }

    #[test]
    fn a_zero_dimension_is_one_pixel() {
        assert_eq!(four_by_three(0, 0), [0, 0, 1, 1]);
    }
}
