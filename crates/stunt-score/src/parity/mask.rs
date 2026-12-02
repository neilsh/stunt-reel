//! Overlay and sky masks, `IoU` and index agreement.

use std::ops::RangeInclusive;

use stunt_core::frame::{
    ASPECT_CORRECTED_HEIGHT, LAYER_NONE, LAYER_OVERLAY, MODE13H_HEIGHT, MODE13H_WIDTH,
};

use super::ssim::rescale_mode13h_frame;

/// First row of the button bar `PLAYONE.EXE` draws over the 3D viewport (rows 185-199).
const UI_BAR_FIRST_ROW: usize = 185;

/// Palette index of the mouse cursor in captured frames.
const CURSOR_INDEX: u8 = 255;

/// Palette indices a captured pixel counts as sky by: elevation bands 227 to 238, down to the
/// horizon (research/formats/concepts/palette-and-shading.md). `PLAYONE.EXE`'s gradient starts at
/// 224, but shapes paint 224 to 226 too, so those count as sky only by position
/// ([`CAPTURE_ZENITH_INDICES`]). This describes captures only; the renderer's sky layout in
/// `stunt-render`'s `sky.rs` is a separate model and is deliberately not shared.
pub(super) const CAPTURE_SKY_INDICES: RangeInclusive<u8> = 227..=238;

/// Palette indices of `PLAYONE.EXE`'s zenith sky above the 227 band, which shapes also
/// paint (research/parity/measurement/method.md section 2.0), so they count as sky only by position:
/// see [`capture_sky_mask`].
pub(super) const CAPTURE_ZENITH_INDICES: RangeInclusive<u8> = 224..=226;

/// Palette index of the sun disc `PLAYONE.EXE` draws over the sky, which shapes also paint,
/// so it counts as sky only by position: see [`capture_sky_mask`].
pub(super) const CAPTURE_SUN_INDEX: u8 = 239;

/// Palette index of the sky drawer's `0xD0` fill below its lowest band, which shapes also
/// paint, so it counts as sky only by position: see [`capture_sky_mask`].
pub(super) const CAPTURE_SKY_FILL_INDEX: u8 = 208;

/// Whether a captured pixel's index is a sky band, whatever its position.
pub(super) fn is_capture_sky(index: u8) -> bool {
    CAPTURE_SKY_INDICES.contains(&index)
}

/// A captured frame's sky: the mask the render is scored against, and the 224 to 226
/// pixels the positional rule counted, which the next frame's runs may overlap.
pub(super) struct CaptureSky {
    /// Every [`CAPTURE_SKY_INDICES`] pixel, every [`CAPTURE_ZENITH_INDICES`] pixel
    /// `zenith` marks, and the [`CAPTURE_SUN_INDEX`] and [`CAPTURE_SKY_FILL_INDEX`] runs
    /// the positional rules count.
    pub(super) sky: Vec<bool>,
    /// The 224 to 226 pixels the full-width or overlapping rule counted.
    pub(super) zenith: Vec<bool>,
}

/// The 4-connected neighbours of `position` in a plane of [`MODE13H_WIDTH`] columns.
fn neighbours(position: usize) -> impl Iterator<Item = usize> {
    let column = position % MODE13H_WIDTH;
    [
        position.checked_sub(MODE13H_WIDTH),
        Some(position + MODE13H_WIDTH),
        (column > 0).then(|| position - 1),
        (column + 1 < MODE13H_WIDTH).then_some(position + 1),
    ]
    .into_iter()
    .flatten()
}

/// Marks every 4-connected run of `index` in `sky` that borders a sky pixel, so a run
/// touching no counted sky stays geometry (research/parity/measurement/method.md section 2.0).
fn mark_runs_bordering_sky(indices: &[u8], index: u8, sky: &mut [bool]) {
    let is_index = |position: usize| indices.get(position) == Some(&index);
    let mut seen = vec![false; indices.len()];
    for seed in 0..indices.len() {
        if !is_index(seed) || seen.get(seed).copied().unwrap_or(true) {
            continue;
        }
        if let Some(cell) = seen.get_mut(seed) {
            *cell = true;
        }
        let mut run = vec![seed];
        let mut stack = vec![seed];
        while let Some(position) = stack.pop() {
            for next in neighbours(position) {
                let next_seen = seen.get(next).copied().unwrap_or(true);
                if next_seen || !is_index(next) {
                    continue;
                }
                if let Some(cell) = seen.get_mut(next) {
                    *cell = true;
                }
                run.push(next);
                stack.push(next);
            }
        }
        let borders_sky = run
            .iter()
            .any(|&position| neighbours(position).any(|next| sky.get(next).is_some_and(|&s| s)));
        if borders_sky {
            for position in run {
                if let Some(cell) = sky.get_mut(position) {
                    *cell = true;
                }
            }
        }
    }
}

/// Marks every row run of [`CAPTURE_SKY_FILL_INDEX`] that has counted sky directly above
/// one of its pixels: the sky drawer's `0xD0` fill lies below the last band, so a run below
/// no sky is shape paint. A level frame counts one row of fill, a banked frame the wedge
/// between the band edge's highest and lowest rows; a frame whose whole viewport is the fill
/// counts it all (research/parity/measurement/method.md section 2.0).
fn mark_sky_fill_runs(indices: &[u8], sky: &mut [bool]) {
    let viewport = indices.len().min(UI_BAR_FIRST_ROW * MODE13H_WIDTH);
    let fills_frame = indices
        .get(..viewport)
        .is_some_and(|viewport| viewport.iter().all(|&i| i == CAPTURE_SKY_FILL_INDEX));
    if fills_frame {
        for (position, &index) in indices.iter().enumerate() {
            if index == CAPTURE_SKY_FILL_INDEX
                && let Some(cell) = sky.get_mut(position)
            {
                *cell = true;
            }
        }
        return;
    }
    // The runs are judged against the sky counted before this pass, so a marked run does
    // not make the run below it sky.
    let counted = sky.to_vec();
    let is_fill = |position: usize| indices.get(position) == Some(&CAPTURE_SKY_FILL_INDEX);
    for row_start in (0..indices.len()).step_by(MODE13H_WIDTH) {
        let mut column = 0;
        while column < MODE13H_WIDTH {
            let position = row_start + column;
            if !is_fill(position) {
                column += 1;
                continue;
            }
            let first = column;
            while column < MODE13H_WIDTH && is_fill(row_start + column) {
                column += 1;
            }
            let touches = row_start >= MODE13H_WIDTH
                && (first..column).any(|c| {
                    counted
                        .get(row_start - MODE13H_WIDTH + c)
                        .is_some_and(|&s| s)
                });
            if touches {
                for c in first..column {
                    if let Some(cell) = sky.get_mut(row_start + c) {
                        *cell = true;
                    }
                }
            }
        }
    }
}

/// Sky pixels of a captured plane, rows of [`MODE13H_WIDTH`]: every
/// [`CAPTURE_SKY_INDICES`] pixel, and every [`CAPTURE_ZENITH_INDICES`] run that is the
/// full-width rule (it reaches row 0 and both side columns) or overlaps `previous_zenith`,
/// a 224 to 226 pixel the previous captured frame counted by this rule; then every
/// [`CAPTURE_SUN_INDEX`] run bordering that sky, and every [`CAPTURE_SKY_FILL_INDEX`] run
/// below it (research/parity/measurement/method.md section 2.0).
pub(super) fn capture_sky_mask(indices: &[u8], previous_zenith: Option<&[bool]>) -> CaptureSky {
    let is_zenith = |position: usize| {
        indices
            .get(position)
            .is_some_and(|index| CAPTURE_ZENITH_INDICES.contains(index))
    };
    let mut sky: Vec<bool> = indices.iter().map(|&index| is_capture_sky(index)).collect();
    let mut zenith = vec![false; indices.len()];
    let mut seen = vec![false; indices.len()];
    let visit = |seen: &mut [bool], position: usize| {
        is_zenith(position)
            && seen
                .get_mut(position)
                .is_some_and(|cell| !std::mem::replace(cell, true))
    };
    for seed in 0..indices.len() {
        if !visit(&mut seen, seed) {
            continue;
        }
        let mut run = vec![seed];
        let mut stack = vec![seed];
        while let Some(position) = stack.pop() {
            for next in neighbours(position) {
                if visit(&mut seen, next) {
                    run.push(next);
                    stack.push(next);
                }
            }
        }
        let touches = |column: usize| run.iter().any(|&p| p % MODE13H_WIDTH == column);
        let full_width =
            run.iter().any(|&p| p < MODE13H_WIDTH) && touches(0) && touches(MODE13H_WIDTH - 1);
        let overlaps = previous_zenith.is_some_and(|previous| {
            run.iter()
                .any(|&p| previous.get(p).is_some_and(|&is_sky| is_sky))
        });
        if full_width || overlaps {
            for position in run {
                if let Some(cell) = sky.get_mut(position) {
                    *cell = true;
                }
                if let Some(cell) = zenith.get_mut(position) {
                    *cell = true;
                }
            }
        }
    }
    mark_runs_bordering_sky(indices, CAPTURE_SUN_INDEX, &mut sky);
    mark_sky_fill_runs(indices, &mut sky);
    CaptureSky { sky, zenith }
}

/// The sky of each captured plane in order, carrying each plane's counted 224 to 226
/// pixels to the next (see [`capture_sky_mask`]).
pub(super) fn capture_skies(planes: &[Vec<u8>]) -> Vec<CaptureSky> {
    let mut skies = Vec::with_capacity(planes.len());
    let mut previous_zenith: Option<Vec<bool>> = None;
    for indices in planes {
        let sky = capture_sky_mask(indices, previous_zenith.as_deref());
        previous_zenith = Some(sky.zenith.clone());
        skies.push(sky);
    }
    skies
}

/// Pixels of a captured frame covered by the UI overlay: the button bar rows and the
/// cursor. Scoring leaves them out because the renderer does not draw them.
///
/// The cursor and the credits ink are both palette index 255. On a tick whose render
/// record says the film shows credits (`credits_drawn`) index 255 stays in play, so the
/// ink is scored; otherwise it is masked as the cursor. The flag comes from the film, not
/// from the render's pixels, so a render that misplaces or loses its credits is scored on
/// the ink it got wrong instead of masking it away.
pub(super) fn ui_overlay_mask(indices: &[u8], credits_drawn: bool) -> Vec<bool> {
    indices
        .iter()
        .enumerate()
        .map(|(position, &index)| {
            position / MODE13H_WIDTH >= UI_BAR_FIRST_ROW
                || (index == CURSOR_INDEX && !credits_drawn)
        })
        .collect()
}

/// True when a render's layer plane holds credits pixels: any [`LAYER_OVERLAY`] pixel.
/// Diagnostic only: the mask keys on the record's flag.
pub(super) fn overlay_drawn(render_layers: &[u16]) -> bool {
    render_layers
        .iter()
        .any(|&layer| u32::from(layer) == LAYER_OVERLAY)
}

/// Stretches a 320x200 mask to the 320x240 raster with the same row mapping as the frames.
pub(super) fn rescale_mask(mask: &[bool]) -> Vec<bool> {
    let plane: Vec<f32> = mask.iter().map(|&m| f32::from(u8::from(m))).collect();
    rescale_mode13h_frame(
        &plane,
        MODE13H_WIDTH,
        MODE13H_HEIGHT,
        ASPECT_CORRECTED_HEIGHT,
    )
    .into_iter()
    .map(|v| v > 0.5)
    .collect()
}

/// Fraction of non-`overlay` pixels where both index planes agree.
pub(super) fn index_agreement(reference: &[u8], render: &[u8], overlay: &[bool]) -> f32 {
    let (mut equal, mut total) = (0usize, 0usize);
    for ((a, b), &masked) in reference.iter().zip(render).zip(overlay) {
        if masked {
            continue;
        }
        total += 1;
        equal += usize::from(a == b);
    }
    if total == 0 {
        1.0
    } else {
        equal as f32 / total as f32
    }
}

/// Intersection-over-union of the non-sky masks of a capture and a render, skipping
/// `overlay` pixels. `sky` is the capture's [`capture_sky_mask`]; the render is filled
/// where its layer plane is not [`stunt_core::frame::LAYER_NONE`].
pub(super) fn mask_iou_planes(sky: &[bool], render_layers: &[u16], overlay: &[bool]) -> f32 {
    let (mut intersection, mut union) = (0usize, 0usize);
    for ((&is_sky, layer), &masked) in sky.iter().zip(render_layers).zip(overlay) {
        if masked {
            continue;
        }
        let reference_filled = !is_sky;
        let test_filled = u32::from(*layer) != LAYER_NONE;
        intersection += usize::from(reference_filled && test_filled);
        union += usize::from(reference_filled || test_filled);
    }
    if union == 0 {
        1.0
    } else {
        intersection as f32 / union as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_mask_covers_the_button_bar_rows_and_cursor_pixels() {
        let mut indices = vec![7u8; MODE13H_WIDTH * MODE13H_HEIGHT];
        indices[100 * MODE13H_WIDTH + 160] = CURSOR_INDEX;
        let mask = ui_overlay_mask(&indices, false);
        assert!(mask[100 * MODE13H_WIDTH + 160]);
        assert!(!mask[100 * MODE13H_WIDTH + 161]);
        assert!(!mask[(UI_BAR_FIRST_ROW - 1) * MODE13H_WIDTH]);
        assert!(mask[UI_BAR_FIRST_ROW * MODE13H_WIDTH]);
        assert!(mask[MODE13H_WIDTH * MODE13H_HEIGHT - 1]);
        let rescaled = rescale_mask(&mask);
        assert_eq!(rescaled.len(), MODE13H_WIDTH * ASPECT_CORRECTED_HEIGHT);
        // Row 185 of 200 stretches to row 222 of 240.
        assert!(rescaled[222 * MODE13H_WIDTH]);
        assert!(!rescaled[221 * MODE13H_WIDTH]);
    }

    #[test]
    fn credits_ink_is_scored_on_a_tick_whose_film_shows_credits() {
        let mut indices = vec![7u8; MODE13H_WIDTH * MODE13H_HEIGHT];
        let ink = 100 * MODE13H_WIDTH + 160;
        indices[ink] = CURSOR_INDEX;
        let mut layers = vec![0u16; indices.len()];
        assert!(!overlay_drawn(&layers));
        assert!(ui_overlay_mask(&indices, false)[ink]);
        layers[50 * MODE13H_WIDTH] = u16::try_from(LAYER_OVERLAY).unwrap();
        assert!(overlay_drawn(&layers));
        // The film's flag keeps the ink, whatever the render drew.
        let mask = ui_overlay_mask(&indices, true);
        assert!(!mask[ink]);
        // The button bar stays masked either way.
        assert!(mask[UI_BAR_FIRST_ROW * MODE13H_WIDTH]);
    }

    #[test]
    fn index_agreement_counts_equal_indices_outside_the_overlay() {
        let reference = [1u8, 2, 3, 4];
        let render = [1u8, 9, 3, 9];
        let overlay = [false, false, false, true];
        // Three counted pixels, two equal.
        assert!((index_agreement(&reference, &render, &overlay) - 2.0 / 3.0).abs() < 1e-6);
        assert_eq!(index_agreement(&reference, &render, &[true; 4]), 1.0);
    }

    #[test]
    fn every_sky_band_counts_as_sky_and_nothing_else_does() {
        for index in 0..=255u8 {
            assert_eq!(
                is_capture_sky(index),
                (227..=238).contains(&index),
                "{index}"
            );
        }
        // The zenith bands 224-226, the sun disc 239 and the sky fill 208 count as sky
        // only by position: shapes paint them too (capture_sky_mask, method.md 2.0).
        assert!(!is_capture_sky(224) && !is_capture_sky(226));
        assert!(!is_capture_sky(CAPTURE_SUN_INDEX) && !is_capture_sky(CAPTURE_SKY_FILL_INDEX));
    }

    /// A plane of `rows` full rows of `fill`.
    fn plane(rows: usize, fill: u8) -> Vec<u8> {
        vec![fill; rows * MODE13H_WIDTH]
    }

    #[test]
    fn full_width_zenith_rows_from_row_0_are_sky() {
        // bomb ticks 606-1002: the top rows are 226 across the frame, above 227.
        let mut indices = plane(6, 40);
        indices[..2 * MODE13H_WIDTH].fill(226);
        indices[2 * MODE13H_WIDTH..3 * MODE13H_WIDTH].fill(227);
        let sky = capture_sky_mask(&indices, None).sky;
        assert!(sky[..3 * MODE13H_WIDTH].iter().all(|&s| s));
        assert!(!sky[3 * MODE13H_WIDTH..].iter().any(|&s| s));
    }

    #[test]
    fn a_zenith_run_bending_round_an_actor_is_sky_where_it_connects() {
        // Row 0 is zenith from side to side; below it the run steps down column 0.
        let mut indices = plane(4, 40);
        indices[..MODE13H_WIDTH].fill(225);
        indices[MODE13H_WIDTH] = 224;
        indices[2 * MODE13H_WIDTH] = 226;
        indices[2 * MODE13H_WIDTH + 50] = 226;
        let sky = capture_sky_mask(&indices, None).sky;
        assert!(sky[MODE13H_WIDTH] && sky[2 * MODE13H_WIDTH]);
        // An isolated 226 below is not part of the run.
        assert!(!sky[2 * MODE13H_WIDTH + 50]);
    }

    #[test]
    fn zenith_paint_clipped_by_row_0_stays_geometry() {
        // traintnl tick 265: a window at 224 cut off by the top edge, not full width.
        let mut indices = plane(4, 40);
        for row in 0..3 {
            indices[row * MODE13H_WIDTH + 30..row * MODE13H_WIDTH + 42].fill(224);
        }
        assert!(!capture_sky_mask(&indices, None).sky.iter().any(|&s| s));
    }

    #[test]
    fn zenith_paint_beside_a_sky_band_stays_geometry() {
        // location tick 1090: a helicopter window's 226 edge borders its 227-238
        // gradient; and bomb's 224 emblem on a wall, away from row 0.
        let mut indices = plane(6, 40);
        indices[2 * MODE13H_WIDTH + 10] = 230;
        indices[2 * MODE13H_WIDTH + 11] = 226;
        for row in 3..5 {
            indices[row * MODE13H_WIDTH + 100..row * MODE13H_WIDTH + 104].fill(224);
        }
        let sky = capture_sky_mask(&indices, None).sky;
        assert!(sky[2 * MODE13H_WIDTH + 10]);
        assert_eq!(sky.iter().filter(|&&s| s).count(), 1);
    }

    #[test]
    fn zenith_runs_do_not_wrap_across_rows() {
        // Row 0 is zenith except its last pixel, which wrapping would reach from
        // row 1's first pixel; the run reaches column 0 only, so it stays geometry.
        let mut indices = plane(3, 40);
        indices[..MODE13H_WIDTH - 1].fill(224);
        indices[MODE13H_WIDTH] = 224;
        indices[2 * MODE13H_WIDTH - 1] = 224;
        assert!(!capture_sky_mask(&indices, None).sky.iter().any(|&s| s));
    }

    #[test]
    fn zenith_sky_cut_off_from_row_0_is_sky_when_it_overlaps_the_previous_frame() {
        // balloon: the balloon cuts the zenith off from row 0, and the run it leaves
        // overlaps the sky the previous captured frame counted there.
        let mut indices = plane(6, 40);
        for row in 1..3 {
            indices[row * MODE13H_WIDTH + 100..row * MODE13H_WIDTH + 120].fill(225);
        }
        assert!(!capture_sky_mask(&indices, None).sky.iter().any(|&s| s));
        let mut previous = vec![false; indices.len()];
        // The previous frame counted sky where this frame paints a zenith 225.
        previous[2 * MODE13H_WIDTH + 110] = true;
        let sky = capture_sky_mask(&indices, Some(&previous)).zenith;
        for row in 1..3 {
            assert!(
                sky[row * MODE13H_WIDTH + 100..row * MODE13H_WIDTH + 120]
                    .iter()
                    .all(|&s| s)
            );
        }
        assert_eq!(sky.iter().filter(|&&s| s).count(), 40);
    }

    #[test]
    fn zenith_sky_cut_off_from_a_side_is_sky_when_it_overlaps_the_previous_frame() {
        // A run reaching row 0 but not both sides is shape paint until the previous
        // frame counted sky on one of its pixels.
        let mut indices = plane(4, 40);
        for row in 0..2 {
            indices[row * MODE13H_WIDTH..row * MODE13H_WIDTH + 8].fill(224);
        }
        assert!(!capture_sky_mask(&indices, None).sky.iter().any(|&s| s));
        let mut previous = vec![false; indices.len()];
        previous[5] = true;
        let sky = capture_sky_mask(&indices, Some(&previous)).zenith;
        assert_eq!(sky.iter().filter(|&&s| s).count(), 16);
    }

    #[test]
    fn zenith_paint_the_previous_frame_did_not_count_stays_geometry() {
        let mut indices = plane(4, 40);
        for row in 0..2 {
            indices[row * MODE13H_WIDTH..row * MODE13H_WIDTH + 8].fill(224);
        }
        let mut previous = vec![false; indices.len()];
        previous[2 * MODE13H_WIDTH + 50] = true;
        assert!(
            !capture_sky_mask(&indices, Some(&previous))
                .zenith
                .iter()
                .any(|&s| s)
        );
    }

    #[test]
    fn a_sun_disc_beside_a_sky_band_is_sky_and_one_in_geometry_is_not() {
        let mut indices = plane(6, 40);
        // A band across row 0; the disc hangs from it in rows 1 and 2.
        indices[..MODE13H_WIDTH].fill(230);
        for row in 1..3 {
            indices[row * MODE13H_WIDTH + 100..row * MODE13H_WIDTH + 106].fill(CAPTURE_SUN_INDEX);
        }
        // The same index on the ground, touching no counted sky.
        for row in 4..6 {
            indices[row * MODE13H_WIDTH + 200..row * MODE13H_WIDTH + 204].fill(CAPTURE_SUN_INDEX);
        }
        let sky = capture_sky_mask(&indices, None).sky;
        for row in 1..3 {
            assert!(
                sky[row * MODE13H_WIDTH + 100..row * MODE13H_WIDTH + 106]
                    .iter()
                    .all(|&s| s)
            );
        }
        assert!(!sky[4 * MODE13H_WIDTH + 200]);
        assert!(!is_capture_sky(CAPTURE_SUN_INDEX));
    }

    #[test]
    fn a_sun_disc_inside_the_counted_zenith_is_sky() {
        // balloon ticks 12 to 200: the whole sky is 224, the full-width rule counts it,
        // and the disc hangs in it.
        let mut indices = plane(4, 40);
        indices[..MODE13H_WIDTH].fill(224);
        for row in 1..3 {
            indices[row * MODE13H_WIDTH + 100..row * MODE13H_WIDTH + 106].fill(CAPTURE_SUN_INDEX);
        }
        let sky = capture_sky_mask(&indices, None).sky;
        for row in 1..3 {
            assert!(
                sky[row * MODE13H_WIDTH + 100..row * MODE13H_WIDTH + 106]
                    .iter()
                    .all(|&s| s)
            );
        }
    }

    #[test]
    fn a_sky_fill_run_below_the_last_band_is_sky_and_fill_in_geometry_is_not() {
        let mut indices = plane(5, 40);
        indices[..MODE13H_WIDTH].fill(238);
        indices[MODE13H_WIDTH..2 * MODE13H_WIDTH].fill(CAPTURE_SKY_FILL_INDEX);
        // The same index inside the ground, touching no counted sky.
        for row in 3..5 {
            indices[row * MODE13H_WIDTH + 100..row * MODE13H_WIDTH + 104]
                .fill(CAPTURE_SKY_FILL_INDEX);
        }
        let sky = capture_sky_mask(&indices, None).sky;
        assert!(sky[MODE13H_WIDTH..2 * MODE13H_WIDTH].iter().all(|&s| s));
        assert!(!sky[3 * MODE13H_WIDTH + 100]);
        assert!(!sky[4 * MODE13H_WIDTH + 100]);
        assert!(!is_capture_sky(CAPTURE_SKY_FILL_INDEX));
    }

    #[test]
    fn a_frame_that_is_only_the_sky_fill_is_sky() {
        // A view looking down with no edge on screen is one 0xD0 fill.
        let indices = plane(4, CAPTURE_SKY_FILL_INDEX);
        assert!(capture_sky_mask(&indices, None).sky.iter().all(|&s| s));
    }

    #[test]
    fn a_level_band_counts_one_row_of_fill() {
        // A fill strip two rows tall under a level band: only the row touching the band
        // counts, so the second row stays geometry.
        let mut indices = plane(4, 40);
        indices[..MODE13H_WIDTH].fill(238);
        indices[MODE13H_WIDTH..3 * MODE13H_WIDTH].fill(CAPTURE_SKY_FILL_INDEX);
        let sky = capture_sky_mask(&indices, None).sky;
        assert!(sky[MODE13H_WIDTH..2 * MODE13H_WIDTH].iter().all(|&s| s));
        assert!(!sky[2 * MODE13H_WIDTH..3 * MODE13H_WIDTH].iter().any(|&s| s));
    }

    #[test]
    fn a_fill_run_below_a_counted_fill_run_does_not_cascade() {
        // Row 2's run touches only row 1's fill, counted in the same pass.
        let mut indices = plane(4, 40);
        indices[..MODE13H_WIDTH].fill(238);
        indices[MODE13H_WIDTH..2 * MODE13H_WIDTH].fill(CAPTURE_SKY_FILL_INDEX);
        indices[2 * MODE13H_WIDTH + 10..2 * MODE13H_WIDTH + 20].fill(CAPTURE_SKY_FILL_INDEX);
        let sky = capture_sky_mask(&indices, None).sky;
        assert!(sky[MODE13H_WIDTH + 15]);
        assert!(!sky[2 * MODE13H_WIDTH + 15]);
    }

    #[test]
    fn a_banked_band_edge_counts_the_fill_wedge_below_it() {
        // Row r is band left of column 300 - 40r and fill right of it: each row's fill run
        // touches the band above at the edge column, so the whole run counts out to the
        // frame side, rows below the edge's highest pixel included.
        let mut indices = plane(8, 40);
        for row in 0..7 {
            let edge = 300 - 40 * row;
            indices[row * MODE13H_WIDTH..row * MODE13H_WIDTH + edge].fill(238);
            indices[row * MODE13H_WIDTH + edge..(row + 1) * MODE13H_WIDTH]
                .fill(CAPTURE_SKY_FILL_INDEX);
        }
        let sky = capture_sky_mask(&indices, None).sky;
        for row in 1..7 {
            let edge = 300 - 40 * row;
            assert!(
                sky[row * MODE13H_WIDTH + edge..(row + 1) * MODE13H_WIDTH]
                    .iter()
                    .all(|&s| s),
                "row {row}"
            );
        }
        assert!(!sky[7 * MODE13H_WIDTH + 319]);
    }

    #[test]
    fn a_sun_disc_touching_sky_only_diagonally_is_geometry() {
        // Runs are 4-connected: the disc pixel's only sky neighbour is a corner.
        let mut indices = plane(3, 40);
        indices[..100].fill(230);
        indices[MODE13H_WIDTH + 100] = CAPTURE_SUN_INDEX;
        assert!(!capture_sky_mask(&indices, None).sky[MODE13H_WIDTH + 100]);
    }

    #[test]
    fn a_sun_disc_beside_a_carried_zenith_is_sky() {
        // The zenith run is cut off from row 0 and counts by overlapping the previous
        // frame's counted zenith; the disc beside it counts through it.
        let mut indices = plane(6, 40);
        for row in 1..3 {
            indices[row * MODE13H_WIDTH + 100..row * MODE13H_WIDTH + 120].fill(225);
            indices[row * MODE13H_WIDTH + 120..row * MODE13H_WIDTH + 124].fill(CAPTURE_SUN_INDEX);
        }
        assert!(!capture_sky_mask(&indices, None).sky[MODE13H_WIDTH + 121]);
        let mut previous = vec![false; indices.len()];
        previous[2 * MODE13H_WIDTH + 110] = true;
        let sky = capture_sky_mask(&indices, Some(&previous)).sky;
        for row in 1..3 {
            assert!(
                sky[row * MODE13H_WIDTH + 120..row * MODE13H_WIDTH + 124]
                    .iter()
                    .all(|&s| s)
            );
        }
    }

    #[test]
    fn the_capture_sky_carry_runs_through_consecutive_frames() {
        // Frame 1: a full-width row 0 with a column at 50 down to row 3, so the
        // full-width rule counts the column and it can seed the next frame.
        let mut first = plane(4, 40);
        first[..MODE13H_WIDTH].fill(225);
        for row in 1..4 {
            first[row * MODE13H_WIDTH + 50] = 226;
        }
        // Frame 2: a run cut off from row 0 that overlaps frame 1's counted column.
        let mut second = plane(4, 40);
        second[3 * MODE13H_WIDTH + 50..3 * MODE13H_WIDTH + 61].fill(225);
        assert!(!capture_sky_mask(&second, None).sky.iter().any(|&s| s));
        // Frame 3: a run overlapping only frame 2's overlap-counted run.
        let mut third = plane(4, 40);
        third[3 * MODE13H_WIDTH + 60..3 * MODE13H_WIDTH + 70].fill(224);
        let skies = capture_skies(&[first, second, third]);
        assert!(skies[0].zenith[3 * MODE13H_WIDTH + 50]);
        assert!(
            skies[1].zenith[3 * MODE13H_WIDTH + 50..3 * MODE13H_WIDTH + 61]
                .iter()
                .all(|&s| s)
        );
        assert!(
            skies[2].zenith[3 * MODE13H_WIDTH + 60..3 * MODE13H_WIDTH + 70]
                .iter()
                .all(|&s| s)
        );
    }

    #[test]
    fn the_first_captured_frame_has_no_previous_frame_to_carry_from() {
        let mut indices = plane(4, 40);
        indices[2 * MODE13H_WIDTH + 100..2 * MODE13H_WIDTH + 120].fill(225);
        let skies = capture_skies(std::slice::from_ref(&indices));
        assert!(!skies[0].sky.iter().any(|&s| s));
    }

    #[test]
    fn a_previous_frame_band_pixel_does_not_seed_the_carry() {
        // Frame 1's band 230 is where frame 2 paints a run cut off from row 0; the
        // carry holds only the counted 224 to 226 pixels, so the run stays geometry.
        let mut first = plane(4, 40);
        first[2 * MODE13H_WIDTH + 110] = 230;
        let mut second = plane(4, 40);
        second[2 * MODE13H_WIDTH + 100..2 * MODE13H_WIDTH + 120].fill(225);
        let skies = capture_skies(&[first, second]);
        assert!(skies[0].sky[2 * MODE13H_WIDTH + 110]);
        assert!(!skies[0].zenith.iter().any(|&s| s));
        assert!(!skies[1].sky.iter().any(|&s| s));
    }

    #[test]
    fn layer_mask_iou_fills_the_render_side_where_a_layer_covers() {
        let reference = [227u8, 238, 7, 7];
        let layers = [0u16, 1, 1, 0];
        // Reference fills pixels 2 and 3 (227 and 238 are sky bands); the render fills
        // pixels 1 and 2.
        let sky = capture_sky_mask(&reference, None).sky;
        let iou = mask_iou_planes(&sky, &layers, &[false; 4]);
        assert!((iou - 1.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn every_sky_band_of_one_capture_is_masked_out() {
        // A capture whose sky spans several bands, with no render geometry: before the
        // band rule only the modal band counted as sky and the rest scored as misses.
        let reference = [227u8, 230, 233, 238, 40];
        let sky = capture_sky_mask(&reference, None).sky;
        let layers = [0u16; 5];
        let iou = mask_iou_planes(&sky, &layers, &[false; 5]);
        // Only pixel 4 is filled (reference only), so the union is 1 and IoU is 0.
        assert_eq!(iou, 0.0);
        let layers = [0u16, 0, 0, 0, 1];
        assert_eq!(mask_iou_planes(&sky, &layers, &[false; 5]), 1.0);
    }
}
