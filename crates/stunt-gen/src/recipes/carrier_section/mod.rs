//! Aircraft-carrier sections whose flight decks meet at y = 5 m (#3387).

use serde::Deserialize;

use crate::parts::paint::Paint;
use crate::parts::railing::{Railing, railing};
use crate::prelude::*;

mod geom;
mod island;

use geom::{
    Dims, add, boxm, centre_x, deck_at, deck_stations, hull, markings, rodm, slab, spon_edges,
    spon_stations,
};
use island::{bridge_island, crane, deckhouse, funnel, gun, hangar};

/// The carrier-section recipe.
#[derive(Clone, Copy, Debug)]
pub struct CarrierSection;

/// Which carrier section a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Bow piece: tapering deck, keel only under the `-z` quarter, then a long rake up.
    Bow,
    /// Stern piece: tapering deck, hull bottom raking up toward `+z`.
    Stern,
    /// Plain rectangular deck piece.
    Deck,
    /// Deck widening toward `+z`, slanted hull end at `-z`, paired whip aerials leaning out to the box top.
    DeckTaper,
    /// Full width for the `-z` 55%, then tapering to 0.6; short rake at `+z`.
    BowThin,
    /// Full width for the `+z` 55%, tapering to 0.5 at `-z`; short rake there.
    SternThin,
    /// Deck narrowing from full at `-z` to 0.83 at `+z`.
    DeckFlare,
    /// Narrowed deck with two posts leaning out from each side, up to the box top.
    DeckPosts,
    /// [`Kind::DeckPosts`] with safety-net wires strung along each side.
    DeckNets,
    /// Deck widening from 0.76 at `-z` to full at `+z`, slanted hull end at `-z`.
    DeckEnd,
    /// Full deck with a dark hangar door on the `-x` hull side.
    DeckHangar,
    /// Island with a stepped bridge tower and mast in the `-z` half, two gun mounts toward `+z`.
    IslandTowerGuns,
    /// Island with a raked funnel in the `+z` half and gun mounts toward `-z`.
    IslandFunnelGuns,
    /// Long island section: deckhouse, funnel, stepped bridge, a gun mount near each end.
    IslandLong,
    /// Low island section: two gun turrets toward `-z` aiming at a lattice crane toward `+z`.
    IslandGuns,
    /// [`Kind::IslandGuns`] plus a railing along the sponson's outer edge.
    IslandGunsRails,
    /// Boxy bridge island with one window strip, a mast and a radar plate.
    IslandBridge,
    /// One large raked funnel with a black cap on a low deckhouse.
    IslandFunnel,
    /// A complete small carrier: parallel-sided amidships, narrowing at the ends.
    Whole,
}

/// What a carrier-section row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which section it is.
    pub kind: Kind,
    /// The flight-deck paint.
    pub deck: Paint,
    /// Mirror the island layout along z (turrets and crane swap ends).
    #[serde(default)]
    pub mirror_z: bool,
}

impl Recipe for CarrierSection {
    const NAME: &'static str = "carrier_section";
    const FLOOR: u32 = 100;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let [w, h, l] = site.size;
        if w <= 0.0 || l <= 0.0 || h <= 0.0 {
            return;
        }
        let top = 5.0f32.min(h);
        let d = Dims {
            w,
            h,
            l,
            top,
            bot: top - 0.45,
            spon_top: top - 0.1,
            spon_w: if p.kind.island() {
                4.0f32.min(w * 0.38)
            } else {
                0.0
            },
            mirror_z: p.mirror_z,
        };
        let stations = deck_stations(p.kind, d);
        let cx = centre_x(p.kind, d, &stations);
        let mut budget = site.budget();
        // Deck and hull first, so a short budget keeps them.
        let mut deck_plan: Vec<[f32; 2]> =
            stations.iter().map(|&(t, _, r)| [r, t * l / 2.0]).collect();
        deck_plan.extend(stations.iter().rev().map(|&(t, lft, _)| [lft, t * l / 2.0]));
        add(m, &mut budget, hull(p.kind, d, &stations, cx));
        // The marks lie inside the deck piece with an unlimited budget, so `try_add`
        // above pays for the deck and its marks together (parts::mark).
        let mut deck = slab(&deck_plan, d.bot, top - 0.02, p.deck.colour());
        for mark in markings(p.kind, d, &stations) {
            mark.lay(&mut deck, &mut Budget(u32::MAX));
        }
        add(m, &mut budget, deck);
        if p.kind == Kind::Whole {
            add(
                m,
                &mut budget,
                boxm(
                    [-w / 2.0, d.spon_top - 1.0, -l * 0.2],
                    [-w / 2.0 + d.spon_w, d.spon_top, l * 0.2],
                    swatch::GREY.lighter(0.12),
                ),
            );
        } else if p.kind.island() {
            let spon: Vec<(f32, f32)> = spon_stations(p.kind, d);
            let mut pts: Vec<[f32; 2]> = spon
                .iter()
                .map(|&(t, wd)| [spon_edges(d, wd).1, t * l / 2.0])
                .collect();
            // A pointed end is one vertex, so the outer side skips it.
            pts.extend(
                spon.iter()
                    .rev()
                    .filter(|&&(_, wd)| wd > 0.0)
                    .map(|&(t, wd)| [spon_edges(d, wd).0, t * l / 2.0]),
            );
            add(
                m,
                &mut budget,
                slab(
                    &pts,
                    d.spon_top - 1.0,
                    d.spon_top,
                    swatch::GREY.lighter(0.12),
                ),
            );
        }
        match p.kind {
            Kind::DeckTaper => {
                let mut piece = Model::new();
                let dark = swatch::BLACK;
                for (side, t) in [(-1.0f32, -0.25f32), (1.0, 0.25)] {
                    let (xl, xr) = deck_at(&stations, t);
                    let x = if side < 0.0 { xl + 0.15 } else { xr - 0.15 };
                    // Each side's pair of whips leans outboard.
                    for z in [t * l / 2.0 - 0.9, t * l / 2.0 + 0.9] {
                        let tip = (x + side * 1.1).clamp(-w / 2.0, w / 2.0);
                        rodm(&mut piece, d, [x, top - 0.1, z], [tip, h, z], 0.04, dark);
                    }
                }
                add(m, &mut budget, piece);
            }
            Kind::DeckPosts | Kind::DeckNets => {
                let mut piece = Model::new();
                let dark = swatch::NAVY_GREY.darker(0.2);
                let (foot_y, ends) = (top - 0.3, [-0.25f32, 0.25]);
                for sx in [-1.0f32, 1.0] {
                    // Each post's foot on the tapering deck edge and tip on the box side.
                    let posts = ends.map(|t| {
                        let foot = sx * deck_at(&stations, t * 2.0).1;
                        [[foot, foot_y, t * l], [sx * w / 2.0, h, t * l]]
                    });
                    for [foot, tip] in posts {
                        rodm(&mut piece, d, foot, tip, 0.07, dark);
                    }
                    if p.kind == Kind::DeckNets {
                        let [aft, fore] = posts;
                        for share in [0.55f32, 1.0] {
                            let at = |[[x0, y0, z0], [x1, y1, z1]]: [[f32; 3]; 2]| {
                                [
                                    x0 + (x1 - x0) * share,
                                    y0 + (y1 - y0) * share,
                                    z0 + (z1 - z0) * share,
                                ]
                            };
                            rodm(&mut piece, d, at(aft), at(fore), 0.03, dark);
                        }
                    }
                }
                add(m, &mut budget, piece);
            }
            Kind::DeckHangar => {
                hangar(m, &mut budget, d);
                if h > top + 0.08 {
                    let mut piece = Model::new();
                    for sx in [-1.0f32, 1.0] {
                        let xa = (sx * (w / 2.0 - 0.3)).min(sx * (w / 2.0 - 0.14));
                        let xb = (sx * (w / 2.0 - 0.3)).max(sx * (w / 2.0 - 0.14));
                        for sz in [-0.25f32, 0.25] {
                            piece.push(boxm(
                                [xa, top, sz * l - 0.08],
                                [xb, h, sz * l + 0.08],
                                swatch::BLACK.lighter(0.15),
                            ));
                        }
                    }
                    add(m, &mut budget, piece);
                }
            }
            Kind::IslandTowerGuns => {
                bridge_island(m, &mut budget, d, -l * 0.22, false);
                gun(m, &mut budget, d, p.kind, 0.25, 1.0, false);
                gun(m, &mut budget, d, p.kind, 0.48, 1.0, false);
            }
            Kind::IslandFunnelGuns => {
                let base = deckhouse(m, &mut budget, d, l * 0.2, l * 0.12);
                funnel(m, &mut budget, d, l * 0.2, base, h, false);
                gun(m, &mut budget, d, p.kind, -0.3, -1.0, false);
                gun(m, &mut budget, d, p.kind, -0.05, -1.0, false);
            }
            Kind::IslandLong => {
                let hz = l * 0.26;
                let top_house = deckhouse(m, &mut budget, d, 0.0, hz);
                bridge_island(m, &mut budget, d, -l * 0.15, false);
                let ftop = d.spon_top + (h - d.spon_top) * 0.78;
                funnel(m, &mut budget, d, l * 0.18, top_house, ftop, false);
                gun(m, &mut budget, d, p.kind, -0.76, -1.0, false);
                gun(m, &mut budget, d, p.kind, 0.76, 1.0, false);
            }
            Kind::IslandGuns | Kind::IslandGunsRails => {
                let s = if p.mirror_z { 1.0 } else { -1.0 };
                gun(m, &mut budget, d, p.kind, s * 0.58, -s, true);
                gun(m, &mut budget, d, p.kind, s * 0.16, -s, false);
                crane(m, &mut budget, d, p.kind, -s * 0.45);
                if p.kind == Kind::IslandGunsRails {
                    let pts: Vec<[f32; 3]> = spon_stations(p.kind, d)
                        .iter()
                        .map(|&(t, wd)| [spon_edges(d, wd).0 + 0.15, d.spon_top, t * l / 2.0])
                        .collect();
                    let height = (h - d.spon_top).clamp(0.2, 0.9);
                    add(
                        m,
                        &mut budget,
                        railing(Path::new(&pts), Railing::new(height), swatch::GREY),
                    );
                }
            }
            Kind::IslandBridge => {
                bridge_island(m, &mut budget, d, 0.0, false);
            }
            Kind::IslandFunnel => {
                let base = deckhouse(m, &mut budget, d, 0.0, l * 0.22);
                funnel(m, &mut budget, d, 0.0, base, h, false);
            }
            Kind::Whole => {
                let house_top = bridge_island(m, &mut budget, d, -l * 0.07, true);
                let ftop = d.spon_top + (h - d.spon_top) * 0.62;
                funnel(m, &mut budget, d, l * 0.09, house_top, ftop, true);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
