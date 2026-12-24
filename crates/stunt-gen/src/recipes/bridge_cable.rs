//! The `bridge` recipe's `cable`: half of a suspension bridge's main cable.
//!
//! The strand rises toward `+z` on a parabola from the bottom of its box to the top,
//! swept as one hexagonal loft in constant-`z` rings so both ends butt flat against
//! their neighbours. A hanger rod drops from it to the floor of the box, where the deck's
//! edge is, with a lamp at its foot, and five fatter collars follow the curve's slope along
//! it. The lowest collar's hanger would be too short to draw. A budget too small for all the
//! collars, as a far row's is, draws none of them.

use crate::parts::cable::strut;
use crate::prelude::*;
use crate::solid::SideShading;

/// Strand half-height in `y`, metres: the first ring's lowest point is `ymin` and the
/// last ring's highest is `ymax`.
const HALF: f32 = 0.16;
/// Band half-height in `y`, metres.
const BAND_HALF_HEIGHT: f32 = 0.22;
/// Band half-length along `z`, metres (each band is 0.5 m long).
const BAND_HALF_LENGTH: f32 = 0.25;
/// Strand half-width as a share of the box half-width.
const STRAND_WIDTH_SHARE: f32 = 0.7;
/// Segments of the curve the strand is swept along.
const SEGMENTS: usize = 8;
/// Darker steel grey of the cable bands.
const BAND_COLOUR: Colour = Colour::rgb(116, 112, 112);
/// Hanger rod half-thickness, metres: the whole of the box's narrow width.
const HANGER_HALF: f32 = 0.05;
/// The shortest hanger drawn, metres; at the sag's foot the cable already meets the deck.
const HANGER_MIN: f32 = 0.3;
/// The palette entry of the lamp at a hanger's foot: white, as the bridge's lamps show in films.
const LAMP_INDEX: u8 = 219;
/// Band positions as shares `s` along the box length.
const BAND_S: [f32; 5] = [0.1, 0.3, 0.5, 0.7, 0.9];
/// Hexagon corners as `[across, up]` shares of the half-width and half-height:
/// pointed top and bottom, vertical sides left and right.
const HEX: [[f32; 2]; 6] = [
    [0.0, 1.0],
    [1.0, 0.5],
    [1.0, -0.5],
    [0.0, -1.0],
    [-1.0, -0.5],
    [-1.0, 0.5],
];

/// The curve's height at share `s` along `z`, clamped into the box's `y` span.
fn curve_y(s: f32, y_lo: f32, y_hi: f32) -> f32 {
    let y0 = y_lo + HALF;
    let y1 = y_hi - HALF;
    (y0 + (y1 - y0) * s * s).clamp(y_lo, y_hi)
}

/// One hexagonal ring at constant `z`, centred on `(cx, cy)` and clamped into `bounds`.
fn hex_ring(bounds: Box3, cx: f32, cy: f32, z: f32, half_w: f32, half_h: f32) -> Vec<[f32; 3]> {
    let [x_lo, y_lo, _] = bounds.min();
    let [x_hi, y_hi, _] = bounds.max();
    HEX.iter()
        .map(|&[across, up]| {
            [
                (cx + across * half_w).clamp(x_lo, x_hi),
                (cy + up * half_h).clamp(y_lo, y_hi),
                z,
            ]
        })
        .collect()
}

/// Adds the half cable.
pub(super) fn cable(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [x1, y1, z1] = bounds.max();
    let width = x1 - x0;
    let length = z1 - z0;
    let cx = f32::midpoint(x0, x1);

    // The strand: one hexagonal loft of SEGMENTS bands along the parabola, in
    // constant-z rings so both ends butt flat and reach ymin / ymax exactly.
    let strand_half_w = STRAND_WIDTH_SHARE * (width / 2.0);
    let rings: Vec<Vec<[f32; 3]>> = (0..=SEGMENTS)
        .map(|i| {
            let s = i as f32 / SEGMENTS as f32;
            let z = z0 + s * length;
            hex_ring(bounds, cx, curve_y(s, y0, y1), z, strand_half_w, HALF)
        })
        .collect();
    if let Ok(strand) = Solid::loft(&rings, Caps::Both, SideShading::Smooth) {
        m.try_add_solid(budget, strand, swatch::CHROME, Look::Smooth);
    }

    // Hangers: a rod under each collar's place to the deck, then the lamp at its foot.
    let hanger_half = HANGER_HALF.min(width / 2.0);
    for &s in &BAND_S {
        let z = z0 + s * length;
        let top = curve_y(s, y0, y1);
        if top - y0 < HANGER_MIN {
            continue;
        }
        let foot = [cx, y0, z];
        if m.try_add(budget, strut(foot, [cx, top, z], hanger_half, BAND_COLOUR)) {
            m.lamp(foot, LAMP_INDEX);
        }
    }

    // Cable bands: short fatter sleeves centred on the curve, following its slope,
    // spanning the box in x; all of them or none, so a far cable is evenly plain.
    let band_half_w = width / 2.0;
    let mut bands = Model::new();
    for &s_centre in &BAND_S {
        let z_centre = z0 + s_centre * length;
        let band_rings: Vec<Vec<[f32; 3]>> = [-BAND_HALF_LENGTH, BAND_HALF_LENGTH]
            .iter()
            .map(|&dz| {
                let z = (z_centre + dz).clamp(z0, z1);
                let s = if length > 0.0 { (z - z0) / length } else { 0.0 };
                hex_ring(
                    bounds,
                    cx,
                    curve_y(s, y0, y1),
                    z,
                    band_half_w,
                    BAND_HALF_HEIGHT,
                )
            })
            .collect();
        if let Ok(band) = Solid::loft(&band_rings, Caps::Both, SideShading::Faceted) {
            bands.add(band, BAND_COLOUR, Look::Flat);
        }
    }
    m.try_add(budget, bands);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cable's box: 0.1 m wide, 8 m tall and 32 m long, centred as `finish` settles it.
    fn cable_box() -> Box3 {
        Box3::try_new([-0.05, 0.0, -16.0], [0.05, 8.0, 16.0]).expect("the cable box")
    }

    /// Builds the cable in `bounds` under `tris`.
    fn built(bounds: Box3, tris: u32) -> Model {
        let mut m = Model::new();
        let mut budget = Budget(tris);
        cable(bounds, &mut budget, &mut m);
        m
    }

    #[test]
    fn the_cable_rises_from_the_low_end_to_the_high_end() {
        let bounds = cable_box();
        let [_, y_lo, z_lo] = bounds.min();
        let [_, y_hi, z_hi] = bounds.max();
        let m = built(bounds, 2000);
        assert_eq!(m.bounds(), Some(bounds), "the model fills its box");
        let mesh = m.finish(bounds.size());
        let verts: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| corners.iter().copied())
            .collect();
        let near_lo: Vec<[f32; 3]> = verts
            .iter()
            .copied()
            .filter(|p| (p[2] - z_lo).abs() < 0.5)
            .collect();
        assert!(!near_lo.is_empty(), "vertices at the low end");
        assert!(
            near_lo.iter().all(|p| (p[1] - y_lo).abs() <= 0.33),
            "low-end vertices within 0.33 m of ymin: {near_lo:?}"
        );
        let near_hi: Vec<[f32; 3]> = verts
            .iter()
            .copied()
            .filter(|p| (p[2] - z_hi).abs() < 0.5)
            .collect();
        assert!(!near_hi.is_empty(), "vertices at the high end");
        assert!(
            near_hi.iter().all(|p| (p[1] - y_hi).abs() <= 0.33),
            "high-end vertices within 0.33 m of ymax: {near_hi:?}"
        );
    }

    #[test]
    fn a_hanger_drops_from_each_band_to_the_floor_with_a_lamp() {
        let bounds = cable_box();
        let mesh = built(bounds, 2000).finish(bounds.size());
        let [_, y_lo, z_lo] = bounds.min();
        for s in [0.3f32, 0.5, 0.7, 0.9] {
            let z = z_lo + s * bounds.length();
            assert!(
                mesh.triangles.iter().any(|(tri, _)| tri
                    .iter()
                    .any(|p| (p[1] - y_lo).abs() < 1e-3 && (p[2] - z).abs() < 0.2)),
                "a hanger reaches the floor at s = {s}"
            );
        }
        assert!(mesh.lamps.len() >= 4, "lamps: {:?}", mesh.lamps);
    }

    #[test]
    fn the_strand_fits_the_floor_budget() {
        let bounds = cable_box();
        let [_, y_lo, z_lo] = bounds.min();
        let [_, y_hi, z_hi] = bounds.max();
        let m = built(bounds, 120);
        assert!(m.tris() > 0, "the strand is drawn");
        assert!(m.tris() <= 120, "the strand alone fits the floor budget");
        let got = m.bounds().expect("the strand's bounds");
        let [_, got_y_lo, got_z_lo] = got.min();
        let [_, got_y_hi, got_z_hi] = got.max();
        assert!((got_y_lo - y_lo).abs() < 1e-4, "spans ymin");
        assert!((got_y_hi - y_hi).abs() < 1e-4, "spans ymax");
        assert!((got_z_lo - z_lo).abs() < 1e-4, "spans zmin");
        assert!((got_z_hi - z_hi).abs() < 1e-4, "spans zmax");
    }
}
