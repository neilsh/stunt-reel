//! Line props (#2353): power-line spans, poles, wires, pylons and a substation transformer.
//!
//! The kinds are a power-line span, the pole that ends a power line, a far row of poles, the wires
//! between pylons (either way round, or one a side), a lattice pylon, a portal pylon and the
//! transformer.
//!
//! Each kind builds in the box's own orientation with [`FitMode::Exact`] from straight members
//! ([`cable`], [`strut`]) and closed boxes. A power span runs along the box's longer horizontal side
//! from its pole at that side's low end; an end pole stands across the longer side at the low end of
//! the shorter one, its guy running to the high end; a pole row puts a pole at each end of, and about
//! every 96 m along, the longer side, each spanning the shorter one. Wires run the longer side at
//! two heights on both sides with no pole; a lattice pylon carries them over a waisted tower and
//! mast; a
//! portal pylon stands four legs with arms both ways and hanging insulators, carrying no wires.

use serde::Deserialize;

use crate::parts::cable::{cable, sag_curve, strut};
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, prism, rod};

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
    /// A far row of timber A-frame poles, no wires.
    PoleRow,
    /// Four sagging wires at two heights, with no pole.
    Wires,
    /// A waisted lattice tower with a mast, carrying four wires over it.
    Pylon,
    /// Four upright legs with arms both ways and hanging insulators, carrying no wires.
    PortalPylon,
    /// Like [`Kind::Wires`], but the wires run along `z` in a square box.
    CrossWires,
    /// Two level wires at opposite heights and opposite edges, and nothing else.
    WirePair,
    /// A substation transformer on a pad, with bushings and conductors to the box top.
    Transformer,
}

/// What a line row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which line prop it is.
    pub kind: Kind,
}

/// The height, as a share of the box, at which a leaning pole leg or guy stands, so that the
/// lowest corner of its slanted end is on the floor.
/// The thinner guy stands a few millimetres above it, inside its anchor.
const FOOT: f32 = 0.00288;
/// [`FOOT`] for a power span's legs, which lean a little less.
const SPAN_FOOT: f32 = 0.00273;
/// How much thinner than the crossarm is deep a pole's legs are, in metres, so that their
/// faces do not share the crossarm's planes.
const LEG_INSET: f32 = 0.001;
/// The poles' timber.
const TIMBER: Colour = swatch::WOOD;
/// The crossarm's darker timber.
const CROSSARM: Colour = swatch::DARK_WOOD;
/// The insulators' pale glaze.
const INSULATOR: Colour = swatch::WHITE;
/// The power cables and guys.
const WIRE: Colour = swatch::NAVY_GREY;
/// The grid wires of the spans and lattice pylons, slightly lighter than [`WIRE`].
const GRID_WIRE: Colour = Colour::rgb(92, 98, 112);
/// The guy's concrete anchor.
const ANCHOR: Colour = swatch::GREY;
/// The lattice steel of the pylons.
const STEEL: Colour = swatch::GREY;
/// The crossarms' steel, a small step darker than [`STEEL`] (`STEEL.darker(0.15)`; spelt out
/// because [`Colour::darker`] is not a `const fn`).
const ARM: Colour = Colour::rgb(130, 130, 130);
/// The upper wires' height above ground at the reference box, in metres.
const UPPER_WIRE: f32 = 8.2;
/// The lower wires' height above ground at the reference box, in metres.
const LOWER_WIRE: f32 = 5.25;
/// How much higher a lattice pylon carries its wires than the spans receive them, in metres.
const HANG: f32 = 0.75;
/// The upper wires' offset either side of the centre line at the reference box, in metres.
const UPPER_OFFSET: f32 = 2.0;
/// The lower wires' offset either side of the centre line at the reference box, in metres.
const LOWER_OFFSET: f32 = 4.0;
/// The wires' half-width, in metres.
const WIRE_R: f32 = 0.07;
/// The transformer's olive switch cabinet.
const OLIVE: Colour = Colour::rgb(96, 92, 48);
/// The transformer's warm tan bushings.
const BUSHING_TAN: Colour = Colour::rgb(190, 160, 110);

impl Recipe for Line {
    const NAME: &'static str = "line";
    const FLOOR: u32 = 60;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::PowerSpan => power_span(bounds, site.detail(), &mut budget, m),
            Kind::EndPole => end_pole(bounds, &mut budget, m),
            Kind::PoleRow => pole_row(bounds, &mut budget, m),
            Kind::Wires => wires(bounds, &mut budget, m, false),
            Kind::Pylon => pylon(bounds, &mut budget, m),
            Kind::PortalPylon => portal_pylon(bounds, &mut budget, m),
            Kind::CrossWires => wires(bounds, &mut budget, m, true),
            Kind::WirePair => wire_pair(bounds, &mut budget, m),
            Kind::Transformer => transformer(bounds, &mut budget, m),
        }
    }
}

/// Adds a closed flat-shaded box from `lo` to `hi` when it has volume and `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return;
    };
    if !bounds.has_volume() {
        return;
    }
    m.try_add_solid(budget, Solid::box_(bounds), colour, Look::Flat);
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
            strut(
                at(leg, SPAN_FOOT, foot),
                at(leg, 0.87, head),
                leg - LEG_INSET,
                TIMBER,
            ),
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
            strut(
                at(foot, FOOT, inset),
                at(head, 0.87, inset),
                leg - LEG_INSET,
                TIMBER,
            ),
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
            at(0.5, FOOT, 1.0 - 2.0 * inset),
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
                strut(
                    at(u, FOOT, foot),
                    at(u, 0.87, head),
                    leg - LEG_INSET,
                    TIMBER,
                ),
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

/// The three corners of a triangle of half-width `r` about `centre`, spanning the orthonormal
/// `across` and `up` directions: one corner along `up`, the base across at `-up`.
fn tri_ring(centre: [f32; 3], across: [f32; 3], up: [f32; 3], r: f32) -> Vec<[f32; 3]> {
    let at = |a: f32, b: f32| {
        [
            centre[0] + a * across[0] + b * up[0],
            centre[1] + a * across[1] + b * up[1],
            centre[2] + a * across[2] + b * up[2],
        ]
    };
    vec![at(0.0, r), at(-r, -r), at(r, -r)]
}

/// Adds the closed faceted loft of `rings` as one solid when `budget` can pay for it.
fn add_loft(m: &mut Model, budget: &mut Budget, rings: &[Vec<[f32; 3]>], colour: Colour) {
    let solid = Solid::loft(rings, Caps::Both, SideShading::Faceted).unwrap_or_default();
    m.try_add_solid(budget, solid, colour, Look::Flat);
}

/// Adds one insulator: a three-sided cone with its point at `point` and a triangular base of
/// half-width 0.10 about `base`, in the horizontal plane spanned by `u_dir` and `v_dir`.
fn add_insulator(
    m: &mut Model,
    budget: &mut Budget,
    point: [f32; 3],
    base: [f32; 3],
    u_dir: [f32; 3],
    v_dir: [f32; 3],
) {
    add_loft(
        m,
        budget,
        &[vec![point; 3], tri_ring(base, u_dir, v_dir, 0.10)],
        INSULATOR,
    );
}

/// Sweeps a triangle of half-width `r` through `points` as one member, the triangle lying in the
/// plane across the member's run (`across` to `up`, both unit and square to the run).
fn sweep_level(
    m: &mut Model,
    budget: &mut Budget,
    points: &[[f32; 3]],
    across: [f32; 3],
    up: [f32; 3],
    r: f32,
    colour: Colour,
) {
    let rings: Vec<Vec<[f32; 3]>> = points.iter().map(|p| tri_ring(*p, across, up, r)).collect();
    add_loft(m, budget, &rings, colour);
}

/// Sweeps a triangle through `points` as one upright or leaning member, the triangle lying in
/// the horizontal plane, so its ends are level and nothing dips below them. `radii` holds one
/// half-width per point, so a member can taper.
fn sweep_upright(
    m: &mut Model,
    budget: &mut Budget,
    points: &[[f32; 3]],
    radii: &[f32],
    colour: Colour,
) {
    // Each point's direction: out of its outgoing segment, or back along the incoming one.
    let mut dirs: Vec<[f32; 3]> = points
        .windows(2)
        .map(|pair| match pair {
            [p, q] => [q[0] - p[0], q[1] - p[1], q[2] - p[2]],
            _ => [1.0, 0.0, 0.0],
        })
        .collect();
    match dirs.last().copied() {
        Some(last) => dirs.push(last),
        None => dirs.push([1.0, 0.0, 0.0]),
    }
    let rings: Vec<Vec<[f32; 3]>> = points
        .iter()
        .zip(&dirs)
        .zip(radii)
        .map(|((p, dir), r)| {
            let len = (dir[0] * dir[0] + dir[2] * dir[2]).sqrt();
            let along = if len > 1e-6 {
                [dir[0] / len, 0.0, dir[2] / len]
            } else {
                [1.0, 0.0, 0.0]
            };
            let across = [-along[2], 0.0, along[0]];
            tri_ring(*p, across, along, *r)
        })
        .collect();
    add_loft(m, budget, &rings, colour);
}

/// Builds the wires into `m`: four sagging wires at two heights on both sides, lower pair first,
/// running the longer horizontal side with no pole. On a long span the end centres are the heights a
/// lattice pylon's wire ends stand at above the ground, so the two meet.
fn wires(bounds: Box3, budget: &mut Budget, m: &mut Model, square_along_z: bool) {
    let [x0, y0, z0] = bounds.min();
    let [width, height, length] = bounds.size();
    // A square box runs the wires along `x`, unless `square_along_z` puts them along `z`.
    let across_x = if square_along_z {
        width > length
    } else {
        width >= length
    };
    let (long, short) = if across_x {
        (width, length)
    } else {
        (length, width)
    };
    // `u` runs along the longer side and `v` across it, both in metres from the box's low corner;
    // `y` is in metres above the box's bottom.
    let at = |u: f32, y: f32, v: f32| {
        if across_x {
            [x0 + u, y0 + y, z0 + v]
        } else {
            [x0 + v, y0 + y, z0 + u]
        }
    };
    let v_dir = if across_x {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    // End centres above the box bottom: the upper pair at the box top, the lower pair below it by
    // the wire heights' gap scaled from the 4.4 m reference box, so both pairs' ends stand at the
    // same heights above the ground as a lattice pylon's ends. A straight short span keeps its
    // lower ends at `WIRE_R`; a sagging span sags by however far that leaves the lower middle
    // above the bottom, so the lower pair's middle touches the box bottom. A far span's box is too
    // short for two heights: it draws the lower pair alone, ending at the box top.
    let upper_end = height - WIRE_R;
    let far = long >= 40.0 && height < 2.0;
    let lower_end = if far {
        upper_end
    } else if long >= 40.0 {
        (upper_end - (UPPER_WIRE - LOWER_WIRE) * (height / 4.4)).max(WIRE_R)
    } else {
        WIRE_R
    };
    let sag = lower_end - WIRE_R;
    let pairs = if far { 2 } else { 4 };
    let segments = if sag == 0.0 {
        1
    } else if budget.0 >= 4 * 38 {
        6
    } else {
        2
    };
    // The scaled offsets: at the reference short side these are `LOWER_OFFSET` and `UPPER_OFFSET`.
    let lower_offset = LOWER_OFFSET * short / 8.0;
    let upper_offset = UPPER_OFFSET * short / 8.0;
    let centre_v = short / 2.0;
    for (v, end_y) in [
        (centre_v - lower_offset + WIRE_R, lower_end),
        (centre_v + lower_offset - WIRE_R, lower_end),
        (centre_v - upper_offset, upper_end),
        (centre_v + upper_offset, upper_end),
    ]
    .into_iter()
    .take(pairs)
    {
        let points = sag_curve(at(0.0, end_y, v), at(long, end_y, v), sag, segments);
        sweep_level(
            m,
            budget,
            &points,
            v_dir,
            [0.0, 1.0, 0.0],
            WIRE_R,
            GRID_WIRE,
        );
    }
}

/// Builds the wire pair into `m`: two level wires along the longer horizontal side, the upper at
/// the shorter side's low edge and the lower at its high edge, each centre one wire half-width
/// from the face it hugs.
fn wire_pair(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [width, height, length] = bounds.size();
    let across_x = width >= length;
    let (long, short) = if across_x {
        (width, length)
    } else {
        (length, width)
    };
    let at = |u: f32, y: f32, v: f32| {
        if across_x {
            [x0 + u, y0 + y, z0 + v]
        } else {
            [x0 + v, y0 + y, z0 + u]
        }
    };
    let v_dir = if across_x {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    for (v, y) in [(WIRE_R, height - WIRE_R), (short - WIRE_R, WIRE_R)] {
        sweep_level(
            m,
            budget,
            &[at(0.0, y, v), at(long, y, v)],
            v_dir,
            [0.0, 1.0, 0.0],
            WIRE_R,
            GRID_WIRE,
        );
    }
}

/// Builds the transformer into `m`, all positions as shares of the box: a thin concrete pad and
/// an olive cabinet along one face, two open braced frames on the pad each carrying one tan
/// bushing on its top bar, a small squat octagonal tank with fins between the frames, and four
/// conductors rising from the bushing tips to the box's top corners.
fn transformer(b: Box3, budget: &mut Budget, m: &mut Model) {
    let frac = |f: [f32; 3]| b.point_at(f);
    let [width, height, length] = b.size();
    add_box(
        m,
        budget,
        // Set in from the cabinet's ends, so that the two share no plane.
        frac([0.25, 0.0, 0.0001]),
        frac([0.75, 0.04, 0.2599]),
        ANCHOR,
    );
    // The cabinet overlaps the pad by a hair, so their shared face is not two coincident faces.
    add_box(
        m,
        budget,
        frac([0.749, 0.0, 0.0]),
        frac([1.0, 0.07, 0.26]),
        OLIVE,
    );
    // The conductors first, so that at the floor budget they still fill the box to its top and
    // far corners; the frames, bushings and tank follow.
    let r = 0.008 * width.min(height).min(length);
    for start_x in [0.35f32, 0.65] {
        let end_x = if start_x < 0.5 { 0.01 } else { 0.99 };
        for end_z in [0.55f32, 0.99] {
            m.try_add_solid(
                budget,
                rod(
                    frac([start_x, 0.31, 0.12]),
                    frac([end_x, 0.99, end_z]),
                    r,
                    3,
                ),
                GRID_WIRE,
                Look::Flat,
            );
        }
    }
    // Two open braced frames on the pad, one at each conductor's foot: thin three-sided posts
    // joined by a top bar, an X of thinner braces between them, and one tan cone bushing on the
    // middle of the top bar, where the conductors start.
    for fx in [0.35f32, 0.65] {
        for fz in [0.06f32, 0.18] {
            m.try_add_solid(
                budget,
                rod(frac([fx, 0.04, fz]), frac([fx, 0.24, fz]), 0.07, 3),
                STEEL,
                Look::Flat,
            );
        }
        m.try_add_solid(
            budget,
            rod(frac([fx, 0.24, 0.06]), frac([fx, 0.24, 0.18]), 0.05, 3),
            STEEL,
            Look::Flat,
        );
        for (lo_z, hi_z) in [(0.06f32, 0.18f32), (0.18, 0.06)] {
            m.try_add_solid(
                budget,
                rod(frac([fx, 0.04, lo_z]), frac([fx, 0.24, hi_z]), 0.035, 3),
                STEEL,
                Look::Flat,
            );
        }
        add_loft(
            m,
            budget,
            &[
                tri_ring(
                    frac([fx, 0.24, 0.12]),
                    [1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0],
                    0.18,
                ),
                vec![frac([fx, 0.31, 0.12]); 3],
            ],
            BUSHING_TAN,
        );
    }
    // A small squat eight-sided tank on the pad between the frames, with three thin wedge fins
    // on its flat `+z` face.
    if let Ok(span) = Box3::try_new(frac([0.44, 0.04, 0.07]), frac([0.56, 0.13, 0.17])) {
        m.try_add_solid(
            budget,
            prism(PrismSpec {
                sides: 8,
                top_radius: 1.0,
                phase_radians: std::f32::consts::FRAC_PI_8,
                side_shading: SideShading::Faceted,
                bottom_cap: BottomCap::Capped,
            })
            .fit_box(span),
            STEEL,
            Look::Flat,
        );
    }
    for cx in [0.485f32, 0.50, 0.515] {
        let ring = |dx: f32| {
            vec![
                frac([cx + dx, 0.06, 0.14]),
                frac([cx + dx, 0.11, 0.14]),
                frac([cx + dx, 0.11, 0.20]),
            ]
        };
        add_loft(m, budget, &[ring(-0.004), ring(0.004)], STEEL);
    }
}

/// Builds the pylon into `m`: four splayed legs meeting at a narrow waist at the lower crossarm's
/// height under one mast tapering to a point, with four wires over it whose end centres match a
/// span's, raised tapered crossarms, an insulator above each wire, and X-bracing between the legs
/// below the waist.
fn pylon(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [width, height, length] = bounds.size();
    let across_x = width >= length;
    let (long, short) = if across_x {
        (width, length)
    } else {
        (length, width)
    };
    let at = |u: f32, y: f32, v: f32| {
        if across_x {
            [x0 + u, y0 + y, z0 + v]
        } else {
            [x0 + v, y0 + y, z0 + u]
        }
    };
    let (u_dir, v_dir): ([f32; 3], [f32; 3]) = if across_x {
        ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0])
    } else {
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0])
    };
    let k = height / 12.0;
    let centre_u = long / 2.0;
    let centre_v = short / 2.0;
    let lower_offset = LOWER_OFFSET * short / 8.0;
    let upper_offset = UPPER_OFFSET * short / 8.0;
    // Wire end centres at the heights a span's ends stand at above the ground, peaks `HANG`
    // above the ends.
    let lower_end = k * LOWER_WIRE - WIRE_R;
    let upper_end = k * UPPER_WIRE - WIRE_R;
    let lower_peak = lower_end + HANG;
    let upper_peak = upper_end + HANG;
    // The waist is a hair under the lower crossarm's top, so their tops share no plane.
    let waist_y = lower_peak + 0.6 * k + 0.1 * k - 0.002;
    // The legs, as `[foot, waist]` in `u, v` metres: splayed at the ground, drawn in to the waist
    // just either side of the mast, so all four run into it with no gap.
    // In (-,-), (-,+), (+,-), (+,+) order in (u, v) signs.
    let legs: [[[f32; 2]; 2]; 4] = [
        [
            [centre_u - long / 6.0, centre_v - short / 4.0],
            [centre_u - 0.06, centre_v - 0.06],
        ],
        [
            [centre_u - long / 6.0, centre_v + short / 4.0],
            [centre_u - 0.06, centre_v + 0.06],
        ],
        [
            [centre_u + long / 6.0, centre_v - short / 4.0],
            [centre_u + 0.06, centre_v - 0.06],
        ],
        [
            [centre_u + long / 6.0, centre_v + short / 4.0],
            [centre_u + 0.06, centre_v + 0.06],
        ],
    ];
    let [leg0, leg1, leg2, leg3] = legs;
    for [foot, waist] in legs {
        sweep_upright(
            m,
            budget,
            &[at(foot[0], 0.0, foot[1]), at(waist[0], waist_y, waist[1])],
            &[0.06, 0.06],
            STEEL,
        );
    }
    // The mast: from a ring of radius 0.13 at the waist tapering to a point at the box top.
    add_loft(
        m,
        budget,
        &[
            tri_ring(at(centre_u, waist_y, centre_v), u_dir, v_dir, 0.13),
            vec![at(centre_u, height, centre_v); 3],
        ],
        STEEL,
    );
    // The point on a leg at height `y`, interpolated along the leg's line.
    let on_leg = |leg: &[[f32; 2]; 2], y: f32| {
        let t = if waist_y > 0.0 { y / waist_y } else { 0.0 };
        at(
            leg[0][0] + t * (leg[1][0] - leg[0][0]),
            y,
            leg[0][1] + t * (leg[1][1] - leg[0][1]),
        )
    };
    // The wires over the tower: lower pair, then upper pair, peaking at the tower.
    for (v, end, peak) in [
        (centre_v - lower_offset + WIRE_R, lower_end, lower_peak),
        (centre_v + lower_offset - WIRE_R, lower_end, lower_peak),
        (centre_v - upper_offset, upper_end, upper_peak),
        (centre_v + upper_offset, upper_end, upper_peak),
    ] {
        sweep_level(
            m,
            budget,
            &[at(0.0, end, v), at(centre_u, peak, v), at(long, end, v)],
            v_dir,
            [0.0, 1.0, 0.0],
            WIRE_R,
            GRID_WIRE,
        );
    }
    // The crossarms, one per wire height, tapered: shallow at the tips, deep at the middle,
    // growing downward from a level top, raised above their wires' peaks; the tips' bottoms sit
    // `0.6 * k` above the peak, where the insulators hang from.
    for (tips, peak) in [
        ([0.0, short], lower_peak),
        ([centre_v - short / 4.0, centre_v + short / 4.0], upper_peak),
    ] {
        let top_y = peak + 0.6 * k + 0.1 * k;
        let ring = |v: f32, depth: f32| {
            vec![
                at(centre_u - 0.1 * k, top_y, v),
                at(centre_u + 0.1 * k, top_y, v),
                at(centre_u, top_y - depth, v),
            ]
        };
        add_loft(
            m,
            budget,
            &[
                ring(tips[0], 0.1 * k),
                ring(centre_v, 0.5 * k),
                ring(tips[1], 0.1 * k),
            ],
            ARM,
        );
    }
    // One insulator above each wire at the tower centre: point up at its crossarm's tip bottom,
    // base at the wire's peak height. The lower wires sit `WIRE_R` from the box faces, inside
    // the base's half-width, so their centres are inset to keep every corner in the box.
    let ins_r = 0.10;
    for (cv, peak) in [
        (short - ins_r, lower_peak),
        (ins_r, lower_peak),
        (centre_v + upper_offset, upper_peak),
        (centre_v - upper_offset, upper_peak),
    ] {
        add_insulator(
            m,
            budget,
            at(centre_u, peak + 0.6 * k, cv),
            at(centre_u, peak, cv),
            u_dir,
            v_dir,
        );
    }
    // Bracing between the splayed legs only: an X from the ground to half the waist's height on
    // each of the four faces, the faces pairing the legs along v at each u sign, then along u at
    // each v sign. Higher up the legs are too close together for a brace to show.
    for (a, b) in [(leg0, leg1), (leg2, leg3), (leg0, leg2), (leg1, leg3)] {
        for (lo_leg, hi_leg) in [(a, b), (b, a)] {
            let [[foot_u, foot_v], _] = lo_leg;
            sweep_upright(
                m,
                budget,
                &[at(foot_u, 0.0, foot_v), on_leg(&hi_leg, waist_y / 2.0)],
                &[0.03, 0.03],
                STEEL,
            );
        }
    }
}

/// Builds the portal pylon into `m`: four tapering upright legs, arms both ways at the top and
/// corner to corner at mid height, insulators hanging to the wire heights, and X-bracing to the
/// top arms.
fn portal_pylon(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [x0, y0, z0] = bounds.min();
    let [width, height, length] = bounds.size();
    let across_x = width >= length;
    let (long, short) = if across_x {
        (width, length)
    } else {
        (length, width)
    };
    let at = |u: f32, y: f32, v: f32| {
        if across_x {
            [x0 + u, y0 + y, z0 + v]
        } else {
            [x0 + v, y0 + y, z0 + u]
        }
    };
    let (u_dir, v_dir): ([f32; 3], [f32; 3]) = if across_x {
        ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0])
    } else {
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0])
    };
    // A `u, v` direction in world axes, for the diagonal mid arms' cross-sections.
    let uv = |a: f32, b: f32| {
        [
            u_dir[0] * a + v_dir[0] * b,
            u_dir[1] * a + v_dir[1] * b,
            u_dir[2] * a + v_dir[2] * b,
        ]
    };
    let k = height / 9.0;
    let centre_u = long / 2.0;
    let centre_v = short / 2.0;
    let upper_offset = UPPER_OFFSET * short / 8.0;
    let mid_y = k * (LOWER_WIRE + HANG);
    // The legs, in `u, v` metres, tapering from the ground ring to the top ring.
    let legs: [[f32; 2]; 4] = [
        [centre_u - long / 4.0, centre_v - short / 4.0],
        [centre_u - long / 4.0, centre_v + short / 4.0],
        [centre_u + long / 4.0, centre_v - short / 4.0],
        [centre_u + long / 4.0, centre_v + short / 4.0],
    ];
    for [u, v] in legs {
        sweep_upright(
            m,
            budget,
            &[at(u, 0.0, v), at(u, height, v)],
            &[0.09, 0.05],
            STEEL,
        );
    }
    // The top arms, tops at the box top: along u at the low v, along v at the low u, then the
    // other two at the high v and high u.
    let arm_r = 0.06;
    let arm_y = height - arm_r;
    for (points, across) in [
        (
            vec![
                at(0.0, arm_y, centre_v - upper_offset),
                at(long, arm_y, centre_v - upper_offset),
            ],
            v_dir,
        ),
        (
            vec![
                at(centre_u - long / 4.0, arm_y, 0.0),
                at(centre_u - long / 4.0, arm_y, short),
            ],
            u_dir,
        ),
        (
            vec![
                at(0.0, arm_y, centre_v + upper_offset),
                at(long, arm_y, centre_v + upper_offset),
            ],
            v_dir,
        ),
        (
            vec![
                at(centre_u + long / 4.0, arm_y, 0.0),
                at(centre_u + long / 4.0, arm_y, short),
            ],
            u_dir,
        ),
    ] {
        sweep_level(m, budget, &points, across, [0.0, 1.0, 0.0], arm_r, STEEL);
    }
    // The mid arms: the box plan's diagonals, corner to corner, inset so no corner leaves the box.
    for (a, b, across_uv) in [
        (
            [arm_r, arm_r],
            [long - arm_r, short - arm_r],
            [-short, long],
        ),
        ([arm_r, short - arm_r], [long - arm_r, arm_r], [short, long]),
    ] {
        let len = (across_uv[0] * across_uv[0] + across_uv[1] * across_uv[1]).sqrt();
        let across = uv(across_uv[0] / len, across_uv[1] / len);
        sweep_level(
            m,
            budget,
            &[at(a[0], mid_y, a[1]), at(b[0], mid_y, b[1])],
            across,
            [0.0, 1.0, 0.0],
            arm_r,
            STEEL,
        );
    }
    // The insulators: three-sided cones, point at an arm, a triangular base at the wire height.
    // Centres at a box face are inset by the base's half-width so no corner leaves the box.
    let ins_r = 0.10;
    let top_point_y = arm_y;
    let upper_base_y = k * UPPER_WIRE;
    for v in [centre_v - upper_offset, centre_v + upper_offset] {
        for cu in [ins_r, long - ins_r] {
            add_insulator(
                m,
                budget,
                at(cu, top_point_y, v),
                at(cu, upper_base_y, v),
                u_dir,
                v_dir,
            );
        }
    }
    for u in [centre_u - long / 4.0, centre_u + long / 4.0] {
        for cv in [ins_r, short - ins_r] {
            add_insulator(
                m,
                budget,
                at(u, top_point_y, cv),
                at(u, upper_base_y, cv),
                u_dir,
                v_dir,
            );
        }
    }
    let lower_base_y = k * LOWER_WIRE;
    for cu in [ins_r, long - ins_r] {
        for cv in [ins_r, short - ins_r] {
            add_insulator(
                m,
                budget,
                at(cu, mid_y, cv),
                at(cu, lower_base_y, cv),
                u_dir,
                v_dir,
            );
        }
    }
    // X-bracing on all four faces, ground to the top arms' height.
    let [leg0, leg1, leg2, leg3] = legs;
    for (a, b) in [(leg0, leg1), (leg2, leg3), (leg0, leg2), (leg1, leg3)] {
        for (lo_leg, hi_leg) in [(a, b), (b, a)] {
            sweep_upright(
                m,
                budget,
                &[
                    at(lo_leg[0], 0.0, lo_leg[1]),
                    at(hi_leg[0], arm_y, hi_leg[1]),
                ],
                &[0.035, 0.035],
                STEEL,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{
        CheckOpts, RowSite, check_recipe, check_rows, corners_in, recipe_case, row_mesh,
    };
    use stunt_core::world::OpenModelMesh;

    const SPAN_ROW: &str = r#"{ kind = "power_span" }"#;
    const END_POLE_ROW: &str = r#"{ kind = "end_pole" }"#;
    const POLE_ROW: &str = r#"{ kind = "pole_row" }"#;
    const WIRES_ROW: &str = r#"{ kind = "wires" }"#;
    const PYLON_ROW: &str = r#"{ kind = "pylon" }"#;
    const PORTAL_PYLON_ROW: &str = r#"{ kind = "portal_pylon" }"#;
    const CROSS_WIRES_ROW: &str = r#"{ kind = "cross_wires" }"#;
    const WIRE_PAIR_ROW: &str = r#"{ kind = "wire_pair" }"#;
    const TRANSFORMER_ROW: &str = r#"{ kind = "transformer" }"#;

    fn build(row: &str, size: [f32; 3]) -> OpenModelMesh {
        row_mesh::<Line>(row, size, 0, 200)
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        let cases = [
            recipe_case("wires", WIRES_ROW),
            recipe_case("pylon", PYLON_ROW),
            recipe_case("portal-pylon", PORTAL_PYLON_ROW),
            recipe_case("cross-wires", CROSS_WIRES_ROW),
            recipe_case("wire-pair", WIRE_PAIR_ROW),
            recipe_case("transformer", TRANSFORMER_ROW),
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

    /// The poles' feet stand on the floor only at their rows' proportions.
    #[test]
    fn pole_rows_fill_their_own_boxes_with_closed_outward_solids() {
        let cases: [(_, &[RowSite]); 3] = [
            (
                recipe_case("power-span", SPAN_ROW),
                &[([4.0, 12.0, 96.0], (0, 42)), ([96.0, 12.0, 4.0], (0, 112))],
            ),
            (
                recipe_case("end-pole", END_POLE_ROW),
                &[([4.0, 12.0, 3.0], (0, 42)), ([3.0, 12.0, 4.0], (0, 112))],
            ),
            (
                recipe_case("pole-row", POLE_ROW),
                &[
                    ([4.0, 12.0, 288.0], (0, 9)),
                    ([288.0, 12.0, 4.0], (0, 28)),
                    ([4.0, 12.0, 192.0], (0, 2)),
                ],
            ),
        ];
        check_rows::<Line>(
            &cases,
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
        let timber = corners_in(&mesh, TIMBER);
        assert!(!timber.is_empty());
        assert!(timber.iter().all(|c| c[0] < -47.0), "pole at low x");
        let wire = corners_in(&mesh, WIRE);
        assert!(wire.iter().any(|c| c[0] > 47.0), "cables reach the far end");
    }

    #[test]
    fn a_power_span_runs_along_the_longer_side() {
        let mesh = build(SPAN_ROW, [4.0, 12.0, 96.0]);
        let timber = corners_in(&mesh, TIMBER);
        assert!(!timber.is_empty());
        assert!(timber.iter().all(|c| c[2] < -47.0), "pole at low z");
        let wire = corners_in(&mesh, WIRE);
        assert!(wire.iter().any(|c| c[2] > 47.0), "cables reach the far end");
    }

    /// A span's crossarm and its wires reach the two ends of its box, where the next pole and
    /// the span before it stand.
    #[test]
    fn a_power_span_reaches_both_ends_of_its_box() {
        for (size, long) in [([96.0, 12.0, 4.0], 0), ([4.0, 12.0, 96.0], 2)] {
            let mesh = build(SPAN_ROW, size);
            let half = 0.5 * size[long];
            let low = corners_in(&mesh, CROSSARM)
                .iter()
                .map(|c| c[long])
                .fold(f32::INFINITY, f32::min);
            let high = corners_in(&mesh, WIRE)
                .iter()
                .map(|c| c[long])
                .fold(f32::NEG_INFINITY, f32::max);
            assert!((low + half).abs() <= 0.001, "{size:?}: crossarm at {low}");
            // The cable's end is square to its sag, so a corner of it passes by millimetres.
            assert!(
                (-0.001..=0.005).contains(&(high - half)),
                "{size:?}: wires end at {high}"
            );
        }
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
            assert!(corners_in(&mesh, WIRE).is_empty(), "{size:?}: no wires");
            let axis = if size[0] > size[2] { 0 } else { 2 };
            let half = 0.5 * size[axis];
            let gap = size[axis] / (poles - 1) as f32;
            let timber = corners_in(&mesh, TIMBER);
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
            let timber = corners_in(&mesh, TIMBER);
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
            let reach = corners_in(&mesh, WIRE)
                .iter()
                .map(|c| c[short])
                .fold(f32::NEG_INFINITY, f32::max);
            assert!(reach > 0.3 * size[short], "{size:?}: guy reaches {reach}");
        }
    }

    /// Wires run the longer side at two heights on both sides of the centre line, reaching
    /// both ends.
    #[test]
    fn wires_reach_both_ends_at_two_heights_on_both_sides() {
        for size in [[84.0, 4.4, 8.0], [8.0, 3.0, 8.0]] {
            let mesh = build(WIRES_ROW, size);
            let (long_axis, short_axis) = if size[0] >= size[2] { (0, 2) } else { (2, 0) };
            let half_long = size[long_axis] / 2.0;
            let wire = corners_in(&mesh, GRID_WIRE);
            assert!(!wire.is_empty(), "{size:?}: no wires");
            for end in [-half_long, half_long] {
                for side in [-1.0f32, 1.0] {
                    for high in [false, true] {
                        let found = wire.iter().any(|c| {
                            (c[long_axis] - end).abs() < 1.0
                                && c[short_axis] * side > 0.0
                                && (if high {
                                    c[1] > size[1] / 2.0
                                } else {
                                    c[1] < size[1] / 2.0
                                })
                        });
                        assert!(
                            found,
                            "{size:?}: no wire at end {end}, side {side}, high {high}"
                        );
                    }
                }
            }
        }
    }

    /// At their real boxes within a budget of 200, the pylon and portal pylon lose nothing
    /// to the budget: the count is the same at a budget of 2000.
    #[test]
    fn a_pylon_and_portal_pylon_fit_200_triangles() {
        for (row, size, want) in [
            (PYLON_ROW, [12.0, 12.0, 8.0], 200),
            (PORTAL_PYLON_ROW, [8.0, 9.0, 8.0], 192),
        ] {
            let at_200 = row_mesh::<Line>(row, size, 0, 200);
            let tris = at_200.triangles.len();
            assert!(tris <= 200, "{size:?}: {tris} triangles over 200");
            assert_eq!(tris, want, "{size:?}");
            let at_2000 = row_mesh::<Line>(row, size, 0, 2000);
            assert_eq!(
                at_2000.triangles.len(),
                tris,
                "{size:?}: budget dropped pieces"
            );
        }
    }

    /// A far span draws the lower pair alone, its ends where the near span's lower pair ends.
    #[test]
    fn a_far_span_draws_the_lower_pair_alone() {
        let mesh = build(WIRES_ROW, [84.0, 0.75, 8.0]);
        let ends: Vec<f32> = corners_in(&mesh, GRID_WIRE)
            .iter()
            .filter(|c| (c[0].abs() - 42.0).abs() < 1.0)
            .map(|c| c[1])
            .collect();
        assert!(!ends.is_empty());
        // The far box stands 4.5 m above the ground.
        for y in ends {
            assert!((4.5 + y - (LOWER_WIRE - WIRE_R)).abs() <= 0.1, "end at {y}");
        }
        assert!(
            corners_in(&mesh, GRID_WIRE)
                .iter()
                .all(|c| c[2].abs() > 3.0),
            "only the outer pair"
        );
    }

    /// A span's wire ends and a lattice pylon's wire ends stand at the same heights above the
    /// ground: the span box starts 3.8 m up, the pylon box at the ground, and the mesh heights
    /// are metres above each box's own bottom.
    #[test]
    fn span_and_pylon_wire_ends_share_heights() {
        let mid = f32::midpoint(LOWER_WIRE, UPPER_WIRE);
        let mut collected: Vec<[[f32; 2]; 2]> = Vec::new();
        for (row, size, ground) in [
            (WIRES_ROW, [84.0, 4.4, 8.0], 3.8),
            (PYLON_ROW, [12.0, 12.0, 8.0], 0.0),
        ] {
            let mesh = build(row, size);
            let half = size[0] / 2.0;
            let mut ranges = [[f32::INFINITY, f32::NEG_INFINITY]; 2];
            for c in corners_in(&mesh, GRID_WIRE) {
                if (c[0].abs() - half).abs() >= 1.0 {
                    continue;
                }
                let h = c[1] + ground;
                let range = &mut ranges[usize::from(h >= mid)];
                range[0] = range[0].min(h);
                range[1] = range[1].max(h);
            }
            collected.push(ranges);
        }
        let centres = [LOWER_WIRE - WIRE_R, UPPER_WIRE - WIRE_R];
        for ranges in &collected {
            for (pair, centre) in centres.iter().enumerate() {
                let [lo, hi] = ranges[pair];
                assert!(
                    lo.is_finite() && hi.is_finite() && lo <= *centre && hi >= *centre,
                    "pair {pair}: end heights {lo}..{hi} miss centre {centre}"
                );
            }
        }
        for pair in 0..2 {
            for end in 0..2 {
                let diff = (collected[0][pair][end] - collected[1][pair][end]).abs();
                assert!(
                    diff <= 0.02,
                    "pair {pair} end {end}: span and pylon heights differ by {diff}"
                );
            }
        }
    }

    /// In a square box the crossed wires run along `z`, at two heights to both ends.
    #[test]
    fn cross_wires_run_along_z_in_a_square_box() {
        let mesh = build(CROSS_WIRES_ROW, [8.0, 3.0, 8.0]);
        let wire = corners_in(&mesh, GRID_WIRE);
        for end in [-4.0f32, 4.0] {
            for high in [false, true] {
                assert!(
                    wire.iter().any(|c| {
                        (c[2] - end).abs() < 1.0 && (if high { c[1] > 1.5 } else { c[1] < 1.5 })
                    }),
                    "no crossed wire at z end {end}, high {high}"
                );
            }
        }
    }

    /// The pair's upper wire hugs the shorter side's low edge and its lower wire the high edge,
    /// whichever way the box is turned.
    #[test]
    fn a_wire_pair_high_side_follows_the_box() {
        for (size, short_axis) in [([8.0, 3.0, 6.0], 2usize), ([6.0, 3.0, 8.0], 0)] {
            let mesh = build(WIRE_PAIR_ROW, size);
            let wire = corners_in(&mesh, GRID_WIRE);
            let (upper, lower): (Vec<_>, Vec<_>) = wire.iter().partition(|c| c[1] > size[1] / 2.0);
            assert!(!upper.is_empty() && !lower.is_empty(), "{size:?}");
            assert!(
                upper.iter().all(|c: &&[f32; 3]| c[short_axis] < 0.0),
                "{size:?}: upper wire at the low end: {upper:?}"
            );
            assert!(
                lower.iter().all(|c: &&[f32; 3]| c[short_axis] > 0.0),
                "{size:?}: lower wire at the high end: {lower:?}"
            );
        }
    }

    /// The new kinds lose nothing at a budget of 200: the mesh is the mesh at 100000.
    #[test]
    fn the_new_kinds_fit_200_triangles() {
        for (row, size) in [
            (CROSS_WIRES_ROW, [8.0, 3.0, 8.0]),
            (WIRE_PAIR_ROW, [8.0, 3.0, 6.0]),
            (TRANSFORMER_ROW, [8.0, 8.2, 8.0]),
        ] {
            let at_200 = row_mesh::<Line>(row, size, 0, 200);
            assert!(
                at_200.triangles.len() <= 200,
                "{row} {size:?}: {} triangles over 200",
                at_200.triangles.len()
            );
            let at_full = row_mesh::<Line>(row, size, 0, 100_000);
            assert_eq!(at_200, at_full, "{row} {size:?}: budget dropped pieces");
        }
    }
}
