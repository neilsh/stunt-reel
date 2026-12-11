//! Gates on the committed sand3d pack (`assets/packs/sand3d/`, ADR 0069): each model as the
//! loader reads it fills its prop's box, stands on the ground, keeps within its triangle budget
//! and the palette, and the pack within its triangle total
//! (`work/2026-12/2394_shape-packs/plan.md` § Gates).

use crate::prop_assets::snap_distance;
use stunt_core::contracts::MODE_13H_PALETTE;

/// The colours of the trial programs whose sheets the owner saw (the sand3d-eval trial's
/// `fitted.py`, `hard.py`, `buildings.py`, `camera_truck.py`, `heli_edit.py`, `rv_edit.py` and
/// `water_tower_edit.py`: every `#rrggbb` literal), less each true yellow (`OKLab` hue 75-115
/// degrees, chroma at least 0.12): the island palette has no true yellow, so a yellow part is
/// recoloured in its program, and a yellow here would set the bar loose. That drops `#f0b818`
/// (the school bus body) and `#c8a030`. Colour choices, not game bytes.
const TRIAL_COLOURS: [[u8; 3]; 84] = [
    [0, 0, 0],
    [30, 26, 26],
    [30, 30, 30],
    [30, 155, 230],
    [32, 32, 32],
    [34, 34, 34],
    [41, 35, 35],
    [41, 36, 36],
    [42, 38, 38],
    [42, 42, 42],
    [42, 74, 154],
    [42, 79, 154],
    [43, 43, 43],
    [51, 51, 51],
    [54, 54, 54],
    [54, 75, 83],
    [55, 51, 52],
    [58, 42, 32],
    [58, 52, 52],
    [58, 58, 58],
    [58, 58, 90],
    [58, 61, 66],
    [69, 69, 69],
    [70, 70, 70],
    [74, 62, 58],
    [74, 74, 74],
    [76, 106, 30],
    [79, 64, 55],
    [79, 106, 82],
    [85, 85, 85],
    [88, 88, 88],
    [90, 76, 72],
    [90, 106, 58],
    [95, 107, 82],
    [98, 102, 90],
    [102, 102, 102],
    [106, 94, 90],
    [106, 96, 96],
    [106, 106, 58],
    [106, 138, 122],
    [107, 95, 95],
    [107, 107, 107],
    [108, 122, 138],
    [119, 119, 116],
    [122, 58, 30],
    [122, 90, 60],
    [131, 127, 124],
    [136, 135, 127],
    [136, 136, 136],
    [138, 106, 62],
    [138, 116, 112],
    [138, 124, 120],
    [138, 126, 122],
    [138, 138, 90],
    [143, 138, 134],
    [153, 64, 64],
    [153, 151, 139],
    [153, 153, 153],
    [154, 154, 154],
    [155, 120, 79],
    [155, 151, 149],
    [155, 156, 152],
    [160, 32, 74],
    [160, 154, 150],
    [163, 158, 152],
    [163, 163, 162],
    [164, 156, 156],
    [170, 170, 170],
    [175, 173, 172],
    [180, 174, 174],
    [182, 176, 170],
    [184, 154, 98],
    [184, 188, 200],
    [187, 187, 187],
    [192, 32, 32],
    [192, 40, 60],
    [192, 42, 90],
    [201, 168, 92],
    [216, 210, 196],
    [222, 222, 211],
    [230, 230, 230],
    [232, 199, 122],
    [240, 138, 176],
    [242, 242, 242],
];

/// The farthest a sand3d model's colour may lie from the palette entry it snaps to
/// ([`snap_distance`]): the farthest of [`TRIAL_COLOURS`], rounded up in the third decimal.
/// Set by `#1e9be6` (0.0848); the next are `#f08ab0` (0.0638) and `#3a3a5a` (0.0585).
const PALETTE_BAR: f32 = 0.085;

/// [`PALETTE_BAR`] rounded up from the farthest trial colour.
#[test]
fn the_palette_bar_is_the_worst_trial_colour() {
    let mut far: Vec<(f32, [u8; 3])> = TRIAL_COLOURS
        .iter()
        .map(|&c| (snap_distance(c.map(f32::from), &MODE_13H_PALETTE), c))
        .collect();
    far.sort_by(|a, b| b.0.total_cmp(&a.0));
    assert!((PALETTE_BAR - (far[0].0 * 1000.0).ceil() / 1000.0).abs() < 1e-6);
}
