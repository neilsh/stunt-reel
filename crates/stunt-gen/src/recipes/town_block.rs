//! Town blocks: quilt tiles of touching flat-roofed blocks round open courts, and sparse
//! scattered houses and trees.
//!
//! A quilt row's `open` rects are left unbuilt, where the game leaves open ground that films
//! stage in.
//!
//! At a small (far-twin) budget the droppable pieces go first: parapets fall back to plain
//! blocks, and roof details and window strips are left out; sparse rows also lose their
//! chimneys. Blocks stay; a court's paving and tree go when the blocks leave no room.

use serde::Deserialize;

use crate::parts::bands;
use crate::parts::roof::{Roof, roof};
use crate::parts::wall::{Plan, walls};
use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, Solid, prism};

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
    /// Quilt: fewer, larger blocks round a bigger court. Sparse: fewer houses, more trees.
    Open,
    /// Quilt: more, smaller blocks round smaller courts. Sparse: more houses, fewer trees.
    Close,
}

/// A sparse layout feature.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// A narrow tarmac strip along the middle.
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
    /// Quilt-only open rects `[u0, v0, u1, v1]` on the 12x12 lattice, in final mirrored
    /// coordinates, left unbuilt.
    #[serde(default)]
    pub open: Vec<[u32; 4]>,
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
const PLAN_D_BLOCKS: [[u32; 4]; 6] = [
    [0, 0, 8, 5],
    [8, 0, 12, 4],
    [8, 4, 12, 8],
    [8, 8, 12, 12],
    [3, 9, 8, 12],
    [0, 5, 3, 12],
];
const PLAN_D_COURTS: [[u32; 4]; 1] = [[3, 5, 8, 9]];
const PLAN_E_BLOCKS: [[u32; 4]; 5] = [
    [0, 0, 5, 7],
    [5, 0, 12, 3],
    [9, 3, 12, 12],
    [5, 8, 9, 12],
    [0, 7, 5, 12],
];
const PLAN_E_COURTS: [[u32; 4]; 1] = [[5, 3, 9, 8]];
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
        Density::Open if seed % 2 == 1 => (&PLAN_E_BLOCKS, &PLAN_E_COURTS),
        Density::Open => (&PLAN_D_BLOCKS, &PLAN_D_COURTS),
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

/// `rects` with every `open` rect subtracted: each overlap splits into up to four
/// non-overlapping pieces, and pieces under 2 lattice units wide or deep are dropped.
fn without_open(rects: Vec<[u32; 4]>, open: &[[u32; 4]]) -> Vec<[u32; 4]> {
    open.iter().fold(rects, |rects, &[ou0, ov0, ou1, ov1]| {
        rects
            .iter()
            .flat_map(|&[u0, v0, u1, v1]| {
                if u1 <= ou0 || ou1 <= u0 || v1 <= ov0 || ov1 <= v0 {
                    vec![[u0, v0, u1, v1]]
                } else {
                    vec![
                        [u0, v0, ou0.clamp(u0, u1), v1],
                        [ou1.clamp(u0, u1), v0, u1, v1],
                        [ou0.clamp(u0, u1), v0, ou1.clamp(u0, u1), ov0.clamp(v0, v1)],
                        [ou0.clamp(u0, u1), ov1.clamp(v0, v1), ou1.clamp(u0, u1), v1],
                    ]
                }
            })
            .filter(|&[u0, v0, u1, v1]| u1 - u0 >= 2 && v1 - v0 >= 2)
            .collect()
    })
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
    poly_walls_except(poly, y0, y1, outward, &[])
}

/// As [`poly_walls`], leaving out the edges `skip` marks (edge `k` runs from vertex `k`
/// to the next).
fn poly_walls_except(poly: &[[f32; 2]], y0: f32, y1: f32, outward: bool, skip: &[bool]) -> Solid {
    let n = poly.len().max(1) as f32;
    let centre = poly
        .iter()
        .fold([0.0f32; 2], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
    let mut solid = Solid::default();
    for (k, &a) in poly.iter().enumerate() {
        if skip.get(k).copied().unwrap_or(false) {
            continue;
        }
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

/// A level face piece holding only `solid` in `colour`, marked `Plain` so it takes no
/// ground pattern. The match cannot catch other pieces: this child holds only these faces.
fn plain_level(solid: Solid, colour: Colour) -> Model {
    let mut model = Model::new();
    model.add(solid, colour, Look::Flat);
    model.ground(GroundKind::Plain, |_| true);
    model
}

/// A plain block: walls and a flat darker roof, ten triangles (thirteen chamfered).
/// Edges in `skip` get no wall here: [`window_bands`] paints them, or a plain fallback does.
fn plain_block(block: &Block, skip: &[bool]) -> Model {
    let mut model = Model::new();
    model.add(
        poly_walls_except(&block.polygon, 0.0, block.top, true, skip),
        block.colour,
        Look::Flat,
    );
    let ring: Vec<[f32; 3]> = block
        .polygon
        .iter()
        .map(|&[x, z]| [x, block.top, z])
        .collect();
    model.push(plain_level(
        crate::solid::facing(&ring, [0.0, 1.0, 0.0]),
        block.roof,
    ));
    model
}

/// A parapet block: outer walls, inner parapet walls, a light coping ring and a sunk tar roof.
/// Edges in `skip` get no outer wall here (see [`plain_block`]); the parapet ring still runs
/// round them, on its own inner polygon.
fn parapet_block(block: &Block, skip: &[bool]) -> Model {
    let inner = inset_poly(&block.polygon, block.parapet_width());
    let roof_y = block.roof_y(true);
    let mut model = Model::new();
    model.add(
        poly_walls_except(&block.polygon, 0.0, block.top, true, skip),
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
    model.push(plain_level(coping, block.colour.lighter(0.25)));
    let ring: Vec<[f32; 3]> = inner.iter().map(|&[x, z]| [x, roof_y, z]).collect();
    model.push(plain_level(
        crate::solid::facing(&ring, [0.0, 1.0, 0.0]),
        block.roof,
    ));
    model
}

/// A stair hut with a shed (wedge) roof on a corner of its block's roof.
fn stair_hut(block: &Block, roof_y: f32, height: f32) -> Model {
    let [x0, z0, _, _] = block.metres;
    let [w, d] = block.span();
    let inset = w.min(d) * 0.14;
    let hw = (w * 0.3).min(3.0);
    let hd = (d * 0.3).min(3.0);
    let wall_h = (height * 0.45).min(hw * 0.6).clamp(0.03, 2.4);
    let roof_h = (height * 0.4).min(wall_h * 0.5).max(0.02);
    let rect = [x0 + inset, z0 + inset, x0 + inset + hw, z0 + inset + hd];
    let mut model = Model::new();
    model.add(
        poly_walls(&rect_poly(rect), roof_y, roof_y + wall_h, true),
        block.colour.darker(0.1),
        Look::Flat,
    );
    if let Ok(bounds) = Box3::try_new(
        [rect[0], roof_y + wall_h, rect[1]],
        [rect[2], roof_y + wall_h + roof_h, rect[3]],
    ) {
        let mut hut_roof = roof(
            bounds,
            Roof::Shed,
            Plan::Rect,
            true,
            Side::S,
            swatch::NAVY_GREY.darker(0.15),
            block.colour.darker(0.1),
            6,
        )
        .model;
        hut_roof.ground(GroundKind::Plain, |_| true);
        model.push(hut_roof);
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
    let curb_cap = (0.25 * hw.min(hd)).min(0.5);
    let roof_cap = (0.35 * hw.min(hd)).min(0.9);
    let curb_h = (height * 0.3).min(curb_cap).max(0.02f32.min(curb_cap));
    let roof_h = (height * 0.4).min(roof_cap).max(0.02f32.min(roof_cap));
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
        let mut lantern = roof(
            bounds,
            Roof::Hip,
            Plan::Rect,
            hw >= hd,
            Side::S,
            swatch::GLASS,
            swatch::GREY,
            6,
        )
        .model;
        lantern.ground(GroundKind::Plain, |_| true);
        model.push(lantern);
    }
    // This model holds only the skylight, curb included: no level face of it takes a
    // ground pattern.
    model.ground(GroundKind::Plain, |_| true);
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

/// Which of `block`'s polygon edges carry window strips: walls facing the tile edge, a
/// court, open ground or the chamfer diagonal. Edge `k` runs from vertex `k` to the next, as in
/// [`walls`].
fn decorated_edges(
    block: &Block,
    courts_m: &[[f32; 4]],
    open_m: &[[f32; 4]],
    bounds: Box3,
) -> Vec<bool> {
    let [bx0, _, bz0] = bounds.min();
    let [bx1, _, bz1] = bounds.max();
    let on_rect = |a: [f32; 2], b: [f32; 2]| {
        // The edge lies on a court or open-ground boundary: collinear and overlapping.
        courts_m.iter().chain(open_m).any(|&[cx0, cz0, cx1, cz1]| {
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
    block
        .polygon
        .iter()
        .enumerate()
        .map(|(k, &a)| {
            let b = block
                .polygon
                .get((k + 1) % block.polygon.len().max(1))
                .copied()
                .unwrap_or(a);
            let diagonal = (a[0] - b[0]).abs() > 1e-4 && (a[1] - b[1]).abs() > 1e-4;
            let outer = ((a[0] - bx0).abs() < 1e-4 && (b[0] - bx0).abs() < 1e-4)
                || ((a[0] - bx1).abs() < 1e-4 && (b[0] - bx1).abs() < 1e-4)
                || ((a[1] - bz0).abs() < 1e-4 && (b[1] - bz0).abs() < 1e-4)
                || ((a[1] - bz1).abs() < 1e-4 && (b[1] - bz1).abs() < 1e-4);
            outer || diagonal || on_rect(a, b)
        })
        .collect()
}

/// Plain walls for `block`'s decorated edges only: what stands there when the budget
/// cannot pay for the painted walls.
fn plain_walls(block: &Block, decorated: &[bool]) -> Model {
    let skip: Vec<bool> = decorated.iter().map(|&d| !d).collect();
    let mut model = Model::new();
    model.add(
        poly_walls_except(&block.polygon, 0.0, block.top, true, &skip),
        block.colour,
        Look::Flat,
    );
    model
}

/// The painted window strips of one block: the wall itself painted on its true line,
/// one [`bands::paint`] per decorated edge in `decorated`. The block's own walls leave
/// those edges out, so no two faces coincide.
fn window_bands(block: &Block, decorated: &[bool]) -> Vec<Model> {
    let mut storeys = 1usize;
    while storeys < 6 && f32::from(u8::try_from(storeys + 1).unwrap_or(255)) * 3.5 <= block.top {
        storeys += 1;
    }
    let ink = swatch::GLASS.darker(0.15);
    let mut out = Vec::new();
    for (face, &strip) in walls(&block.polygon, 0.0, block.top).iter().zip(decorated) {
        if !strip {
            continue;
        }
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
        out.push(bands::paint(face, block.colour, &patches));
    }
    out
}

/// Builds the quilt town.
fn build_quilt(p: &Params, site: &Site, m: &mut Model) {
    let Ok(bounds) = site.box3() else { return };
    let size = bounds.size();
    let height = size[1];
    let (blocks_lat, courts_lat) = plan_for(p.density, site.seed);
    let (blocks_lat, courts_lat) = (
        without_open(blocks_lat, &p.open),
        without_open(courts_lat, &p.open),
    );
    let n = blocks_lat.len();
    let courts_m: Vec<[f32; 4]> = courts_lat.iter().map(|&r| metres(r, size)).collect();
    let open_m: Vec<[f32; 4]> = p.open.iter().map(|&r| metres(r, size)).collect();

    // Heights, all drawn before any budget decision. The blocks alone fill the box: the
    // tallest block's top is exactly `height` (nothing on it but its parapet), so dropping
    // any roof detail never changes the model's size.
    let mut rng_h = site.rng("heights");
    let mut tops: Vec<f32> = Vec::new();
    // Tall rows (>= 8 m): the tallest block, and the second tall block that does not touch
    // it (it carries the water tank). Low rows: one block at `height`, the rest below.
    let (mut tallest, mut second_tall): (Option<usize>, Option<usize>) = (None, None);
    if height < 8.0 {
        for _ in 0..n {
            tops.push(height * rng_h.range(0.62, 0.92));
        }
        let full =
            usize::try_from(rng_h.next_u32() % u32::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0);
        if let Some(slot) = tops.get_mut(full) {
            *slot = height;
        }
        tallest = Some(full);
    } else {
        for _ in 0..n {
            tops.push(height * rng_h.range(0.22, 0.42));
        }
        let start =
            usize::try_from(rng_h.next_u32() % u32::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0);
        for k in 0..n {
            let cand = (start + k) % n.max(1);
            let rect = blocks_lat.get(cand).copied();
            let partner = (0..n).find(|&j| {
                j != cand
                    && rect
                        .zip(blocks_lat.get(j).copied())
                        .is_some_and(|(a, b)| !touching(a, b))
            });
            if let Some(other) = partner {
                tallest = Some(cand);
                second_tall = Some(other);
                break;
            }
        }
        if tallest.is_none() {
            tallest = Some(start % n.max(1));
        }
        if let Some(i) = tallest
            && let Some(slot) = tops.get_mut(i)
        {
            *slot = height;
        }
        if let Some(i) = second_tall
            && let Some(slot) = tops.get_mut(i)
        {
            *slot = height * 0.8;
        }
    }

    // Block colours: seeded, never a touching neighbour's base.
    let palette = [
        swatch::WALL,
        swatch::DESERT,
        swatch::ROCK,
        swatch::BRICK.lighter(0.2),
    ];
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

    // The decorated edges of every block, decided before any budget is spent: each
    // block leaves those sides out of its own walls, and the painted wall (or, when the
    // budget cannot pay for paint, a plain wall) stands in their place in steps 4 and 6.
    let decorated: Vec<Vec<bool>> = blocks
        .iter()
        .map(|b| decorated_edges(b, &courts_m, &open_m, bounds))
        .collect();
    // Two triangles a decorated edge: the plain fallback wall it can always fall back to.
    let fallback_cost: u32 = decorated
        .iter()
        .map(|d| 2 * u32::try_from(d.iter().filter(|&&x| x).count()).unwrap_or(0))
        .sum();
    let mut budget = site.budget();
    // 1. Every block first: parapets when the whole set fits, plain boxes otherwise.
    // The skipped parapet models plus the fallback reserve are what whole parapet
    // blocks cost with every wall standing, so the choice is the one it was when the
    // painted walls were separate overlays.
    let parapet_models: Vec<Model> = blocks
        .iter()
        .zip(&decorated)
        .map(|(b, d)| parapet_block(b, d))
        .collect();
    let parapet_cost: u32 = parapet_models.iter().map(Model::tris).sum::<u32>() + fallback_cost;
    let parapet = parapet_cost <= site.budget;
    if parapet {
        for model in parapet_models {
            m.try_add(&mut budget, model);
        }
    } else {
        for (block, d) in blocks.iter().zip(&decorated) {
            m.try_add(&mut budget, plain_block(block, d));
        }
    }
    // Those sides are charged here, as the plain walls they replaced were, so every later
    // piece has the budget it had when the paint lay over a standing wall.
    let reserved = budget.spend(fallback_cost);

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
            model.ground(GroundKind::Tarmac, |c| c == pave.0);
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
        slab.ground(GroundKind::Tarmac, |c| c == pave.0);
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

    // 4. Low rows (< 8 m) have no stair hut, skylight or water tank (no roof details at
    // all), and their windows are all or nothing: every outer and court wall is painted
    // in one child, so either every such wall has its strips or every one stands plain.
    if height < 8.0 {
        let mut windows = Model::new();
        for (block, d) in blocks.iter().zip(&decorated) {
            for child in window_bands(block, d) {
                windows.push(child);
            }
        }
        if !m.try_add(&mut budget, windows) && reserved {
            for (block, d) in blocks.iter().zip(&decorated) {
                m.push(plain_walls(block, d));
            }
        }
    }

    // 5. Roof details (tall rows only), each on a different low-ish block, never on the
    // tallest block (its parapet alone sits on it) nor, except for the tank, on the second
    // tall block. The tank's top is at most the box top.
    if height >= 8.0 {
        let mut rng_d = site.rng("roof_details");
        let start =
            usize::try_from(rng_d.next_u32() % u32::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0);
        let mut order: Vec<usize> = (0..n).map(|k| (start + k) % n.max(1)).collect();
        order.sort_by(|&a, &b| {
            tops.get(a)
                .copied()
                .unwrap_or(0.0)
                .total_cmp(&tops.get(b).copied().unwrap_or(0.0))
        });
        order.retain(|&i| Some(i) != tallest && Some(i) != second_tall);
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
        if let Some(block) = second_tall.and_then(|i| blocks.get(i)) {
            let roof_y = block.roof_y(parapet);
            if height > roof_y {
                m.try_add(&mut budget, water_tank(block, roof_y, height - roof_y));
            }
        }
        if let Some(block) = pick(&order, 2).and_then(|i| blocks.get(i)) {
            let roof_y = block.roof_y(parapet);
            m.try_add(&mut budget, roof_garden(block, roof_y, height - roof_y));
        }
    }

    // 6. Tall rows buy their painted walls one whole block at a time (all of that
    // block's decorated walls in one child), tallest block first.
    if height >= 8.0 {
        let mut by_tall: Vec<usize> = (0..n).collect();
        by_tall.sort_by(|&a, &b| {
            tops.get(b)
                .copied()
                .unwrap_or(0.0)
                .total_cmp(&tops.get(a).copied().unwrap_or(0.0))
        });
        // A lower block never gets strips while a taller one stays blank.
        let mut painting = true;
        for &i in &by_tall {
            let Some((block, d)) = blocks.get(i).zip(decorated.get(i)) else {
                continue;
            };
            if painting {
                let mut child = Model::new();
                for band in window_bands(block, d) {
                    child.push(band);
                }
                painting = m.try_add(&mut budget, child);
            }
            if !painting && reserved {
                m.push(plain_walls(block, d));
            }
        }
    }
}

/// A smaller wing touching a sparse house, with its own gable roof.
struct Wing {
    rect: [f32; 4],
    wall_h: f32,
    roof_h: f32,
    ridge_x: bool,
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
    wing: Option<Wing>,
}

/// Whether rects `a` and `b` overlap, grown by `margin` on every side.
fn rects_overlap(a: [f32; 4], b: [f32; 4], margin: f32) -> bool {
    a[0] - margin < b[2] && b[0] - margin < a[2] && a[1] - margin < b[3] && b[1] - margin < a[3]
}

/// Whether `rect` meets any planned house or wing (with a small gap between them).
fn planned_hit(planned: &[House], rect: [f32; 4]) -> bool {
    planned.iter().any(|h| {
        rects_overlap(rect, h.rect, 0.05)
            || h.wing
                .as_ref()
                .is_some_and(|w| rects_overlap(rect, w.rect, 0.05))
    })
}

/// Whether the circle at (`cx`, `cz`) with `radius` meets rect `r`, grown by `margin`.
fn circle_meets_rect(cx: f32, cz: f32, radius: f32, r: [f32; 4], margin: f32) -> bool {
    let nx = cx.clamp(r[0] - margin, r[2] + margin);
    let nz = cz.clamp(r[1] - margin, r[3] + margin);
    (cx - nx).hypot(cz - nz) < radius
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

    // The two corner cells always hold houses, flush to the box corners, and are never
    // given to another choice: they are reserved here, before any selection, and kept out
    // of the free pool the shuffle draws houses and trees from.
    let road_w = (size[0] * 0.08).min(5.0);
    // A row without a road keeps nothing clear: the strip then lies far outside the box.
    let road_rect: [f32; 4] = if road {
        [-road_w / 2.0, -size[2] / 2.0, road_w / 2.0, size[2] / 2.0]
    } else {
        [2.0 * size[0], 2.0 * size[2], 2.0 * size[0], 2.0 * size[2]]
    };
    let mut free: Vec<(usize, usize)> = Vec::new();
    for i in 0..6usize {
        for j in 0..6usize {
            if (i, j) == (0, 0) || (i, j) == (5, 5) {
                continue;
            }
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
    let mut houses_cells: Vec<(usize, usize)> = vec![(0, 0), (5, 5)];
    houses_cells.extend(free.iter().take(house_count.saturating_sub(2)).copied());
    let tree_cells: Vec<(usize, usize)> = free
        .iter()
        .skip(house_count.saturating_sub(2))
        .take(tree_count)
        .copied()
        .collect();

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
        let corner = idx < 2;
        let (wall_h, roof_h) = if corner {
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
        // Placement. Corner houses sit flush to the box corners. Other houses jitter
        // round their cell, crossing cell lines where the neighbours allow, so the 6 by
        // 6 grid does not show; a cell-confined spot is the fallback. About a third of
        // the houses (never the corner two) carry a smaller wing touching the main house,
        // inside the same cell.
        let mut wing: Option<Wing> = None;
        let rect: [f32; 4] = if corner {
            let w = cell_w * rng.range(0.62, 0.88);
            let d = cell_d * rng.range(0.62, 0.88);
            let off_x = if i == 0 { 0.0 } else { cell_w - w };
            let off_z = if j == 0 { 0.0 } else { cell_d - d };
            [
                cell[0] + off_x,
                cell[1] + off_z,
                cell[0] + off_x + w,
                cell[1] + off_z + d,
            ]
        } else {
            let mut placed: Option<[f32; 4]> = None;
            if idx % 3 == 2 {
                // A paired house: main rect and a wing rect side by side in the cell,
                // sharing part of an edge where they touch.
                let along_x = rng.chance(0.5);
                let wing_first = rng.chance(0.5);
                let main_along = rng.range(0.42, 0.55);
                let wing_along = rng.range(0.24, 0.34);
                let main_cross = rng.range(0.62, 0.85);
                let wing_cross = rng.range(0.38, 0.58);
                let total = main_along + wing_along;
                let start_along = rng.range(0.02, (0.98 - total).max(0.03));
                let start_cross = rng.range(0.02, (0.98 - main_cross).max(0.03));
                let wing_lo = (start_cross - 0.08).max(0.02);
                let wing_hi = (start_cross + main_cross - wing_cross + 0.08)
                    .min(0.98 - wing_cross)
                    .max(wing_lo);
                let wing_cross_start = rng.range(wing_lo, wing_hi);
                let (main_seg, wing_seg) = if wing_first {
                    (
                        [
                            start_along + wing_along,
                            start_along + wing_along + main_along,
                        ],
                        [start_along, start_along + wing_along],
                    )
                } else {
                    (
                        [start_along, start_along + main_along],
                        [
                            start_along + main_along,
                            start_along + main_along + wing_along,
                        ],
                    )
                };
                let to_rect = |a0: f32, a1: f32, c0: f32, c1: f32| -> [f32; 4] {
                    if along_x {
                        [
                            cell[0] + a0 * cell_w,
                            cell[1] + c0 * cell_d,
                            cell[0] + a1 * cell_w,
                            cell[1] + c1 * cell_d,
                        ]
                    } else {
                        [
                            cell[0] + c0 * cell_w,
                            cell[1] + a0 * cell_d,
                            cell[0] + c1 * cell_w,
                            cell[1] + a1 * cell_d,
                        ]
                    }
                };
                let main_rect = to_rect(
                    main_seg[0],
                    main_seg[1],
                    start_cross,
                    start_cross + main_cross,
                );
                let wing_rect = to_rect(
                    wing_seg[0],
                    wing_seg[1],
                    wing_cross_start,
                    wing_cross_start + wing_cross,
                );
                if !planned_hit(&planned, main_rect)
                    && !planned_hit(&planned, wing_rect)
                    && !rects_overlap(main_rect, road_rect, 0.0)
                    && !rects_overlap(wing_rect, road_rect, 0.0)
                {
                    let wing_wall_h = wall_h * rng.range(0.65, 0.85);
                    let wing_roof_h =
                        (wing_wall_h * rng.range(0.3, 0.5)).min((height - wing_wall_h).max(0.05));
                    wing = Some(Wing {
                        rect: wing_rect,
                        wall_h: wing_wall_h,
                        roof_h: wing_roof_h,
                        ridge_x: rng.chance(0.5),
                    });
                    placed = Some(main_rect);
                }
            }
            if placed.is_none() {
                for _ in 0..12 {
                    let cx = cell[0] + cell_w * rng.range(0.08, 0.92);
                    let cz = cell[1] + cell_d * rng.range(0.08, 0.92);
                    let w = cell_w * rng.range(0.5, 0.88);
                    let d = cell_d * rng.range(0.5, 0.88);
                    let cand = [cx - w / 2.0, cz - d / 2.0, cx + w / 2.0, cz + d / 2.0];
                    if cand[0] < -size[0] / 2.0
                        || cand[2] > size[0] / 2.0
                        || cand[1] < -size[2] / 2.0
                        || cand[3] > size[2] / 2.0
                        || rects_overlap(cand, road_rect, 0.02)
                        || planned_hit(&planned, cand)
                    {
                        continue;
                    }
                    placed = Some(cand);
                    break;
                }
            }
            if placed.is_none() {
                for _ in 0..12 {
                    let frac_w = rng.range(0.5, 0.88);
                    let frac_d = rng.range(0.5, 0.88);
                    let w = cell_w * frac_w;
                    let d = cell_d * frac_d;
                    let off_x = rng.range(0.0, (1.0 - frac_w).max(0.0)) * cell_w;
                    let off_z = rng.range(0.0, (1.0 - frac_d).max(0.0)) * cell_d;
                    let cand = [
                        cell[0] + off_x,
                        cell[1] + off_z,
                        cell[0] + off_x + w,
                        cell[1] + off_z + d,
                    ];
                    if rects_overlap(cand, road_rect, 0.02) || planned_hit(&planned, cand) {
                        continue;
                    }
                    placed = Some(cand);
                    break;
                }
            }
            // A house with no clear spot is left out rather than stood on a neighbour.
            let Some(rect) = placed else {
                continue;
            };
            rect
        };
        planned.push(House {
            rect,
            wall_h,
            roof_h,
            wall,
            roof_colour,
            hip: rng.chance(0.5),
            ridge_x: rng.chance(0.5),
            chimney: idx > 0 && rng.chance(0.4),
            wing,
        });
    }
    // Trees jitter round their cell centre and must not meet a house, the road or
    // another tree; one with no clear spot is left out.
    let mut tree_plan: Vec<([f32; 2], f32, f32, Colour)> = Vec::new();
    for &(i, j) in &tree_cells {
        let cell_cx =
            -size[0] / 2.0 + (f32::from(u8::try_from(i).unwrap_or(0)) + 0.5) * size[0] / 6.0;
        let cell_cz =
            -size[2] / 2.0 + (f32::from(u8::try_from(j).unwrap_or(0)) + 0.5) * size[2] / 6.0;
        let th = height * rng.range(0.55, 0.9);
        let radius = (size[0] / 6.0).min(size[2] / 6.0) * rng.range(0.28, 0.4);
        let leaf = [swatch::FOLIAGE, swatch::FOLIAGE_DARK, swatch::FOLIAGE_OLIVE]
            .get(usize::try_from(rng.next_u32() % 3).unwrap_or(0) % 3)
            .copied()
            .unwrap_or(swatch::FOLIAGE);
        let cell_w = size[0] / 6.0;
        let cell_d = size[2] / 6.0;
        let clear =
            |cx: f32, cz: f32, planned: &[House], trees: &[([f32; 2], f32, f32, Colour)]| {
                cx - radius >= -size[0] / 2.0
                    && cx + radius <= size[0] / 2.0
                    && cz - radius >= -size[2] / 2.0
                    && cz + radius <= size[2] / 2.0
                    && !circle_meets_rect(cx, cz, radius, road_rect, 0.02)
                    && !planned.iter().any(|h| {
                        circle_meets_rect(cx, cz, radius, h.rect, 0.02)
                            || h.wing
                                .as_ref()
                                .is_some_and(|w| circle_meets_rect(cx, cz, radius, w.rect, 0.02))
                    })
                    && !trees
                        .iter()
                        .any(|&([tx, tz], _, tr, _)| (cx - tx).hypot(cz - tz) < radius + tr + 0.05)
            };
        let mut spot = None;
        for _ in 0..12 {
            let cx = cell_cx + rng.range(-0.38, 0.38) * cell_w;
            let cz = cell_cz + rng.range(-0.38, 0.38) * cell_d;
            if clear(cx, cz, &planned, &tree_plan) {
                spot = Some([cx, cz]);
                break;
            }
        }
        if let Some(spot) = spot {
            tree_plan.push((spot, th, radius, leaf));
        }
    }

    let mut budget = site.budget();
    if road {
        let road_colour = swatch::ASPHALT;
        let mut model = Model::new();
        let x0 = road_rect[0];
        let x1 = road_rect[2];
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
        if let Some(wing) = &house.wing {
            let [wx0, wz0, wx1, wz1] = wing.rect;
            model.add(
                poly_walls(&rect_poly(wing.rect), 0.0, wing.wall_h, true),
                house.wall,
                Look::Flat,
            );
            if let Ok(rb) = Box3::try_new(
                [wx0, wing.wall_h, wz0],
                [wx1, wing.wall_h + wing.roof_h, wz1],
            ) {
                model.push(
                    roof(
                        rb,
                        Roof::Gable,
                        Plan::Rect,
                        wing.ridge_x,
                        Side::S,
                        house.roof_colour,
                        house.wall,
                        6,
                    )
                    .model,
                );
            }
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
    const FIT: FitMode = FitMode::Exact;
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
        if p.kind == Kind::Sparse && !p.open.is_empty() {
            return Err(RecipeError::invalid("open rects are for quilt rows only"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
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
            open: Vec::new(),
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
            open: Vec::new(),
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
        for (density, seed) in [
            (Density::Close, 5u32),
            (Density::Open, 2),
            (Density::Open, 1),
            (Density::Close, 4),
        ] {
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
    fn every_committed_row_leaves_its_open_ground_clear_at_full_height() {
        let mut checked = 0;
        for (id, params, seed, size, tris, placed) in committed_rows() {
            if params.open.is_empty() {
                continue;
            }
            checked += 1;
            let built = mesh(&params, size, seed, budget(tris, placed));
            for &rect in &params.open {
                // Walls on the rect's own edge are not inside it.
                let [x0, z0, x1, z1] = metres(rect, size);
                let [x0, z0, x1, z1] = [x0 + 0.05, z0 + 0.05, x1 - 0.05, z1 - 0.05];
                for (tri, _) in &built.triangles {
                    let c = tri.iter().fold([0.0f32; 3], |m, p| {
                        [m[0] + p[0] / 3.0, m[1] + p[1] / 3.0, m[2] + p[2] / 3.0]
                    });
                    assert!(
                        !(c[0] > x0 && c[0] < x1 && c[2] > z0 && c[2] < z1),
                        "{id:#06X}: centroid {c:?} inside open {rect:?}"
                    );
                }
            }
            let top = built
                .triangles
                .iter()
                .flat_map(|(t, _)| t.iter().copied())
                .map(|p| p[1])
                .fold(f32::MIN, f32::max);
            assert!(
                (top - size[1]).abs() < 1e-3,
                "{id:#06X}: top {top} != {}",
                size[1]
            );
        }
        assert_eq!(checked, 26, "every quilt row names open ground");
    }

    #[test]
    fn quilt_blocks_meet_all_four_sides() {
        let size = [24.0, 6.0, 24.0];
        for (density, seed) in [
            (Density::Close, 5u32),
            (Density::Open, 2),
            (Density::Open, 1),
            (Density::Open, 3),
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
    fn footprint_points(built: &OpenModelMesh) -> Vec<[f32; 2]> {
        let mut out: Vec<[f32; 2]> = Vec::new();
        for ((tri, _), colours) in built.triangles.iter().zip(&built.corner_colours) {
            // A court tree's trunk and its paving slab's rim stand on the floor too, and only
            // a fuller budget may draw them.
            if colours[0] == swatch::TRUNK.0 || colours[0] == swatch::GREY.lighter(0.2).0 {
                continue;
            }
            let on_floor = tri.iter().any(|p| p[1].abs() < 1e-4);
            // A wall triangle stands upright and touches the floor. A painted wall is
            // split into horizontal bands, so no one triangle of a short block's wall
            // need reach a metre up; its bottom band still stands on the floor at the
            // wall's own corners. Level faces on the floor (a slab's underside) are out.
            let n = crate::solid::facet(*tri);
            let len = n[0].hypot(n[1]).hypot(n[2]);
            let vertical = len > 0.0 && n[1].abs() <= 0.1 * len;
            if on_floor && vertical {
                for p in tri {
                    let point = [p[0], p[2]];
                    if !out
                        .iter()
                        .any(|q| (q[0] - point[0]).abs() < 1e-4 && (q[1] - point[1]).abs() < 1e-4)
                    {
                        out.push(point);
                    }
                }
            }
        }
        out
    }

    /// Both footprint point sets lie within `tol` metres of each other, point for point.
    /// A tolerance, not rounding to 0.1 m: 18.05 sits on a rounding boundary and rounds
    /// either way, so the same corner can land in different buckets.
    fn assert_same_footprint(a: &OpenModelMesh, b: &OpenModelMesh, what: &str) {
        const TOL: f32 = 0.05;
        let (pa, pb) = (footprint_points(a), footprint_points(b));
        let near = |p: &[f32; 2], set: &[[f32; 2]]| {
            set.iter()
                .any(|q| (p[0] - q[0]).abs() <= TOL && (p[1] - q[1]).abs() <= TOL)
        };
        assert!(
            pa.iter().all(|p| near(p, &pb)) && pb.iter().all(|p| near(p, &pa)),
            "{what}: footprints differ by more than {TOL} m\nonly in first: {:?}\n\
             only in second: {:?}",
            pa.iter().filter(|p| !near(p, &pb)).collect::<Vec<_>>(),
            pb.iter().filter(|p| !near(p, &pa)).collect::<Vec<_>>(),
        );
    }

    #[test]
    fn a_smaller_budget_keeps_the_same_block_footprints() {
        let params = quilt(Density::Close);
        let small = mesh(&params, [24.0, 6.0, 24.0], 5, 200);
        let large = mesh(&params, [24.0, 6.0, 24.0], 5, 2500);
        assert_same_footprint(&small, &large, "near and far twins share their plan");
    }

    #[test]
    fn a_row_at_its_own_budget_draws_the_same_blocks_as_at_a_huge_budget() {
        let size = [24.0, 6.0, 24.0];
        let close = quilt(Density::Close);
        let own = mesh(&close, size, 5, budget(44, 29));
        let huge = mesh(&close, size, 5, 2500);
        assert_same_footprint(&own, &huge, "quilt close");
        let sparse_close = Params {
            kind: Kind::Sparse,
            density: Density::Close,
            features: Vec::new(),
            open: Vec::new(),
        };
        let own = mesh(&sparse_close, size, 4, budget(176, 1));
        let huge = mesh(&sparse_close, size, 4, 2500);
        assert_same_footprint(&own, &huge, "sparse close");
    }

    fn sparse(density: Density, features: &[Feature]) -> Params {
        Params {
            kind: Kind::Sparse,
            density,
            features: features.to_vec(),
            open: Vec::new(),
        }
    }

    type CommittedRow = (u16, Params, u32, [f32; 3], u32, u32);

    /// The open rects each committed quilt row names, by id.
    fn committed_open(id: u16) -> Vec<[u32; 4]> {
        #[derive(Deserialize)]
        struct Row {
            id: u16,
            params: Params,
        }
        #[derive(Deserialize)]
        struct Table {
            recipe: Vec<Row>,
        }
        let table: Table = toml::from_str(include_str!(
            "../../../../data/open/packs/stunt-gen/town_block.toml"
        ))
        .expect("town_block.toml parses");
        let row = table.recipe.into_iter().find(|r| r.id == id);
        row.expect("the row is committed").params.open
    }

    /// Every committed row's id, params, seed, box, game triangles and near placements.
    fn committed_rows() -> Vec<CommittedRow> {
        #[rustfmt::skip]
        let rows: [CommittedRow; 33] = [
        (0x02C8, quilt(Density::Close), 0, [36.09, 12.00, 36.09], 52, 0),
        (0x02C9, quilt(Density::Close), 0, [36.09, 12.00, 36.09], 88, 29),
        (0x02CA, quilt(Density::Open), 1, [36.09, 16.00, 36.09], 44, 0),
        (0x02CB, quilt(Density::Open), 1, [36.09, 16.00, 36.09], 69, 28),
        (0x02CC, quilt(Density::Close), 5, [36.09, 16.00, 36.09], 44, 0),
        (0x02CD, quilt(Density::Close), 5, [36.09, 16.00, 36.09], 74, 29),
        (0x02D0, quilt(Density::Open), 3, [36.09, 24.00, 36.09], 42, 0),
        (0x02D1, quilt(Density::Open), 3, [36.09, 24.00, 36.09], 73, 10),
        (0x02D2, quilt(Density::Close), 6, [36.09, 28.00, 36.09], 46, 0),
        (0x02D3, quilt(Density::Close), 6, [36.09, 28.00, 36.09], 68, 9),
        (0x02D7, quilt(Density::Close), 3, [36.09, 3.00, 36.09], 40, 0),
        (0x02D8, quilt(Density::Close), 3, [36.09, 4.00, 36.09], 121, 31),
        (0x02D9, quilt(Density::Open), 2, [36.09, 3.00, 36.09], 20, 0),
        (0x02DA, quilt(Density::Open), 2, [36.09, 4.00, 36.09], 42, 166),
        (0x02DB, quilt(Density::Open), 4, [36.09, 3.00, 36.09], 20, 0),
        (0x02DC, quilt(Density::Open), 4, [36.09, 4.00, 36.09], 47, 138),
        (0x02DD, quilt(Density::Close), 4, [36.09, 3.00, 36.09], 38, 0),
        (0x02DE, quilt(Density::Close), 4, [36.09, 4.00, 36.09], 123, 40),
        (0x02DF, quilt(Density::Open), 7, [36.09, 3.00, 36.09], 28, 0),
        (0x02E0, quilt(Density::Open), 7, [36.09, 4.00, 36.09], 66, 68),
        (0x02E1, quilt(Density::Open), 0, [36.09, 3.00, 36.09], 20, 0),
        (0x02E2, quilt(Density::Open), 0, [36.09, 4.00, 36.09], 80, 66),
        (0x02E3, quilt(Density::Close), 1, [36.09, 3.00, 36.09], 32, 0),
        (0x02E4, quilt(Density::Close), 1, [36.09, 4.00, 36.09], 94, 40),
        (0x02E5, quilt(Density::Open), 5, [36.09, 12.00, 36.09], 44, 0),
        (0x02E6, quilt(Density::Open), 5, [36.09, 12.00, 36.09], 87, 28),
        (0x0669, sparse(Density::Open, &[]), 0, [64.00, 4.00, 64.00], 108, 0),
        (0x066A, sparse(Density::Open, &[Feature::Road]), 1, [64.00, 8.54, 64.00], 88, 0),
        (0x066B, sparse(Density::Open, &[]), 2, [64.00, 4.00, 65.75], 106, 0),
        (0x066C, sparse(Density::Close, &[]), 3, [64.00, 5.46, 64.00], 188, 0),
        (0x066D, sparse(Density::Close, &[]), 4, [64.15, 5.46, 64.34], 176, 0),
        (0x066E, sparse(Density::Open, &[]), 5, [64.00, 4.00, 65.62], 102, 0),
        (0x066F, sparse(Density::Open, &[Feature::Diagonal]), 6, [49.03, 4.30, 57.37], 54, 0),
        ];
        rows.into_iter()
            .map(|(id, mut params, seed, size, tris, placed)| {
                params.open = committed_open(id);
                (id, params, seed, size, tris, placed)
            })
            .collect()
    }

    /// Every committed row at its own box and budget keeps what a huge budget draws of its
    /// walls: only parapets, roof details, window strips and chimneys may go.
    #[test]
    fn every_row_at_its_own_budget_keeps_its_footprint() {
        for (id, params, seed, size, tris, placed) in committed_rows() {
            let own = mesh(&params, size, seed, budget(tris, placed));
            let huge = mesh(&params, size, seed, 2500);
            assert_same_footprint(&own, &huge, &format!("{id:#06X}"));
            // A quilt tile continues into its neighbours, so at its own budget it must
            // reach all four sides of its box within 1 mm (and not past them).
            if params.kind == Kind::Quilt {
                for axis in [0usize, 2] {
                    let half = size[axis] / 2.0;
                    let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
                    for tri in own.triangles.iter().map(|(t, _)| t) {
                        for p in tri {
                            lo = lo.min(p[axis]);
                            hi = hi.max(p[axis]);
                        }
                    }
                    assert!(
                        (lo + half).abs() <= 1e-3 && (hi - half).abs() <= 1e-3,
                        "{id:#06X}: axis {axis} reaches {lo}..{hi}, box is \
                         {}..{half} (within 1 mm)",
                        -half
                    );
                }
            }
        }
    }

    /// Triangles wholly painted `colour`.
    fn colour_count(built: &OpenModelMesh, colour: Colour) -> usize {
        built
            .corner_colours
            .iter()
            .filter(|c| c.iter().all(|rgb| *rgb == colour.0))
            .count()
    }

    /// Short upright triangles standing clear of the floor: the inner parapet walls
    /// (their span is the parapet depth, at most 0.45 m and over 0.2 m here). A plain
    /// block has none.
    fn parapet_wall_count(built: &OpenModelMesh) -> usize {
        built
            .triangles
            .iter()
            .filter(|(tri, _)| {
                let (lo, hi) = tri
                    .iter()
                    .map(|p| p[1])
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), y| {
                        (lo.min(y), hi.max(y))
                    });
                let span = hi - lo;
                let n = crate::solid::facet(*tri);
                let len = n[0].hypot(n[1]).hypot(n[2]);
                lo > 0.1 && span > 0.2 && span <= 0.5 && len > 0.0 && n[1].abs() <= 0.1 * len
            })
            .count()
    }

    #[test]
    fn sample_rows_draw_every_block_parapet_court_and_tree() {
        let rows: [(Density, u32, [f32; 3], u32); 3] = [
            (Density::Close, 5, [36.0, 16.0, 36.0], 740),
            (Density::Close, 5, [36.0, 16.0, 36.0], 440),
            (Density::Open, 2, [36.0, 4.0, 36.0], 420),
        ];
        for (density, seed, size, budget) in rows {
            let params = quilt(density);
            let own = mesh(&params, size, seed, budget);
            let huge = mesh(&params, size, seed, 2500);
            let what = format!("{density:?} seed {seed} size {size:?} budget {budget}");

            assert!(
                own.triangles.len() <= usize::try_from(budget).unwrap_or(usize::MAX),
                "{what}: over budget"
            );
            assert_same_footprint(&own, &huge, &format!("{what}: blocks"));
            let parapets = parapet_wall_count(&own);
            assert!(parapets > 0, "{what}: no parapets drawn");
            assert_eq!(
                parapets,
                parapet_wall_count(&huge),
                "{what}: parapets vs a huge budget"
            );
            assert_eq!(
                colour_count(&own, swatch::TRUNK),
                colour_count(&huge, swatch::TRUNK),
                "{what}: court trees vs a huge budget"
            );
            let (_, courts) = plan_for(density, seed);
            for court in &courts {
                let cm = metres(*court, size);
                // Off the slab's diagonal, so the count does not hinge on a point
                // exactly on a triangle edge.
                let cx = cm[0] + 0.3 * (cm[2] - cm[0]);
                let cz = cm[1] + 0.6 * (cm[3] - cm[1]);
                let pave = |built: &OpenModelMesh| {
                    built
                        .corner_colours
                        .iter()
                        .zip(&built.triangles)
                        .filter(|(c, (tri, _))| {
                            c[0] == swatch::GREY.lighter(0.2).0 && covers(*tri, cx, cz)
                        })
                        .count()
                };
                assert!(pave(&own) > 0, "{what}: court {court:?} slab drawn");
                assert_eq!(pave(&own), pave(&huge), "{what}: court {court:?} slab");
            }
            if size[1] < 8.0 {
                // Low rows: windows are all or nothing, and this row must get them.
                let ink = swatch::GLASS.darker(0.15);
                let windows = colour_count(&own, ink);
                assert!(windows > 0, "{what}: no window strips drawn");
                assert_eq!(
                    windows,
                    colour_count(&huge, ink),
                    "{what}: window strips vs a huge budget"
                );
            }
        }
    }

    #[test]
    fn sparse_reaches_the_box_sides_for_every_seed_density_and_features() {
        let size = [36.0, 6.0, 36.0];
        let feature_sets: [Vec<Feature>; 4] = [
            Vec::new(),
            vec![Feature::Road],
            vec![Feature::Diagonal],
            vec![Feature::Road, Feature::Diagonal],
        ];
        for density in [Density::Open, Density::Close] {
            for features in &feature_sets {
                for seed in 0..64u32 {
                    let params = Params {
                        kind: Kind::Sparse,
                        density,
                        features: features.clone(),
                        open: Vec::new(),
                    };
                    let site = Site {
                        size,
                        seed,
                        budget: 2500,
                    };
                    let mut model = Model::new();
                    TownBlock::build(&params, &site, &mut model);
                    let Some(bounds) = model.bounds() else {
                        panic!("{density:?} {features:?} seed {seed}: empty model");
                    };
                    let (lo, hi) = (bounds.min(), bounds.max());
                    for (axis, want_lo, want_hi) in [(0usize, -18.0f32, 18.0f32), (2, -18.0, 18.0)]
                    {
                        assert!(
                            (lo[axis] - want_lo).abs() < 1e-3 && (hi[axis] - want_hi).abs() < 1e-3,
                            "{density:?} {features:?} seed {seed}: axis {axis} bounds \
                             {}..{} != {want_lo}..{want_hi}",
                            lo[axis],
                            hi[axis]
                        );
                    }
                }
            }
        }
    }

    /// Dropping every roof detail must not change the height the blocks give the model.
    #[test]
    fn quilt_blocks_alone_reach_the_box_top() {
        for (density, height) in [
            (Density::Open, 28.0f32),
            (Density::Close, 28.0),
            (Density::Open, 4.0),
            (Density::Close, 4.0),
        ] {
            for seed in 0..64u32 {
                let size = [36.0, height, 36.0];
                let site = Site {
                    size,
                    seed,
                    budget: 200,
                };
                let mut model = Model::new();
                TownBlock::build(&quilt(density), &site, &mut model);
                let top = model.bounds().map_or(0.0, |b| b.max()[1]);
                assert!(
                    (top - height).abs() < 1e-3,
                    "{density:?} seed {seed}: top {top} != {height}"
                );
            }
        }
    }

    #[test]
    fn a_skylight_stays_low_under_a_tall_box() {
        let block = Block {
            metres: [0.0, 0.0, 15.0, 15.0],
            top: 7.0,
            colour: swatch::WALL,
            roof: swatch::ROAD,
            polygon: rect_poly([0.0, 0.0, 15.0, 15.0]),
        };
        let top = skylight(&block, 7.0, 10.0)
            .bounds()
            .map_or(0.0, |b| b.max()[1]);
        assert!(top > 7.0 && top <= 7.0 + 1.4 + 1e-3, "skylight top {top}");
    }
}
