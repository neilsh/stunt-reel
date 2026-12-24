//! Aircraft-carrier sections whose flight decks meet at y = 5 m (#3387).

use serde::Deserialize;

use crate::parts::paint::Paint;
use crate::parts::railing::{Railing, railing};
use crate::prelude::*;

mod geom;
mod island;

use geom::{
    Dims, add, boxm, centre_x, deck_at, deck_stations, hull, markings, rodm, slab, spon_stations,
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
    /// Deck widening toward `+z`, slanted hull end at `-z`, whip aerials to the box top.
    DeckTaper,
    /// Full width for the `-z` 55%, then tapering to 0.6; shallow hull.
    BowThin,
    /// Full width for the `+z` 55%, tapering to 0.5 at `-z`; shallow hull.
    SternThin,
    /// Deck narrowing from full at `-z` to 0.83 at `+z`.
    DeckFlare,
    /// Full deck with two edge posts each side up to the box top.
    DeckPosts,
    /// Full deck with a pair of posts joined by two wires across it, up to the box top.
    DeckBarrier,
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
    /// Low island section: two gun turrets toward `-z`, a lattice crane toward `+z`.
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
    const FIT: FitMode = FitMode::Stretch;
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
        add(
            m,
            &mut budget,
            slab(&deck_plan, d.bot, top - 0.02, p.deck.colour()),
        );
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
                .map(|&(t, wd)| [-w / 2.0 + wd, t * l / 2.0])
                .collect();
            pts.extend(spon.iter().rev().map(|&(t, _)| [-w / 2.0, t * l / 2.0]));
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
        add(m, &mut budget, markings(p.kind, d, &stations));
        match p.kind {
            Kind::DeckTaper => {
                let mut piece = Model::new();
                let dark = swatch::BLACK;
                for (side, t) in [(-1.0f32, -0.25f32), (1.0, 0.25)] {
                    let (xl, xr) = deck_at(&stations, t);
                    let x = if side < 0.0 { xl + 0.15 } else { xr - 0.15 };
                    rodm(
                        &mut piece,
                        [x, top, t * l / 2.0],
                        [x, h, t * l / 2.0],
                        0.03,
                        dark,
                    );
                }
                add(m, &mut budget, piece);
            }
            Kind::DeckPosts => {
                let mut piece = Model::new();
                for sx in [-1.0f32, 1.0] {
                    let xa = (sx * (w / 2.0 - 0.28)).min(sx * (w / 2.0 - 0.06));
                    let xb = (sx * (w / 2.0 - 0.28)).max(sx * (w / 2.0 - 0.06));
                    for sz in [-0.25f32, 0.25] {
                        piece.push(boxm(
                            [xa, top, sz * l - 0.11],
                            [xb, h, sz * l + 0.11],
                            swatch::NAVY_GREY.darker(0.2),
                        ));
                    }
                }
                add(m, &mut budget, piece);
            }
            Kind::DeckBarrier => {
                let mut piece = Model::new();
                let dark = swatch::NAVY_GREY.darker(0.2);
                for sx in [-1.0f32, 1.0] {
                    let xa = (sx * (w / 2.0 - 0.28)).min(sx * (w / 2.0 - 0.06));
                    let xb = (sx * (w / 2.0 - 0.28)).max(sx * (w / 2.0 - 0.06));
                    piece.push(boxm([xa, top, -0.11], [xb, h, 0.11], dark));
                }
                for dy in [0.45f32, 1.0] {
                    let y = if h - dy > top + 0.1 {
                        h - dy
                    } else {
                        top + dy * 0.3
                    };
                    rodm(
                        &mut piece,
                        [-w / 2.0 + 0.17, y, 0.0],
                        [w / 2.0 - 0.17, y, 0.0],
                        0.025,
                        dark,
                    );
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
                bridge_island(m, &mut budget, d, p.kind, -l * 0.22, -0.44, false);
                gun(m, &mut budget, d, p.kind, 0.25, false);
                gun(m, &mut budget, d, p.kind, 0.48, false);
            }
            Kind::IslandFunnelGuns => {
                let base = deckhouse(m, &mut budget, d, p.kind, l * 0.2, 0.4, l * 0.12);
                funnel(m, &mut budget, d, p.kind, l * 0.2, 0.4, base, h, false);
                gun(m, &mut budget, d, p.kind, -0.3, false);
                gun(m, &mut budget, d, p.kind, -0.05, false);
            }
            Kind::IslandLong => {
                let hz = l * 0.26;
                let top_house = deckhouse(m, &mut budget, d, p.kind, 0.0, 0.0, hz);
                bridge_island(m, &mut budget, d, p.kind, -l * 0.15, -0.3, false);
                let ftop = d.spon_top + (h - d.spon_top) * 0.78;
                funnel(
                    m,
                    &mut budget,
                    d,
                    p.kind,
                    l * 0.18,
                    0.36,
                    top_house,
                    ftop,
                    false,
                );
                gun(m, &mut budget, d, p.kind, -0.76, false);
                gun(m, &mut budget, d, p.kind, 0.76, false);
            }
            Kind::IslandGuns | Kind::IslandGunsRails => {
                let s = if p.mirror_z { 1.0 } else { -1.0 };
                gun(m, &mut budget, d, p.kind, s * 0.58, true);
                gun(m, &mut budget, d, p.kind, s * 0.16, false);
                crane(m, &mut budget, d, p.kind, -s * 0.45);
                if p.kind == Kind::IslandGunsRails {
                    let pts: Vec<[f32; 3]> = spon_stations(p.kind, d)
                        .iter()
                        .map(|&(t, _)| [-w / 2.0 + 0.15, d.spon_top, t * l / 2.0])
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
                bridge_island(m, &mut budget, d, p.kind, 0.0, 0.0, false);
            }
            Kind::IslandFunnel => {
                let base = deckhouse(m, &mut budget, d, p.kind, 0.0, 0.0, l * 0.22);
                funnel(m, &mut budget, d, p.kind, 0.0, 0.0, base, h, false);
            }
            Kind::Whole => {
                let house_top = bridge_island(m, &mut budget, d, p.kind, -l * 0.07, 0.0, true);
                let ftop = d.spon_top + (h - d.spon_top) * 0.62;
                funnel(
                    m,
                    &mut budget,
                    d,
                    p.kind,
                    l * 0.09,
                    0.0,
                    house_top,
                    ftop,
                    true,
                );
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
