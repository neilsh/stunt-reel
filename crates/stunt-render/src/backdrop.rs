//! Space backdrops: the huge black boxes, walls and floors some community films hang round a
//! scene as outer space, which the modern look draws without fog or haze.

use glam::Vec3;
use stunt_core::contracts::{SodModelIr, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE};

/// The least length in metres of a space backdrop's or blackout shadow's longest side.
const MIN_LENGTH: f32 = 1_500.0;
/// The least share of a space backdrop's filled area painted in [`BLACK`].
const MIN_BLACK: f32 = 0.6;
/// The palette entries that are black, or within one DAC step of it.
const BLACK: [u8; 3] = [0, 1, 128];

/// Whether `ir`'s box is at least [`MIN_LENGTH`] long on its longest side, so the modern look
/// draws its ground shadow as a solid black blackout over flat ground.
pub(crate) fn is_blackout_shadow(ir: &SodModelIr) -> bool {
    ir.extent().is_some_and(|e| {
        (Vec3::from_array(e.max) - Vec3::from_array(e.min)).max_element() >= MIN_LENGTH
    })
}

/// Whether `ir` is a space backdrop: at least [`MIN_LENGTH`] long and mostly black. Lines and
/// discs (its stars) count for neither area.
pub(crate) fn is_space_backdrop(ir: &SodModelIr) -> bool {
    if !is_blackout_shadow(ir) {
        return false;
    }
    let (mut black, mut filled) = (0.0, 0.0);
    for corners in ir.indices.as_chunks::<3>().0 {
        let [Some(a), Some(b), Some(c)] = corners.map(|i| ir.vertices.get(i as usize)) else {
            continue;
        };
        if a.flags & (VERTEX_FLAG_LINE | VERTEX_FLAG_DISC) != 0 {
            continue;
        }
        let [p, q, r] = [a, b, c].map(|v| Vec3::from_array(v.position));
        let area = (q - p).cross(r - p).length();
        filled += area;
        if BLACK.contains(&a.palette_index) {
            black += area;
        }
    }
    filled > 0.0 && black >= MIN_BLACK * filled
}

#[cfg(test)]
mod tests {
    use super::*;
    use stunt_core::contracts::SodVertex;

    /// Upright rectangles 1 m apart, each `width` by `height` metres in one palette index.
    fn walls(walls: &[(f32, f32, u8, u8)]) -> SodModelIr {
        let mut ir = SodModelIr::new("WALLS");
        for (z, &(width, height, palette_index, flags)) in (0u8..).zip(walls) {
            let base = u32::try_from(ir.vertices.len()).unwrap();
            for (x, y) in [(0.0, 0.0), (0.0, height), (width, height), (width, 0.0)] {
                ir.vertices.push(SodVertex {
                    position: [x, y, f32::from(z)],
                    normal: [0.0, 0.0, 1.0],
                    palette_index,
                    flags,
                    scenery_class: 0,
                    decal_tie: 0,
                    list_rank: 0,
                    floor_bias: 0.0,
                    true_colour: [0; 4],
                    smooth_normal: [0; 4],
                });
            }
            ir.indices
                .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
        }
        ir
    }

    #[test]
    fn a_huge_mostly_black_shape_is_a_space_backdrop() {
        for index in BLACK {
            assert!(is_space_backdrop(&walls(&[(1_500.0, 10.0, index, 0)])));
        }
        let six_in_ten = [(8_000.0, 600.0, 0, 0), (8_000.0, 400.0, 2, 0)];
        assert!(is_space_backdrop(&walls(&six_in_ten)));
        let half = [(8_000.0, 500.0, 0, 0), (8_000.0, 500.0, 31, 0)];
        assert!(!is_space_backdrop(&walls(&half)));
        assert!(!is_space_backdrop(&walls(&[(10_000.0, 10_000.0, 208, 0)])));
        assert!(!is_space_backdrop(&walls(&[(1_499.0, 1_499.0, 0, 0)])));
        assert!(!is_space_backdrop(&walls(&[])));
    }

    #[test]
    fn lines_and_discs_do_not_count_for_a_space_backdrops_area() {
        for flag in [VERTEX_FLAG_LINE, VERTEX_FLAG_DISC] {
            assert!(!is_space_backdrop(&walls(&[(8_000.0, 10.0, 0, flag)])));
            let starry = [(8_000.0, 10.0, 0, 0), (8_000.0, 90.0, 31, flag)];
            assert!(is_space_backdrop(&walls(&starry)));
        }
    }

    #[test]
    fn a_huge_shape_casts_a_blackout_shadow() {
        assert!(is_blackout_shadow(&walls(&[(1_500.0, 10.0, 31, 0)])));
        assert!(is_blackout_shadow(&walls(&[(2_000.0, 10.0, 208, 0)])));
        assert!(!is_blackout_shadow(&walls(&[(1_499.0, 1_499.0, 0, 0)])));
        assert!(!is_blackout_shadow(&walls(&[])));
    }
}
