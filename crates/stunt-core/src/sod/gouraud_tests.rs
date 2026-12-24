use super::*;

/// A right triangle: the top corner, the bottom right one, the bottom left one.
const RISING: [WalkCorner; 3] = [([0, 0], 0x1000), ([4, 4], 0x1800), ([0, 4], 0x1000)];

#[test]
fn a_rising_right_edge_runs_half_a_step_ahead() {
    // Row 2: the right walk is at column 2 (steep, midpoint) and 0x1000 + 512 * 2.5;
    // the span 0x1000..0x1500 over three pixels steps by 1280 / 3 = 426.
    assert_eq!(walk_value(&RISING, [2, 2]), Some(0x1354));
    assert_eq!(walk_value(&RISING, [0, 2]), Some(0x1000));
}

#[test]
fn the_bottom_row_takes_the_end_corners_value() {
    // Row 4 spans 0..4 from 0x1000 to 0x1800: 2048 / 5 = 409 a pixel.
    assert_eq!(walk_value(&RISING, [4, 4]), Some(0x1000 + 4 * 409));
}

#[test]
fn a_falling_shallow_right_edge_ends_half_its_whole_step_past_the_corner() {
    let corners = [([0, 0], 0x2000), ([2, 2], 0x1000), ([0, 2], 0x2000)];
    // Row 1: half a step behind the start, 0x2000 - 0x400, at column 1.
    assert_eq!(walk_value(&corners, [1, 1]), Some(0x1E00));
    // Row 2: the right end is 0x1000 + 0x800 / 2, so the span steps by -0xC00 / 3.
    assert_eq!(walk_value(&corners, [2, 2]), Some(0x1800));
}

#[test]
fn the_left_walk_steps_from_the_second_divisions_remainder() {
    let corners = [([0, 0], 0x0300), ([3, 3], 0x0300), ([0, 3], 0x0001)];
    // 767 / 3 rows: step 255 + 43690 / 65536, remainder 2.
    assert_eq!(walk_value(&corners, [0, 1]), Some(0x0200));
    assert_eq!(walk_value(&corners, [0, 2]), Some(0x0100));
    assert_eq!(walk_value(&corners, [0, 3]), Some(0x0001));
}

#[test]
fn a_quad_whose_shades_are_not_coplanar_differs_from_its_fan() {
    // The fan (0, 1, 2), (0, 2, 3) puts pixel (3, 3) on the diagonal at 0x1000; the walk
    // interpolates the left edge to 0x1600 and the span to 0x1000 over five pixels.
    let corners = [
        ([0, 0], 0x1000),
        ([4, 0], 0x1000),
        ([4, 4], 0x1000),
        ([0, 4], 0x1800),
    ];
    assert_eq!(walk_value(&corners, [3, 3]), Some(0x1600 - 3 * 307));
}

#[test]
fn a_polygon_on_one_row_takes_its_columns_as_its_shades() {
    let corners = [([3, 5], 0x4080), ([10, 5], 0x4080), ([6, 5], 0x4080)];
    assert_eq!(walk_value(&corners, [7, 5]), Some(3));
}

#[test]
fn a_pixel_off_the_polygon_takes_the_nearest_row_and_span_end() {
    assert_eq!(walk_value(&RISING, [9, -3]), walk_value(&RISING, [0, 0]));
    assert_eq!(walk_value(&RISING, [-2, 9]), walk_value(&RISING, [0, 4]));
    assert_eq!(walk_value(&RISING, [9, 2]), walk_value(&RISING, [2, 2]));
}

#[test]
fn the_span_step_is_a_signed_word_and_wraps() {
    // 0x9000 - 0 is -0x7000 as a word, so the span steps down through 0.
    assert_eq!(span_value(0, 1, 0x0000, 0x9000, 1), 0xC800);
}

#[test]
fn an_empty_span_gives_its_left_end() {
    assert_eq!(span_value(5, 3, 0x1234, 0x2000, 4), 0x1234);
}

#[test]
fn a_walk_that_never_descends_gives_none() {
    let points = [[0, 0], [0, 1], [0, 2]];
    assert_eq!(
        walk(
            points.len(),
            |i| points.get(i).copied(),
            0,
            Side::Left,
            0,
            1
        ),
        None
    );
}

#[test]
fn a_one_pixel_span_takes_its_left_end() {
    // Row 0 is the apex alone: the right walk starts half a step ahead (0x2400), the left
    // at 0x2000, and a span one pixel wide writes its left end.
    let corners = [([2, 0], 0x2000), ([4, 2], 0x3000), ([0, 2], 0x2000)];
    assert_eq!(walk_value(&corners, [2, 0]), Some(0x2000));
}

#[test]
fn the_filler_covers_both_ends_of_every_row_and_nothing_past_them() {
    // Rows 0 to 4; row 2 spans columns 0 to 2 (`a_rising_right_edge_runs_half_a_step_ahead`).
    for pixel in [[0, 0], [0, 2], [2, 2], [0, 4], [4, 4]] {
        assert_eq!(walk_covers(&RISING, pixel), Some(true), "{pixel:?}");
    }
    for pixel in [[3, 2], [-1, 2], [0, -1], [0, 5], [1, 0]] {
        assert_eq!(walk_covers(&RISING, pixel), Some(false), "{pixel:?}");
    }
}

#[test]
fn a_polygon_on_one_row_covers_its_columns() {
    let corners = [([3, 7], 0x1000), ([6, 7], 0x2000), ([4, 7], 0x1800)];
    assert_eq!(walk_covers(&corners, [3, 7]), Some(true));
    assert_eq!(walk_covers(&corners, [6, 7]), Some(true));
    assert_eq!(walk_covers(&corners, [7, 7]), Some(false));
    assert_eq!(walk_covers(&corners, [4, 8]), Some(false));
}

#[test]
fn a_row_whose_span_is_empty_covers_nothing() {
    // Wound the other way: the right walk (forward) runs down the left side and the left
    // walk (backward) down the right, so row 1's right end lies left of its left end.
    let corners = [([10, 0], 0x1000), ([2, 2], 0x1000), ([18, 2], 0x1000)];
    let (l, r, _, _) = row_ends(&corners, 1).unwrap();
    assert!(r < l, "row 1 spans {l}..={r}");
    assert!((0..=20).all(|x| walk_covers(&corners, [x, 1]) == Some(false)));
}
