//! Town blocks: quilt tiles of touching flat-roofed blocks round open courts, and sparse
//! scattered houses and trees.

use serde::Deserialize;

use crate::parts::bands;
use crate::parts::roof::{Roof, roof};
use crate::parts::wall::{Plan, walls};
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, Solid, prism, unit};

/// The town-block recipe.
#[derive(Clone, Copy, Debug)]
pub struct TownBlock;

/// Which town a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A whole tile of touching blocks round open courts.
    Quilt,
    /// Scattered houses and trees on a 6 by 6 grid.
    Sparse,
}

/// How tightly a town is built.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    /// Fewer, larger pieces.
    Open,
    /// More, denser pieces.
    Close,
}

/// A sparse layout feature.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A tarmac strip down the two middle columns.
    Road,
    /// Only cells near the diagonal.
    Diagonal,
}

/// What a town-block row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which town it is.
    pub kind: Kind,
    /// How tightly it is built.
    pub density: Density,
    /// Sparse-only layout features.
    #[serde(default)]
    pub features: Vec<Feature>,
}

const PLAN_A_BLOCKS: [[u32; 4]; 8] = [
    [0, 0, 4, 5],
    [4, 0, 9, 4],
    [9, 0, 12, 6],
    [9, 6, 12, 12],
    [4, 8, 9, 12],
    [0, 9, 4, 12],
    [0, 5, 4, 9],
    [4, 4, 6, 8],
];
const PLAN_A_COURTS: [[u32; 4]; 1] = [[6, 4, 9, 8]];
const PLAN_B_BLOCKS: [[u32; 4]; 10] = [
    [0, 0, 7, 2],
    [7, 0, 12, 4],
    [0, 2, 2, 8],
    [5, 2, 7, 7],
    [2, 5, 5, 8],
    [7, 4, 12, 7],
    [10, 7, 12, 12],
    [5, 10, 10, 12],
    [5, 7, 7, 10],
    [0, 8, 5, 12],
];
const PLAN_B_COURTS: [[u32; 4]; 2] = [[2, 2, 5, 5], [7, 7, 10, 10]];
const PLAN_C_BLOCKS: [[u32; 4]; 8] = [
    [0, 0, 5, 3],
    [5, 0, 12, 3],
    [0, 3, 4, 7],
    [8, 3, 12, 8],
    [0, 7, 4, 12],
    [4, 9, 8, 12],
    [6, 6, 8, 9],
    [8, 8, 12, 12],
];
const PLAN_C_COURTS: [[u32; 4]; 2] = [[4, 3, 8, 6], [4, 6, 6, 9]];

/// The plan a quilt row draws, mirrored by the seed's bit 1 in `u` and bit 2 in `v`.
fn plan_for(density: Density, seed: u32) -> (Vec<[u32; 4]>, Vec<[u32; 4]>) {
    let (blocks, courts): (&[[u32; 4]], &[[u32; 4]]) = match density {
        Density::Open => (&PLAN_B_BLOCKS, &PLAN_B_COURTS),
        Density::Close if seed % 2 == 1 => (&PLAN_C_BLOCKS, &PLAN_C_COURTS),
        Density::Close => (&PLAN_A_BLOCKS, &PLAN_A_COURTS),
    };
    let mirror = |rect: [u32; 4]| {
        let [u0, v0, u1, v1] = rect;
        let (u0, u1) = if seed & 2 != 0 {
            (12 - u1, 12 - u0)
        } else {
            (u0, u1)
        };
        let (v0, v1) = if seed & 4 != 0 {
            (12 - v1, 12 - v0)
        } else {
            (v0, v1)
        };
        [u0, v0, u1, v1]
    };
    (
        blocks.iter().map(|&r| mirror(r)).collect(),
        courts.iter().map(|&r| mirror(r)).collect(),
    )
}

/// A lattice rect `[u0, v0, u1, v1]` in metres as `[x0, z0, x1, z1]`.
fn metres(rect: [u32; 4], size: [f32; 3]) -> [f32; 4] {
    let share = |k: u32| f32::from(u8::try_from(k).unwrap_or(12)) / 12.0;
    [
        -size[0] / 2.0 + share(rect[0]) * size[0],
        -size[2] / 2.0 + share(rect[1]) * size[2],
        -size[0] / 2.0 + share(rect[2]) * size[0],
        -size[2] / 2.0 + share(rect[3]) * size[2],
    ]
}

/// Whether two lattice rects touch (share an edge segment or a corner).
fn touching(a: [u32; 4], b: [u32; 4]) -> bool {
    !(a[2] < b[0] || b[2] < a[0] || a[3] < b[1] || b[3] < a[1])
}

/// The rectangle's corners in `(x, z)`, in order round it.
fn rect_poly(rect: [f32; 4]) -> Vec<[f32; 2]> {
    let [x0, z0, x1, z1] = rect;
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// A quad solid `a -> b -> c -> d` facing `out`.
fn quad(a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3], out: [f32; 3]) -> Solid {
    crate::solid::facing(&[a, b, c, d], out)
}

/// Walls round the `(x, z)` polygon `poly` from `y0` to `y1`, facing out of it when
/// `outward`, or into it when not.
fn poly_walls(poly: &[[f32; 2]], y0: f32, y1: f32, outward: bool) -> Solid {
    let n = poly.len().max(1) as f32;
    let centre = poly
        .iter()
        .fold([0.0f32; 2], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
    let mut solid = Solid::default();
    for (k, &a) in poly.iter().enumerate() {
        let Some(&b) = poly.get((k + 1) % poly.len()) else {
            continue;
        };
        let mid = [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])];
        let edge = [b[0] - a[0], b[1] - a[1]];
        let mut out = [-edge[1], 0.0, edge[0]];
        let to_mid = [mid[0] - centre[0], 0.0, mid[1] - centre[1]];
        let dot = out[0] * to_mid[0] + out[2] * to_mid[2];
        if (dot > 0.0) != outward {
            out = out.map(|v| -v);
        }
        solid.append(quad(
            [a[0], y0, a[1]],
            [b[0], y0, b[1]],
            [b[0], y1, b[1]],
            [a[0], y1, a[1]],
            out,
        ));
    }
    solid
}

/// The polygon `poly` inset by `pw`: each edge moved in by `pw`, corners re-intersected.
fn inset_poly(poly: &[[f32; 2]], pw: f32) -> Vec<[f32; 2]> {
    let n = poly.len().max(1) as f32;
    let centre = poly
        .iter()
        .fold([0.0f32; 2], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
    let mut lines: Vec<([f32; 2], [f32; 2])> = Vec::new();
    for (k, &a) in poly.iter().enumerate() {
        let Some(&b) = poly.get((k + 1) % poly.len()) else {
            continue;
        };
        let edge = [b[0] - a[0], b[1] - a[1]];
        let len = edge[0].hypot(edge[1]).max(1e-9);
        let dir = [edge[0] / len, edge[1] / len];
        let mid = [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])];
        let mut normal = [-dir[1], dir[0]];
        if normal[0] * (centre[0] - mid[0]) + normal[1] * (centre[1] - mid[1]) < 0.0 {
            normal = normal.map(|v| -v);
        }
        lines.push(([a[0] + normal[0] * pw, a[1] + normal[1] * pw], dir));
    }
    let mut out = Vec::new();
    for k in 0..lines.len() {
        let (Some(&(p, d)), Some(&(q, e))) = (lines.get(k), lines.get((k + 1) % lines.len()))
        else {
            continue;
        };
        let denom = d[0] * e[1] - d[1] * e[0];
        if denom.abs() < 1e-9 {
            out.push(q);
            continue;
        }
        let t = ((q[0] - p[0]) * e[1] - (q[1] - p[1]) * e[0]) / denom;
        out.push([p[0] + t * d[0], p[1] + t * d[1]]);
    }
    // Lines `k` and `k + 1` meet at vertex `k + 1`: turn so that entry `k` insets vertex `k`.
    let shift = usize::from(!out.is_empty());
    out.rotate_right(shift);
    out
}

/// A small faceted tree: a square trunk and a two-tier six-sided cone crown at `(cx, cz)`.
fn tree_model(cx: f32, cz: f32, height: f32, radius: f32, leaf: Colour) -> Model {
    let mut model = Model::new();
    let half = (radius * 0.14).max(0.02);
    let trunk = rect_poly([cx - half, cz - half, cx + half, cz + half]);
    model.add(
        poly_walls(&trunk, 0.0, height * 0.34, true),
        swatch::TRUNK,
        Look::Flat,
    );
    let cone = |r: f32, y0: f32, y1: f32| {
        prism(PrismSpec {
            sides: 6,
            top_radius: 0.0,
            phase_radians: 0.0,
            side_shading: SideShading::Faceted,
            bottom_cap: BottomCap::Open,
        })
        .fit([cx - r, y0, cz - r], [cx + r, y1, cz + r])
    };
    model.add(cone(radius, height * 0.30, height * 0.75), leaf, Look::Flat);
    model.add(
        cone(radius * 0.62, height * 0.62, height),
        leaf.darker(0.12),
        Look::Flat,
    );
    model
}

/// One quilt block as planned: its lattice rect, metres rect, top, colour and polygon.
struct Block {
    metres: [f32; 4],
    top: f32,
    colour: Colour,
    roof: Colour,
    polygon: Vec<[f32; 2]>,
}

impl Block {
    /// The block's metres width and depth.
    fn span(&self) -> [f32; 2] {
        [
            self.metres[2] - self.metres[0],
            self.metres[3] - self.metres[1],
        ]
    }

    /// The parapet width here: about half a metre, scaled down on small boxes.
    fn parapet_width(&self) -> f32 {
        let [w, d] = self.span();
        0.5f32.min(w * 0.22).min(d * 0.22).max(0.02)
    }

    /// How far the roof sits below the parapet top.
    fn parapet_depth(&self) -> f32 {
        0.45f32.min(self.top * 0.3).max(0.02)
    }

    /// The roof's height in parapet (`true`) or plain mode.
    fn roof_y(&self, parapet: bool) -> f32 {
        if parapet {
            self.top - self.parapet_depth()
        } else {
            self.top
        }
    }
}

/// Which block has a court corner cut, and that corner in lattice units.
fn chamfer_choice(blocks: &[[u32; 4]], courts: &[[u32; 4]]) -> Option<(usize, [u32; 2])> {
    for (i, &[u0, v0, u1, v1]) in blocks.iter().enumerate() {
        for corner in [[u0, v0], [u1, v0], [u1, v1], [u0, v1]] {
            let [u, v] = corner;
            if u == 0 || u == 12 || v == 0 || v == 12 {
                continue;
            }
            if courts.iter().any(|&[a, b, c, d]| {
                corner == [a, b] || corner == [c, b] || corner == [c, d] || corner == [a, d]
            }) {
                return Some((i, corner));
            }
        }
    }
    None
}

/// `poly` with corner `at` cut at 45 degrees, about `cut` metres along each edge.
fn cut_corner(poly: &[[f32; 2]], at: [f32; 2], cut: f32) -> Vec<[f32; 2]> {
    let Some(k) = poly
        .iter()
        .position(|p| (p[0] - at[0]).abs() < 1e-4 && (p[1] - at[1]).abs() < 1e-4)
    else {
        return poly.to_vec();
    };
    let n = poly.len();
    let prev = poly.get((k + n - 1) % n).copied().unwrap_or(at);
    let next = poly.get((k + 1) % n).copied().unwrap_or(at);
    let toward = |from: [f32; 2], to: [f32; 2]| {
        let edge = [to[0] - from[0], to[1] - from[1]];
        let len = edge[0].hypot(edge[1]).max(1e-9);
        let d = cut.min(len * 0.45);
        [from[0] + edge[0] / len * d, from[1] + edge[1] / len * d]
    };
    let mut out = Vec::new();
    for (i, &p) in poly.iter().enumerate() {
        if i == k {
            out.push(toward(p, prev));
            out.push(toward(p, next));
        } else {
            out.push(p);
        }
    }
    out
}

/// A plain block: walls and a flat darker roof, ten triangles (thirteen chamfered).
fn plain_block(block: &Block) -> Model {
    if block.polygon.len() == 4 {
        let solid = crate::solid::taper_box([0.0; 4], false).fit(
            [block.metres[0], 0.0, block.metres[1]],
            [block.metres[2], block.top, block.metres[3]],
        );
        let wall = block.colour.0;
        let roof_colour = block.roof.0;
        let mut colours = vec![wall; 8];
        colours.extend([roof_colour, roof_colour]);
        let mut model = Model::new();
        model.add_painted(solid, colours, Look::Flat);
        model
    } else {
        let mut model = Model::new();
        model.add(
            poly_walls(&block.polygon, 0.0, block.top, true),
            block.colour,
            Look::Flat,
        );
        let ring: Vec<[f32; 3]> = block
            .polygon
            .iter()
            .map(|&[x, z]| [x, block.top, z])
            .collect();
        model.add(
            crate::solid::facing(&ring, [0.0, 1.0, 0.0]),
            block.roof,
            Look::Flat,
        );
        model
    }
}

/// A parapet block: outer walls, inner parapet walls, a light coping ring and a sunk tar roof.
fn parapet_block(block: &Block) -> Model {
    let inner = inset_poly(&block.polygon, block.parapet_width());
    let roof_y = block.roof_y(true);
    let mut model = Model::new();
    model.add(
        poly_walls(&block.polygon, 0.0, block.top, true),
        block.colour,
        Look::Flat,
    );
    model.add(
        poly_walls(&inner, roof_y, block.top, false),
        block.colour.darker(0.12),
        Look::Flat,
    );
    // The coping: a flat ring at the top between the outer and inner polygons.
    let mut coping = Solid::default();
    for (k, &a) in block.polygon.iter().enumerate() {
        let m = (k + 1) % block.polygon.len();
        let (Some(&b), Some(&a2), Some(&b2)) = (block.polygon.get(m), inner.get(k), inner.get(m))
        else {
            continue;
        };
        coping.append(quad(
            [a[0], block.top, a[1]],
            [b[0], block.top, b[1]],
            [b2[0], block.top, b2[1]],
            [a2[0], block.top, a2[1]],
            [0.0, 1.0, 0.0],
        ));
    }
    model.add(coping, block.colour.lighter(0.4), Look::Flat);
    let ring: Vec<[f32; 3]> = inner.iter().map(|&[x, z]| [x, roof_y, z]).collect();
    model.add(
        crate::solid::facing(&ring, [0.0, 1.0, 0.0]),
        block.roof,
        Look::Flat,
    );
    model
}

/// A stair hut with a shed (wedge) roof on a corner of its block's roof.
fn stair_hut(block: &Block, roof_y: f32, height: f32) -> Model {
    let [x0, z0, _, _] = block.metres;
    let [w, d] = block.span();
    let inset = w.min(d) * 0.14;
    let hw = (w * 0.42).min(2.8).max(w * 0.3);
    let hd = (d * 0.42).min(2.8).max(d * 0.3);
    let wall_h = (height * 0.45).min(hw * 0.6).max(0.03);
    let roof_h = (height * 0.4).min(wall_h * 0.9).max(0.02);
    let rect = [x0 + inset, z0 + inset, x0 + inset + hw, z0 + inset + hd];
    let mut model = Model::new();
    model.add(
        poly_walls(&rect_poly(rect), roof_y, roof_y + wall_h, true),
        block.colour.lighter(0.18),
        Look::Flat,
    );
    if let Ok(bounds) = Box3::try_new(
        [rect[0], roof_y + wall_h, rect[1]],
        [rect[2], roof_y + wall_h + roof_h, rect[3]],
    ) {
        model.push(
            roof(
                bounds,
                Roof::Shed,
                Plan::Rect,
                true,
                Side::S,
                swatch::NAVY_GREY.darker(0.15),
                block.colour.lighter(0.18),
                6,
            )
            .model,
        );
    }
    model
}

/// A hipped glass skylight lantern on a corner of its block's roof.
fn skylight(block: &Block, roof_y: f32, height: f32) -> Model {
    let [_, _, x1, z1] = block.metres;
    let [w, d] = block.span();
    let inset = w.min(d) * 0.14;
    let hw = (w * 0.36).min(2.4).max(w * 0.24);
    let hd = (d * 0.36).min(2.4).max(d * 0.24);
    let curb_h = (height * 0.3).max(0.03);
    let roof_h = (height * 0.4).max(0.02);
    let rect = [x1 - inset - hw, z1 - inset - hd, x1 - inset, z1 - inset];
    let mut model = Model::new();
    model.add(
        poly_walls(&rect_poly(rect), roof_y, roof_y + curb_h, true),
        swatch::GREY,
        Look::Flat,
    );
    if let Ok(bounds) = Box3::try_new(
        [rect[0], roof_y + curb_h, rect[1]],
        [rect[2], roof_y + curb_h + roof_h, rect[3]],
    ) {
        model.push(
            roof(
                bounds,
                Roof::Hip,
                Plan::Rect,
                hw >= hd,
                Side::S,
                swatch::GLASS,
                swatch::GREY,
                6,
            )
            .model,
        );
    }
    model
}

/// An octagonal water tank on short legs with a conical cap, its top at `height` above the
/// roof (`roof_y` to `roof_y + height`), smooth-sided and Gouraud.
fn water_tank(block: &Block, roof_y: f32, height: f32) -> Model {
    let [w, d] = block.span();
    let cx = f32::midpoint(block.metres[0], block.metres[2]);
    let cz = f32::midpoint(block.metres[1], block.metres[3]);
    let radius = (w.min(d) * 0.2).max(0.05);
    let leg_h = height * 0.3;
    let body_h = height * 0.45;
    let mut model = Model::new();
    let leg_half = (radius * 0.14).max(0.02);
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            let lx = cx + sx * radius * 0.66;
            let lz = cz + sz * radius * 0.66;
            let leg = rect_poly([lx - leg_half, lz - leg_half, lx + leg_half, lz + leg_half]);
            model.add(
                poly_walls(&leg, roof_y, roof_y + leg_h, true),
                swatch::NAVY_GREY,
                Look::Flat,
            );
        }
    }
    let prism8 = |top_radius: f32| PrismSpec {
        sides: 8,
        top_radius,
        phase_radians: 0.0,
        side_shading: SideShading::Smooth,
        bottom_cap: BottomCap::Open,
    };
    let body = prism(prism8(1.0)).fit(
        [cx - radius, roof_y + leg_h, cz - radius],
        [cx + radius, roof_y + leg_h + body_h, cz + radius],
    );
    model.add(body, swatch::CHROME.darker(0.3), Look::Gouraud);
    let cap = prism(prism8(0.0)).fit(
        [cx - radius, roof_y + leg_h + body_h, cz - radius],
        [cx + radius, roof_y + height, cz + radius],
    );
    model.add(cap, swatch::NAVY_GREY.darker(0.2), Look::Gouraud);
    model
}

/// A grass roof-garden patch on its block's roof.
fn roof_garden(block: &Block, roof_y: f32, height: f32) -> Model {
    let [w, d] = block.span();
    let inset = w.min(d) * 0.16;
    let gw = (w * 0.5).min(3.2).max(w * 0.34);
    let gd = (d * 0.5).min(3.2).max(d * 0.34);
    let thick = (height * 0.3).clamp(0.02, 0.12);
    let mut model = Model::new();
    if let Ok(bounds) = Box3::try_new(
        [block.metres[0] + inset, roof_y, block.metres[1] + inset],
        [
            block.metres[0] + inset + gw,
            roof_y + thick,
            block.metres[1] + inset + gd,
        ],
    ) {
        model.add(Solid::box_(bounds), swatch::GRASS, Look::Flat);
    }
    model.ground(GroundKind::Grass, |c| c == swatch::GRASS.0);
    model
}

/// The painted window strips of one block: bands on walls facing the tile edge or a court.
fn window_bands(block: &Block, courts_m: &[[f32; 4]], bounds: Box3) -> Vec<Model> {
    let [bx0, _, bz0] = bounds.min();
    let [bx1, _, bz1] = bounds.max();
    let mut storeys = 1usize;
    while storeys < 6 && f32::from(u8::try_from(storeys + 1).unwrap_or(255)) * 3.5 <= block.top {
        storeys += 1;
    }
    let ink = swatch::GLASS.darker(0.15);
    let on_court = |a: [f32; 2], b: [f32; 2]| {
        // The edge lies on a court boundary: collinear and overlapping.
        courts_m.iter().any(|&[cx0, cz0, cx1, cz1]| {
            let vertical = (a[0] - b[0]).abs() < 1e-4;
            let horizontal = (a[1] - b[1]).abs() < 1e-4;
            let overlap = |lo: f32, hi: f32, other_lo: f32, other_hi: f32| {
                hi.min(other_hi) - lo.max(other_lo) > 1e-4
            };
            (vertical
                && ((a[0] - cx0).abs() < 1e-4 || (a[0] - cx1).abs() < 1e-4)
                && overlap(a[1].min(b[1]), a[1].max(b[1]), cz0, cz1))
                || (horizontal
                    && ((a[1] - cz0).abs() < 1e-4 || (a[1] - cz1).abs() < 1e-4)
                    && overlap(a[0].min(b[0]), a[0].max(b[0]), cx0, cx1))
        })
    };
    let mut out = Vec::new();
    for face in walls(&block.polygon, 0.0, block.top) {
        let a = [face.o[0], face.o[2]];
        let b = [a[0] + face.u[0], a[1] + face.u[2]];
        let diagonal = (a[0] - b[0]).abs() > 1e-4 && (a[1] - b[1]).abs() > 1e-4;
        let outer = ((a[0] - bx0).abs() < 1e-4 && (b[0] - bx0).abs() < 1e-4)
            || ((a[0] - bx1).abs() < 1e-4 && (b[0] - bx1).abs() < 1e-4)
            || ((a[1] - bz0).abs() < 1e-4 && (b[1] - bz0).abs() < 1e-4)
            || ((a[1] - bz1).abs() < 1e-4 && (b[1] - bz1).abs() < 1e-4);
        if !(outer || diagonal || on_court(a, b)) {
            continue;
        }
        let normal = unit(crate::solid::cross(face.u, face.v));
        let shifted = FaceFrame {
            o: [
                face.o[0] + normal[0] * 0.02,
                face.o[1] + normal[1] * 0.02,
                face.o[2] + normal[2] * 0.02,
            ],
            u: face.u,
            v: face.v,
        };
        let mut patches = Vec::new();
        for k in 0..storeys {
            let t0 = f32::from(u8::try_from(k).unwrap_or(0))
                / f32::from(u8::try_from(storeys).unwrap_or(1));
            let t1 = t0 + 1.0 / f32::from(u8::try_from(storeys).unwrap_or(1));
            patches.push(bands::Patch::new(
                [0.12, t0 + 0.38 * (t1 - t0), 0.88, t0 + 0.78 * (t1 - t0)],
                ink,
            ));
        }
        out.push(bands::paint(&shifted, block.colour, &patches));
    }
    out
}

/// Builds the quilt town.
fn build_quilt(p: &Params, site: &Site, m: &mut Model) {
    let Ok(bounds) = site.box3() else { return };
    let size = bounds.size();
    let height = size[1];
    let (blocks_lat, courts_lat) = plan_for(p.density, site.seed);
    let n = blocks_lat.len();
    let courts_m: Vec<[f32; 4]> = courts_lat.iter().map(|&r| metres(r, size)).collect();

    // Heights and the tank block, all drawn before any budget decision.
    let mut rng_h = site.rng("heights");
    let tank = usize::try_from(rng_h.next_u32() % u32::try_from(n).unwrap_or(1)).unwrap_or(0);
    let mut tops: Vec<f32> = Vec::new();
    if height < 8.0 {
        for _ in 0..n {
            tops.push(height * rng_h.range(0.62, 0.92));
        }
        let full = (tank
            + 1
            + usize::try_from(
                rng_h.next_u32() % u32::try_from(n.saturating_sub(1).max(1)).unwrap_or(1),
            )
            .unwrap_or(0))
            % n.max(1);
        if let Some(slot) = tops.get_mut(full) {
            *slot = height;
        }
        if let Some(slot) = tops.get_mut(tank) {
            *slot = height * 0.82;
        }
    } else {
        for _ in 0..n {
            tops.push(height * rng_h.range(0.22, 0.42));
        }
        if let Some(slot) = tops.get_mut(tank) {
            *slot = height * 0.9;
        }
        // The second tall block: the first seeded candidate not touching the tank block.
        let start = usize::try_from(rng_h.next_u32() % u32::try_from(n).unwrap_or(1)).unwrap_or(0);
        for k in 0..n {
            let cand = (start + k) % n.max(1);
            let touches = blocks_lat
                .get(cand)
                .copied()
                .zip(blocks_lat.get(tank).copied())
                .is_some_and(|(a, b)| touching(a, b));
            if cand != tank && !touches {
                if let Some(slot) = tops.get_mut(cand) {
                    *slot = height * 0.82;
                }
                break;
            }
        }
    }

    // Block colours: seeded, never a touching neighbour's base.
    let palette = [swatch::BRICK, swatch::DESERT, swatch::WALL, swatch::ROCK];
    let mut rng_c = site.rng("colours");
    let mut bases: Vec<usize> = Vec::new();
    let mut blocks: Vec<Block> = Vec::new();
    let chamfer = chamfer_choice(&blocks_lat, &courts_lat);
    for (i, &rect) in blocks_lat.iter().enumerate() {
        let mut base = usize::try_from(rng_c.next_u32() % 4).unwrap_or(0);
        // Bounded: a block touching neighbours in all four bases keeps its first base
        // and differs from them by shade.
        for _ in 0..palette.len() {
            let clash = bases
                .iter()
                .enumerate()
                .any(|(j, &b)| b == base && blocks_lat.get(j).is_some_and(|&r| touching(r, rect)));
            if !clash {
                break;
            }
            base = (base + 1) % palette.len();
        }
        bases.push(base);
        let colour = palette
            .get(base % palette.len())
            .copied()
            .unwrap_or(swatch::WALL)
            .darker(rng_c.unit() * 0.15);
        let metres_rect = metres(rect, size);
        let mut polygon = rect_poly(metres_rect);
        if let Some((_, corner)) = chamfer.filter(|(ci, _)| *ci == i) {
            let at = [
                -size[0] / 2.0 + f32::from(u8::try_from(corner[0]).unwrap_or(12)) / 12.0 * size[0],
                -size[2] / 2.0 + f32::from(u8::try_from(corner[1]).unwrap_or(12)) / 12.0 * size[2],
            ];
            polygon = cut_corner(&polygon, at, 2.5);
        }
        let roofs = [
            swatch::ROAD,
            swatch::GREY.darker(0.2),
            swatch::DESERT.darker(0.25),
        ];
        let roof = roofs.get(i % roofs.len()).copied().unwrap_or(swatch::ROAD);
        blocks.push(Block {
            roof,
            metres: metres_rect,
            top: tops.get(i).copied().unwrap_or(height * 0.5),
            colour,
            polygon,
        });
    }

    let mut budget = site.budget();
    // 1. Every block first: parapets when the whole set fits, plain boxes otherwise.
    let parapet_models: Vec<Model> = blocks.iter().map(parapet_block).collect();
    let parapet_cost: u32 = parapet_models.iter().map(Model::tris).sum();
    let parapet = parapet_cost <= site.budget;
    if parapet {
        for model in parapet_models {
            m.try_add(&mut budget, model);
        }
    } else {
        for block in &blocks {
            m.try_add(&mut budget, plain_block(block));
        }
    }

    // 2. Pave the notch the cut corner leaves, so no hole shows through.
    if let Some((i, corner)) = chamfer
        && let Some(block) = blocks.get(i)
    {
        let at = [
            -size[0] / 2.0 + f32::from(u8::try_from(corner[0]).unwrap_or(12)) / 12.0 * size[0],
            -size[2] / 2.0 + f32::from(u8::try_from(corner[1]).unwrap_or(12)) / 12.0 * size[2],
        ];
        let y = (height * 0.02).clamp(0.02, 0.1);
        let mut notch: Vec<[f32; 3]> = vec![[at[0], y, at[1]]];
        notch.extend(
            block
                .polygon
                .iter()
                .filter(|p| (p[0] - at[0]).hypot(p[1] - at[1]) < 3.0)
                .map(|p| [p[0], y, p[1]]),
        );
        if notch.len() == 3 {
            let mut model = Model::new();
            let pave = swatch::GREY.lighter(0.2);
            model.add(
                crate::solid::facing(&notch, [0.0, 1.0, 0.0]),
                pave,
                Look::Flat,
            );
            model.ground(GroundKind::Plain, |c| c == pave.0);
            m.try_add(&mut budget, model);
        }
    }
    // 3. Courts: a paving slab and one small tree each.
    let mut rng_t = site.rng("court_trees");
    for court in &courts_m {
        let [cx0, cz0, cx1, cz1] = *court;
        let pave = swatch::GREY.lighter(0.2);
        let slab_h = (height * 0.02).clamp(0.02, 0.1);
        let mut slab = Model::new();
        if let Ok(b) = Box3::try_new([cx0, 0.0, cz0], [cx1, slab_h, cz1]) {
            slab.add(Solid::box_(b), pave, Look::Flat);
        }
        slab.ground(GroundKind::Plain, |c| c == pave.0);
        m.try_add(&mut budget, slab);
        let cw = cx1 - cx0;
        let cd = cz1 - cz0;
        let tree_h = (cw.min(cd) * 0.55).max(0.3).min(height * 0.95);
        let radius = (cw.min(cd) * 0.3).max(0.08).min(tree_h * 0.6);
        let leaf = swatch::FOLIAGE.darker(rng_t.unit() * 0.2);
        m.try_add(
            &mut budget,
            tree_model(
                f32::midpoint(cx0, cx1),
                f32::midpoint(cz0, cz1),
                tree_h,
                radius,
                leaf,
            ),
        );
    }

    // 4. Roof details, each on a different low-ish block, all below the box top (the tank,
    // whose top is the box top, on the tallest-designated block).
    let mut rng_d = site.rng("roof_details");
    let start = usize::try_from(rng_d.next_u32() % u32::try_from(n).unwrap_or(1)).unwrap_or(0);
    let mut order: Vec<usize> = (0..n).map(|k| (start + k) % n.max(1)).collect();
    order.sort_by(|&a, &b| {
        tops.get(a)
            .copied()
            .unwrap_or(0.0)
            .total_cmp(&tops.get(b).copied().unwrap_or(0.0))
    });
    order.retain(|&i| i != tank);
    let pick = |order: &Vec<usize>, slot: usize| order.get(slot).copied();
    if let Some(block) = pick(&order, 0).and_then(|i| blocks.get(i)) {
        let roof_y = block.roof_y(parapet);
        m.try_add(
            &mut budget,
            stair_hut(block, roof_y, (height - roof_y) * 0.5),
        );
    }
    if let Some(block) = pick(&order, 1).and_then(|i| blocks.get(i)) {
        let roof_y = block.roof_y(parapet);
        m.try_add(
            &mut budget,
            skylight(block, roof_y, (height - roof_y) * 0.45),
        );
    }
    if let Some(block) = blocks.get(tank) {
        let roof_y = block.roof_y(parapet);
        m.try_add(&mut budget, water_tank(block, roof_y, height - roof_y));
    }
    if let Some(block) = pick(&order, 2).and_then(|i| blocks.get(i)) {
        let roof_y = block.roof_y(parapet);
        m.try_add(&mut budget, roof_garden(block, roof_y, height - roof_y));
    }

    // 5. Painted window strips where budget remains.
    for block in &blocks {
        for child in window_bands(block, &courts_m, bounds) {
            m.try_add(&mut budget, child);
        }
    }
}

/// One planned sparse house.
struct House {
    rect: [f32; 4],
    wall_h: f32,
    roof_h: f32,
    wall: Colour,
    roof_colour: Colour,
    hip: bool,
    ridge_x: bool,
    chimney: bool,
}

/// Builds the sparse town.
fn build_sparse(p: &Params, site: &Site, m: &mut Model) {
    let Ok(bounds) = site.box3() else { return };
    let size = bounds.size();
    let height = size[1];
    let road = p.features.contains(&Feature::Road);
    let diagonal = p.features.contains(&Feature::Diagonal);
    let (house_count, tree_count) = match p.density {
        Density::Close => (15usize, 4usize),
        Density::Open => (9, 12),
    };

    let mut free: Vec<(usize, usize)> = Vec::new();
    for i in 0..6usize {
        for j in 0..6usize {
            if road && (i == 2 || i == 3) {
                continue;
            }
            if diagonal && i.abs_diff(j) > 1 {
                continue;
            }
            free.push((i, j));
        }
    }
    let mut rng = site.rng("sparse");
    for k in (1..free.len()).rev() {
        let j = usize::try_from(rng.next_u32() % u32::try_from(k + 1).unwrap_or(1)).unwrap_or(0);
        free.swap(k, j);
    }
    let mut houses_cells: Vec<(usize, usize)> = free.iter().take(house_count).copied().collect();
    let mut tree_cells: Vec<(usize, usize)> = free
        .iter()
        .skip(house_count)
        .take(tree_count)
        .copied()
        .collect();
    // Keep a house in the (0, 0) corner and something in the far corner, so the plan
    // reaches the box sides.
    let ensure = |houses: &mut Vec<(usize, usize)>,
                  trees: &mut Vec<(usize, usize)>,
                  cell: (usize, usize)| {
        if !free.contains(&cell) || houses.contains(&cell) || trees.contains(&cell) {
            return;
        }
        if let Some(last) = trees.last_mut() {
            *last = cell;
        } else if let Some(last) = houses.last_mut() {
            *last = cell;
        } else {
            houses.push(cell);
        }
    };
    ensure(&mut houses_cells, &mut tree_cells, (0, 0));
    ensure(&mut houses_cells, &mut tree_cells, (5, 5));
    if let Some(pos) = houses_cells.iter().position(|&c| c == (0, 0)) {
        houses_cells.swap(0, pos);
    } else if let Some(pos) = tree_cells.iter().position(|&c| c == (0, 0))
        && let (Some(first), Some(cell)) = (houses_cells.first_mut(), tree_cells.get_mut(pos))
    {
        std::mem::swap(first, cell);
    }

    // Plan every house before spending anything.
    let walls_palette = [swatch::GREY, swatch::DESERT, swatch::BRICK, swatch::WHITE];
    let roofs_palette = [swatch::DARK_RED, swatch::NAVY_GREY];
    let mut planned: Vec<House> = Vec::new();
    for (idx, &(i, j)) in houses_cells.iter().enumerate() {
        let cell = [
            -size[0] / 2.0 + f32::from(u8::try_from(i).unwrap_or(0)) * size[0] / 6.0,
            -size[2] / 2.0 + f32::from(u8::try_from(j).unwrap_or(0)) * size[2] / 6.0,
        ];
        let cell_w = size[0] / 6.0;
        let cell_d = size[2] / 6.0;
        let frac_w = rng.range(0.62, 0.88);
        let frac_d = rng.range(0.62, 0.88);
        let w = cell_w * frac_w;
        let d = cell_d * frac_d;
        let off_x = if i == 0 {
            0.0
        } else if i == 5 {
            cell_w - w
        } else {
            rng.range(0.04, (1.0 - frac_w - 0.04).max(0.05)) * cell_w
        };
        let off_z = if j == 0 {
            0.0
        } else if j == 5 {
            cell_d - d
        } else {
            rng.range(0.04, (1.0 - frac_d - 0.04).max(0.05)) * cell_d
        };
        let (wall_h, roof_h) = if idx == 0 {
            (height * 0.76, height * 0.24)
        } else {
            let lo = 2.5f32.min(height * 0.6);
            let hi = 5.0f32.min(height * 0.75).max(lo);
            let wall_h = rng.range(lo, hi);
            let roof_h = (wall_h * rng.range(0.3, 0.5)).min((height - wall_h).max(0.05));
            (wall_h, roof_h)
        };
        let wall = walls_palette
            .get(usize::try_from(rng.next_u32() % 4).unwrap_or(0) % 4)
            .copied()
            .unwrap_or(swatch::GREY)
            .darker(rng.unit() * 0.12);
        let roof_colour = roofs_palette
            .get(usize::try_from(rng.next_u32() % 2).unwrap_or(0) % 2)
            .copied()
            .unwrap_or(swatch::NAVY_GREY);
        planned.push(House {
            rect: [
                cell[0] + off_x,
                cell[1] + off_z,
                cell[0] + off_x + w,
                cell[1] + off_z + d,
            ],
            wall_h,
            roof_h,
            wall,
            roof_colour,
            hip: rng.chance(0.5),
            ridge_x: rng.chance(0.5),
            chimney: idx > 0 && rng.chance(0.4),
        });
    }
    let mut tree_plan: Vec<([f32; 2], f32, f32, Colour)> = Vec::new();
    for &(i, j) in &tree_cells {
        let cx = -size[0] / 2.0 + (f32::from(u8::try_from(i).unwrap_or(0)) + 0.5) * size[0] / 6.0;
        let cz = -size[2] / 2.0 + (f32::from(u8::try_from(j).unwrap_or(0)) + 0.5) * size[2] / 6.0;
        let th = height * rng.range(0.55, 0.9);
        let radius = (size[0] / 6.0).min(size[2] / 6.0) * rng.range(0.28, 0.4);
        let leaf = [swatch::FOLIAGE, swatch::FOLIAGE_DARK, swatch::FOLIAGE_OLIVE]
            .get(usize::try_from(rng.next_u32() % 3).unwrap_or(0) % 3)
            .copied()
            .unwrap_or(swatch::FOLIAGE);
        tree_plan.push(([cx, cz], th, radius, leaf));
    }

    let mut budget = site.budget();
    if road {
        let road_colour = swatch::ASPHALT;
        let mut model = Model::new();
        let x0 = -size[0] / 2.0 + 2.0 * size[0] / 6.0;
        let x1 = -size[0] / 2.0 + 4.0 * size[0] / 6.0;
        let thick = (height * 0.02).clamp(0.02, 0.08);
        if let Ok(b) = Box3::try_new([x0, 0.0, -size[2] / 2.0], [x1, thick, size[2] / 2.0]) {
            model.add(Solid::box_(b), road_colour, Look::Flat);
        }
        model.ground(GroundKind::Tarmac, |c| c == road_colour.0);
        m.try_add(&mut budget, model);
    }
    for house in &planned {
        let [x0, z0, x1, z1] = house.rect;
        let mut model = Model::new();
        model.add(
            poly_walls(&rect_poly(house.rect), 0.0, house.wall_h, true),
            house.wall,
            Look::Flat,
        );
        if let Ok(rb) = Box3::try_new(
            [x0, house.wall_h, z0],
            [x1, house.wall_h + house.roof_h, z1],
        ) {
            let kind = if house.hip { Roof::Hip } else { Roof::Gable };
            model.push(
                roof(
                    rb,
                    kind,
                    Plan::Rect,
                    house.ridge_x,
                    Side::S,
                    house.roof_colour,
                    house.wall,
                    6,
                )
                .model,
            );
        }
        m.try_add(&mut budget, model);
    }
    for &([cx, cz], th, radius, leaf) in &tree_plan {
        m.try_add(&mut budget, tree_model(cx, cz, th, radius, leaf));
    }
    // Chimneys last, when budget remains.
    for house in &planned {
        if !house.chimney {
            continue;
        }
        let [x0, z0, x1, z1] = house.rect;
        let cw = (x1 - x0) * 0.16;
        let cd = (z1 - z0) * 0.16;
        let cx = x0 + (x1 - x0) * 0.62;
        let cz = f32::midpoint(z0, z1);
        let base_y = house.wall_h + house.roof_h * 0.45;
        let top_y = (house.wall_h + house.roof_h * 1.15).min(height);
        if top_y <= base_y {
            continue;
        }
        let mut model = Model::new();
        if let Ok(b) = Box3::try_new(
            [cx - cw / 2.0, base_y, cz - cd / 2.0],
            [cx + cw / 2.0, top_y, cz + cd / 2.0],
        ) {
            model.add(Solid::box_(b), swatch::BRICK, Look::Flat);
        }
        m.try_add(&mut budget, model);
    }
}

impl Recipe for TownBlock {
    const NAME: &'static str = "town_block";
    const FLOOR: u32 = 110;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        match p.kind {
            Kind::Quilt => build_quilt(p, site, m),
            Kind::Sparse => build_sparse(p, site, m),
        }
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        if p.kind == Kind::Quilt && !p.features.is_empty() {
            return Err(RecipeError::invalid("features are for sparse rows only"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use std::collections::HashSet;
    use stunt_core::world::OpenModelMesh;

    fn mesh(params: &Params, size: [f32; 3], seed: u32, budget: u32) -> OpenModelMesh {
        let site = Site { size, seed, budget };
        let mut model = Model::new();
        TownBlock::build(params, &site, &mut model);
        model.finish_with(size, TownBlock::FIT)
    }

    fn quilt(density: Density) -> Params {
        Params {
            kind: Kind::Quilt,
            density,
            features: Vec::new(),
        }
    }

    #[test]
    fn town_block_fills_its_box_within_its_budgets() {
        let cases = [
            recipe_case::<Params>("quilt-close", r#"{ kind = "quilt", density = "close" }"#),
            recipe_case::<Params>("quilt-open", r#"{ kind = "quilt", density = "open" }"#),
            recipe_case::<Params>("sparse-close", r#"{ kind = "sparse", density = "close" }"#),
            recipe_case::<Params>(
                "sparse-close-road",
                r#"{ kind = "sparse", density = "close", features = ["road"] }"#,
            ),
            recipe_case::<Params>(
                "sparse-open-diagonal",
                r#"{ kind = "sparse", density = "open", features = ["diagonal"] }"#,
            ),
        ];
        check_recipe::<TownBlock>(
            &cases,
            &[(44, 29), (74, 29), (20, 166), (42, 166), (176, 1)],
            CheckOpts {
                fit: TownBlock::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn two_seeds_give_different_meshes() {
        let a = mesh(&quilt(Density::Close), [24.0, 12.0, 24.0], 1, 2500);
        let b = mesh(&quilt(Density::Close), [24.0, 12.0, 24.0], 2, 2500);
        assert_ne!(a.triangles, b.triangles, "quilt seeds differ");
        let sparse = Params {
            kind: Kind::Sparse,
            density: Density::Open,
            features: Vec::new(),
        };
        let c = mesh(&sparse, [24.0, 6.0, 24.0], 1, 2500);
        let d = mesh(&sparse, [24.0, 6.0, 24.0], 2, 2500);
        assert_ne!(c.triangles, d.triangles, "sparse seeds differ");
    }

    /// Whether `(x, z)` lies in triangle `t` (in `x`/`z`), edges included.
    fn covers(t: [[f32; 3]; 3], x: f32, z: f32) -> bool {
        let [[ax, _, az], [bx, _, bz], [cx, _, cz]] = t;
        // Barycentric coordinates in `x`/`z`; a triangle seen edge-on (a wall) has no
        // area there and covers only points between its corners.
        let (v0, v1, v2) = ([bx - ax, bz - az], [cx - ax, cz - az], [x - ax, z - az]);
        let dot00 = v0[0] * v0[0] + v0[1] * v0[1];
        let dot01 = v0[0] * v1[0] + v0[1] * v1[1];
        let dot11 = v1[0] * v1[0] + v1[1] * v1[1];
        let dot02 = v0[0] * v2[0] + v0[1] * v2[1];
        let dot12 = v1[0] * v2[0] + v1[1] * v2[1];
        let denom = dot00 * dot11 - dot01 * dot01;
        if denom.abs() < 1e-9 {
            let (lo_x, hi_x) = (
                t.iter().map(|p| p[0]).fold(f32::MAX, f32::min),
                t.iter().map(|p| p[0]).fold(f32::MIN, f32::max),
            );
            let (lo_z, hi_z) = (
                t.iter().map(|p| p[2]).fold(f32::MAX, f32::min),
                t.iter().map(|p| p[2]).fold(f32::MIN, f32::max),
            );
            return x >= lo_x - 1e-4 && x <= hi_x + 1e-4 && z >= lo_z - 1e-4 && z <= hi_z + 1e-4;
        }
        let u = (dot11 * dot02 - dot01 * dot12) / denom;
        let v = (dot00 * dot12 - dot01 * dot02) / denom;
        u >= -1e-4 && v >= -1e-4 && u + v <= 1.0 + 1e-4
    }

    #[test]
    fn quilt_courts_stay_open() {
        let size = [24.0, 6.0, 24.0];
        for (density, seed) in [(Density::Close, 5u32), (Density::Open, 2)] {
            let params = quilt(density);
            let built = mesh(&params, size, seed, 2500);
            let (_, courts) = plan_for(density, seed);
            for court in &courts {
                let cm = metres(*court, size);
                let cx = f32::midpoint(cm[0], cm[2]);
                let cz = f32::midpoint(cm[1], cm[3]);
                for (tri, colours) in built.triangles.iter().zip(&built.corner_colours) {
                    if !covers(tri.0, cx, cz) {
                        continue;
                    }
                    let colour = colours[0];
                    let [r, g, b] = colour;
                    let allowed = colour == swatch::TRUNK.0
                        || colour == swatch::GREY.lighter(0.2).0
                        || (g > r && g > b);
                    assert!(
                        allowed,
                        "court {court:?} centre covered by {tri:?} in {colour:?} (seed {seed})"
                    );
                }
            }
        }
    }

    #[test]
    fn quilt_blocks_meet_all_four_sides() {
        let size = [24.0, 6.0, 24.0];
        for (density, seed) in [
            (Density::Close, 5u32),
            (Density::Open, 2),
            (Density::Close, 4),
        ] {
            let built = mesh(&quilt(density), size, seed, 2500);
            let corners: Vec<[f32; 3]> = built
                .triangles
                .iter()
                .flat_map(|(t, _)| t.iter().copied())
                .collect();
            for (axis, want) in [(0usize, -12.0f32), (0, 12.0), (2, -12.0), (2, 12.0)] {
                assert!(
                    corners.iter().any(|p| (p[axis] - want).abs() < 1e-3),
                    "density {density:?} seed {seed}: no corner at {want} on axis {axis}"
                );
            }
        }
    }

    /// The `(x, z)` corners of tall walls standing on the floor: a block footprint's points.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "coordinates are metres inside a prop box"
    )]
    fn footprint_points(built: &OpenModelMesh) -> HashSet<(i32, i32)> {
        let mut out = HashSet::new();
        for ((tri, _), colours) in built.triangles.iter().zip(&built.corner_colours) {
            // A court tree's trunk stands on the floor too, and only a fuller budget draws it.
            if colours[0] == swatch::TRUNK.0 {
                continue;
            }
            let ys: Vec<f32> = tri.iter().map(|p| p[1]).collect();
            let on_floor = ys.iter().any(|&y| y.abs() < 1e-4);
            let tall = ys.iter().any(|&y| y > 1.0);
            // A wall triangle: its `x`/`z` span lies along one axis or the chamfer diagonal,
            // and it reaches from the floor to above a metre.
            let vertical = tri[0][1].abs() < 1e-4 && tri.iter().any(|p| p[1] > 1.0);
            if on_floor && tall && vertical {
                for p in tri {
                    // Rounded to 0.1 m, so a window band 0.02 m proud of its wall
                    // counts as the wall's own footprint point.
                    out.insert(((p[0] * 10.0).round() as i32, (p[2] * 10.0).round() as i32));
                }
            }
        }
        out
    }

    #[test]
    fn a_smaller_budget_keeps_the_same_block_footprints() {
        let params = quilt(Density::Close);
        let small = mesh(&params, [24.0, 6.0, 24.0], 5, 200);
        let large = mesh(&params, [24.0, 6.0, 24.0], 5, 2500);
        assert_eq!(
            footprint_points(&small),
            footprint_points(&large),
            "near and far twins share their plan"
        );
    }

    #[test]
    fn a_row_at_its_own_budget_draws_the_same_blocks_as_at_a_huge_budget() {
        let size = [24.0, 6.0, 24.0];
        let close = quilt(Density::Close);
        let own = mesh(&close, size, 5, budget(44, 29));
        let huge = mesh(&close, size, 5, 2500);
        assert_eq!(
            footprint_points(&own),
            footprint_points(&huge),
            "quilt close"
        );
        let sparse_close = Params {
            kind: Kind::Sparse,
            density: Density::Close,
            features: Vec::new(),
        };
        let own = mesh(&sparse_close, size, 4, budget(176, 1));
        let huge = mesh(&sparse_close, size, 4, 2500);
        assert_eq!(
            footprint_points(&own),
            footprint_points(&huge),
            "sparse close"
        );
    }
}
