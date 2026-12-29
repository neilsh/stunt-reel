//! The ground features (#2520): the building stands on part of its box and a low lawn or
//! paving fills the rest.
//!
//! [`apply`] runs last in the design, after the style and the other features: it takes the
//! row's `at` or picks, from its own `ground` stream, where on the box the building stands, moves every mass into that
//! rectangle, lowers them onto a ground slab spanning the whole box and may lay a drive or a
//! pair of bushes on a lawn. A design without `lawn` or `plaza` is left as it was.
//! A row with a `second` building takes [`apply_pair`] instead: two lots on one slab.

use super::{
    ASPHALT, BuildingParams, Frame, MASSES_MAX, Mass, Placement, ROAD, ROCK, grid, pick, snap,
};
use crate::colour::{Colour, swatch};
use crate::parts::roof::Roof;
use crate::rng::Rng;
use crate::space::{Axis, Side};

use super::Bands;

/// The ground slab's height, as a share of the box's.
const SLAB: f32 = 0.05;
/// A drive stands this much proud of the lawn, so the two never share a plane.
const PROUD: f32 = 0.05;
/// A bush's height above the slab, as a share of the box's.
const BUSH: f32 = 0.15;
/// The grid step of a masses design.
const STEP: f32 = 0.05;
/// The side of a second building's lot, as a share of the box's.
const SECOND_SIDE: f32 = 0.25;
/// A second building's height, as a share of its own design's.
const SECOND_HEIGHT: f32 = 0.75;

/// The grounds a row may ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ground {
    /// Grass round the building.
    Lawn,
    /// Paving round the building.
    Plaza,
    /// Half grass, half paving.
    Both,
}

/// Stands the building `b` on part of its box, on a ground of `ground`, drawn from `r`.
///
/// At `at`, when given, the building stands at that place instead of the drawn one;
/// widening a squeezed lot never pulls it off that place. Does nothing when the design
/// has no room for the slab under [`MASSES_MAX`].
pub(super) fn apply(
    b: &mut BuildingParams,
    ground: Ground,
    f: Frame,
    at: Option<Placement>,
    r: &mut Rng,
) {
    if b.masses.len() >= MASSES_MAX {
        return;
    }
    let [mut u0, v0, mut u1, v1] = f.uv(place(f, at, r));
    // The end of `u` the place pins, if any; widening grows away from a pinned end and
    // alternates ends about a centred one, a step at a time as without a place.
    let pin = at.map(|at| {
        let (px, pz) = pins(at);
        match f.front {
            Side::S | Side::N => px,
            Side::E | Side::W => pz,
        }
    });
    let mut hi_next = true;
    while u1 - u0 < 1.0 - 1e-4 && squeezed(&b.masses, f.rect([u0, v0, u1, v1])) {
        let grow_hi = match pin {
            None | Some(Pin::Lo) => u1 + STEP <= 1.0 + 1e-4,
            Some(Pin::Hi) => false,
            Some(Pin::Centre) => hi_next && u1 + STEP <= 1.0 + 1e-4,
        };
        if grow_hi {
            u1 = snap(u1 + STEP, 0.0, 1.0);
        } else if u0 - STEP >= -1e-4 {
            u0 = snap(u0 - STEP, 0.0, 1.0);
        } else if u1 + STEP <= 1.0 + 1e-4 {
            u1 = snap(u1 + STEP, 0.0, 1.0);
        } else {
            break;
        }
        hi_next = !hi_next;
    }
    let lot = f.rect([u0, v0, u1, v1]);
    for m in &mut b.masses {
        fit(m, lot);
    }
    slab_only(b, ground, f, r);
    if ground == Ground::Lawn && b.masses.len() < MASSES_MAX {
        let [u0, v0, u1, _] = f.uv(lot);
        match pick(r, &[0, 1, 2]) {
            // A drive from the building's front to the box's front edge.
            0 if v0 >= 0.2 => {
                let dw = snap((u1 - u0) * r.range(0.2, 0.35), STEP, 0.3);
                let du = snap(
                    u0 + (u1 - u0 - dw) * pick(r, &[0.0, 0.5, 1.0]),
                    0.0,
                    1.0 - dw,
                );
                b.masses.push(raised_mass(
                    f.rect([du, 0.0, du + dw, v0]),
                    pick(r, &[ROAD, ASPHALT]),
                ));
            }
            // Two short bushes on the side away from the building, when that side has room.
            1 => {
                let pw = grid(r, 0.15, 0.25);
                let (left, right) = (u0, 1.0 - u1);
                let pu = if right >= left {
                    snap(u1 + (right - pw) / 2.0, 0.0, 1.0 - pw)
                } else {
                    snap((left - pw) / 2.0, 0.0, 1.0 - pw)
                };
                let pv = grid(r, 0.1, 0.9 - pw);
                if left.max(right) >= pw + 2.0 * STEP && b.masses.len() + 2 <= MASSES_MAX {
                    for v in [pv, snap(pv + pw - STEP, 0.0, 1.0 - STEP)] {
                        b.masses.push(bush(f.rect([pu, v, pu + pw, v + STEP])));
                    }
                }
            }
            _ => {}
        }
    }
}

/// The ground slab alone, under the masses.
pub(super) fn slab_only(b: &mut BuildingParams, ground: Ground, f: Frame, r: &mut Rng) {
    let (top, paving) = (swatch::GRASS, pick(r, &[ROCK, ROAD]));
    let mut slab = ground_mass([0.0, 0.0, 1.0, 1.0], SLAB, top);
    match ground {
        Ground::Lawn => {}
        Ground::Plaza => {
            slab.wall = Some(paving);
            slab.roof_colour = Some(paving);
        }
        Ground::Both => {
            // Paving on the front half, grass behind: the bands change along the depth.
            let across = match f.front {
                Side::S | Side::N => Axis::Z,
                Side::E | Side::W => Axis::X,
            };
            let front_first = matches!(f.front, Side::S | Side::W);
            slab.roof_bands = Some(Bands {
                colours: if front_first {
                    vec![paving, top]
                } else {
                    vec![top, paving]
                },
                n: 2,
                across,
                check: false,
                rows: 0,
            });
        }
    }
    b.masses.insert(0, slab);
}

/// Stands `b` and the smaller `second` on two lots of one ground, at the places `at`.
///
/// Returns `false`, leaving `b` as it was, when the two places are the same or the two
/// buildings and the slab do not fit under [`MASSES_MAX`].
pub(super) fn apply_pair(
    b: &mut BuildingParams,
    second: &BuildingParams,
    ground: Ground,
    f: Frame,
    at: [Placement; 2],
    seed: u32,
) -> bool {
    if at[0] == at[1] || 1 + b.masses.len() + second.masses.len() > MASSES_MAX {
        return false;
    }
    let [one, two] = pair(at, &mut Rng::new(seed, "ground"));
    let mut masses: Vec<Mass> = b
        .masses
        .iter()
        .map(|m| into_lot(with_own_look(m, b), one, 1.0))
        .collect();
    masses.extend(
        second
            .masses
            .iter()
            .map(|m| into_lot(with_own_look(m, second), two, SECOND_HEIGHT)),
    );
    b.masses = masses;
    slab_only(b, ground, f, &mut Rng::new(seed, "paving"));
    true
}

/// `m` with the colours, windows and storeys it takes from `d` set on itself, so it keeps
/// them beside another design's masses.
fn with_own_look(m: &Mass, d: &BuildingParams) -> Mass {
    let wall = m.wall.unwrap_or(d.wall);
    let windows = m.windows.or(d.windows);
    Mass {
        wall: Some(wall),
        roof_colour: m
            .roof_colour
            .or(d.roof_colour)
            .or_else(|| Some(wall.darker(0.3))),
        windows,
        blank: m.blank || windows.is_none(),
        storeys: m.storeys.or(Some(d.storeys)),
        ..m.clone()
    }
}

/// `m` moved into `lot`, at `scale` of its height.
fn into_lot(mut m: Mass, lot: [f32; 4], scale: f32) -> Mass {
    m.y0 *= scale;
    m.h *= scale;
    fit(&mut m, lot);
    m
}

/// The lots of two buildings at `a` and `b`, at least a grid step apart when the two differ.
fn pair([a, b]: [Placement; 2], r: &mut Rng) -> [[f32; 4]; 2] {
    let (pa, pb) = (pins(a), pins(b));
    let mut axis = |p: Pin, q: Pin| {
        let end = |p: Pin| !matches!(p, Pin::Centre);
        let most = if end(p) && !end(q) { 0.35 } else { 0.45 };
        let cap = match (end(p), end(q)) {
            (true, false) => 0.3,
            (false, true) => 0.4,
            _ => 0.45,
        };
        let size = grid(r, 0.3, most).min(cap);
        let span = |pin: Pin, size: f32| {
            let lo = match pin {
                Pin::Lo => 0.0,
                Pin::Hi => 1.0 - size,
                Pin::Centre => (1.0 - size) / 2.0,
            };
            let lo = snap(lo, 0.0, 1.0 - size);
            [lo, lo + size]
        };
        (span(p, size), span(q, SECOND_SIDE))
    };
    let (ax, bx) = axis(pa.0, pb.0);
    let (az, bz) = axis(pa.1, pb.1);
    [[ax[0], az[0], ax[1], az[1]], [bx[0], bz[0], bx[1], bz[1]]]
}

/// Whether fitting into `lot` pushes two masses that stand apart into each other, as
/// [`fit_plan`]'s least width does to a row of houses on a narrow lot.
fn squeezed(masses: &[Mass], lot: [f32; 4]) -> bool {
    let meet = |a: [f32; 4], b: [f32; 4]| {
        a[0].max(b[0]) + 1e-3 < a[2].min(b[2]) && a[1].max(b[1]) + 1e-3 < a[3].min(b[3])
    };
    let fitted: Vec<[f32; 4]> = masses
        .iter()
        .map(|m| {
            let mut m = m.clone();
            fit_plan(&mut m, lot);
            m.rect
        })
        .collect();
    let mut pairs = masses.iter().zip(fitted);
    while let Some((a, fitted_a)) = pairs.next() {
        if pairs
            .clone()
            .any(|(b, fitted_b)| meet(fitted_a, fitted_b) && !meet(a.rect, b.rect))
        {
            return true;
        }
    }
    false
}

/// Which end of an axis a [`Placement`] pins: the low edge, the high edge, or the centre.
#[derive(Clone, Copy)]
enum Pin {
    Lo,
    Hi,
    Centre,
}

/// The pins of `at` along `x` and `z`, by box side.
const fn pins(at: Placement) -> (Pin, Pin) {
    let x = match at {
        Placement::W | Placement::Nw | Placement::Sw => Pin::Lo,
        Placement::E | Placement::Ne | Placement::Se => Pin::Hi,
        Placement::N | Placement::S | Placement::Middle => Pin::Centre,
    };
    let z = match at {
        Placement::S | Placement::Se | Placement::Sw => Pin::Lo,
        Placement::N | Placement::Ne | Placement::Nw => Pin::Hi,
        Placement::E | Placement::W | Placement::Middle => Pin::Centre,
    };
    (x, z)
}

/// The plan rectangle the building stands in: a share of each side, at a corner, an edge or
/// the middle, set back from the front more often than not.
///
/// At `at`, when given, the same rectangle stands at that place instead: the size and the
/// draws are the seeded ones either way, only the position moves, onto the grid.
fn place(f: Frame, at: Option<Placement>, r: &mut Rng) -> [f32; 4] {
    let su = grid(r, 0.3, 0.6);
    let sv = grid(r, 0.3, 0.6);
    let u0 = snap((1.0 - su) * pick(r, &[0.0, 0.5, 1.0]), 0.0, 1.0 - su);
    let v0 = snap((1.0 - sv) * pick(r, &[0.5, 1.0, 1.0]), 0.0, 1.0 - sv);
    let rect = f.rect([u0, v0, u0 + su, v0 + sv]);
    let Some(at) = at else {
        return rect;
    };
    let (px, pz) = pins(at);
    let (sx, sz) = (rect[2] - rect[0], rect[3] - rect[1]);
    let start = |pin: Pin, size: f32| match pin {
        Pin::Lo => 0.0,
        Pin::Hi => 1.0 - size,
        Pin::Centre => (1.0 - size) / 2.0,
    };
    let nx0 = snap(start(px, sx), 0.0, 1.0 - sx);
    let nz0 = snap(start(pz, sz), 0.0, 1.0 - sz);
    [nx0, nz0, nx0 + sx, nz0 + sz]
}

/// Moves `m` into `lot` and onto the slab, keeping every edge on the grid; a side at least two
/// steps long keeps two, so a roof never shrinks to a single step (a hip there is degenerate).
fn fit(m: &mut Mass, lot: [f32; 4]) {
    fit_plan(m, lot);
    let keep = 1.0 - SLAB;
    m.y0 = snap(SLAB + m.y0 * keep, SLAB, 1.0 - STEP);
    m.h = snap(m.h * keep, STEP, 1.0 - m.y0);
}

/// Moves `m`'s plan into `lot` as [`fit`] does, leaving its heights alone.
pub(super) fn fit_plan(m: &mut Mass, [x0, z0, x1, z1]: [f32; 4]) {
    let span = |a: f32, b: f32, lo: f32, hi: f32| {
        let least = if b - a >= 2.0 * STEP - 1e-4 {
            2.0 * STEP
        } else {
            STEP
        };
        let mut s0 = snap(lo + a * (hi - lo), lo, hi - least);
        let mut s1 = snap(lo + b * (hi - lo), lo + least, hi);
        if s1 < s0 + least - 1e-4 {
            s1 = snap(s0 + least, lo + least, hi);
            s0 = snap(s1 - least, lo, hi - least);
        }
        (s0, s1)
    };
    let [a0, b0, a1, b1] = m.rect;
    let (nx0, nx1) = span(a0, a1, x0, x1);
    let (nz0, nz1) = span(b0, b1, z0, z1);
    m.rect = [nx0, nz0, nx1, nz1];
}

/// A drive over `rect`, lying on the slab so their sides never share a place.
fn raised_mass(rect: [f32; 4], colour: Colour) -> Mass {
    Mass {
        y0: SLAB,
        on_slab: true,
        ..ground_mass(rect, PROUD, colour)
    }
}

/// A short dark bush over `rect`, standing on the slab.
fn bush(rect: [f32; 4]) -> Mass {
    Mass {
        open_ground: false,
        blank: true,
        h: BUSH,
        ..raised_mass(rect, swatch::GREEN.darker(0.3))
    }
}

/// A flat ground mass over `rect`, `h` tall, all in `colour`, with no windows.
fn ground_mass(rect: [f32; 4], h: f32, colour: Colour) -> Mass {
    Mass {
        rect,
        h,
        roof: Roof::Flat,
        wall: Some(colour),
        roof_colour: Some(colour),
        storeys: Some(0),
        open_ground: true,
        ..Mass::default()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        DARK_RED, DESIGN_MASSES, Feature, GREEN, Kind, KindParams, Placement, SAND, Second,
        check_up_to, design, frame,
    };
    use super::{
        ASPHALT, BuildingParams, Frame, Ground, MASSES_MAX, Mass, ROAD, ROCK, STEP, apply,
        apply_pair, ground_mass, pair, place,
    };
    use crate::model::{FitMode, Model};
    use crate::recipe::Site;
    use crate::rng::Rng;
    use crate::space::Side;
    use crate::testing::toml_row;
    use stunt_core::contracts::GroundKind;

    fn site(seed: u32) -> Site {
        Site {
            size: [30.0, 8.0, 24.0],
            seed,
            budget: 2000,
        }
    }

    fn row(kind: Kind, features: Vec<Feature>) -> KindParams {
        row_at(kind, None, features, None)
    }

    fn row_at(
        kind: Kind,
        front: Option<Side>,
        features: Vec<Feature>,
        at: Option<Placement>,
    ) -> KindParams {
        KindParams {
            kind,
            front,
            style: None,
            features,
            at,
            second: None,
        }
    }

    const PLACEMENTS: [Placement; 9] = [
        Placement::N,
        Placement::S,
        Placement::E,
        Placement::W,
        Placement::Ne,
        Placement::Nw,
        Placement::Se,
        Placement::Sw,
        Placement::Middle,
    ];

    /// Whether `rect` stands against the sides `at` names, centred on the other axis.
    ///
    /// A centre may be one grid step off: it is snapped to the grid, and widening a squeezed
    /// lot may shift it a further step.
    fn assert_placed(rect: [f32; 4], at: Placement) {
        let [x0, z0, x1, z1] = rect;
        let edge = |v: f32, want: f32| (v - want).abs() < 1e-3;
        let centred = |a: f32, b: f32| (f32::midpoint(a, b) - 0.5).abs() < 0.055;
        match at {
            Placement::N => {
                assert!(edge(z1, 1.0) && centred(x0, x1), "{at:?} {rect:?}");
            }
            Placement::S => {
                assert!(edge(z0, 0.0) && centred(x0, x1), "{at:?} {rect:?}");
            }
            Placement::E => {
                assert!(edge(x1, 1.0) && centred(z0, z1), "{at:?} {rect:?}");
            }
            Placement::W => {
                assert!(edge(x0, 0.0) && centred(z0, z1), "{at:?} {rect:?}");
            }
            Placement::Ne => {
                assert!(edge(x1, 1.0) && edge(z1, 1.0), "{at:?} {rect:?}");
            }
            Placement::Nw => {
                assert!(edge(x0, 0.0) && edge(z1, 1.0), "{at:?} {rect:?}");
            }
            Placement::Se => {
                assert!(edge(x1, 1.0) && edge(z0, 0.0), "{at:?} {rect:?}");
            }
            Placement::Sw => {
                assert!(edge(x0, 0.0) && edge(z0, 0.0), "{at:?} {rect:?}");
            }
            Placement::Middle => {
                assert!(centred(x0, x1) && centred(z0, z1), "{at:?} {rect:?}");
            }
        }
    }

    /// The rectangle the bodies (all but the ground slab) stand in.
    fn bodies_rect(d: &BuildingParams) -> [f32; 4] {
        d.masses
            .iter()
            .skip(1)
            .filter(|m| !m.on_slab)
            .fold([1.0, 1.0, 0.0, 0.0], |r, m| {
                [
                    r[0].min(m.rect[0]),
                    r[1].min(m.rect[1]),
                    r[2].max(m.rect[2]),
                    r[3].max(m.rect[3]),
                ]
            })
    }

    #[test]
    fn a_lawn_spans_the_box_and_the_building_stands_on_it() {
        for kind in [Kind::House, Kind::LowBlock, Kind::Cottages, Kind::Barn] {
            for seed in 0..40 {
                let d = design(&row(kind, vec![Feature::Lawn]), &site(seed));
                check_up_to(&d, DESIGN_MASSES).unwrap();
                let slab = &d.masses[0];
                assert_eq!(slab.rect, [0.0, 0.0, 1.0, 1.0], "{kind:?} seed {seed}");
                assert_eq!((slab.y0, slab.h), (0.0, 0.05));
                for m in &d.masses[1..] {
                    assert!(
                        m.on_slab || m.y0 >= 0.05 - 1e-4,
                        "{kind:?} seed {seed}: a body below the lawn {m:?}"
                    );
                }
                let bodies: Vec<_> = d.masses[1..].iter().filter(|m| !m.on_slab).collect();
                let area: f32 = bodies
                    .iter()
                    .map(|m| (m.rect[2] - m.rect[0]) * (m.rect[3] - m.rect[1]))
                    .sum();
                assert!(
                    area < 0.7,
                    "{kind:?} seed {seed}: the building fills the lot"
                );
            }
        }
    }

    #[test]
    fn a_narrow_lawn_never_pushes_cottages_into_each_other() {
        for seed in (0..400).chain([0x0685, 0x0686]) {
            let params = design(&row(Kind::Cottages, vec![Feature::Lawn]), &site(seed));
            let houses: Vec<[f32; 4]> = params
                .masses
                .iter()
                .skip(1)
                .filter(|m| !m.on_slab)
                .map(|m| m.rect)
                .collect();
            for (i, a) in houses.iter().enumerate() {
                for b in houses.iter().skip(i + 1) {
                    let w = a[2].min(b[2]) - a[0].max(b[0]);
                    let d = a[3].min(b[3]) - a[1].max(b[1]);
                    assert!(w < 1e-3 || d < 1e-3, "seed {seed}: {a:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn lawn_and_plaza_give_two_ground_colours() {
        for seed in 0..20 {
            let d = design(
                &row(Kind::House, vec![Feature::Lawn, Feature::Plaza]),
                &site(seed),
            );
            let bands = d.masses[0]
                .roof_bands
                .as_ref()
                .expect("half lawn, half paving");
            assert_eq!(bands.n, 2);
            assert_ne!(bands.colours[0], bands.colours[1]);
        }
    }

    /// A design of `n` one-step masses in a row along x, filling the box.
    fn masses(n: usize) -> BuildingParams {
        let w = 1.0 / n as f32;
        let ms = (0..n)
            .map(|k| Mass {
                rect: [k as f32 * w, 0.0, (k + 1) as f32 * w, 1.0],
                h: 1.0,
                ..Mass::default()
            })
            .collect();
        BuildingParams::authored(ROCK, Side::S, ms)
    }

    #[test]
    fn a_roof_is_unmarked_and_the_lot_is_marked_by_its_colour() {
        for (colour, want) in [
            (ROAD, GroundKind::Tarmac),
            (ASPHALT, GroundKind::Tarmac),
            (ROCK, GroundKind::Tarmac),
            (DARK_RED, GroundKind::Tarmac),
            (GREEN, GroundKind::Grass),
            (SAND, GroundKind::Sand),
        ] {
            let house = Mass {
                rect: [0.2, 0.2, 0.6, 0.6],
                y0: 0.05,
                h: 0.5,
                roof_colour: Some(colour),
                ..Mass::default()
            };
            let lot = ground_mass([0.0, 0.0, 1.0, 1.0], 0.05, colour);
            let p = BuildingParams::authored(ROCK, Side::S, vec![lot, house]);
            let site = site(1);
            let mut m = Model::new();
            crate::recipes::building::masses::build(&p, &site, &mut m);
            let mesh = m.finish_with(site.size, FitMode::Stretch);
            let slots: Vec<GroundKind> = mesh.materials.slots().map(|s| s.ground).collect();
            let (mut lot_tops, mut roofs) = (0, 0);
            for (i, (tri, _)) in mesh.triangles.iter().enumerate() {
                let height = tri[0][1];
                let level = tri.iter().all(|v| (v[1] - height).abs() < 1e-3);
                if !level || mesh.corner_colours[i][0] != colour.0 {
                    continue;
                }
                let kind = slots[usize::from(mesh.material_slot(i))];
                if height < 1.0 {
                    assert_eq!(kind, want, "the lot at {height}");
                    lot_tops += 1;
                } else {
                    assert_eq!(kind, GroundKind::ByColour, "the roof at {height}");
                    roofs += 1;
                }
            }
            assert!(lot_tops > 0 && roofs > 0, "{lot_tops} lot, {roofs} roof");
        }
    }

    #[test]
    fn at_places_the_bodies_against_the_named_sides_for_every_front() {
        // Seeds 0x0685 and 0x0686 squeeze a cottages lot, so widening runs here too.
        for front in [Side::S, Side::N, Side::E, Side::W] {
            for at in PLACEMENTS {
                for seed in (0..20).chain([0x0685, 0x0686]) {
                    let got = design(
                        &row_at(Kind::Cottages, Some(front), vec![Feature::Lawn], Some(at)),
                        &site(seed),
                    );
                    assert_placed(bodies_rect(&got), at);
                }
            }
        }
    }

    #[test]
    fn at_moves_the_seeded_rectangle_without_resizing_it() {
        for front in [Side::S, Side::N, Side::E, Side::W] {
            for at in PLACEMENTS {
                for seed in [1u32, 7, 42, 0x0685] {
                    let f = Frame { front };
                    let got = place(f, Some(at), &mut Rng::new(seed, "ground"));
                    let want = place(f, None, &mut Rng::new(seed, "ground"));
                    assert!(
                        ((got[2] - got[0]) - (want[2] - want[0])).abs() < 1e-4
                            && ((got[3] - got[1]) - (want[3] - want[1])).abs() < 1e-4,
                        "{front:?} {at:?} seed {seed}: size {got:?} beside {want:?}"
                    );
                    for v in got {
                        assert!(
                            ((v * 20.0).round() - v * 20.0).abs() < 1e-3,
                            "{front:?} {at:?} seed {seed}: {got:?} off the grid"
                        );
                    }
                    assert_placed(got, at);
                }
            }
        }
    }

    #[test]
    fn an_absent_at_keeps_the_seeded_place() {
        // The places `place` picked before `at` existed, for the same seeds.
        let cases: [(Side, u32, [f32; 4]); 12] = [
            (Side::S, 1, [0.3, 0.55, 0.7, 1.0]),
            (Side::S, 7, [0.0, 0.3, 0.5, 0.7]),
            (Side::S, 42, [0.3, 0.3, 0.65, 0.7]),
            (Side::N, 1, [0.3, 0.0, 0.7, 0.45]),
            (Side::N, 7, [0.0, 0.3, 0.5, 0.7]),
            (Side::N, 42, [0.3, 0.3, 0.65, 0.7]),
            (Side::E, 1, [0.0, 0.3, 0.45, 0.7]),
            (Side::E, 7, [0.3, 0.0, 0.7, 0.5]),
            (Side::E, 42, [0.3, 0.3, 0.7, 0.65]),
            (Side::W, 1, [0.55, 0.3, 1.0, 0.7]),
            (Side::W, 7, [0.3, 0.0, 0.7, 0.5]),
            (Side::W, 42, [0.3, 0.3, 0.7, 0.65]),
        ];
        for (front, seed, want) in cases {
            let got = place(Frame { front }, None, &mut Rng::new(seed, "ground"));
            for (a, b) in got.iter().zip(want) {
                assert!((a - b).abs() < 1e-4, "{front:?} seed {seed}: {got:?}");
            }
        }
    }

    #[test]
    fn at_without_lawn_or_plaza_does_nothing() {
        // `at` only moves the building within its ground; with neither feature there is
        // no ground, so the design is the one without `at`.
        for front in [Side::S, Side::N, Side::E, Side::W] {
            for at in PLACEMENTS {
                let got = design(
                    &row_at(Kind::House, Some(front), Vec::new(), Some(at)),
                    &site(3),
                );
                let plain = design(
                    &row_at(Kind::House, Some(front), Vec::new(), None),
                    &site(3),
                );
                assert_eq!(got, plain, "{front:?} {at:?}");
            }
        }
    }

    #[test]
    fn at_reads_from_the_row() {
        for (text, want) in [
            ("n", Placement::N),
            ("s", Placement::S),
            ("e", Placement::E),
            ("w", Placement::W),
            ("ne", Placement::Ne),
            ("nw", Placement::Nw),
            ("se", Placement::Se),
            ("sw", Placement::Sw),
            ("middle", Placement::Middle),
        ] {
            let row: KindParams = toml_row(&format!(r#"{{ kind = "house", at = "{text}" }}"#))
                .try_into()
                .unwrap();
            assert_eq!(row.at, Some(want), "{text}");
        }
        let row: KindParams = toml_row(r#"{ kind = "house" }"#).try_into().unwrap();
        assert_eq!(row.at, None);
    }

    #[test]
    fn a_full_design_skips_the_ground() {
        let frame = Frame { front: Side::S };
        let mut full = masses(DESIGN_MASSES);
        let before = full.clone();
        apply(
            &mut full,
            Ground::Lawn,
            frame,
            None,
            &mut Rng::new(1, "ground"),
        );
        assert_eq!(full, before);
        let mut room = masses(DESIGN_MASSES - 2);
        apply(
            &mut room,
            Ground::Lawn,
            frame,
            None,
            &mut Rng::new(1, "ground"),
        );
        assert!((DESIGN_MASSES - 1..=DESIGN_MASSES).contains(&room.masses.len()));
        assert_eq!(room.masses[0].rect, [0.0, 0.0, 1.0, 1.0]);
    }

    fn lots(kind: Kind, at: Placement, second: (Kind, Placement), front: Side) -> KindParams {
        KindParams {
            second: Some(Second {
                kind: second.0,
                style: None,
                at: second.1,
            }),
            ..row_at(kind, Some(front), vec![Feature::Lawn], Some(at))
        }
    }

    #[test]
    fn two_lots_never_meet_and_stay_in_the_box() {
        for a in PLACEMENTS {
            for b in PLACEMENTS.into_iter().filter(|&b| b != a) {
                for seed in 0..200 {
                    let [p, q] = pair([a, b], &mut Rng::new(seed, "ground"));
                    let apart = (0..2)
                        .any(|k| p[k + 2] + STEP <= q[k] + 1e-4 || q[k + 2] + STEP <= p[k] + 1e-4);
                    assert!(apart, "{a:?} {b:?} {seed}: {p:?} {q:?}");
                    for v in p.into_iter().chain(q) {
                        assert!((-1e-4..=1.0 + 1e-4).contains(&v), "{v}");
                        assert!(((v / STEP).round() * STEP - v).abs() < 1e-3, "{v}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_two_building_row_draws_a_slab_and_each_body_in_its_own_lot() {
        let inside = |m: &Mass, lot: [f32; 4]| {
            (0..2).all(|k| m.rect[k] >= lot[k] - 1e-3 && m.rect[k + 2] <= lot[k + 2] + 1e-3)
        };
        for front in [Side::N, Side::S, Side::E, Side::W] {
            for a in PLACEMENTS {
                for b in PLACEMENTS.into_iter().filter(|&b| b != a) {
                    for seed in 0..8 {
                        let p = lots(Kind::House, a, (Kind::Barn, b), front);
                        let d = design(&p, &site(seed));
                        check_up_to(&d, DESIGN_MASSES).unwrap();
                        let (slab, bodies) = d.masses.split_first().unwrap();
                        assert_eq!(slab.rect, [0.0, 0.0, 1.0, 1.0]);
                        let [one, two] = pair([a, b], &mut Rng::new(seed, "ground"));
                        let own =
                            super::super::design_second(p.second.unwrap(), p.front, &site(seed));
                        let (first, second) = bodies.split_at(bodies.len() - own.masses.len());
                        assert!(!first.is_empty() && !second.is_empty());
                        assert!(
                            first.iter().all(|m| inside(m, one))
                                && second.iter().all(|m| inside(m, two)),
                            "{front:?} {a:?} {b:?} {seed}: {bodies:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_second_building_keeps_its_own_colours_and_windows() {
        for kind in [Kind::Barn, Kind::Hut, Kind::Warehouse] {
            for seed in 0..50 {
                let p = lots(Kind::House, Placement::Sw, (kind, Placement::Ne), Side::S);
                let d = design(&p, &site(seed));
                let own = super::super::design_second(p.second.unwrap(), p.front, &site(seed));
                let second = &d.masses[d.masses.len() - own.masses.len()..];
                for (m, o) in second.iter().zip(&own.masses) {
                    assert_eq!(m.wall, Some(o.wall.unwrap_or(own.wall)), "{kind:?} {seed}");
                    let roof = o.roof_colour.or(own.roof_colour);
                    let roof = roof.unwrap_or_else(|| o.wall.unwrap_or(own.wall).darker(0.3));
                    assert_eq!(m.roof_colour, Some(roof), "{kind:?} {seed}");
                    let windows = o.windows.or(own.windows);
                    assert_eq!(m.windows, windows, "{kind:?} {seed}");
                    assert!(m.blank || windows.is_some(), "{kind:?} {seed}");
                }
            }
        }
    }

    #[test]
    fn two_buildings_that_do_not_fit_leave_the_first_alone() {
        let first = row_at(
            Kind::House,
            Some(Side::S),
            vec![Feature::Lawn],
            Some(Placement::W),
        );
        let mut big = design(&first, &site(0));
        let body = big.masses[1].clone();
        big.masses = vec![body; MASSES_MAX - 1];
        let mut b = design(&row(Kind::House, Vec::new()), &site(0));
        let before = b.clone();
        let f = frame(&first, &site(0));
        let at = [Placement::W, Placement::E];
        assert!(!apply_pair(&mut b, &big, Ground::Lawn, f, at, 0));
        assert_eq!(b.masses, before.masses);
    }

    #[test]
    fn a_second_building_reads_from_a_row() {
        let p: KindParams = toml::from_str(
            r#"kind = "house"
            features = ["lawn"]
            at = "w"
            second = { kind = "barn", at = "se" }"#,
        )
        .unwrap();
        let second = p.second.unwrap();
        assert_eq!((second.kind, second.at), (Kind::Barn, Placement::Se));
        let bad = r#"kind = "house"
            second = { kind = "barn", at = "se", width = 2 }"#;
        toml::from_str::<KindParams>(bad).unwrap_err();
    }

    #[test]
    fn every_committed_two_building_row_draws_both() {
        let pack: toml::Table = toml::from_str(include_str!(
            "../../../../../data/open/packs/stunt-gen/building.toml"
        ))
        .unwrap();
        let mut rows = 0;
        for row in pack["recipe"].as_array().unwrap() {
            let params = row["params"].clone();
            if params.get("second").is_none() {
                continue;
            }
            rows += 1;
            let p: KindParams = params.try_into().unwrap();
            let id = row["id"].as_integer().unwrap();
            let seed = row
                .get("seed")
                .and_then(toml::Value::as_integer)
                .unwrap_or(id);
            let site = site(u32::try_from(seed).unwrap());
            let (at, second) = p.at.zip(p.second).expect("a row with `second` has an `at`");
            assert_ne!(at, second.at, "{id:#06x}");
            let mut bare = p.clone();
            (bare.at, bare.second) = (None, None);
            bare.features
                .retain(|f| !matches!(f, Feature::Lawn | Feature::Plaza));
            let first = design(&bare, &site).masses.len();
            let other = super::super::design_second(second, p.front, &site);
            assert_eq!(
                design(&p, &site).masses.len(),
                1 + first + other.masses.len(),
                "{id:#06x}"
            );
        }
        assert!(rows > 0);
    }
}
