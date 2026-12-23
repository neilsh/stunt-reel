//! Line props (#2353): a suspension bridge's main cable with its hangers, a power-line span, the
//! pole that ends a power line, and a far row of poles.
//!
//! Each kind builds in the box's own orientation with [`FitMode::Stretch`] from straight members
//! ([`cable`], [`strut`]) and closed boxes. The suspension cable runs along `z`, rising toward
//! `+z`; a power span runs along the box's longer horizontal side from its pole at that side's low
//! end; an end pole stands across the longer side at the low end of the shorter one, its guy
//! running to the high end; a pole row puts a pole at each end of, and about every 96 m along, the
//! longer side, each spanning the shorter one.

use serde::Deserialize;

use crate::parts::cable::{cable, strut};
use crate::prelude::*;

/// The line recipe.
#[derive(Clone, Copy, Debug)]
pub struct Line;

/// Which line prop a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// One span of a suspension bridge's sloping main cable, with four hangers.
    SuspensionCable,
    /// A timber A-frame pole and the two cables it carries to the next pole.
    PowerSpan,
    /// A timber A-frame pole held by a guy wire.
    EndPole,
    /// A far row of timber A-frame poles, no wires.
    PoleRow,
}

/// What a line row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which line prop it is.
    pub kind: Kind,
}

/// The suspension cable's deep crimson, matching the bridge's other spans.
const BRIDGE_CABLE: Colour = Colour::rgb(0x84, 0x24, 0x30);
/// The hangers' light steel, lighter than the cable so ours reads as its own design.
const HANGER: Colour = swatch::CHROME;
/// The clamp blocks' dark steel.
const CLAMP: Colour = swatch::NAVY_GREY;
/// The poles' timber.
const TIMBER: Colour = swatch::WOOD;
/// The crossarm's darker timber.
const CROSSARM: Colour = swatch::DARK_WOOD;
/// The insulators' pale glaze.
const INSULATOR: Colour = swatch::WHITE;
/// The power cables and guys.
const WIRE: Colour = swatch::NAVY_GREY;
/// The guy's concrete anchor.
const ANCHOR: Colour = swatch::GREY;

/// The suspension cable's height at its low end, as a share of the box: about half way up.
const LOW_END: f32 = 0.52;
/// The four hangers' places along the span from the low end: every quarter, the last at the high
/// end, so chained spans keep one spacing.
const HANGERS: [f32; 4] = [0.25, 0.5, 0.75, 1.0];

impl Recipe for Line {
    const NAME: &'static str = "line";
    const FLOOR: u32 = 60;
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::SuspensionCable => suspension_cable(bounds, &mut budget, m),
            Kind::PowerSpan => power_span(bounds, site.detail(), &mut budget, m),
            Kind::EndPole => end_pole(bounds, &mut budget, m),
            Kind::PoleRow => pole_row(bounds, &mut budget, m),
        }
    }
}

/// Adds a closed flat-shaded box from `lo` to `hi` when it has volume and `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return;
    };
    if bounds.width() <= 0.0 || bounds.height() <= 0.0 || bounds.length() <= 0.0 {
        return;
    }
    let mut child = Model::new();
    child.add(Solid::box_(bounds), colour, Look::Flat);
    m.try_add(budget, child);
}

/// Builds the suspension cable into `m`: the cable, then its hangers, then their clamps.
fn suspension_cable(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [_, height, length] = bounds.size();
    let rise = |t: f32| LOW_END + (1.0 - LOW_END) * t;
    m.try_add(
        budget,
        strut(
            bounds.point_at([0.5, rise(0.0), 0.0]),
            bounds.point_at([0.5, rise(1.0), 1.0]),
            0.01 * height,
            BRIDGE_CABLE,
        ),
    );
    for t in HANGERS {
        m.try_add(
            budget,
            strut(
                bounds.point_at([0.5, 0.0, t]),
                bounds.point_at([0.5, rise(t), t]),
                0.004 * height,
                HANGER,
            ),
        );
    }
    for t in HANGERS {
        let [x, y, z] = bounds.point_at([0.5, rise(t), t]);
        let half = [0.012 * height, 0.018 * height, 0.012 * length];
        // The end clamp stops at the box, so the stretch fit does not pull the cable short of the
        // next span.
        let [_, top, end] = bounds.max();
        add_box(
            m,
            budget,
            [x - half[0], y - half[1], z - half[2]],
            [x + half[0], (y + half[1]).min(top), (z + half[2]).min(end)],
            CLAMP,
        );
    }
}

/// Builds the power span into `m`: the A-frame at the low end of the longer horizontal side, its
/// crossarm, the two sagging cables, then the insulators.
fn power_span(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [width, height, length] = bounds.size();
    let across_x = width >= length;
    let (long, short) = if across_x {
        (width, length)
    } else {
        (length, width)
    };
    let leg = 0.02 * height;
    // `u` is the distance along the longer side, `v` a share of the shorter one.
    let at = |u: f32, y: f32, v: f32| {
        if across_x {
            [x0 + u, y0 + y * height, z0 + v * short]
        } else {
            [x0 + v * short, y0 + y * height, z0 + u]
        }
    };
    for (foot, head) in [(0.1, 0.46), (0.9, 0.54)] {
        m.try_add(
            budget,
            strut(at(leg, 0.0, foot), at(leg, 0.87, head), leg, TIMBER),
        );
    }
    add_box(
        m,
        budget,
        at(0.0, 0.86, 0.0),
        at(2.0 * leg, 0.9, 1.0),
        CROSSARM,
    );
    for v in [0.1, 0.9] {
        m.try_add(
            budget,
            cable(
                at(leg, 0.95, v),
                at(long, 0.95, v),
                0.12 * height,
                0.0045 * height,
                detail,
                WIRE,
            ),
        );
    }
    for v in [0.1, 0.9] {
        add_box(
            m,
            budget,
            at(0.4 * leg, 0.89, v - 0.04),
            at(1.6 * leg, 0.97, v + 0.04),
            INSULATOR,
        );
    }
}

/// Builds the end pole into `m`: the A-frame, its crossarm, the guy and its anchor, then the
/// insulators.
fn end_pole(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [width, height, length] = bounds.size();
    let across_x = width >= length;
    let (long, short) = if across_x {
        (width, length)
    } else {
        (length, width)
    };
    // `u` runs along the longer side, `v` along the shorter, both as shares of the box.
    let at = |u: f32, y: f32, v: f32| {
        let (x, z) = if across_x { (u, v) } else { (v, u) };
        [x0 + x * width, y0 + y * height, z0 + z * length]
    };
    let leg = 0.02 * height;
    let inset = leg / short;
    for (foot, head) in [(0.08, 0.46), (0.92, 0.54)] {
        m.try_add(
            budget,
            strut(at(foot, 0.0, inset), at(head, 0.87, inset), leg, TIMBER),
        );
    }
    let arm = 2.0 * leg / short;
    let block = |m: &mut Model, budget: &mut Budget, a: [f32; 3], b: [f32; 3], colour| {
        let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
        let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
        add_box(m, budget, lo, hi, colour);
    };
    block(m, budget, at(0.0, 0.86, 0.0), at(1.0, 0.9, arm), CROSSARM);
    let anchor = 0.5 * leg / long;
    m.try_add(
        budget,
        strut(
            at(0.5, 0.87, inset),
            at(0.5, 0.0, 1.0 - 2.0 * inset),
            0.008 * height,
            WIRE,
        ),
    );
    block(
        m,
        budget,
        at(0.5 - 4.0 * anchor, 0.0, 1.0 - 4.0 * inset),
        at(0.5 + 4.0 * anchor, 0.03, 1.0),
        ANCHOR,
    );
    for u in [0.12, 0.88] {
        block(
            m,
            budget,
            at(u - 0.035, 0.89, 0.2 * arm),
            at(u + 0.035, 0.97, 0.8 * arm),
            INSULATOR,
        );
    }
}

/// The gaps between the poles of a row `long` metres long, about 96 m each and at least one.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a box side is a few hundred metres"
)]
fn intervals(long: f32) -> u16 {
    (long / 96.0).round().max(1.0) as u16
}

/// Builds the pole row into `m`: a timber A-frame and its crossarm at each end of the longer
/// horizontal side and about every 96 m between, each spanning the shorter side.
fn pole_row(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [width, height, length] = bounds.size();
    let across_x = width >= length;
    let long = if across_x { width } else { length };
    // `u` runs along the longer side, `v` along the shorter, both as shares of the box.
    let at = |u: f32, y: f32, v: f32| {
        let (x, z) = if across_x { (u, v) } else { (v, u) };
        [x0 + x * width, y0 + y * height, z0 + z * length]
    };
    let leg = 0.02 * height;
    let inset = leg / long;
    let intervals = intervals(long);
    for i in 0..=intervals {
        let u = inset + (1.0 - 2.0 * inset) * (f32::from(i) / f32::from(intervals));
        for (foot, head) in [(0.08, 0.46), (0.92, 0.54)] {
            m.try_add(
                budget,
                strut(at(u, 0.0, foot), at(u, 0.87, head), leg, TIMBER),
            );
        }
        add_box(
            m,
            budget,
            at(u - inset, 0.86, 0.0),
            at(u + inset, 0.9, 1.0),
            CROSSARM,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    const CABLE_ROW: &str = r#"{ kind = "suspension_cable" }"#;
    const SPAN_ROW: &str = r#"{ kind = "power_span" }"#;
    const END_POLE_ROW: &str = r#"{ kind = "end_pole" }"#;
    const POLE_ROW: &str = r#"{ kind = "pole_row" }"#;

    fn build(row: &str, size: [f32; 3]) -> OpenModelMesh {
        let value = crate::testing::toml_row(row);
        let site = Site {
            size,
            seed: 0,
            budget: 200,
        };
        build_row(Line::NAME, value, &site).unwrap_or_else(|err| panic!("{row}: {err}"))
    }

    fn corners(mesh: &OpenModelMesh, colour: Colour) -> Vec<[f32; 3]> {
        let want: [u8; 3] = colour.into();
        let mut out = Vec::new();
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (corner, rgb) in corners.iter().zip(colours) {
                if *rgb == want {
                    out.push(*corner);
                }
            }
        }
        out
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        let cases = [
            recipe_case("suspension-cable", CABLE_ROW),
            recipe_case("power-span", SPAN_ROW),
            recipe_case("end-pole", END_POLE_ROW),
            recipe_case("pole-row", POLE_ROW),
        ];
        check_recipe::<Line>(
            &cases,
            &[(0, 0), (2, 0)],
            CheckOpts {
                fit: Line::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    /// Four hangers, each running from the floor up to the cable, and the cable rises toward `+z`.
    #[test]
    fn the_cable_rises_and_four_hangers_reach_it() {
        let size = [0.75, 58.75, 64.0];
        let mesh = build(CABLE_ROW, size);
        let cable = corners(&mesh, BRIDGE_CABLE);
        let height_at = |z: f32| {
            cable
                .iter()
                .filter(|c| (c[2] - z).abs() < 2.0)
                .map(|c| c[1])
                .fold(0.0f32, f32::max)
        };
        assert!(height_at(32.0) > height_at(-32.0) + 0.3 * size[1]);
        let hangers = corners(&mesh, HANGER);
        assert_eq!(hangers.len(), 4 * 12 * 3, "four straight hangers");
        for t in HANGERS {
            let z = (t - 0.5) * size[2];
            let near: Vec<_> = hangers.iter().filter(|c| (c[2] - z).abs() < 2.0).collect();
            let top = near.iter().map(|c| c[1]).fold(0.0f32, f32::max);
            let bottom = near.iter().map(|c| c[1]).fold(f32::INFINITY, f32::min);
            let want = (LOW_END + (1.0 - LOW_END) * t) * size[1];
            assert!(bottom < 0.01 * size[1], "hanger {t} reaches {bottom}");
            assert!(
                (top - want).abs() < 0.03 * size[1],
                "hanger {t}: {top} {want}"
            );
        }
    }

    #[test]
    fn a_power_span_has_its_pole_at_the_low_x_end() {
        let mesh = build(SPAN_ROW, [96.0, 12.0, 4.0]);
        let timber = corners(&mesh, TIMBER);
        assert!(!timber.is_empty());
        assert!(timber.iter().all(|c| c[0] < -47.0), "pole at low x");
        let wire = corners(&mesh, WIRE);
        assert!(wire.iter().any(|c| c[0] > 47.0), "cables reach the far end");
    }

    #[test]
    fn a_power_span_runs_along_the_longer_side() {
        let mesh = build(SPAN_ROW, [4.0, 12.0, 96.0]);
        let timber = corners(&mesh, TIMBER);
        assert!(!timber.is_empty());
        assert!(timber.iter().all(|c| c[2] < -47.0), "pole at low z");
        let wire = corners(&mesh, WIRE);
        assert!(wire.iter().any(|c| c[2] > 47.0), "cables reach the far end");
    }

    /// Poles stand at both ends and evenly between, along the longer side.
    #[test]
    fn a_pole_row_has_a_pole_every_96_metres() {
        for (size, poles) in [
            ([288.0, 12.0, 4.0], 4),
            ([192.0, 12.0, 4.0], 3),
            ([4.0, 12.0, 288.0], 4),
            ([4.0, 12.0, 192.0], 3),
        ] {
            let mesh = build(POLE_ROW, size);
            assert_eq!(mesh.triangles.len(), poles * 36, "{size:?}");
            assert!(corners(&mesh, WIRE).is_empty(), "{size:?}: no wires");
            let axis = if size[0] > size[2] { 0 } else { 2 };
            let half = 0.5 * size[axis];
            let gap = size[axis] / (poles - 1) as f32;
            let timber = corners(&mesh, TIMBER);
            for i in 0..poles {
                let at = -half + gap * i as f32;
                assert!(
                    timber.iter().any(|c| (c[axis] - at).abs() < 1.0),
                    "{size:?}: no pole at {at}"
                );
            }
            assert!(
                timber.iter().all(|c| {
                    let steps = (c[axis] + half) / gap;
                    (steps - steps.round()).abs() * gap < 1.0
                }),
                "{size:?}: timber between poles"
            );
        }
    }

    /// The A-frame spreads across the box's longer side, at the low end of the shorter one, and
    /// the guy runs to the high end: both of the recipe's rows.
    #[test]
    fn an_end_pole_stands_across_the_longer_side() {
        for (size, long, short) in [([4.0, 12.0, 3.0], 0, 2), ([3.0, 12.0, 4.0], 2, 0)] {
            let mesh = build(END_POLE_ROW, size);
            let timber = corners(&mesh, TIMBER);
            let span = |axis: usize| {
                let lo = timber.iter().map(|c| c[axis]).fold(f32::INFINITY, f32::min);
                let hi = timber
                    .iter()
                    .map(|c| c[axis])
                    .fold(f32::NEG_INFINITY, f32::max);
                (lo, hi)
            };
            let (lo, hi) = span(long);
            assert!(hi - lo > 0.8 * size[long], "{size:?}: A-frame {lo}..{hi}");
            let (_, hi) = span(short);
            assert!(hi < 0.0, "{size:?}: legs at the low end, {hi}");
            let reach = corners(&mesh, WIRE)
                .iter()
                .map(|c| c[short])
                .fold(f32::NEG_INFINITY, f32::max);
            assert!(reach > 0.3 * size[short], "{size:?}: guy reaches {reach}");
        }
    }
}
