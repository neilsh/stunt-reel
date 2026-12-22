//! Line props (#2353): a power-line span and the pole that ends a power line.
//!
//! Each kind builds in the box's own orientation with [`FitMode::Stretch`] from straight members
//! ([`cable`], [`strut`]) and closed boxes. A power span runs along `x` from its pole at the low-`x` end; an end pole stands across
//! the box's longer horizontal side at the low end of the shorter one, its guy running to the high
//! end.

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
    /// A timber A-frame pole and the two cables it carries to the next pole.
    PowerSpan,
    /// A timber A-frame pole held by a guy wire.
    EndPole,
}

/// What a line row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which line prop it is.
    pub kind: Kind,
}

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
            Kind::PowerSpan => power_span(bounds, site.detail(), &mut budget, m),
            Kind::EndPole => end_pole(bounds, &mut budget, m),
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

/// Builds the power span into `m`: the A-frame at the low-`x` end, its crossarm, the two sagging
/// cables, then the insulators.
fn power_span(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [length, height, width] = bounds.size();
    let leg = 0.02 * height;
    let at = |x: f32, y: f32, z: f32| [x0 + x, y0 + y * height, z0 + z * width];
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
    for z in [0.1, 0.9] {
        m.try_add(
            budget,
            cable(
                at(leg, 0.95, z),
                at(length, 0.95, z),
                0.12 * height,
                0.0045 * height,
                detail,
                WIRE,
            ),
        );
    }
    for z in [0.1, 0.9] {
        add_box(
            m,
            budget,
            at(0.4 * leg, 0.89, z - 0.04),
            at(1.6 * leg, 0.97, z + 0.04),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    const SPAN_ROW: &str = r#"{ kind = "power_span" }"#;
    const POLE_ROW: &str = r#"{ kind = "end_pole" }"#;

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
            recipe_case("power-span", SPAN_ROW),
            recipe_case("end-pole", POLE_ROW),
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

    #[test]
    fn a_power_span_has_its_pole_at_the_low_x_end() {
        let mesh = build(SPAN_ROW, [96.0, 12.0, 4.0]);
        let timber = corners(&mesh, TIMBER);
        assert!(!timber.is_empty());
        assert!(timber.iter().all(|c| c[0] < -47.0), "pole at low x");
        let wire = corners(&mesh, WIRE);
        assert!(wire.iter().any(|c| c[0] > 47.0), "cables reach the far end");
    }

    /// The A-frame spreads across the box's longer side, at the low end of the shorter one, and
    /// the guy runs to the high end: both of the recipe's rows.
    #[test]
    fn an_end_pole_stands_across_the_longer_side() {
        for (size, long, short) in [([4.0, 12.0, 3.0], 0, 2), ([3.0, 12.0, 4.0], 2, 0)] {
            let mesh = build(POLE_ROW, size);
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
