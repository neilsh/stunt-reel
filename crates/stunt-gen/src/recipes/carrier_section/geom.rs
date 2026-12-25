//! Deck, hull and marking geometry for carrier sections.

use super::Kind;
use crate::parts::mark::Mark;
use crate::prelude::*;
use crate::solid::{SideShading, rod, taper_box};

/// Box measures in centred metres, with the deck top pinned at 5 m.
#[derive(Clone, Copy)]
pub(super) struct Dims {
    pub(super) w: f32,
    pub(super) h: f32,
    pub(super) l: f32,
    pub(super) top: f32,
    pub(super) bot: f32,
    pub(super) spon_top: f32,
    pub(super) spon_w: f32,
    pub(super) mirror_z: bool,
}

impl Kind {
    pub(super) const fn island(self) -> bool {
        matches!(
            self,
            Self::IslandTowerGuns
                | Self::IslandFunnelGuns
                | Self::IslandLong
                | Self::IslandGuns
                | Self::IslandGunsRails
                | Self::IslandBridge
                | Self::IslandFunnel
                | Self::Whole
        )
    }
}

/// Linear interpolation over `(t, value)` control points, clamped at the ends.
pub(super) fn interp(points: &[(f32, f32)], t: f32) -> f32 {
    let Some(&first) = points.first() else {
        return 0.0;
    };
    let Some(&last) = points.last() else {
        return first.1;
    };
    if t <= first.0 {
        return first.1;
    }
    if t >= last.0 {
        return last.1;
    }
    for pair in points.windows(2) {
        let [(t0, v0), (t1, v1)] = pair else {
            continue;
        };
        if t >= *t0 && t <= *t1 && t1 > t0 {
            return v0 + (v1 - v0) * (t - t0) / (t1 - t0);
        }
    }
    last.1
}

/// Deck stations `(t, left x, right x)`, `t` from `-z` (-1) to `+z` (1).
pub(super) fn deck_stations(kind: Kind, d: Dims) -> Vec<(f32, f32, f32)> {
    let hw = d.w / 2.0;
    let full = (-hw, hw);
    let island = (-hw + d.spon_w, hw);
    // Where a sponson narrows, the deck fills in to its inner edge.
    let beside_sponson = || {
        spon_stations(kind, d)
            .iter()
            .map(|&(t, width)| (t, spon_edges(d, width).1, hw))
            .collect()
    };
    match kind {
        Kind::Bow => vec![(-1.0, full.0, full.1), (1.0, -hw * 0.84, hw * 0.84)],
        Kind::Stern => vec![(-1.0, full.0, full.1), (1.0, -hw * 0.67, hw * 0.67)],
        Kind::Deck | Kind::DeckHangar => {
            vec![(-1.0, full.0, full.1), (1.0, full.0, full.1)]
        }
        // Narrower and tapering, so the edge posts lean out to the box sides.
        Kind::DeckPosts | Kind::DeckNets => {
            vec![(-1.0, -hw * 0.76, hw * 0.76), (1.0, -hw * 0.9, hw * 0.9)]
        }
        Kind::DeckTaper => vec![(-1.0, -hw * 0.68, hw * 0.68), (1.0, full.0, full.1)],
        Kind::BowThin => {
            vec![
                (-1.0, full.0, full.1),
                (0.1, full.0, full.1),
                (1.0, -hw * 0.6, hw * 0.6),
            ]
        }
        Kind::SternThin => vec![
            (-1.0, -hw * 0.5, hw * 0.5),
            (-0.1, full.0, full.1),
            (1.0, full.0, full.1),
        ],
        Kind::DeckFlare => vec![(-1.0, full.0, full.1), (1.0, -hw * 0.83, hw * 0.83)],
        Kind::DeckEnd => vec![(-1.0, -hw * 0.76, hw * 0.76), (1.0, full.0, full.1)],
        Kind::Whole => {
            let cx = f32::midpoint(island.0, island.1);
            let hd = (island.1 - island.0) / 2.0;
            vec![
                (-1.0, cx - hd * 0.55, cx + hd * 0.55),
                (-0.75, island.0, island.1),
                (0.75, island.0, island.1),
                (1.0, cx - hd * 0.65, cx + hd * 0.65),
            ]
        }
        _ => beside_sponson(),
    }
}

/// The outer and inner x of a sponson `width` wide, centred on its full width's centreline.
pub(super) fn spon_edges(d: Dims, width: f32) -> (f32, f32) {
    let centre = spon_centre(d);
    (centre - width / 2.0, centre + width / 2.0)
}

/// The deck's left and right edges at share `t` of its length.
pub(super) fn deck_at(stations: &[(f32, f32, f32)], t: f32) -> (f32, f32) {
    let left: Vec<(f32, f32)> = stations.iter().map(|&(s, l, _)| (s, l)).collect();
    let right: Vec<(f32, f32)> = stations.iter().map(|&(s, _, r)| (s, r)).collect();
    (interp(&left, t), interp(&right, t))
}

/// Sponson width stations `(t, width)` for island kinds.
pub(super) fn spon_stations(kind: Kind, d: Dims) -> Vec<(f32, f32)> {
    let sw = d.spon_w;
    match kind {
        Kind::IslandTowerGuns => vec![(-1.0, sw), (0.1, sw), (1.0, 0.0)],
        Kind::IslandFunnelGuns => vec![(-1.0, 0.0), (-0.6, sw), (1.0, sw)],
        Kind::IslandLong => vec![(-1.0, 0.0), (-0.55, sw), (0.55, sw), (1.0, 0.0)],
        Kind::IslandGuns | Kind::IslandGunsRails => {
            if d.mirror_z {
                vec![(-1.0, 0.0), (1.0, sw)]
            } else {
                vec![(-1.0, sw), (1.0, 0.0)]
            }
        }
        Kind::Whole => vec![(-0.45, 0.0), (-0.2, sw), (0.2, sw), (0.45, 0.0)],
        _ => vec![(-1.0, sw), (1.0, sw)],
    }
}

/// Control points `(t, share)` of the hull bottom's height along the section.
pub(super) fn hull_bottom_points(kind: Kind) -> &'static [(f32, f32)] {
    match kind {
        Kind::Bow => &[(-1.0, 0.0), (-0.5, 0.0), (1.0, 1.0)],
        Kind::Stern => &[(-1.0, 0.0), (0.3, 0.0), (1.0, 0.85)],
        Kind::DeckTaper => &[(-1.0, 1.0), (-0.8, 0.0), (1.0, 0.0)],
        Kind::DeckEnd => &[(-1.0, 1.0), (-0.76, 0.0), (1.0, 0.0)],
        Kind::BowThin => &[(-1.0, 0.0), (0.6, 0.0), (1.0, 1.0)],
        Kind::SternThin => &[(-1.0, 1.0), (-0.84, 0.0), (1.0, 0.0)],
        Kind::Whole => &[(-1.0, 0.9), (-0.75, 0.0), (0.75, 0.0), (1.0, 0.9)],
        _ => &[(-1.0, 0.0), (1.0, 0.0)],
    }
}

/// The hull bottom's height share of the hull depth at share `t`.
pub(super) fn hull_bottom(kind: Kind, t: f32) -> f32 {
    interp(hull_bottom_points(kind), t)
}

/// A plan polygon extruded between `y0` and `y1` in `colour`.
pub(super) fn slab(plan: &[[f32; 2]], y0: f32, y1: f32, colour: Colour) -> Model {
    let mut model = Model::new();
    if let Ok(profile) = Profile::poly(plan)
        && let Ok(solid) = Solid::extrude(&profile, Axis::Y, y0..y1, Caps::Both)
    {
        model.add(solid, colour, Look::Flat);
    }
    model
}

/// A plain box between opposite corners in `colour`.
pub(super) fn boxm(lo: [f32; 3], hi: [f32; 3], colour: Colour) -> Model {
    let mut model = Model::new();
    if let Ok(span) = Box3::from_min_max(lo, hi) {
        model.add(Solid::box_(span), colour, Look::Flat);
    }
    model
}

/// A tapered box between opposite corners in `colour`, top pulled in by `insets`.
pub(super) fn taperm(lo: [f32; 3], hi: [f32; 3], insets: [f32; 4], colour: Colour) -> Model {
    let mut model = Model::new();
    if let Ok(span) = Box3::from_min_max(lo, hi) {
        model.add(taper_box(insets, false).fit_box(span), colour, Look::Flat);
    }
    model
}

/// One three-sided rod from `a` to `b`, when it has any area, held inside the box: a rod
/// poking out would make the fit shrink the whole section and move its deck.
pub(super) fn rodm(
    model: &mut Model,
    d: Dims,
    a: [f32; 3],
    b: [f32; 3],
    radius: f32,
    colour: Colour,
) {
    let (hw, hl) = (d.w / 2.0, d.l / 2.0);
    let solid = rod(a, b, radius, 3)
        .map(|[x, y, z]| [x.clamp(-hw, hw), y.clamp(0.0, d.h), z.clamp(-hl, hl)]);
    if solid.tris() > 0 {
        model.add(solid, colour, Look::Flat);
    }
}

/// A flat upward quad `corners` on the deck slab's top face, as a decal in `colour`.
///
/// The corners are in sheet order (across, then along); the frame swaps the axes so
/// `u x v` points up, and the unit square ring then covers the quad exactly.
pub(super) fn quad_mark(corners: [[f32; 3]; 4], colour: Colour) -> Mark {
    let [c0, c1, _, c3] = corners;
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    Mark {
        frame: FaceFrame {
            o: c0,
            u: sub(c3, c0),
            v: sub(c1, c0),
        },
        reach: 0.01,
        ring: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        colour,
        look: None,
    }
}

/// Adds `piece` to `m` when `budget` can pay for it.
pub(super) fn add(m: &mut Model, budget: &mut Budget, piece: Model) {
    m.try_add(budget, piece);
}

/// The dark navy-grey hull loft under the deck, centred on the ship's centreline.
pub(super) fn hull(kind: Kind, d: Dims, stations: &[(f32, f32, f32)], centre_x: f32) -> Model {
    let mut rings = Vec::new();
    let ts: Vec<f32> = if kind == Kind::Whole {
        vec![-1.0, -0.75, 0.75, 1.0]
    } else {
        let mut v: Vec<f32> = hull_bottom_points(kind).iter().map(|&(t, _)| t).collect();
        v.extend([-0.5, 0.0, 0.5]);
        v.sort_by(f32::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        v
    };
    for &t in &ts {
        // An island section's hull keeps one width under a deck that fills in beside the sponson.
        let (xl, xr) = if kind.island() && kind != Kind::Whole {
            (-d.w / 2.0 + d.spon_w, d.w / 2.0)
        } else {
            deck_at(stations, t)
        };
        let half_t = ((xr - xl) / 2.0 * 0.82).max(0.25);
        let cx = if kind.island() {
            centre_x
        } else {
            f32::midpoint(xl, xr)
        };
        let yb = d.bot * hull_bottom(kind, t);
        // The hull top ends exactly at the deck slab's underside (`d.bot`): no overlap,
        // and no second plane inside the slab.
        let yt = d.bot;
        let ybelt = yb + (yt - yb) * 0.5;
        let (hb, hs) = (half_t * 0.55, half_t);
        let ht = half_t * 0.92;
        let z = t * d.l / 2.0;
        if kind == Kind::Whole {
            rings.push(vec![
                [cx - hb, yb, z],
                [cx + hb, yb, z],
                [cx + ht, yt, z],
                [cx - ht, yt, z],
            ]);
        } else {
            rings.push(vec![
                [cx - hb, yb, z],
                [cx + hb, yb, z],
                [cx + hs, ybelt, z],
                [cx + ht, yt, z],
                [cx - ht, yt, z],
                [cx - hs, ybelt, z],
            ]);
        }
    }
    let mut model = Model::new();
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        model.add(solid, swatch::NAVY_GREY.darker(0.25), Look::Flat);
    }
    model
}

/// The centreline's x: offset on island sections, the deck's middle on `whole`, else 0.
pub(super) fn centre_x(kind: Kind, d: Dims, stations: &[(f32, f32, f32)]) -> f32 {
    let (xl, xr) = deck_at(stations, 0.0);
    let want = match kind {
        Kind::Whole => f32::midpoint(xl, xr),
        _ if kind.island() => d.w / 2.0 - 6.0,
        _ => 0.0,
    };
    want.clamp(xl + 0.35, xr - 0.35)
}

/// The deck markings' weathered white.
pub(super) fn paint_white() -> Colour {
    swatch::WHITE.darker(0.2)
}

/// Deck markings: dashed white centreline and white lines 0.8 m inside each edge, as decals
/// on the deck slab's top face (`top - 0.02`), keeping the sheets' plan outline.
pub(super) fn markings(kind: Kind, d: Dims, stations: &[(f32, f32, f32)]) -> Vec<Mark> {
    let top = d.top - 0.02;
    let mut marks = Vec::new();
    let cx = centre_x(kind, d, stations);
    for k in 0..64u16 {
        let z = -d.l / 2.0 + 1.0 + 4.0 * f32::from(k);
        if z >= d.l / 2.0 - 0.3 {
            break;
        }
        let end = (z + 2.0).min(d.l / 2.0 - 0.05);
        let (xl, xr) = deck_at(stations, (z + end) / d.l);
        let whole_end = kind == Kind::Whole && ((z + end) / d.l).abs() > 0.75;
        if !whole_end && xr - xl > 0.7 && cx > xl + 0.25 && cx < xr - 0.25 && end > z {
            marks.push(quad_mark(
                [
                    [cx - 0.08, top, z],
                    [cx + 0.08, top, z],
                    [cx + 0.08, top, end],
                    [cx - 0.08, top, end],
                ],
                paint_white(),
            ));
        }
    }
    for pair in stations.windows(2) {
        let [(t0, l0, r0), (t1, l1, r1)] = pair else {
            continue;
        };
        let z0 = t0 * d.l / 2.0;
        let z1 = t1 * d.l / 2.0;
        let whole_end = kind == Kind::Whole && (*t0 < -0.7 || *t1 > 0.7);
        if !whole_end && r0 - l0 > 1.3 && r1 - l1 > 1.3 {
            marks.push(quad_mark(
                [
                    [l0 + 0.68, top, z0],
                    [l0 + 0.8, top, z0],
                    [l1 + 0.8, top, z1],
                    [l1 + 0.68, top, z1],
                ],
                paint_white(),
            ));
            marks.push(quad_mark(
                [
                    [r0 - 0.8, top, z0],
                    [r0 - 0.68, top, z0],
                    [r1 - 0.68, top, z1],
                    [r1 - 0.8, top, z1],
                ],
                paint_white(),
            ));
        }
    }
    marks
}

/// Light superstructure grey.
pub(super) fn light() -> Colour {
    swatch::GREY.lighter(0.3)
}

/// Dark window-band grey.
pub(super) fn glass() -> Colour {
    swatch::GLASS
}

/// The sponson's centreline.
pub(super) fn spon_centre(d: Dims) -> f32 {
    -d.w / 2.0 + d.spon_w / 2.0
}
