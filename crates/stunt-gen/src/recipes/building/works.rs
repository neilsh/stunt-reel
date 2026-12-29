//! The industrial plant (#3060): twin silos, a boiler house with an open steel tower, a pipe
//! bridge and an arched machine hall.

use crate::colour::swatch;
use crate::model::{Look, Model};
use crate::parts::roof::Roof;
use crate::solid::{BottomCap, PrismSpec, SideShading, Solid, prism, rod};

use super::trim::Placed;
use super::{BuildingParams, Frame, Mass, Trim, mass, params};

/// A piece of the works drawn in a mass's box in place of walls and a roof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Two domed silos side by side along `u`, each with a ladder up its front.
    Silos,
    /// An open steel tower: posts and decks, with a stair up its front.
    Tower,
    /// A pipe bridge running along `u` on trestles.
    Bridge,
    /// Bent pipes rising from the floor into the wall at `u = 0`.
    Manifold,
}

/// How thick a steel post or a thin pipe is, in metres.
const ROD: f32 = 0.18;
/// How thick a pipe on the bridge or at the hall is, in metres.
const PIPE: f32 = 0.35;

/// The model of `piece` at `p`, in metres; `fine` adds its small pieces.
pub(super) fn draw(piece: Piece, p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    match piece {
        Piece::Silos => silos(&mut out, p, fine),
        Piece::Tower => tower(&mut out, p, fine),
        Piece::Bridge => bridge(&mut out, p, fine),
        Piece::Manifold => manifold(&mut out, p, fine),
    }
    out
}

/// Half a rod of `r` metres, as shares of the box along `u` and `v`.
fn inset(p: &Placed, r: f32) -> [f32; 2] {
    let [w, _, l] = p.bounds.size();
    let (x, z) = (r / w.max(1e-6), r / l.max(1e-6));
    match p.front {
        crate::space::Side::S | crate::space::Side::N => [x, z],
        crate::space::Side::E | crate::space::Side::W => [z, x],
    }
}

/// A rod of radius `r` between two `[u, v, t]` points of the box.
fn bar(p: &Placed, a: [f32; 3], b: [f32; 3], r: f32) -> Solid {
    rod(p.at(a[0], a[1], a[2]), p.at(b[0], b[1], b[2]), r, 3)
}

/// An upright round of `sides` about `foot`, its radius `r` metres narrowing to `top` of it.
fn round(foot: [f32; 3], r: f32, height: f32, top: f32, sides: usize) -> Solid {
    let spec = PrismSpec {
        sides,
        top_radius: top,
        phase_radians: 0.0,
        side_shading: SideShading::Smooth,
        bottom_cap: BottomCap::Capped,
    };
    prism(spec).scale([r, height, r]).translate(foot)
}

fn silos(out: &mut Model, p: &Placed, fine: bool) {
    let [w, h, l] = p.bounds.size();
    let (along, deep) = match p.front {
        crate::space::Side::S | crate::space::Side::N => (w, l),
        crate::space::Side::E | crate::space::Side::W => (l, w),
    };
    let r = (along * 0.23).min(deep * 0.48);
    let sides = if fine { 10 } else { 5 };
    for u in [0.25, 0.75] {
        let foot = p.at(u, 0.5, 0.0);
        let tall = if fine { 0.9 } else { 1.0 };
        out.add(
            round(foot, r, h * tall, 1.0, sides),
            swatch::WHITE,
            Look::Gouraud,
        );
        if fine {
            out.add(
                round(p.at(u, 0.5, 0.9), r, h * 0.1, 0.25, sides),
                swatch::CHROME,
                Look::Gouraud,
            );
            // A ladder up the front and a rail round the top.
            let v = 0.5 - r / deep;
            let du = 0.35 / along;
            out.add(
                p.block([u - du, u + du], [v - 0.3 / deep, v], [0.0, 0.96]),
                swatch::GOLD,
                Look::Flat,
            );
            out.add(
                round(p.at(u, 0.5, 0.87), r * 1.08, h * 0.025, 1.0, sides),
                swatch::GOLD,
                Look::Flat,
            );
        }
    }
}

fn tower(out: &mut Model, p: &Placed, fine: bool) {
    let [du, dv] = inset(p, ROD);
    let mut steel = Solid::default();
    let us: &[f32] = if fine {
        &[du, 0.5, 1.0 - du]
    } else {
        &[du, 1.0 - du]
    };
    for &u in us {
        for v in [dv, 1.0 - dv] {
            steel.append(bar(p, [u, v, 0.0], [u, v, 1.0], ROD));
        }
    }
    out.add(steel, swatch::NAVY_GREY, Look::Flat);
    let decks: &[f32] = if fine {
        &[0.22, 0.42, 0.62, 0.82]
    } else {
        &[0.82]
    };
    let ring = [
        [du, dv],
        [1.0 - du, dv],
        [1.0 - du, 1.0 - dv],
        [du, 1.0 - dv],
    ];
    for &t in decks {
        // An open deck: a floor reaching every post, a beam round the edge.
        out.add(
            p.block([du, 1.0 - du], [dv, 1.0 - dv], [t, t + 0.02]),
            swatch::GREY,
            Look::Flat,
        );
        if fine {
            let mut beams = Solid::default();
            let mut rails = Solid::default();
            for ([u, v], [x, y]) in ring.into_iter().zip(ring.into_iter().cycle().skip(1)) {
                beams.append(bar(p, [u, v, t], [x, y, t], ROD));
                rails.append(bar(p, [u, v, t + 0.07], [x, y, t + 0.07], ROD * 0.5));
            }
            out.add(beams, swatch::NAVY_GREY, Look::Flat);
            out.add(rails, swatch::GOLD, Look::Flat);
        }
    }
    if !fine {
        return;
    }
    // Ties across the top of the posts.
    let mut head = Solid::default();
    for ([u, v], [x, y]) in ring.into_iter().zip(ring.into_iter().cycle().skip(1)) {
        head.append(bar(p, [u, v, 0.98], [x, y, 0.98], ROD));
    }
    out.add(head, swatch::NAVY_GREY, Look::Flat);
    if fine {
        // A stair zigzagging up the front, deck to deck.
        let mut stair = Solid::default();
        // Its foot clears the ground, and it stands a hair off the posts' faces.
        let mut low = ROD / p.bounds.size()[1].max(1e-6);
        let at = dv + inset(p, 0.002)[1];
        for (k, &t) in decks.iter().enumerate() {
            let (a, b) = if k % 2 == 0 { (0.1, 0.9) } else { (0.9, 0.1) };
            stair.append(bar(p, [a, at, low], [b, at, t], ROD));
            low = t;
        }
        out.add(stair, swatch::GOLD, Look::Flat);
    }
}

fn bridge(out: &mut Model, p: &Placed, fine: bool) {
    let [du, dv] = inset(p, PIPE);
    let mut legs = Solid::default();
    let stations: &[f32] = if fine {
        &[du, 0.35, 0.65, 1.0 - du]
    } else {
        &[0.5]
    };
    for &u in stations {
        for v in [0.15, 0.85] {
            legs.append(bar(p, [u, v, 0.0], [u, v, 0.8], ROD));
        }
    }
    out.add(legs, swatch::NAVY_GREY, Look::Flat);
    out.add(
        p.block([0.0, 1.0], [0.1, 0.9], [0.74, 0.8]),
        swatch::NAVY_GREY,
        Look::Flat,
    );
    // The pipes rest on the walkway deck (its top is 0.8), sunk a hair into it.
    let top = 0.79 + PIPE / p.bounds.size()[1].max(1e-6);
    let mut pipes = Solid::default();
    let lanes: &[f32] = if fine {
        &[dv + 0.15, 0.5, 0.85 - dv]
    } else {
        &[0.5]
    };
    for &v in lanes {
        pipes.append(bar(p, [du, v, top], [1.0 - du, v, top], PIPE));
    }
    out.add(pipes, swatch::CHROME, Look::Flat);
}

fn manifold(out: &mut Model, p: &Placed, fine: bool) {
    let [du, dv] = inset(p, PIPE);
    let top = 1.0 - PIPE / p.bounds.size()[1].max(1e-6);
    let mut pipes = Solid::default();
    let lanes: &[f32] = if fine {
        &[dv, 0.33, 0.67, 1.0 - dv]
    } else {
        &[0.5]
    };
    for &v in lanes {
        pipes.append(bar(p, [0.0, v, top], [1.0 - du, v, top], PIPE));
        pipes.append(bar(p, [1.0 - du, v, top], [1.0 - du, v, 0.0], PIPE));
    }
    out.add(pipes, swatch::CHROME, Look::Flat);
}

/// Twin silos at the front of the `u = 0` end, a boiler house and its steel tower behind them, a
/// pipe bridge across to an arched machine hall with a low annex, and pipes at its far side.
pub(super) fn plant(f: Frame) -> BuildingParams {
    let wall = swatch::WHITE.darker(0.1);
    let roof = swatch::GREY;
    let trim = |uv, h: f32, piece| {
        let mut m: Mass = mass(f, uv, h);
        m.storeys = Some(0);
        m.trim = Some(Trim::Works(piece));
        m
    };
    let shed = |uv, h: f32| {
        let mut m: Mass = mass(f, uv, h);
        m.roof = Roof::Flat;
        m.storeys = Some(0);
        m.blank = true;
        m
    };
    let windowed = |uv, h: f32, storeys: u8| {
        let mut m = shed(uv, h);
        m.storeys = Some(storeys);
        m.blank = false;
        m
    };
    let mut boiler = windowed([0.0, 0.55, 0.25, 1.0], 1.0, 4);
    boiler.roof_colour = Some(swatch::NAVY_GREY);
    let mut wing = windowed([0.0, 0.35, 0.15, 0.55], 0.55, 2);
    wing.roof_colour = Some(swatch::NAVY_GREY);
    let mut hall = windowed([0.6, 0.15, 0.95, 1.0], 0.55, 1);
    hall.roof = Roof::Barrel;
    hall.pitch = Some(0.45);
    hall.ridge = Some(f.ridge(false));
    hall.roof_colour = Some(swatch::CHROME);
    let mut annex = windowed([0.6, 0.0, 0.95, 0.15], 0.2, 1);
    annex.door = Some(swatch::GLASS);
    let masses = vec![
        trim([0.0, 0.0, 0.25, 0.3], 0.65, Piece::Silos),
        boiler,
        wing,
        trim([0.25, 0.6, 0.45, 0.95], 0.9, Piece::Tower),
        trim([0.15, 0.3, 0.6, 0.45], 0.4, Piece::Bridge),
        hall,
        annex,
        trim([0.95, 0.2, 1.0, 0.55], 0.35, Piece::Manifold),
    ];
    params(wall, roof, Some(swatch::GLASS), masses)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::{Recipe as _, Site};
    use crate::recipes::building::{Building, Kind, KindParams};
    use crate::space::{Box3, Side};

    /// The steel tower can be seen through.
    #[test]
    fn the_plant_tower_is_open() {
        let size = [9.0, 18.0, 8.0];
        let p = Placed {
            bounds: Box3::try_new([0.0; 3], size).unwrap(),
            front: Side::S,
            wall: swatch::GREY,
            roof: swatch::GREY,
        };
        for fine in [false, true] {
            let mesh = draw(Piece::Tower, &p, fine).finish_with(size, crate::model::FitMode::Exact);
            let seen: f32 = mesh
                .triangles
                .iter()
                .map(|(c, _)| crate::solid::facet(*c)[2].abs() / 2.0)
                .sum();
            // Both faces of the front and the back.
            assert!(seen / 4.0 < 0.35 * size[0] * size[1], "{fine}: {seen}");
        }
    }

    /// Every tower platform reaches its posts, and the bridge pipes rest on its deck.
    #[test]
    fn the_plant_platforms_touch_their_posts() {
        let size = [9.0, 18.0, 8.0];
        let p = Placed {
            bounds: Box3::try_new([0.0; 3], size).unwrap(),
            front: Side::S,
            wall: swatch::GREY,
            roof: swatch::GREY,
        };
        for fine in [false, true] {
            let mesh = draw(Piece::Tower, &p, fine).finish_with(size, crate::model::FitMode::Exact);
            // Grey is the platform paint: its corners must reach (within a post
            // radius) the box faces where the corner posts stand.
            let mut lo = [f32::MAX; 3];
            let mut hi = [f32::MIN; 3];
            for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
                if !colours.iter().all(|c| *c == swatch::GREY.0) {
                    continue;
                }
                for c in corners {
                    for a in 0..3 {
                        lo[a] = lo[a].min(c[a]);
                        hi[a] = hi[a].max(c[a]);
                    }
                }
            }
            assert!(
                lo[0].abs() < 0.3 && hi[0] > size[0] - 0.3,
                "{fine}: x {lo:?}..{hi:?}"
            );
            assert!(
                lo[2].abs() < 0.3 && hi[2] > size[2] - 0.3,
                "{fine}: z {lo:?}..{hi:?}"
            );
            assert!(hi[1] > 0.6 * size[1], "{fine}: high platforms missing");
        }
        // Bridge pipes: chrome underside sits on the deck block (top at 0.8).
        let mesh = draw(Piece::Bridge, &p, true).finish_with(size, crate::model::FitMode::Exact);
        let underside = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| colours.iter().all(|c| *c == swatch::CHROME.0))
            .flat_map(|((corners, _), _)| *corners)
            .map(|c| c[1])
            .fold(f32::MAX, f32::min);
        assert!(
            underside <= 0.82 * size[1],
            "bridge pipes float at {underside} of {}",
            size[1]
        );
    }

    /// The far rows' budgets still pay for the whole works, not the fallback box.
    #[test]
    fn the_far_plants_keep_their_pieces() {
        let p = KindParams {
            kind: Kind::Plant,
            front: None,
            style: None,
            features: Vec::new(),
            at: None,
            second: None,
        };
        for budget in [220, 300, 1120] {
            let site = Site {
                size: [47.0, 19.8, 23.4],
                seed: 1746,
                budget,
            };
            let mut m = Model::new();
            Building::build(&p, &site, &mut m);
            assert!(
                m.tris() <= budget && m.tris() > 100,
                "{budget}: {}",
                m.tris()
            );
        }
    }
}
