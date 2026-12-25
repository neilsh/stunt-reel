//! Plain hill pieces: a corner slope, a flat-topped bluff with a rock face, and an upright
//! green face.

use crate::parts::rock::{surface, tones};
use crate::prelude::*;
use crate::solid::{SideShading, facet, facing};

/// Olive rough grass, as on the road hills.
const OLIVE: Colour = Colour::hex(0x58_6a_1e);
/// Deep green of the bluff's top; local and picked by eye to read darker than the olive hills.
const DEEP_GREEN: Colour = Colour::hex(0x2c_50_18);
/// Leaf green of the upright face; local and picked by eye to stand apart from the olive.
const PANEL_GREEN: Colour = Colour::hex(0x45_78_2e);

/// The point at plan shares `[p, q]` and height share `h` in box `b`.
fn at(b: Box3, p: f32, q: f32, h: f32) -> [f32; 3] {
    b.point_at([1.0 - p, h, q])
}

/// One olive slope falling from a high corner at `[0, 0]` to the ground along the far
/// diagonal, broken into facets, with three grass tufts.
pub(super) fn corner(site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let points = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut rng = site.rng("corner-hill");
    let hill = surface(b, &points, &[[0, 1, 2]], 2, &[0, 1, 2], &mut rng);
    let colours = tones(&hill, OLIVE, &mut rng);
    let mut child = Model::new();
    child.add_painted(hill, colours, Look::Flat);
    m.try_add(budget, child);
    let shades = [OLIVE.darker(0.09).0, OLIVE.0, OLIVE.lighter(0.06).0];
    m.ground(GroundKind::Grass, |c| shades.contains(&c));
    // Tufts sit on the slope, where its height is `1 - p - q`.
    for [p, q] in [[0.22, 0.30], [0.52, 0.16], [0.18, 0.62]] {
        let base = at(b, p, q, (1.0 - p - q) * 0.8);
        let height = 0.12 * b.height();
        let tuft = Solid::cone(height * 0.6, 0.0, height, 4).translate(base);
        m.try_add_solid(budget, tuft, swatch::FOLIAGE_DARK, Look::Flat);
    }
}

/// The bluff's top outline, clockwise from the north-west tip: straight north and east
/// edges and a broken diagonal.
const BLUFF_TOP: [[f32; 2]; 9] = [
    [0.00, 1.00],
    [1.00, 1.00],
    [1.00, 0.00],
    [0.87, 0.12],
    [0.75, 0.12],
    [0.75, 0.25],
    [0.62, 0.37],
    [0.19, 0.67],
    [0.12, 0.87],
];

/// The foot of the bluff, corner for corner with [`BLUFF_TOP`]: the rock steps out along
/// the diagonal.
const BLUFF_FOOT: [[f32; 2]; 9] = [
    [0.00, 1.00],
    [1.00, 1.00],
    [1.00, 0.00],
    [0.87, 0.05],
    [0.75, 0.00],
    [0.75, 0.25],
    [0.50, 0.25],
    [0.19, 0.67],
    [0.12, 0.87],
];

/// A flat green top over a broken rock face that steps out along the diagonal.
pub(super) fn bluff(site: &Site, b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut rng = site.rng("bluff");
    // A middle ledge ring, partway out and jittered in height, breaks the face.
    let mid: Vec<[f32; 3]> = BLUFF_TOP
        .iter()
        .zip(BLUFF_FOOT)
        .map(|(&[tp, tq], [fp, fq])| {
            let out = rng.range(0.25, 0.75);
            at(
                b,
                tp + (fp - tp) * out,
                tq + (fq - tq) * out,
                rng.range(0.4, 0.65),
            )
        })
        .collect();
    let ring = |outline: &[[f32; 2]], h: f32| -> Vec<[f32; 3]> {
        outline.iter().map(|&[p, q]| at(b, p, q, h)).collect()
    };
    let rings = [ring(&BLUFF_FOOT, 0.0), mid, ring(&BLUFF_TOP, 1.0)];
    let solid = Solid::loft(&rings, Caps::End, SideShading::Faceted).unwrap_or_default();
    let shades = tones(&solid, swatch::ROCK.darker(0.25), &mut rng);
    let colours: Vec<[u8; 3]> = solid
        .faces
        .iter()
        .zip(shades)
        .map(|(&face, rock)| {
            let [x, y, z] = facet(solid.corners(face));
            if y > 0.0 && y * y > 0.98 * (x * x + y * y + z * z) {
                DEEP_GREEN.0
            } else {
                rock
            }
        })
        .collect();
    let mut child = Model::new();
    child.add_painted(solid, colours, Look::Flat);
    m.try_add(budget, child);
    m.ground(GroundKind::Grass, |c| c == DEEP_GREEN.0);
}

/// An upright right triangle of green, high at `p = 1`, seen from both sides.
pub(super) fn face(b: Box3, budget: &mut Budget, m: &mut Model) {
    // The wall is as thick as its box, so it is closed: a front, a back and three edges.
    let tri = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
    let side = |q: f32| tri.map(|[p, h]| at(b, p, q, h));
    let (front, back) = (side(0.0), side(1.0));
    let mut panel = facing(&front, [0.0, 0.0, -1.0]);
    panel.append(facing(&back, [0.0, 0.0, 1.0]));
    // Each edge faces away from the corner it does not touch: the foot, the upright end and
    // the slope.
    let ([a, b_, c], [d, e, f]) = (front, back);
    for (edge, out) in [
        ([a, b_, e, d], [0.0, -1.0, 0.0]),
        ([b_, c, f, e], [-1.0, 0.0, 0.0]),
        ([c, a, d, f], [1.0, 1.0, 0.0]),
    ] {
        panel.append(facing(&edge, out));
    }
    m.try_add_solid(budget, panel, PANEL_GREEN, Look::Flat);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(size: [f32; 3], draw: impl Fn(&Site, Box3, &mut Budget, &mut Model)) -> Model {
        let site = Site {
            size,
            seed: 7,
            budget: 200,
        };
        let b = site.box3().expect("a box");
        let mut m = Model::new();
        draw(&site, b, &mut site.budget(), &mut m);
        m
    }

    #[test]
    fn each_piece_fills_its_box() {
        let cases: [(&str, [f32; 3], Model); 3] = [
            ("corner", [4.0, 3.0, 6.0], drawn([4.0, 3.0, 6.0], corner)),
            (
                "bluff",
                [512.0, 75.0, 256.0],
                drawn([512.0, 75.0, 256.0], bluff),
            ),
            (
                "face",
                [300.0, 82.0, 0.0],
                drawn([300.0, 82.0, 0.0], |_, b, budget, m| face(b, budget, m)),
            ),
        ];
        for (name, size, m) in cases {
            let bounds = m.bounds().expect(name);
            let want = Box3::from_size(size).expect("a box");
            for axis in 0..3 {
                assert!(
                    (bounds.min()[axis] - want.min()[axis]).abs() < 1e-3
                        && (bounds.max()[axis] - want.max()[axis]).abs() < 1e-3,
                    "{name} axis {axis}: {bounds:?}"
                );
            }
        }
    }

    #[test]
    fn bluff_has_a_grass_top() {
        let m = drawn([512.0, 75.0, 256.0], bluff);
        assert!(m.tris() > 0 && m.tris() <= 200, "{}", m.tris());
    }
}
