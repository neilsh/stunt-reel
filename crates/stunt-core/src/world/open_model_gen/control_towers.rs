//! Airfield control towers and a watchtower (issue #2488): a square shaft under a flared glass
//! cab whose windows are night-lit (palette 213) and a roof mast with an always-lit beacon, alone
//! or beside the low buildings each layout names. Each is drawn in metres for its usual box, then
//! its bounds are mapped onto the unit box; the layouts are our own, by eye from pictures of the shapes.
//! A control tower's shaft, cab and roof glow at night.

use super::geometry::pyramid_frustum;
use super::{
    GLASS, HANGAR_OLIVE, OpenModelMesh, Paint, ROOF_DARK, ROOF_RED, WALL_GREY, WALL_TAN,
    WALL_WHITE, cuboid,
};
use crate::contracts::shape::EmissiveMaterial;

/// A night-lit window: palette entry 213, grey by day and amber at night
/// ([`crate::world::NIGHT_FACE_ENTRIES`]).
const NIGHT_WINDOW: Paint = Paint {
    base: 213,
    dim: 0,
    bright: 0,
};

/// A beacon's palette entry: the red that stays bright at night (entries from 215 up are never
/// darkened, `research/playone-exe/palette-fade.md` § 3), as an obstruction light.
const BEACON_LAMP: u8 = 215;

/// A side door: the olive of the game's hangar doors.
const HANGAR_DOOR: Paint = HANGAR_OLIVE;

/// How far a night pane stands proud of the glass, in metres.
const PANE: f32 = 0.03;

/// The sRGB night glow of a control tower's shaft, of its flare and cab, and of its roof slab,
/// so lamp light does not leave the tower dark.
const SHAFT_GLOW: [u8; 3] = [104, 96, 82];
const CAB_GLOW: [u8; 3] = [70, 65, 62];
const ROOF_GLOW: [u8; 3] = [58, 54, 52];

/// The generator names this module knows.
#[cfg(test)]
const NAMES: &[&str] = &[
    "tower:control",
    "tower:control:annex",
    "tower:control:terminal",
    "tower:control:complex",
    "tower:watch",
];

/// The mesh for the control tower generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = OpenModelMesh::default();
    match name {
        // A lone tower filling its box.
        "tower:control" => {
            tower(&mut mesh, [2.0, 2.0], 2.4, 4.0, 10.0);
        }
        // A tower at one end of a low two-storey annex (0x0744).
        "tower:control:annex" => {
            tower(&mut mesh, [2.0, 2.0], 2.6, 4.0, 12.0);
            block(&mut mesh, [4.0, 0.0, 0.3], [12.0, 3.4, 3.7]);
        }
        // A tower beside a long low terminal (0x03E3).
        "tower:control:terminal" => {
            terminal(&mut mesh);
            tower(&mut mesh, [11.2, 2.85], 2.4, 3.6, 8.2);
            tower_trim(&mut mesh, [11.2, 2.85], 2.4, 3.6, 8.2);
        }
        // A tower over the middle of a spread of low wings (0x04C1).
        "tower:control:complex" => {
            for [min, max] in [
                [[0.0, 0.0, 0.0], [40.0, 3.6, 14.0]],
                [[0.0, 0.0, 14.0], [26.0, 3.6, 40.0]],
                [[26.0, 0.0, 14.0], [32.0, 3.6, 30.0]],
            ] {
                block(&mut mesh, min, max);
            }
            cuboid(&mut mesh, [14.0, 3.6, 12.0], [30.0, 5.4, 26.0], WALL_WHITE);
            tower(&mut mesh, [22.0, 19.0], 3.2, 5.6, 12.0);
        }
        // A slim tower with an open lookout under a pyramid roof (0x4060).
        "tower:watch" => {
            cuboid(&mut mesh, [0.1, 0.0, 0.1], [1.1, 4.1, 1.1], WALL_TAN);
            cuboid(&mut mesh, [0.0, 4.1, 0.0], [1.2, 4.2, 1.2], WALL_WHITE);
            cuboid(&mut mesh, [0.12, 4.2, 0.12], [1.08, 4.65, 1.08], GLASS);
            panes(&mut mesh, [0.12, 0.12], [1.08, 1.08], 4.25, 4.6);
            pyramid_frustum(&mut mesh, [0.0, 4.65, 0.0], [1.2, 5.4, 1.2], 0.5, ROOF_RED);
            mesh.lamps.push(([0.6, 5.5, 0.6], BEACON_LAMP));
        }
        _ => return None,
    }
    scale(&mut mesh);
    Some(mesh)
}

/// A control tower centred on `(x, z)`: a square shaft `shaft` wide, a cab `cab` wide flaring out
/// above it, a dark roof and a mast with a beacon reaching `height`, all in metres.
fn tower(mesh: &mut OpenModelMesh, [x, z]: [f32; 2], shaft: f32, cab: f32, height: f32) {
    let (s, c) = (0.5 * shaft, 0.5 * cab);
    let [neck, glass, roof, top] = [0.74, 0.8, 0.93, 0.96].map(|k| k * height);
    let first = mesh.triangles.len();
    cuboid(mesh, [x - s, 0.0, z - s], [x + s, neck, z + s], WALL_GREY);
    mark_glow(mesh, first, SHAFT_GLOW);
    // The flare under the cab: a frustum widening from the shaft to the cab.
    let first = mesh.triangles.len();
    pyramid_frustum(
        mesh,
        [x - s, neck, z - s],
        [x + s, glass, z + s],
        -0.5 * (cab - shaft) / shaft,
        ROOF_DARK,
    );
    cuboid(mesh, [x - c, glass, z - c], [x + c, roof, z + c], GLASS);
    mark_glow(mesh, first, CAB_GLOW);
    let band = 0.15 * (roof - glass);
    panes(
        mesh,
        [x - c, z - c],
        [x + c, z + c],
        glass + band,
        roof - band,
    );
    let eave = 0.08 * cab;
    let first = mesh.triangles.len();
    cuboid(
        mesh,
        [x - c - eave, roof, z - c - eave],
        [x + c + eave, top, z + c + eave],
        ROOF_DARK,
    );
    mark_glow(mesh, first, ROOF_GLOW);
    let mast = 0.05 * cab;
    cuboid(
        mesh,
        [x - mast, top, z - mast],
        [x + mast, height, z + mast],
        WALL_GREY,
    );
    mesh.lamps.push(([x, height + 0.1, z], BEACON_LAMP));
}

/// Makes the triangles of `mesh` from `first` on glow `rgb` by night.
fn mark_glow(mesh: &mut OpenModelMesh, first: usize, rgb: [u8; 3]) {
    let glow = EmissiveMaterial::night(rgb);
    for index in first..mesh.triangles.len() {
        // A new table has room for every glow.
        mesh.set_material(index, glow);
    }
}

/// The terminal beside its tower (0x03E3): a hangar-roofed hall with a wide dark door on its
/// apron side (`+z`), a lower office wing at its `-x` end with a row of windows, a tan fascia
/// under the hall's ribbed roof, in metres.
fn terminal(mesh: &mut OpenModelMesh) {
    // The office wing and the hall.
    block(mesh, [0.0, 0.0, 0.4], [3.0, 3.2, 5.3]);
    cuboid(mesh, [3.0, 0.0, 0.0], [9.4, 4.0, 5.7], WALL_WHITE);
    cuboid(mesh, [3.0, 4.0, 0.0], [9.4, 4.3, 5.7], WALL_TAN);
    // The hall's roof: a low ridge along x with ribs across it.
    pyramid_frustum(mesh, [3.0, 4.3, 0.0], [9.4, 4.9, 5.7], 0.0, ROOF_DARK);
    for k in 0..6u8 {
        let x = 3.4 + 1.1 * f32::from(k);
        cuboid(mesh, [x, 4.9, 0.2], [x + 0.15, 5.0, 5.5], WALL_GREY);
    }
    // The wide door and a side door on the hall.
    cuboid(mesh, [4.0, 0.0, 5.7], [8.4, 3.3, 5.7 + PANE], ROOF_DARK);
    cuboid(mesh, [5.6, 0.0, -PANE], [6.8, 2.2, 0.0], HANGAR_DOOR);
    // Night-lit windows high on the hall's landward wall.
    for k in 0..4u8 {
        let x = 3.6 + 1.5 * f32::from(k);
        cuboid(mesh, [x, 2.6, -PANE], [x + 0.9, 3.4, 0.0], NIGHT_WINDOW);
    }
}

/// A tower's small details: a door at its foot on the apron side (`+z`), slit windows up the shaft and
/// a rail round the cab roof, for the tower `tower` draws with the same arguments.
fn tower_trim(mesh: &mut OpenModelMesh, [x, z]: [f32; 2], shaft: f32, cab: f32, height: f32) {
    let s = 0.5 * shaft;
    cuboid(
        mesh,
        [x - 0.4, 0.0, z + s],
        [x + 0.4, 2.0, z + s + PANE],
        ROOF_DARK,
    );
    for k in 1..4u8 {
        let y = 0.18 * height * f32::from(k);
        cuboid(
            mesh,
            [x - 0.25, y, z + s],
            [x + 0.25, y + 0.5, z + s + PANE],
            GLASS,
        );
    }
    let top = 0.96 * height;
    let r = 0.5 * cab;
    for [lo, hi] in [
        [[x - r, top, z - r], [x + r, top + 0.3, z - r + 0.04]],
        [[x - r, top, z + r - 0.04], [x + r, top + 0.3, z + r]],
        [[x - r, top, z - r], [x - r + 0.04, top + 0.3, z + r]],
        [[x + r - 0.04, top, z - r], [x + r, top + 0.3, z + r]],
    ] {
        cuboid(mesh, lo, hi, WALL_GREY);
    }
}

/// Night-lit panes just proud of each side of the glass box `low..high` in plan, from `y0` to
/// `y1`, set in from its corners so the frame shows.
fn panes(mesh: &mut OpenModelMesh, [x0, z0]: [f32; 2], [x1, z1]: [f32; 2], y0: f32, y1: f32) {
    let (ix, iz) = (0.1 * (x1 - x0), 0.1 * (z1 - z0));
    for [min, max] in [
        [[x0 - PANE, y0, z0 + iz], [x0, y1, z1 - iz]],
        [[x1, y0, z0 + iz], [x1 + PANE, y1, z1 - iz]],
        [[x0 + ix, y0, z0 - PANE], [x1 - ix, y1, z0]],
        [[x0 + ix, y0, z1], [x1 - ix, y1, z1 + PANE]],
    ] {
        cuboid(mesh, min, max, NIGHT_WINDOW);
    }
}

/// A low flat-roofed building `min..max` in metres, a band of windows round it and its parapet
/// dark.
fn block(mesh: &mut OpenModelMesh, min: [f32; 3], max: [f32; 3]) {
    cuboid(mesh, min, max, WALL_WHITE);
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    let (w0, w1) = (y0 + 0.45 * (y1 - y0), y0 + 0.75 * (y1 - y0));
    for [lo, hi] in [
        [[x0 - PANE, w0, z0 + 0.5], [x0, w1, z1 - 0.5]],
        [[x1, w0, z0 + 0.5], [x1 + PANE, w1, z1 - 0.5]],
        [[x0 + 0.5, w0, z0 - PANE], [x1 - 0.5, w1, z0]],
        [[x0 + 0.5, w0, z1], [x1 - 0.5, w1, z1 + PANE]],
    ] {
        cuboid(mesh, lo, hi, GLASS);
    }
    cuboid(
        mesh,
        [x0 + 0.3, y1, z0 + 0.3],
        [x1 - 0.3, y1 + 0.05, z1 - 0.3],
        ROOF_DARK,
    );
}

/// Maps `mesh`'s triangles' bounds onto the unit box, its lamps with them: metres to the unit box.
fn scale(mesh: &mut OpenModelMesh) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for p in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
        for ((l, h), v) in lo.iter_mut().zip(hi.iter_mut()).zip(p) {
            *l = l.min(*v);
            *h = h.max(*v);
        }
    }
    let unit = |mut p: [f32; 3]| {
        for ((v, l), h) in p.iter_mut().zip(lo).zip(hi) {
            *v = (*v - l) / (h - l).max(1e-6);
        }
        p
    };
    for (t, _) in &mut mesh.triangles {
        *t = t.map(unit);
    }
    for (at, _) in &mut mesh.lamps {
        *at = unit(*at);
    }
}

#[cfg(test)]
mod tests {
    use super::{BEACON_LAMP, CAB_GLOW, NAMES, ROOF_GLOW, SHAFT_GLOW, mesh};
    use crate::contracts::shape::EmissiveMaterial;
    use crate::world::is_night_face;

    /// Each control tower's shaft, flare, cab and roof slab glow by night, and nothing else does.
    #[test]
    fn a_control_towers_shaft_cab_and_roof_glow_by_night() {
        let glows = [SHAFT_GLOW, CAB_GLOW, ROOF_GLOW].map(EmissiveMaterial::night);
        for name in NAMES {
            let m = mesh(name).unwrap_or_else(|| panic!("{name} has a mesh"));
            let slots: Vec<_> = m.materials.slots().skip(8).copied().collect();
            let lit: Vec<usize> = (0..m.triangles.len())
                .filter(|&i| m.material_slot(i) != 0)
                .collect();
            if *name == "tower:watch" {
                assert_eq!((slots.len(), lit.len()), (0, 0), "{name}");
                continue;
            }
            assert_eq!(slots, glows, "{name}");
            // The solids `tower` draws in order: 12 triangles each, the panes and mast unlit.
            let first = lit[0];
            for (offset, slot) in [(0, 8), (12, 9), (24, 9), (84, 10)] {
                for i in first + offset..first + offset + 12 {
                    assert_eq!(m.material_slot(i), slot, "{name}: triangle {i}");
                }
            }
            assert_eq!(lit.len(), 48, "{name}");
        }
    }

    #[test]
    fn every_tower_has_night_panes_and_a_beacon_in_the_unit_box() {
        for name in NAMES {
            let m = mesh(name).unwrap_or_else(|| panic!("{name} has a mesh"));
            assert!(m.triangles.iter().any(|(_, c)| is_night_face(*c)), "{name}");
            let [(at, index)] = m.lamps.as_slice() else {
                panic!("{name}: one beacon, got {:?}", m.lamps);
            };
            assert_eq!(*index, BEACON_LAMP);
            assert!(at[1] > 0.95, "{name}: the beacon tops the tower, {at:?}");
            for v in m.triangles.iter().flat_map(|(t, _)| t.iter()).flatten() {
                assert!(
                    (-0.01..=1.01).contains(v),
                    "{name}: {v} leaves the unit box"
                );
            }
        }
        assert!(mesh("tower:control:spare").is_none());
    }
}
