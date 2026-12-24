//! Control towers (#3464).

use core::f32::consts::{FRAC_PI_8, TAU};

use stunt_core::contracts::EmissiveMaterial;

use super::{Feature, add, annulus, bar, ribbon, skin};
use crate::parts::roof::{Roof, roof};
use crate::parts::wall::Plan;
use crate::prelude::*;
use crate::solid::{facing, rod};

/// Night glows of the shaft, the cab band and the roof, kept from the old generator.
const SHAFT_GLOW: [u8; 3] = [104, 96, 82];
const CAB_GLOW: [u8; 3] = [70, 65, 62];
const ROOF_GLOW: [u8; 3] = [58, 54, 52];

/// Adds `solid` in `colour`, glowing `glow` at night.
fn add_glowing(m: &mut Model, budget: &mut Budget, solid: Solid, colour: Colour, glow: [u8; 3]) {
    m.try_add_solid(
        budget,
        solid,
        colour,
        Look::Emissive(EmissiveMaterial::night(glow)),
    );
}

/// Appends one quad `low0, low1, high1, high0` facing `out` to `solid`.
fn quad(solid: &mut Solid, low0: [f32; 3], low1: [f32; 3], y1: f32, out: [f32; 3]) {
    let high0 = [low0[0], y1, low0[2]];
    let high1 = [low1[0], y1, low1[2]];
    solid.append(facing(&[low0, low1, high1, high0], out));
}

/// Builds it into `m`, filling `b`, within `budget`.
pub(super) fn build(b: Box3, features: &[Feature], budget: &mut Budget, m: &mut Model) {
    let (w, h, l) = (b.width(), b.height(), b.length());
    // Metres from the box's min corner, as the old layout was drawn.
    let pt = |x: f32, y: f32, z: f32| b.point_at([x / w, y / h, z / l]);
    let has_wings = features.contains(&Feature::Wings);
    if !has_wings {
        tower(b, budget, m, [w / 2.0, l / 2.0], 0.34 * w, 0.58 * w, h);
        return;
    }

    // 0. First, the apron the buildings stand on: a thin chamfered slab over the whole box
    // footprint, its corners cut by about 5 m, marked tarmac before anything else is added.
    let cham = 5.0;
    let apron_ring = |y: f32| -> [[f32; 3]; 8] {
        [
            (cham, 0.0),
            (w - cham, 0.0),
            (w, cham),
            (w, l - cham),
            (w - cham, l),
            (cham, l),
            (0.0, l - cham),
            (0.0, cham),
        ]
        .map(|(x, z)| pt(x, y, z))
    };
    let mut apron = skin(apron_ring(0.0), apron_ring(0.06), pt(w / 2.0, 0.0, l / 2.0));
    apron.append(facing(&apron_ring(0.06), [0.0, 1.0, 0.0]));
    apron.append(facing(&apron_ring(0.0), [0.0, -1.0, 0.0]));
    m.try_add_solid(budget, apron, swatch::ROAD, Look::Flat);
    m.ground(GroundKind::Tarmac, |c| c == swatch::ROAD.0);

    // 1. Three low wings, pulled well in from the box sides: white walls about 2.2 m tall and
    // dark set-back roof slabs leaving a pale parapet lip; the largest wing carries a low hip
    // roof instead, so the wings are not one flat plate.
    for (wing, ([x0, z0], [x1, z1])) in [
        ([3.0, 3.0], [33.0, 13.0]),
        ([4.0, 13.0], [18.0, 34.0]),
        ([18.0, 15.0], [26.0, 28.0]),
    ]
    .into_iter()
    .enumerate()
    {
        m.try_add_box(budget, pt(x0, 0.0, z0), pt(x1, 2.05, z1), swatch::WALL);
        if wing == 0 {
            if let Ok(hip_box) = Box3::try_new(pt(x0, 2.05, z0), pt(x1, 2.05 + 1.2, z1)) {
                let hip = roof(
                    hip_box,
                    Roof::Hip,
                    Plan::Rect,
                    true,
                    Side::S,
                    swatch::ASPHALT,
                    swatch::WALL,
                    8,
                );
                m.try_add(budget, hip.model);
            }
        } else {
            m.try_add_box(
                budget,
                pt(x0 + 0.35, 2.05, z0 + 0.35),
                pt(x1 - 0.35, 2.22, z1 - 0.35),
                swatch::ASPHALT.lighter(0.12),
            );
        }
    }

    // 2-6. The tower over the wings' junction: a 4.8 m shaft under a cab about 9 m across.
    tower(b, budget, m, [22.0, 19.0], 4.8, 7.4, 12.0);

    // 7. The raised block under the tower, top at about 3.4 m, with a band of windows. It
    // stands on the apron and through the wings it overlaps, so it reads as one mass.
    m.try_add_box(
        budget,
        pt(16.0, 0.0, 13.0),
        pt(28.0, 3.25, 25.0),
        swatch::WHITE,
    );
    m.try_add_box(
        budget,
        pt(16.35, 3.25, 13.35),
        pt(27.65, 3.4, 24.65),
        swatch::ASPHALT.lighter(0.12),
    );
    let mut raised_windows = Solid::default();
    for k in 0..3 {
        let t0 = 0.18 + 0.28 * k as f32;
        let t1 = t0 + 0.16;
        let seg = |a: f32, c: f32| a + (c - a) * t0;
        let seg1 = |a: f32, c: f32| a + (c - a) * t1;
        quad(
            &mut raised_windows,
            pt(seg(16.0, 28.0), 2.5, 12.97),
            pt(seg1(16.0, 28.0), 2.5, 12.97),
            pt(0.0, 3.05, 0.0)[1],
            [0.0, 0.0, -1.0],
        );
        quad(
            &mut raised_windows,
            pt(seg(16.0, 28.0), 2.5, 25.03),
            pt(seg1(16.0, 28.0), 2.5, 25.03),
            pt(0.0, 3.05, 0.0)[1],
            [0.0, 0.0, 1.0],
        );
        quad(
            &mut raised_windows,
            pt(15.97, 2.5, seg(13.0, 25.0)),
            pt(15.97, 2.5, seg1(13.0, 25.0)),
            pt(0.0, 3.05, 0.0)[1],
            [-1.0, 0.0, 0.0],
        );
        quad(
            &mut raised_windows,
            pt(28.03, 2.5, seg(13.0, 25.0)),
            pt(28.03, 2.5, seg1(13.0, 25.0)),
            pt(0.0, 3.05, 0.0)[1],
            [1.0, 0.0, 0.0],
        );
    }
    add(m, budget, raised_windows, swatch::GLASS.lighter(0.35));

    // 8. Window bands on the exposed wing faces, in segments with piers the doors stand in,
    // so no door overlaps a pane on its plane; then the doors, shaft slits and rooftop details.
    let win_y = pt(0.0, 1.75, 0.0)[1];
    let mut windows = Solid::default();
    // The south wing's faces (x 3..33, z 3..13); its door stands in the x segment gap.
    for (a, c) in [
        (4.0, 8.0),
        (9.0, 12.0),
        (15.5, 19.0),
        (20.0, 24.0),
        (25.0, 29.0),
        (30.0, 32.0),
    ] {
        quad(
            &mut windows,
            pt(a, 1.15, 2.97),
            pt(c, 1.15, 2.97),
            win_y,
            [0.0, 0.0, -1.0],
        );
    }
    for (a, c) in [(4.0, 6.5), (7.5, 12.0)] {
        quad(
            &mut windows,
            pt(2.97, 1.15, a),
            pt(2.97, 1.15, c),
            win_y,
            [-1.0, 0.0, 0.0],
        );
        quad(
            &mut windows,
            pt(33.03, 1.15, a),
            pt(33.03, 1.15, c),
            win_y,
            [1.0, 0.0, 0.0],
        );
    }
    // The middle wing's west end and the strip of its east end clear of the third wing.
    for (a, c) in [(14.0, 18.0), (19.0, 23.0), (24.0, 28.0), (29.0, 33.0)] {
        quad(
            &mut windows,
            pt(3.97, 1.15, a),
            pt(3.97, 1.15, c),
            win_y,
            [-1.0, 0.0, 0.0],
        );
    }
    quad(
        &mut windows,
        pt(18.03, 1.15, 29.0),
        pt(18.03, 1.15, 33.0),
        win_y,
        [1.0, 0.0, 0.0],
    );
    // The middle wing's north end (z = 34); its door stands in the x segment gap.
    for (a, c) in [(5.0, 7.5), (8.5, 11.0), (14.0, 17.0)] {
        quad(
            &mut windows,
            pt(a, 1.15, 34.03),
            pt(c, 1.15, 34.03),
            win_y,
            [0.0, 0.0, 1.0],
        );
    }
    // The third wing's exposed north end and east strip clear of the raised block; its door
    // stands in the x segment gap on the north face.
    for (a, c) in [(19.0, 21.4), (23.2, 25.4)] {
        quad(
            &mut windows,
            pt(a, 1.15, 28.03),
            pt(c, 1.15, 28.03),
            win_y,
            [0.0, 0.0, 1.0],
        );
    }
    quad(
        &mut windows,
        pt(26.03, 1.15, 25.3),
        pt(26.03, 1.15, 27.7),
        win_y,
        [1.0, 0.0, 0.0],
    );
    add(m, budget, windows, swatch::GLASS.lighter(0.35));

    // Shaft slits on two diagonal faces, set just proud of the tapering octagon.
    let (cx, cz) = (22.0, 19.0);
    let ring_at = |r: f32, y: f32| -> [[f32; 3]; 8] {
        core::array::from_fn(|k| {
            let a = FRAC_PI_8 + TAU * k as f32 / 8.0;
            pt(cx + r * a.cos(), y, cz + r * a.sin())
        })
    };
    let mut slits = Solid::default();
    for face in [0usize, 2, 4, 6] {
        let next = (face + 1) % 8;
        for (y0, y1, r0, r1) in [(5.8, 6.6, 1.96, 1.9), (6.9, 7.6, 1.87, 1.82)] {
            let (lo, hi) = (ring_at(r0 * 1.02, y0), ring_at(r1 * 1.02, y1));
            let lp = |ring: &[[f32; 3]; 8], t: f32| {
                let a = ring[face];
                let c = ring[next];
                [a[0] + (c[0] - a[0]) * t, a[1], a[2] + (c[2] - a[2]) * t]
            };
            let mid = lp(&hi, 0.5);
            let out = [
                mid[0] - pt(cx, 0.0, cz)[0],
                0.0,
                mid[2] - pt(cx, 0.0, cz)[2],
            ];
            slits.append(facing(
                &[lp(&lo, 0.38), lp(&lo, 0.62), lp(&hi, 0.62), lp(&hi, 0.38)],
                out,
            ));
        }
    }
    add(m, budget, slits, swatch::GLASS);

    // Doors in the piers between window segments, on the south wing's south face, the middle
    // wing's north face and the third wing's north face.
    let door_top = pt(0.0, 1.9, 0.0)[1];
    let mut doors = Solid::default();
    quad(
        &mut doors,
        pt(13.2, 0.0, 2.97),
        pt(14.6, 0.0, 2.97),
        door_top,
        [0.0, 0.0, -1.0],
    );
    quad(
        &mut doors,
        pt(11.8, 0.0, 34.03),
        pt(13.2, 0.0, 34.03),
        door_top,
        [0.0, 0.0, 1.0],
    );
    quad(
        &mut doors,
        pt(21.7, 0.0, 28.03),
        pt(22.9, 0.0, 28.03),
        door_top,
        [0.0, 0.0, 1.0],
    );
    add(m, budget, doors, swatch::ASPHALT.darker(0.3));

    // Vent boxes on the flat wing roofs (the hip-roofed south wing keeps its slope clear).
    m.try_add_box(
        budget,
        pt(6.0, 2.22, 17.0),
        pt(7.4, 2.9, 18.6),
        swatch::GREY,
    );
    m.try_add_box(
        budget,
        pt(19.0, 2.22, 26.2),
        pt(20.4, 2.85, 27.4),
        swatch::GREY,
    );

    // A small radar dish on the raised block's roof and an antenna on the middle wing.
    let dish_c = pt(17.2, 3.4, 23.8);
    let mut radar = rod(dish_c, pt(17.2, 4.35, 23.8), 0.2, 6);
    let mut dish = Solid::default();
    let apex = pt(17.2, 4.45, 23.8);
    let centre_d = pt(17.2, 4.9, 23.8);
    let ring_d: [[f32; 3]; 8] = core::array::from_fn(|k| {
        let a = FRAC_PI_8 + TAU * k as f32 / 8.0;
        pt(17.2 + 1.05 * a.cos(), 4.9, 23.8 + 1.05 * a.sin())
    });
    for k in 0..8 {
        let (p, q) = (ring_d[k], ring_d[(k + 1) % 8]);
        let out = [
            f32::midpoint(p[0], q[0]) - centre_d[0],
            1.0,
            f32::midpoint(p[2], q[2]) - centre_d[2],
        ];
        dish.append(facing(&[p, q, apex], out));
    }
    radar.append(dish);
    add(m, budget, radar, swatch::GREY);
    let mut antenna = rod(pt(6.0, 2.22, 31.0), pt(6.0, 4.6, 31.0), 0.06, 4);
    antenna.append(bar(pt(5.4, 4.3, 31.0), pt(6.6, 4.3, 31.0), 0.05));
    add(m, budget, antenna, swatch::GREY.darker(0.2));
}

/// The tower alone: an octagonal tapering shaft, a flared outward-leaning glass cab, a faceted
/// roof cap, a railed gallery and a beacon mast. `centre`, `shaft`, `cab` and `height` are in
/// metres from the box's min corner; `shaft` is the shaft's diameter and `cab` the glass's
/// diameter at its foot, the glass leaning out to about 1.22 times it at the top.
fn tower(
    b: Box3,
    budget: &mut Budget,
    m: &mut Model,
    centre: [f32; 2],
    shaft: f32,
    cab: f32,
    height: f32,
) {
    let (w, h, l) = (b.width(), b.height(), b.length());
    let pt = |x: f32, y: f32, z: f32| b.point_at([x / w, y / h, z / l]);
    let [cx, cz] = centre;
    let axis = pt(cx, 0.0, cz);
    let ring = |r: f32, y: f32| -> [[f32; 3]; 8] {
        core::array::from_fn(|k| {
            let a = FRAC_PI_8 + TAU * k as f32 / 8.0;
            pt(cx + r * a.cos(), y, cz + r * a.sin())
        })
    };
    let (r_shaft, r_cab) = (shaft / 2.0, cab / 2.0);
    let y_neck = 0.65 * height;
    let y_flare = 0.725 * height;
    let y_cab_top = 0.85 * height;
    let y_head = 0.8625 * height;

    // 2. The shaft: octagonal, in two tapering reaches.
    let mut shaft_solid = skin(
        ring(r_shaft, 0.0),
        ring(0.86 * r_shaft, 0.375 * height),
        axis,
    );
    shaft_solid.append(skin(
        ring(0.86 * r_shaft, 0.375 * height),
        ring(0.75 * r_shaft, y_neck),
        axis,
    ));
    add_glowing(
        m,
        budget,
        shaft_solid,
        swatch::WALL.darker(0.12),
        SHAFT_GLOW,
    );

    // 3. The flare, the sill, the outward-leaning night-lit glass, its mullions and head band.
    add_glowing(
        m,
        budget,
        skin(ring(0.75 * r_shaft, y_neck), ring(r_cab, y_flare), axis),
        swatch::WALL.darker(0.45),
        CAB_GLOW,
    );
    add_glowing(
        m,
        budget,
        skin(
            ring(1.06 * r_cab, y_flare - 0.025 * height),
            ring(1.02 * r_cab, y_flare),
            axis,
        ),
        swatch::WALL.darker(0.45),
        CAB_GLOW,
    );
    m.try_add_solid(
        budget,
        skin(ring(r_cab, y_flare), ring(1.22 * r_cab, y_cab_top), axis),
        swatch::GLASS.lighter(0.35),
        Look::NightLit,
    );
    let mut mullions = Solid::default();
    for (p, q) in ring(r_cab, y_flare)
        .into_iter()
        .zip(ring(1.22 * r_cab, y_cab_top))
    {
        let out = [
            f32::midpoint(p[0], q[0]) - axis[0],
            0.0,
            f32::midpoint(p[2], q[2]) - axis[2],
        ];
        mullions.append(ribbon(p, q, out, 0.018 * cab));
    }
    add(m, budget, mullions, swatch::GLASS);
    add_glowing(
        m,
        budget,
        skin(
            ring(1.22 * r_cab, y_cab_top),
            ring(1.26 * r_cab, y_head),
            axis,
        ),
        swatch::WALL.darker(0.45),
        CAB_GLOW,
    );

    // 4. The overhanging faceted roof cap, in two falls to a small flat top near 11.2 m of 12 m.
    let y_roof_mid = 0.904 * height;
    let y_roof_top = 0.933 * height;
    let mut roof = annulus(
        ring(1.26 * r_cab, y_head),
        ring(1.34 * r_cab, y_head),
        false,
    );
    roof.append(skin(
        ring(1.34 * r_cab, y_head),
        ring(0.7 * r_cab, y_roof_mid),
        axis,
    ));
    roof.append(skin(
        ring(0.7 * r_cab, y_roof_mid),
        ring(0.18 * r_cab, y_roof_top),
        axis,
    ));
    roof.append(facing(&ring(0.18 * r_cab, y_roof_top), [0.0, 1.0, 0.0]));
    add_glowing(m, budget, roof, swatch::GLASS.darker(0.25), ROOF_GLOW);

    // 5. A mast to the box top with the beacon lamp at its tip.
    let tip = pt(cx, height, cz);
    let mast_base = pt(cx, y_roof_top - 0.01 * height, cz);
    let mut mast = Model::new();
    mast.add(
        rod(mast_base, tip, 0.016 * cab, 6),
        swatch::GREY,
        Look::Flat,
    );
    mast.lamp(tip, 215);
    m.try_add(budget, mast);

    // 6. A gallery walkway ring round the cab floor, with posts and a top rail.
    let r_walk = 1.34 * r_cab;
    let y_walk = y_flare - 0.012 * height;
    let y_under = y_flare - 0.035 * height;
    let mut walk = annulus(ring(1.05 * r_cab, y_walk), ring(r_walk, y_walk), true);
    walk.append(annulus(
        ring(0.8 * r_shaft, y_under),
        ring(r_walk, y_under),
        false,
    ));
    walk.append(skin(ring(r_walk, y_under), ring(r_walk, y_walk), axis));
    add(m, budget, walk, swatch::ASPHALT);
    let mut rail = Solid::default();
    let rail_top = y_walk + 0.075 * height;
    for p in ring(r_walk - 0.012 * cab, y_walk) {
        let top = [p[0], rail_top, p[2]];
        let out = [p[0] - axis[0], 0.0, p[2] - axis[2]];
        rail.append(ribbon(p, top, out, 0.012 * cab));
    }
    rail.append(skin(
        ring(r_walk - 0.012 * cab, rail_top - 0.008 * height),
        ring(r_walk - 0.012 * cab, rail_top),
        axis,
    ));
    add(m, budget, rail, swatch::GREY.darker(0.15));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::materials_in;
    use stunt_core::world::{NIGHT_FACE_ENTRIES, OpenModelMesh};

    /// The row's box: 40 m square by 12 m tall.
    const SIZE: [f32; 3] = [40.0, 12.0, 40.0];

    /// The mesh at `budget` with `features`, stretched into the box.
    fn mesh(budget: u32, features: &[Feature]) -> OpenModelMesh {
        let site = Site {
            size: SIZE,
            seed: 0,
            budget,
        };
        let mut m = Model::new();
        super::super::Tower::build(
            &super::super::Params {
                kind: super::super::Kind::Control,
                features: features.to_vec(),
            },
            &site,
            &mut m,
        );
        m.finish(SIZE)
    }

    /// The complex mesh at its row budget.
    fn complex() -> OpenModelMesh {
        mesh(780, &[Feature::Wings])
    }

    #[test]
    fn there_are_night_lit_panes() {
        let m = complex();
        let lit = m
            .triangles
            .iter()
            .filter(|(_, paint)| *paint == NIGHT_FACE_ENTRIES[0])
            .count();
        assert_eq!(lit, 16, "the cab's eight night-lit panes");
    }

    #[test]
    fn there_is_exactly_one_beacon_lamp_at_the_top() {
        let m = complex();
        assert_eq!(m.lamps.len(), 1, "{:?}", m.lamps);
        let (at, index) = m.lamps[0];
        assert_eq!(index, 215);
        assert!(
            (at[1] - SIZE[1]).abs() < 0.01,
            "the lamp tops the box: {at:?}"
        );
        assert!(
            (at[0] - 2.0).abs() < 0.05 && (at[2] + 1.0).abs() < 0.05,
            "over the tower: {at:?}"
        );
    }

    #[test]
    fn shaft_cab_band_and_roof_carry_their_night_glows() {
        let m = complex();
        for (colour, glow) in [
            (swatch::WALL.darker(0.12), SHAFT_GLOW),
            (swatch::WALL.darker(0.45), CAB_GLOW),
            (swatch::GLASS.darker(0.25), ROOF_GLOW),
        ] {
            let faces = materials_in(&m, colour);
            assert!(!faces.is_empty(), "{colour:?} carries no glow");
            for (_, _, material) in &faces {
                assert_eq!(*material, EmissiveMaterial::night(glow), "{colour:?}");
            }
        }
    }

    #[test]
    fn the_model_reaches_all_sides_of_the_box() {
        for features in [&[Feature::Wings][..], &[][..]] {
            let m = mesh(780, features);
            let points: Vec<[f32; 3]> = m.triangles.iter().flat_map(|(t, _)| *t).collect();
            assert!(!points.is_empty());
            for axis in 0..3 {
                let lo = points.iter().map(|p| p[axis]).fold(f32::MAX, f32::min);
                let hi = points.iter().map(|p| p[axis]).fold(f32::MIN, f32::max);
                let (want_lo, want_hi) = match axis {
                    1 => (0.0, SIZE[1]),
                    a => (-SIZE[a] / 2.0, SIZE[a] / 2.0),
                };
                assert!(
                    (lo - want_lo).abs() < 0.05,
                    "axis {axis} lo {lo}, want {want_lo}"
                );
                assert!(
                    (hi - want_hi).abs() < 0.05,
                    "axis {axis} hi {hi}, want {want_hi}"
                );
            }
        }
        let low = mesh(120, &[Feature::Wings]);
        let points: Vec<[f32; 3]> = low.triangles.iter().flat_map(|(t, _)| *t).collect();
        assert!(
            points.iter().any(|p| p[0].abs() > 19.9),
            "120 triangles lose the sides"
        );
        assert!(
            points.iter().any(|p| p[1] > 11.9),
            "120 triangles lose the top"
        );
        assert!(
            points.iter().any(|p| p[1].abs() < 0.01),
            "120 triangles lose the floor"
        );
    }

    #[test]
    fn the_tower_is_chunky_under_a_short_mast() {
        let m = complex();
        // The stretched mesh keeps the box's metres: x/z centred on the tower at (2, -1).
        let centre = [2.0, -1.0];
        let panes: Vec<[f32; 3]> = m
            .triangles
            .iter()
            .filter(|(_, paint)| *paint == NIGHT_FACE_ENTRIES[0])
            .flat_map(|(t, _)| *t)
            .collect();
        let widest = panes
            .iter()
            .map(|p| ((p[0] - centre[0]).powi(2) + (p[2] - centre[1]).powi(2)).sqrt())
            .fold(f32::MIN, f32::max);
        assert!(
            (2.0 * widest - 9.0).abs() < 0.4,
            "cab about 9 m across at its widest, got {} m",
            2.0 * widest
        );
        let (lo, hi) = panes
            .iter()
            .map(|p| p[1])
            .fold((f32::MAX, f32::MIN), |(lo, hi), y| (lo.min(y), hi.max(y)));
        assert!(hi - lo > 1.4, "glass band only {} m tall", hi - lo);
        let shaft = materials_in(&m, swatch::WALL.darker(0.12));
        let shaft_span = |axis: usize| {
            let pts: Vec<f32> = shaft
                .iter()
                .flat_map(|(c, _, _)| c.iter().map(move |p| p[axis]))
                .collect();
            pts.iter().fold(f32::MIN, |a, &b| a.max(b))
                - pts.iter().fold(f32::MAX, |a, &b| a.min(b))
        };
        assert!(
            (shaft_span(0) - 4.8).abs() < 0.5 && (shaft_span(2) - 4.8).abs() < 0.5,
            "shaft about 4.8 m across, got {} x {}",
            shaft_span(0),
            shaft_span(2)
        );
        let roof_top = materials_in(&m, swatch::GLASS.darker(0.25))
            .iter()
            .flat_map(|(c, _, _)| *c)
            .map(|p| p[1])
            .fold(f32::MIN, f32::max);
        assert!(
            (roof_top - 11.2).abs() < 0.2,
            "roof cap top near 11.2 m, got {roof_top}"
        );
        // The largest wing's hip roof rises to about 3.25 m, past the flat slabs' 2.22 m tops.
        let hip_ridge = materials_in(&m, swatch::ASPHALT)
            .iter()
            .flat_map(|(c, _, _)| *c)
            .any(|p| (3.05..3.45).contains(&p[1]));
        assert!(hip_ridge, "no hip roof on the largest wing");
        // The apron is tarmac where it lies level.
        let road = materials_in(&m, swatch::ROAD);
        assert!(!road.is_empty(), "no apron");
        assert!(
            road.iter()
                .any(|(_, _, mat)| mat.ground == GroundKind::Tarmac),
            "the apron is not marked tarmac"
        );
    }

    /// No door triangle overlaps a window triangle on the same plane: both are axis-aligned
    /// quads a hair proud of their walls, so sharing ground would flicker.
    #[test]
    fn no_door_overlaps_a_window_on_the_same_plane() {
        let m = complex();
        // (plane axis, plane value, along lo, along hi, y lo, y hi) for each triangle.
        let planes = |colour: Colour| -> Vec<(usize, f32, f32, f32, f32, f32)> {
            m.triangles
                .iter()
                .zip(&m.corner_colours)
                .filter(|(_, c)| c[0] == colour.0)
                .filter_map(|((t, _), _)| {
                    let span = |axis: usize| {
                        (
                            t.iter().map(|p| p[axis]).fold(f32::MAX, f32::min),
                            t.iter().map(|p| p[axis]).fold(f32::MIN, f32::max),
                        )
                    };
                    let (x, y, z) = (span(0), span(1), span(2));
                    if x.1 - x.0 < 1e-4 {
                        Some((0, x.0, z.0, z.1, y.0, y.1))
                    } else if z.1 - z.0 < 1e-4 {
                        Some((2, z.0, x.0, x.1, y.0, y.1))
                    } else {
                        None
                    }
                })
                .collect()
        };
        let doors = planes(swatch::ASPHALT.darker(0.3));
        let windows = planes(swatch::GLASS.lighter(0.35));
        assert!(
            !doors.is_empty() && !windows.is_empty(),
            "doors or windows missing"
        );
        for door in &doors {
            for window in &windows {
                if door.0 == window.0 && (door.1 - window.1).abs() < 0.01 {
                    let along = door.3.min(window.3) - door.2.max(window.2);
                    let up = door.5.min(window.5) - door.4.max(window.4);
                    assert!(
                        along <= 1e-4 || up <= 1e-4,
                        "door {door:?} overlaps window {window:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn budget_780_draws_what_a_large_budget_draws() {
        let at_row = complex().triangles.len();
        let whole = mesh(100_000, &[Feature::Wings]).triangles.len();
        assert_eq!(at_row, whole, "a piece is dropped at budget 780");
        assert!(at_row <= 780, "{at_row} triangles over the row budget");
        eprintln!("control with wings: {at_row} tris");
    }
}
