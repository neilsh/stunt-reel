//! Arched bridge structures (#2637): a humped footbridge and an arched two-leg trestle bent.
//!
//! Both kinds build from the shared [`curved_band`] part in the final box orientation: the
//! footbridge is one closed humped deck band, and the bent is a narrower arch band under a cap
//! with two grounded legs, feet and end blocks. Kind is the only row parameter.

use serde::Deserialize;

use crate::parts::curved_band::curved_band;
use crate::prelude::*;

/// The arched bridge recipe.
#[derive(Clone, Copy, Debug)]
pub struct ArchedBridge;

/// Which arched structure a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A humped footbridge: one curved deck band grounded at both approaches.
    Footbridge,
    /// A two-leg trestle bent: a narrower arch band under a cap, legs, feet and end blocks.
    PierBent,
}

/// What an arched bridge row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which arched structure it is.
    pub kind: Kind,
}

/// The olive-brown footbridge deck.
const FOOTBRIDGE: Colour = Colour::rgb(144, 124, 76);
/// The pinkish-tan bent stone.
const BENT: Colour = Colour::rgb(192, 150, 140);
/// The darker bent cap and end blocks.
const BENT_CAP: Colour = Colour::rgb(176, 140, 130);

/// Footbridge deck thickness, as a share of height.
const FOOTBRIDGE_DEPTH: f32 = 0.14;

/// Bent cap height and foot height, as shares of height.
const BENT_CAP_H: f32 = 0.09;
const BENT_FOOT_H: f32 = 0.10;
/// Bent curved-band vertical depth, as a share of height.
const BENT_BAND_DEPTH: f32 = 0.10;
/// Bent band inner ends above the ground, the crown overlap into the cap, all shares of height.
const BENT_BAND_SPRING: f32 = 0.20;
const BENT_CROWN_OVERLAP: f32 = 0.02;
/// Bent leg centre offset from mid-length, as a share of length.
const BENT_LEG_Z: f32 = 0.34;
/// Bent leg and foot extents, as shares of the box.
const BENT_LEG_DEPTH: f32 = 0.09;
const BENT_LEG_WIDTH: f32 = 0.66;
const BENT_FOOT_DEPTH: f32 = 0.14;
const BENT_FOOT_WIDTH: f32 = 0.86;
/// Bent cap-end block extents, as shares of the box.
const BENT_BLOCK_WIDTH: f32 = 0.78;
const BENT_BLOCK_H: f32 = 0.12;
/// Bent curved-band width, as a share of width.
const BENT_BAND_WIDTH: f32 = 0.30;

impl Recipe for ArchedBridge {
    const NAME: &'static str = "arched_bridge";
    /// The bent's lowest-detail closed assembly.
    const FLOOR: u32 = 120;
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::Footbridge => add(m, &mut budget, footbridge_band(bounds, site.detail())),
            Kind::PierBent => pier_bent(bounds, site.detail(), &mut budget, m),
        }
    }
}

/// The footbridge's full-box humped deck band.
fn footbridge_band(bounds: Box3, detail: Detail) -> Model {
    let thickness = bounds.height() * FOOTBRIDGE_DEPTH;
    curved_band(
        bounds,
        bounds.height() - thickness,
        thickness,
        detail,
        FOOTBRIDGE,
    )
}

/// The bent's narrower arch band between the leg centres, its crown overlapping the cap.
fn bent_band(bounds: Box3, detail: Detail) -> Model {
    let band = bent_band_bounds(bounds);
    let thickness = bounds.height() * BENT_BAND_DEPTH;
    curved_band(band, band.height() - thickness, thickness, detail, BENT)
}

/// The bent's arch band box: narrower in x, between the leg centres in z, from the spring line
/// beneath the cap.
fn bent_band_bounds(bounds: Box3) -> Box3 {
    let [width, height, length] = bounds.size();
    let centre = bounds.center();
    let half_width = width * BENT_BAND_WIDTH / 2.0;
    let half_length = length * BENT_LEG_Z;
    let cap_base = bounds.min()[1] + height * (1.0 - BENT_CAP_H);
    let bottom = bounds.min()[1] + height * BENT_BAND_SPRING;
    let top = cap_base + height * BENT_CROWN_OVERLAP;
    Box3::try_new(
        [centre[0] - half_width, bottom, centre[2] - half_length],
        [centre[0] + half_width, top, centre[2] + half_length],
    )
    .unwrap_or(bounds)
}

/// Adds `child` to `m` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, child: Model) {
    m.try_add(budget, child);
}

/// Adds a closed flat-shaded box from `lo` to `hi` when `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return;
    };
    let mut child = Model::new();
    child.add(Solid::box_(bounds), colour, Look::Flat);
    add(m, budget, child);
}

/// Builds the arched two-leg trestle bent into `m`.
fn pier_bent(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let centre = bounds.center();
    let y0 = bounds.min()[1];
    let y1 = bounds.max()[1];
    let z0 = bounds.min()[2];
    let z1 = bounds.max()[2];
    let cap_base = y0 + height * (1.0 - BENT_CAP_H);
    let foot_h = y0 + height * BENT_FOOT_H;
    let foot_half_w = width * BENT_FOOT_WIDTH / 2.0;
    let leg_half_w = width * BENT_LEG_WIDTH / 2.0;
    let block_half_w = width * BENT_BLOCK_WIDTH / 2.0;
    let leg_half_d = length * BENT_LEG_DEPTH / 2.0;
    let foot_half_d = length * BENT_FOOT_DEPTH / 2.0;
    let leg_offset = length * BENT_LEG_Z;
    let leg_outer = leg_offset + leg_half_d;
    let block_len = z1 - (centre[2] + leg_outer);
    let block_head = cap_base - height * BENT_BLOCK_H;

    add(m, budget, bent_band(bounds, detail));
    add_box(
        m,
        budget,
        [bounds.min()[0], cap_base, z0],
        [bounds.max()[0], y1, z1],
        BENT_CAP,
    );
    for sign in [-1.0f32, 1.0] {
        let leg_z = centre[2] + sign * leg_offset;
        add_box(
            m,
            budget,
            [centre[0] - leg_half_w, foot_h, leg_z - leg_half_d],
            [centre[0] + leg_half_w, cap_base, leg_z + leg_half_d],
            BENT,
        );
    }
    for sign in [-1.0f32, 1.0] {
        let leg_z = centre[2] + sign * leg_offset;
        add_box(
            m,
            budget,
            [centre[0] - foot_half_w, y0, leg_z - foot_half_d],
            [centre[0] + foot_half_w, foot_h, leg_z + foot_half_d],
            BENT,
        );
    }
    for sign in [-1.0f32, 1.0] {
        let (lo_z, hi_z) = if sign < 0.0 {
            (z0, z0 + block_len)
        } else {
            (z1 - block_len, z1)
        };
        add_box(
            m,
            budget,
            [centre[0] - block_half_w, block_head, lo_z],
            [centre[0] + block_half_w, cap_base, hi_z],
            BENT_CAP,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{cross, dot, facet};
    use crate::testing::{CheckOpts, RecipeCase, check_recipe};
    use stunt_core::world::OpenModelMesh;

    const FOOTBRIDGE_ROW: &str = r#"{ kind = "footbridge" }"#;
    const PIER_BENT_ROW: &str = r#"{ kind = "pier_bent" }"#;

    fn row(text: &str) -> toml::Value {
        let doc: toml::Value = toml::from_str(&format!("p = {text}")).expect("TOML row");
        doc.get("p").cloned().expect("row value")
    }

    fn case(label: &'static str, text: &'static str) -> RecipeCase<'static, Params> {
        let params: Params = row(text).try_into().expect("params");
        RecipeCase {
            label,
            params,
            toml: text,
            flat: false,
        }
    }

    fn site(size: [f32; 3], budget: u32) -> Site {
        Site {
            size,
            seed: 0,
            budget,
        }
    }

    fn mesh_bounds(mesh: &OpenModelMesh) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for (corners, _) in &mesh.triangles {
            for p in corners {
                for axis in 0..3 {
                    lo[axis] = lo[axis].min(p[axis]);
                    hi[axis] = hi[axis].max(p[axis]);
                }
            }
        }
        (lo, hi)
    }

    fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    fn closed_and_outward(mesh: &OpenModelMesh) -> bool {
        if mesh.triangles.is_empty() {
            return false;
        }
        let bits = |p: [f32; 3]| p.map(|v| if v.abs() > 0.0 { v.to_bits() } else { 0 });
        let mut edges = Vec::with_capacity(mesh.triangles.len() * 3);
        let mut volume = 0.0f32;
        for (corners, _) in &mesh.triangles {
            let normal = facet(*corners);
            assert!(dot(normal, normal) > 1e-12, "degenerate triangle");
            let [a, b, c] = *corners;
            volume += dot(a, cross(b, c)) / 6.0;
            let v = corners.map(bits);
            edges.extend([(v[0], v[1]), (v[1], v[2]), (v[2], v[0])]);
        }
        edges.sort_unstable();
        let unique = edges.windows(2).all(|pair| pair.first() != pair.last());
        unique
            && edges
                .iter()
                .all(|&(a, b)| edges.binary_search(&(b, a)).is_ok())
            && volume > 0.0
    }

    fn segment_hits(mesh: &OpenModelMesh, start: [f32; 3], end: [f32; 3]) -> bool {
        let dir = sub(end, start);
        for (corners, _) in &mesh.triangles {
            let [a, b, c] = *corners;
            let e1 = sub(b, a);
            let e2 = sub(c, a);
            let h = cross(dir, e2);
            let det = dot(e1, h);
            if det.abs() < 1e-9 {
                continue;
            }
            let inv = 1.0 / det;
            let s = sub(start, a);
            let u = inv * dot(s, h);
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let q = cross(s, e1);
            let v = inv * dot(dir, q);
            if v < 0.0 || u + v > 1.0 {
                continue;
            }
            let t = inv * dot(e2, q);
            if (0.0..=1.0).contains(&t) {
                return true;
            }
        }
        false
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        let cases = [
            case("footbridge", FOOTBRIDGE_ROW),
            case("pier-bent", PIER_BENT_ROW),
        ];
        check_recipe::<ArchedBridge>(
            &cases,
            &[(44, 1), (174, 1)],
            CheckOpts {
                fit: ArchedBridge::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn kind_is_the_only_required_parameter() {
        for text in [r#"{ kind = "footbridge" }"#, r#"{ kind = "pier_bent" }"#] {
            check_row(ArchedBridge::NAME, row(text)).unwrap_or_else(|err| panic!("{text}: {err}"));
        }
        for bad in [
            "{}",
            r#"{ kind = "arch" }"#,
            r#"{ kind = "footbridge", rise = 1.0 }"#,
        ] {
            let err = check_row(ArchedBridge::NAME, row(bad)).expect_err(bad);
            assert!(err.to_string().contains(ArchedBridge::NAME), "{bad}: {err}");
        }
    }

    #[test]
    fn footbridge_grounds_at_both_approaches_with_a_clear_underpass() {
        let size = [1.0, 2.0, 10.0];
        let mesh = build_row(ArchedBridge::NAME, row(FOOTBRIDGE_ROW), &site(size, 440))
            .expect("footbridge builds");
        assert!(mesh.triangles.len() <= 440, "within budget");
        assert!(mesh.keep_orientation, "kept orientation");
        assert_eq!(mesh.yaw_quarters, 0, "yaw 0");
        let (lo, hi) = mesh_bounds(&mesh);
        for (axis, want_lo, want_hi) in [(0, -0.5, 0.5), (1, 0.0, 2.0), (2, -5.0, 5.0)] {
            assert!(
                (lo[axis] - want_lo).abs() < 1e-4 && (hi[axis] - want_hi).abs() < 1e-4,
                "axis {axis}: {lo:?}..{hi:?}"
            );
        }
        assert!(closed_and_outward(&mesh), "closed and outward");
        let verts = || mesh.triangles.iter().flat_map(|(t, _)| t.iter().copied());
        for end in [-5.0f32, 5.0] {
            let foot_min = verts()
                .filter(|p| (p[2] - end).abs() < 1e-3)
                .map(|p| p[1])
                .fold(f32::INFINITY, f32::min);
            assert!(foot_min.abs() <= 1e-4, "approach at z {end}: {foot_min}");
        }
        let top_at = |z: f32| {
            verts()
                .filter(|p| (p[2] - z).abs() < 1e-3)
                .map(|p| p[1])
                .fold(f32::MIN, f32::max)
        };
        assert!(top_at(0.0) > top_at(4.9) + 0.5, "humped walking surface");
        assert!(
            !segment_hits(&mesh, [0.0, 0.02, 0.0], [0.0, 1.65, 0.0]),
            "open under the crown"
        );
    }

    #[test]
    fn pier_bent_has_two_grounded_supports_a_connected_crown_and_open_between_legs() {
        let size = [3.0, 10.3, 12.0];
        let mesh = build_row(ArchedBridge::NAME, row(PIER_BENT_ROW), &site(size, 1740))
            .expect("bent builds");
        assert!(mesh.triangles.len() <= 1740, "within budget");
        assert!(mesh.keep_orientation, "kept orientation");
        assert_eq!(mesh.yaw_quarters, 0, "yaw 0");
        let (lo, hi) = mesh_bounds(&mesh);
        for (axis, want_lo, want_hi) in [(0, -1.5, 1.5), (1, 0.0, 10.3), (2, -6.0, 6.0)] {
            assert!(
                (lo[axis] - want_lo).abs() < 1e-4 && (hi[axis] - want_hi).abs() < 1e-4,
                "axis {axis}: {lo:?}..{hi:?}"
            );
        }
        assert!(closed_and_outward(&mesh), "closed and outward");
        let verts = || mesh.triangles.iter().flat_map(|(t, _)| t.iter().copied());
        for (lo_z, hi_z) in [(-6.0f32, -2.5f32), (2.5, 6.0)] {
            let support_min = verts()
                .filter(|p| p[2] >= lo_z && p[2] <= hi_z)
                .map(|p| p[1])
                .fold(f32::INFINITY, f32::min);
            assert!(
                support_min.abs() <= 1e-4,
                "support {lo_z}..{hi_z}: {support_min}"
            );
        }
        let leg_inner = size[2] * (BENT_LEG_Z - BENT_LEG_DEPTH / 2.0);
        assert!(
            !segment_hits(&mesh, [0.0, 0.05, 0.0], [0.0, 8.45, 0.0]),
            "open under the arch crown"
        );
        assert!(
            !segment_hits(
                &mesh,
                [0.0, size[1] * BENT_FOOT_H + 0.2, -(leg_inner - 0.5)],
                [0.0, size[1] * BENT_FOOT_H + 0.2, leg_inner - 0.5]
            ),
            "open between the legs"
        );
        let cap_base = size[1] * (1.0 - BENT_CAP_H);
        let band_top = cap_base + size[1] * BENT_CROWN_OVERLAP;
        let band_half_w = size[0] * BENT_BAND_WIDTH / 2.0;
        let crown_contact = verts().any(|p| {
            (p[0].abs() - band_half_w).abs() < 1e-3
                && (p[1] - band_top).abs() < 1e-3
                && p[2].abs() < 1e-3
        });
        assert!(crown_contact, "band crown reaches the cap at mid-span");
        assert!(
            band_top > cap_base,
            "the arch crown overlaps the cap: {band_top} vs {cap_base}"
        );
        let foot_h = size[1] * BENT_FOOT_H;
        let leg_offset = size[2] * BENT_LEG_Z;
        for sign in [-1.0f32, 1.0] {
            let leg_z = sign * leg_offset;
            assert!(
                verts().any(|p| {
                    (p[1] - foot_h).abs() < 1e-4
                        && (p[2] - leg_z).abs() < size[2] * BENT_LEG_DEPTH / 2.0
                        && p[0].abs() <= size[0] * BENT_LEG_WIDTH / 2.0
                }),
                "leg {sign} meets its foot at y {foot_h}"
            );
            assert!(
                verts().any(|p| {
                    (p[1] - cap_base).abs() < 1e-4
                        && (p[2] - leg_z).abs() < size[2] * BENT_LEG_DEPTH / 2.0
                        && p[0].abs() <= size[0] * BENT_LEG_WIDTH / 2.0
                }),
                "leg {sign} meets the cap at y {cap_base}"
            );
        }
    }

    #[test]
    fn both_kinds_use_the_curved_band_part() {
        let bounds = Box3::from_size([4.0, 6.0, 4.0]).expect("a box");
        let detail = Detail::from_budget(440);
        let footbridge_band = footbridge_band(bounds, detail);
        let footbridge_size = footbridge_band.bounds().expect("band").size();
        let mut footbridge = Model::new();
        ArchedBridge::build(
            &Params {
                kind: Kind::Footbridge,
            },
            &site([4.0, 6.0, 4.0], 440),
            &mut footbridge,
        );
        let direct = footbridge.finish_with([4.0, 6.0, 4.0], FitMode::Exact);
        let shared = footbridge_band.finish_with([4.0, 6.0, 4.0], FitMode::Exact);
        assert_eq!(
            direct, shared,
            "footbridge uses the shared curved_band helper"
        );
        let direct_band = curved_band(
            bounds,
            bounds.height() * (1.0 - FOOTBRIDGE_DEPTH),
            bounds.height() * FOOTBRIDGE_DEPTH,
            detail,
            FOOTBRIDGE,
        )
        .finish_with([4.0, 6.0, 4.0], FitMode::Exact);
        assert_eq!(
            direct, direct_band,
            "footbridge matches curved_band directly"
        );

        let bent_band = bent_band(bounds, detail);
        let bent_size = bent_band.bounds().expect("band").size();
        let mut bent = Model::new();
        ArchedBridge::build(
            &Params {
                kind: Kind::PierBent,
            },
            &site([4.0, 6.0, 4.0], 440),
            &mut bent,
        );
        let total = bent.finish_with([4.0, 6.0, 4.0], FitMode::Exact);
        let band = bent_band.finish_with([4.0, 6.0, 4.0], FitMode::Exact);
        let direct_bent_box = bent_band_bounds(bounds);
        let direct_bent_band = curved_band(
            direct_bent_box,
            direct_bent_box.height() - bounds.height() * BENT_BAND_DEPTH,
            bounds.height() * BENT_BAND_DEPTH,
            detail,
            BENT,
        )
        .finish_with([4.0, 6.0, 4.0], FitMode::Exact);
        assert_eq!(
            band, direct_bent_band,
            "bent arch matches curved_band directly"
        );
        assert_eq!(
            total.triangles[..band.triangles.len()],
            band.triangles[..],
            "bent starts with the shared curved_band helper"
        );
        assert_eq!(
            total.corner_colours[..band.triangles.len()],
            band.corner_colours[..]
        );
        assert_eq!(
            total.corner_normals[..band.triangles.len()],
            band.corner_normals[..]
        );
        assert!(
            (0..3).any(|axis| (bent_size[axis] - footbridge_size[axis]).abs() > 0.5),
            "the two kinds give the helper distinct bounds: {footbridge_size:?} vs {bent_size:?}"
        );
    }

    #[test]
    fn lower_budgets_stay_closed_within_budget() {
        for kind in [Kind::Footbridge, Kind::PierBent] {
            for size in [[1.0, 2.0, 10.0], [3.0, 10.3, 12.0]] {
                for budget in [ArchedBridge::FLOOR, 200, 440, 1740, 2000] {
                    let params = Params { kind };
                    let site = site(size, budget);
                    let mut m = Model::new();
                    ArchedBridge::build(&params, &site, &mut m);
                    let mesh = m.finish_with(size, FitMode::Stretch);
                    assert!(
                        u32::try_from(mesh.triangles.len()).expect("fits") <= budget,
                        "{kind:?} {size:?} budget {budget}"
                    );
                    assert!(closed_and_outward(&mesh), "{kind:?} {budget}");
                }
            }
        }
    }
}
