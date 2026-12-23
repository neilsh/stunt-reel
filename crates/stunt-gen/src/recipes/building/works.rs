//! The industrial plant (#3060): an octagonal tank tower in an open steel frame, beside a low block
//! with a tapered hopper and a pipe rack.

use crate::colour::swatch;
use crate::model::{Look, Model};
use crate::parts::wall::Plan;
use crate::solid::{Solid, rod, taper_box};

use super::trim::Placed;
use super::{BuildingParams, Frame, Mass, Roof, Trim, mass, params};

/// A piece of the works drawn in a mass's box in place of walls and a roof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Thin posts round the box's edge, tied by two levels of beams, with nothing between them.
    Frame,
    /// A hopper narrowing toward its top.
    Hopper,
    /// A pipe falling from the box's top at its `u = 0` end to its floor at the other.
    Pipe,
    /// Two pipes on short posts, running from front to back.
    Rack,
}

/// How thick the frame's posts and pipes are, in metres.
const ROD: f32 = 0.18;

/// The model of `piece` at `p`, in metres; `fine` adds its small pieces.
pub(super) fn draw(piece: Piece, p: &Placed, fine: bool) -> Model {
    let mut out = Model::new();
    let [w, _, l] = p.bounds.size();
    // Half a rod, as a share of the width and depth, which keeps the rods in the box.
    let (du, dv) = (ROD / w.max(1e-6), ROD / l.max(1e-6));
    let (du, dv) = match p.front {
        crate::space::Side::S | crate::space::Side::N => (du, dv),
        crate::space::Side::E | crate::space::Side::W => (dv, du),
    };
    let bar =
        |a: [f32; 3], b: [f32; 3]| rod(p.at(a[0], a[1], a[2]), p.at(b[0], b[1], b[2]), ROD, 3);
    let top = 1.0 - ROD / p.bounds.size()[1].max(1e-6);
    let mut steel = Solid::default();
    match piece {
        Piece::Frame => {
            let posts = [
                [du, dv],
                [1.0 - du, dv],
                [1.0 - du, 1.0 - dv],
                [du, 1.0 - dv],
            ];
            for [u, v] in posts {
                steel.append(bar([u, v, 0.0], [u, v, 1.0]));
            }
            let levels: &[f32] = if fine { &[0.55, 0.78, top] } else { &[top] };
            for &t in levels {
                for ([u, v], [x, y]) in posts.into_iter().zip(posts.into_iter().cycle().skip(1)) {
                    steel.append(bar([u, v, t], [x, y, t]));
                }
            }
        }
        Piece::Hopper => {
            let lo = p.at(0.0, 0.0, 0.0);
            let hi = p.at(1.0, 1.0, 1.0);
            let min = [lo[0].min(hi[0]), lo[1], lo[2].min(hi[2])];
            let max = [lo[0].max(hi[0]), hi[1], lo[2].max(hi[2])];
            out.add(taper_box([0.25; 4], true).fit(min, max), p.roof, Look::Flat);
        }
        Piece::Pipe => {
            steel.append(bar([du, 0.5, top], [0.35, 0.5, top]));
            steel.append(bar([0.35, 0.5, top], [1.0 - du, 0.5, 0.0]));
        }
        Piece::Rack => {
            for v in [0.3, 0.7] {
                steel.append(bar([du, v, top], [1.0 - du, v, top]));
                steel.append(bar([1.0 - du, v, 0.0], [1.0 - du, v, 1.0]));
            }
        }
    }
    if !steel.faces.is_empty() {
        out.add(steel, p.wall, Look::Flat);
    }
    out
}

/// A tank tower in a frame on the `u = 0` half, a low block with a hopper beside it and a pipe
/// rack at the far end.
pub(super) fn plant(f: Frame) -> BuildingParams {
    let (steel, hopper) = (swatch::GREY, swatch::FOLIAGE_OLIVE);
    let tank_wall = swatch::WHITE;
    let block_wall = tank_wall.darker(0.12);
    let trim = |uv, y0: f32, h: f32, piece| {
        let mut m: Mass = mass(f, uv, h);
        m.y0 = y0;
        m.wall = Some(steel);
        m.roof_colour = Some(hopper);
        m.storeys = Some(0);
        m.trim = Some(Trim::Works(piece));
        m
    };
    let mut tank = mass(f, [0.1, 0.25, 0.35, 0.75], 0.95);
    tank.plan = Plan::Octagon;
    tank.roof = Roof::Cone;
    tank.pitch = Some(0.08);
    tank.wall = Some(tank_wall);
    tank.storeys = Some(0);
    tank.blank = true;
    let mut block = mass(f, [0.5, 0.1, 0.9, 0.9], 0.45);
    block.roof = Roof::Flat;
    block.wall = Some(block_wall);
    block.storeys = Some(1);
    block.door = Some(swatch::GLASS);
    let masses = vec![
        tank,
        trim([0.0, 0.0, 0.45, 1.0], 0.0, 1.0, Piece::Frame),
        block,
        trim([0.65, 0.3, 0.8, 0.7], 0.45, 0.3, Piece::Hopper),
        trim([0.35, 0.4, 0.65, 0.6], 0.6, 0.3, Piece::Pipe),
        trim([0.9, 0.2, 1.0, 0.8], 0.0, 0.3, Piece::Rack),
    ];
    params(
        tank_wall,
        block_wall.darker(0.15),
        Some(swatch::GLASS),
        masses,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::space::{Box3, Side};

    /// Nothing but the thin frame stands between its posts and beams.
    #[test]
    fn the_plant_frame_is_open() {
        let size = [21.0, 19.0, 23.0];
        let p = Placed {
            bounds: Box3::try_new([0.0; 3], size).unwrap(),
            front: Side::S,
            wall: swatch::GREY,
            roof: swatch::GREY,
        };
        for fine in [false, true] {
            let m = draw(Piece::Frame, &p, fine);
            let mesh = m.finish_with(size, crate::model::FitMode::Exact);
            let seen: f32 = mesh
                .triangles
                .iter()
                .map(|(c, _)| crate::solid::facet(*c)[2].abs() / 2.0)
                .sum();
            // Both faces of the front and the back.
            assert!(seen / 4.0 < 0.15 * size[0] * size[1], "{fine}: {seen}");
        }
    }
}
