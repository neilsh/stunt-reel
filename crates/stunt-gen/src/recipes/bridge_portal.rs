//! The `bridge` recipe's `arched_portal`: a stone tunnel mouth with wing walls. A dark
//! sheet at the back of the bore faces out only, so a camera coming out sees through it.

use crate::prelude::*;
use crate::solid::{Face, dot, facet};

/// The nominal box the design dimensions are written for, in metres.
const NOMINAL_W: f32 = 4.4;
/// Nominal height.
const NOMINAL_H: f32 = 1.96;
/// Nominal depth.
const NOMINAL_L: f32 = 1.22;
/// Front plane at the foot, as a nominal `z`.
const FOOT: f32 = 1.18;
/// How far the front plane leans back over the full nominal height.
const LEAN: f32 = 0.45;
/// Half width of the opening, from the box centre.
const OPEN_X: f32 = 0.95;
/// Springing height of the arch.
const SPRING: f32 = 1.0;
/// Arch rise from springing to apex.
const ARCH_RISE: f32 = 0.45;
/// Number of straight chords in the arch.
const CHORDS: usize = 7;
/// Masonry block half width.
const BLOCK_X: f32 = 1.32;
/// Masonry top, below the coping.
const BLOCK_TOP: f32 = 1.84;
/// Wing wall top at the block and at the outer end.
const WING_TOP_IN: f32 = 1.47;
/// Wing wall outer top.
const WING_TOP_OUT: f32 = 1.07;
/// How far wing tops are lowered to make room for their capping strips.
const WING_LOWER: f32 = 0.06;
/// Coping half width.
const COPING_X: f32 = 1.40;
/// How far voussoirs and coping stand proud of the front plane.
const PROUD: f32 = 0.04;
/// Each voussoir's share of its full size: the mortar joint round it keeps separate stones
/// from sharing edges.
const STONE_SHARE: f32 = 0.985;
/// Radial width of a voussoir.
const VOUSS_WIDTH: f32 = 0.16;
/// Radial width of the taller keystone, the arch's middle stone.
const KEY_WIDTH: f32 = 0.26;
/// How deep a wing wall is in `z` at the block, at its top.
const WING_DEPTH: f32 = 0.25;
/// The dark sheet's nominal `z`, just inside the back plane so it shares no edge with it.
const SHEET_Z: f32 = 0.02;
/// Pale masonry stone.
const STONE: Colour = Colour::rgb(172, 164, 156);
/// Dark stone lining the bore.
const BORE: Colour = Colour::rgb(52, 48, 46);
/// Wing wall stone, a touch darker.
const WING: Colour = Colour::rgb(160, 152, 146);
/// Coping and capping stone.
const COPING: Colour = Colour::rgb(204, 198, 190);
/// Light voussoir stone.
const VOUSS_LIGHT: Colour = Colour::rgb(216, 216, 216);
/// Dark voussoir stone.
const VOUSS_DARK: Colour = Colour::rgb(112, 112, 112);

/// The front plane's nominal `z` at nominal height `y`.
fn front_z(y: f32) -> f32 {
    FOOT - LEAN * y / NOMINAL_H
}

/// `a - b`.
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Moves a nominal-space solid into `bounds`, scaling each axis from the nominal box.
fn placed(solid: Solid, bounds: Box3) -> Solid {
    let [width, height, length] = bounds.size();
    let centre = bounds.center();
    let min = bounds.min();
    let scale = [
        if width > 0.0 { width / NOMINAL_W } else { 1.0 },
        if height > 0.0 {
            height / NOMINAL_H
        } else {
            1.0
        },
        if length > 0.0 {
            length / NOMINAL_L
        } else {
            1.0
        },
    ];
    solid.map(|p| {
        [
            centre[0] + p[0] * scale[0],
            min[1] + p[1] * scale[1],
            min[2] + p[2] * scale[2],
        ]
    })
}

/// A closed convex hexahedron from eight nominal corners and six quad loops,
/// each quad wound away from the corners' centroid.
fn hexa(pts: [[f32; 3]; 8], quads: [[usize; 4]; 6]) -> Solid {
    let mut centroid = [0.0; 3];
    for p in pts {
        for (slot, value) in centroid.iter_mut().zip(p) {
            *slot += value / 8.0;
        }
    }
    let mut solid = Solid {
        verts: pts.to_vec(),
        faces: Vec::new(),
    };
    for quad in quads {
        let [q0, q1, q2, q3] = quad;
        let get = |i: usize| pts.get(i).copied().unwrap_or_default();
        let corners = [get(q0), get(q1), get(q2), get(q3)];
        let normal = facet([corners[0], corners[1], corners[2]]);
        let mut centre = [0.0; 3];
        for p in corners {
            for (slot, value) in centre.iter_mut().zip(p) {
                *slot += value / 4.0;
            }
        }
        let order = if dot(normal, sub(centre, centroid)) < 0.0 {
            [q0, q3, q2, q1]
        } else {
            [q0, q1, q2, q3]
        };
        for tri in [
            [order[0], order[1], order[2]],
            [order[0], order[2], order[3]],
        ] {
            let converted = tri.map(|i| u32::try_from(i).unwrap_or(u32::MAX));
            solid.faces.push(Face {
                v: converted,
                smooth: false,
            });
        }
    }
    solid
}

/// A voussoir stone over the nominal XY loop `[inner start, inner end, outer end,
/// outer start]`, standing proud on the leaning front plane. A corner on the ground stays
/// on it.
fn stone(loop_xy: [[f32; 2]; 4]) -> Solid {
    let mid = loop_xy
        .iter()
        .fold([0.0, 0.0], |[x, y], p| [x + p[0] / 4.0, y + p[1] / 4.0]);
    let loop_xy = loop_xy.map(|[x, y]| {
        let shrunk = |v: f32, to: f32| to + (v - to) * STONE_SHARE;
        [
            shrunk(x, mid[0]),
            if y > 0.0 { shrunk(y, mid[1]) } else { y },
        ]
    });
    let back = |[x, y]: [f32; 2]| [x, y, front_z(y)];
    let front = |[x, y]: [f32; 2]| [x, y, front_z(y) + PROUD];
    hexa(
        [
            back(loop_xy[0]),
            back(loop_xy[1]),
            back(loop_xy[2]),
            back(loop_xy[3]),
            front(loop_xy[0]),
            front(loop_xy[1]),
            front(loop_xy[2]),
            front(loop_xy[3]),
        ],
        [
            [0, 1, 2, 3],
            [4, 5, 6, 7],
            [0, 1, 5, 4],
            [3, 2, 6, 7],
            [0, 3, 7, 4],
            [1, 2, 6, 5],
        ],
    )
}

/// A painted solid as a one-solid model, for [`Model::try_add`].
fn painted(solid: Solid, colours: Vec<[u8; 3]>) -> Model {
    let mut child = Model::new();
    child.add_painted(solid, colours, Look::Flat);
    child
}

/// Whether the profile edge `a -> b` (nominal XY) faces into the bore.
fn bore_edge(a: [f32; 2], b: [f32; 2]) -> bool {
    let jamb = (a[0] - b[0]).abs() < 1e-4 && ((a[0].abs() - OPEN_X).abs() < 1e-3);
    let arch = a[1] >= SPRING - 1e-3
        && b[1] >= SPRING - 1e-3
        && a[0].abs() <= OPEN_X + 1e-3
        && b[0].abs() <= OPEN_X + 1e-3;
    jamb || arch
}

/// The masonry block around the opening: one closed prism between the back plane
/// and the leaning front plane. Its bore faces are painted dark, the rest pale.
fn masonry() -> Option<(Solid, Vec<[u8; 3]>)> {
    let mut outline = vec![[-BLOCK_X, 0.0], [-OPEN_X, 0.0]];
    outline.extend(arch_points(0.0));
    outline.extend([
        [OPEN_X, 0.0],
        [BLOCK_X, 0.0],
        [BLOCK_X, BLOCK_TOP],
        [-BLOCK_X, BLOCK_TOP],
    ]);
    let profile = Profile::poly(&outline).ok()?;
    let points = profile.points();
    let triangles = profile.triangles().ok()?;
    let n = points.len();
    let back = |[x, y]: [f32; 2]| [x, y, 0.0];
    let front = |[x, y]: [f32; 2]| [x, y, front_z(y)];
    let mut verts: Vec<[f32; 3]> = points.iter().map(|&p| back(p)).collect();
    verts.extend(points.iter().map(|&p| front(p)));
    let mut faces = Vec::new();
    let mut colours = Vec::new();
    let push =
        |faces: &mut Vec<Face>, colours: &mut Vec<[u8; 3]>, v: [usize; 3], colour: Colour| {
            faces.push(Face {
                v: v.map(|i| u32::try_from(i).unwrap_or(u32::MAX)),
                smooth: false,
            });
            colours.push(colour.0);
        };
    for tri in &triangles {
        let [a, b, c] = *tri;
        push(&mut faces, &mut colours, [a, c, b], STONE);
        push(&mut faces, &mut colours, [a + n, b + n, c + n], STONE);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let (Some(&pa), Some(&pb)) = (points.get(i), points.get(j)) else {
            continue;
        };
        let colour = if bore_edge(pa, pb) { BORE } else { STONE };
        push(&mut faces, &mut colours, [i, j, n + j], colour);
        push(&mut faces, &mut colours, [i, n + j, n + i], colour);
    }
    Some((Solid { verts, faces }, colours))
}

/// The dark sheet closing the back of the bore, wound to face out of the mouth.
fn bore_sheet() -> Option<Solid> {
    let mut outline = vec![[-OPEN_X, 0.0]];
    outline.extend(arch_points(0.0));
    outline.push([OPEN_X, 0.0]);
    let profile = Profile::poly(&outline).ok()?;
    let index = |i: usize| u32::try_from(i).unwrap_or(u32::MAX);
    Some(Solid {
        verts: profile
            .points()
            .iter()
            .map(|&[x, y]| [x, y, SHEET_Z])
            .collect(),
        faces: profile
            .triangles()
            .ok()?
            .iter()
            .map(|tri| Face {
                v: tri.map(index),
                smooth: false,
            })
            .collect(),
    })
}

/// The arch from springing to springing in `CHORDS` chords, `out` metres outside the opening.
fn arch_points(out: f32) -> Vec<[f32; 2]> {
    (0..=CHORDS)
        .map(|k| {
            let angle = std::f32::consts::PI * k as f32 / CHORDS as f32;
            [
                -(OPEN_X + out) * angle.cos(),
                SPRING + (ARCH_RISE + out) * angle.sin(),
            ]
        })
        .collect()
}

/// The six faces of a [`hexa`] whose corners run bottom ring then top ring.
const BOX_QUADS: [[usize; 4]; 6] = [
    [0, 1, 2, 3],
    [4, 5, 6, 7],
    [0, 3, 7, 4],
    [1, 2, 6, 5],
    [3, 2, 6, 7],
    [0, 1, 5, 4],
];

/// Adds the arched tunnel mouth: masonry, the dark sheet, wing walls and coping first
/// (spanning the box early), then voussoirs and wing capping strips as budget allows.
pub(super) fn arched_portal(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    // 1. The masonry block around the open bore.
    if let Some((solid, colours)) = masonry() {
        m.try_add(budget, painted(placed(solid, bounds), colours));
    }
    if let Some(sheet) = bore_sheet() {
        m.try_add_solid(budget, placed(sheet, bounds), BORE, Look::Flat);
    }

    // 2. Wing walls, one each side, leaning with the face, tops lowered for their caps.
    let top_in = WING_TOP_IN - WING_LOWER;
    let top_out = WING_TOP_OUT - WING_LOWER;
    let head_z = front_z(top_in);
    let wing = |sign: f32| {
        let inner = sign * BLOCK_X;
        let outer = sign * NOMINAL_W / 2.0;
        hexa(
            [
                [inner, 0.0, FOOT - 0.30],
                [outer, 0.0, 0.13],
                [outer, 0.0, 0.43],
                [inner, 0.0, FOOT],
                [inner, top_in, head_z - WING_DEPTH],
                [outer, top_out, 0.05],
                [outer, top_out, 0.35],
                [inner, top_in, head_z],
            ],
            BOX_QUADS,
        )
    };
    for sign in [-1.0f32, 1.0] {
        m.try_add_solid(budget, placed(wing(sign), bounds), WING, Look::Flat);
    }

    // 3. The coping cap course, giving the box its full height.
    let near = front_z(BLOCK_TOP) + PROUD;
    let far = front_z(NOMINAL_H) + PROUD;
    let coping = hexa(
        [
            [-COPING_X, BLOCK_TOP, 0.0],
            [COPING_X, BLOCK_TOP, 0.0],
            [COPING_X, NOMINAL_H, 0.0],
            [-COPING_X, NOMINAL_H, 0.0],
            [-COPING_X, BLOCK_TOP, near],
            [COPING_X, BLOCK_TOP, near],
            [COPING_X, NOMINAL_H, far],
            [-COPING_X, NOMINAL_H, far],
        ],
        [
            [0, 1, 2, 3],
            [4, 5, 6, 7],
            [0, 1, 5, 4],
            [3, 2, 6, 7],
            [0, 3, 7, 4],
            [1, 2, 6, 5],
        ],
    );
    m.try_add_solid(budget, placed(coping, bounds), COPING, Look::Flat);

    // 4. Voussoirs: the foot jamb stones first (they reach the front face of the box), then
    // the ring with its keystone, then the upper jamb stones.
    let jamb_stone = |sign: f32, y0: f32, y1: f32| {
        let inner = sign * OPEN_X;
        let outer = sign * (OPEN_X + VOUSS_WIDTH);
        stone([[inner, y0], [inner, y1], [outer, y1], [outer, y0]])
    };
    let half = SPRING / 2.0;
    let mut stones = vec![
        (jamb_stone(-1.0, 0.0, half), VOUSS_DARK),
        (jamb_stone(1.0, 0.0, half), VOUSS_DARK),
    ];
    let inner = arch_points(0.0);
    let ring = arch_points(VOUSS_WIDTH);
    let key = arch_points(KEY_WIDTH);
    for i in 0..CHORDS {
        let is_key = i == CHORDS / 2;
        let outer = if is_key { &key } else { &ring };
        let (Some(&a), Some(&b), Some(&c), Some(&d)) = (
            inner.get(i),
            inner.get(i + 1),
            outer.get(i + 1),
            outer.get(i),
        ) else {
            continue;
        };
        // Light and dark in turn, the keystone light.
        let colour = if is_key || i % 2 == 0 {
            VOUSS_LIGHT
        } else {
            VOUSS_DARK
        };
        stones.push((stone([a, b, c, d]), colour));
    }
    stones.push((jamb_stone(-1.0, half, SPRING), VOUSS_LIGHT));
    stones.push((jamb_stone(1.0, half, SPRING), VOUSS_LIGHT));
    for (solid, colour) in stones {
        m.try_add_solid(budget, placed(solid, bounds), colour, Look::Flat);
    }

    // 5. Narrow capping strips on the lowered, sloping wing tops.
    let cap = |sign: f32| {
        let inner = sign * BLOCK_X;
        let outer = sign * NOMINAL_W / 2.0;
        hexa(
            [
                [inner, top_in, head_z - WING_DEPTH + 0.05],
                [outer, top_out, 0.10],
                [outer, top_out, 0.30],
                [inner, top_in, head_z - 0.05],
                [inner, WING_TOP_IN, head_z - WING_DEPTH + 0.05],
                [outer, WING_TOP_OUT, 0.10],
                [outer, WING_TOP_OUT, 0.30],
                [inner, WING_TOP_IN, head_z - 0.05],
            ],
            BOX_QUADS,
        )
    };
    for sign in [-1.0f32, 1.0] {
        m.try_add_solid(budget, placed(cap(sign), bounds), COPING, Look::Flat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::cross;
    use stunt_core::world::OpenModelMesh;

    fn build(budget: u32) -> (Box3, Model) {
        let bounds = Box3::try_new([-2.2, 0.0, -0.61], [2.2, NOMINAL_H, 0.61]).expect("a test box");
        let mut m = Model::new();
        let mut b = Budget(budget);
        arched_portal(bounds, &mut b, &mut m);
        (bounds, m)
    }

    fn segment_hits(mesh: &OpenModelMesh, start: [f32; 3], end: [f32; 3]) -> bool {
        let dir = sub(end, start);
        for (corners, _) in &mesh.triangles {
            let [a, b, c] = *corners;
            let e1 = sub(b, a);
            let e2 = sub(c, a);
            let h = cross(dir, e2);
            let det = dot(e1, h);
            if det.abs() < 1e-9 {
                continue;
            }
            let inv = 1.0 / det;
            let s = sub(start, a);
            let u = inv * dot(s, h);
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let q = cross(s, e1);
            let v = inv * dot(dir, q);
            if v < 0.0 || u + v > 1.0 {
                continue;
            }
            let t = inv * dot(e2, q);
            if (0.0..=1.0).contains(&t) {
                return true;
            }
        }
        false
    }

    /// The mesh's triangles split into the dark sheet and everything else.
    fn split_sheet(bounds: Box3, m: Model) -> (OpenModelMesh, OpenModelMesh) {
        let mut rest = m.finish(bounds.size());
        let mut sheet = rest.clone();
        let z = bounds.min()[2] + SHEET_Z * bounds.size()[2] / NOMINAL_L;
        let on_sheet = |corners: &[[f32; 3]; 3]| corners.iter().all(|c| (c[2] - z).abs() < 1e-4);
        rest.triangles.retain(|(corners, _)| !on_sheet(corners));
        sheet.triangles.retain(|(corners, _)| on_sheet(corners));
        (sheet, rest)
    }

    #[test]
    fn only_the_dark_sheet_closes_the_bore() {
        for budget in [2000u32, 120] {
            let (bounds, m) = build(budget);
            let (sheet, rest) = split_sheet(bounds, m);
            for x in [-0.85f32, 0.0, 0.85] {
                for y in [0.1f32, 0.9, 1.35] {
                    // The arch is lower than 1.35 m away from the middle.
                    if y > 1.0 && x.abs() > 0.0 {
                        continue;
                    }
                    let (start, end) = ([x, y, -2.0], [x, y, 2.0]);
                    assert!(!segment_hits(&rest, start, end), "blocked at ({x}, {y})");
                    assert!(
                        segment_hits(&sheet, start, end),
                        "see-through at ({x}, {y})"
                    );
                }
            }
            for ([a, b, c], _) in &sheet.triangles {
                let normal = cross(sub(*b, *a), sub(*c, *a));
                assert!(normal[2] > 0.0, "the sheet faces into the hill");
            }
        }
    }

    #[test]
    fn everything_but_the_sheet_is_closed() {
        let (bounds, m) = build(2000);
        assert!(crate::testing::is_closed(&split_sheet(bounds, m).1));
    }

    #[test]
    fn the_mouth_fills_its_box() {
        for budget in [2000u32, 120] {
            let (bounds, m) = build(budget);
            let got = m.bounds().expect("a built model");
            for axis in 0..3 {
                assert!(
                    (got.min()[axis] - bounds.min()[axis]).abs() < 1e-4,
                    "budget {budget} axis {axis} min {} != {}",
                    got.min()[axis],
                    bounds.min()[axis]
                );
                assert!(
                    (got.max()[axis] - bounds.max()[axis]).abs() < 1e-4,
                    "budget {budget} axis {axis} max {} != {}",
                    got.max()[axis],
                    bounds.max()[axis]
                );
            }
        }
    }
}
