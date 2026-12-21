//! The vessel recipe (#2525 sample rows): a speedboat, a gunboat and a junk, each built bow
//! `+z` from hull sections in its local box and yawed to the row's `front`.
//!
//! Later kinds (`rowboat`, `sailboat`, ...) join here as new [`Kind`] variants with their own
//! build function; each numbered piece is one budget spend in hull-first, details-last order,
//! so a small budget drops trailing pieces and keeps a recognisable boat.

use serde::Deserialize;

use crate::parts::bands;
use crate::parts::body::{self, Section};
use crate::parts::paint::Paint;
use crate::parts::railing::{self, Railing};
use crate::parts::tiers;
use crate::prelude::*;
use crate::solid::{facing, rod, taper_box, taper_sides};

/// The palette index of a white lamp, as the other recipes use.
const LAMP_INDEX: u8 = 218;

/// The vessel recipe.
#[derive(Clone, Copy, Debug)]
pub struct Vessel;

/// Which vessel a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A small planing boat with a raked windscreen and a cabin top.
    Speedboat,
    /// A grey-green gunboat with a stepped bridge, funnels, turrets and a mast.
    Gunboat,
    /// A dark junk with raised ends, a stern castle and (with [`Feature::Sails`]) battened sails.
    Junk,
}

/// An optional fitting a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Deck-edge railings.
    Rails,
    /// Battened lug sails on the junk's masts.
    Sails,
}

/// What a vessel row says: the kind, the hull paint, an optional trim paint, the side the bow
/// faces (`+z`/the long axis when absent) and any features.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which vessel it is.
    pub kind: Kind,
    /// The hull paint.
    pub paint: Paint,
    /// The second colour, as the kind says; the hull paint when absent.
    pub trim: Option<Paint>,
    /// The side the bow faces; the longer horizontal side when absent.
    #[serde(default)]
    pub front: Option<Side>,
    /// The fittings the row names; empty when absent.
    #[serde(default)]
    pub features: Vec<Feature>,
}

impl Recipe for Vessel {
    const NAME: &'static str = "vessel";
    const FLOOR: u32 = 60;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let (local, frame) = body::heading(site.size, p.front);
        let Ok(b) = Box3::from_size(local) else {
            return;
        };
        let mut budget = site.budget();
        let mut built = Model::new();
        match p.kind {
            Kind::Speedboat => speedboat(p, b, &mut budget, &mut built),
            Kind::Gunboat => gunboat(p, b, &mut budget, &mut built),
            Kind::Junk => junk(p, b, &mut budget, &mut built),
        }
        m.place(&built, frame);
    }
}

/// One hull section: `(at, y0, belt, y1, bottom, shoulder, top)` as shares of the local box.
const fn sec(
    at: f32,
    y0: f32,
    belt: f32,
    y1: f32,
    bottom: f32,
    shoulder: f32,
    top: f32,
) -> Section {
    Section {
        at,
        y0,
        belt,
        y1,
        bottom,
        shoulder,
        top,
    }
}

/// The point of `b` at shares `(x, y, z)`.
fn at(b: Box3, x: f32, y: f32, z: f32) -> [f32; 3] {
    b.point_at([x, y, z])
}

/// The sub-box of `b` between share ranges, or `None` when inverted.
fn share_box(b: Box3, x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32) -> Option<Box3> {
    Box3::from_min_max(at(b, x0, y0, z0), at(b, x1, y1, z1)).ok()
}

/// One solid in `colour` as a model.
fn single(solid: Solid, colour: Colour) -> Model {
    let mut model = Model::new();
    model.add(solid, colour, Look::Flat);
    model
}

/// A plain box in the share sub-box of `b`.
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "the six share bounds are the caller's contract"
)]
fn box_piece(
    b: Box3,
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
    z0: f32,
    z1: f32,
    colour: Colour,
) -> Model {
    share_box(b, x0, x1, y0, y1, z0, z1).map_or_else(Model::new, |s| single(Solid::box_(s), colour))
}

/// A tapered box in the share sub-box of `b`, its top pulled in by `insets` (`-x`, `+x`, `-z`, `+z`).
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "the six share bounds are the caller's contract"
)]
fn taper_piece(
    b: Box3,
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
    z0: f32,
    z1: f32,
    insets: [f32; 4],
    colour: Colour,
) -> Model {
    share_box(b, x0, x1, y0, y1, z0, z1).map_or_else(Model::new, |s| {
        single(taper_box(insets, true).fit_box(s), colour)
    })
}

/// `solid` with a reversed-winding copy appended, so it shows from both sides.
#[must_use]
fn both_windings(solid: Solid) -> Solid {
    let mut reversed = solid.clone();
    for face in &mut reversed.faces {
        face.v.swap(1, 2);
    }
    let mut out = solid;
    out.append(reversed);
    out
}

/// Rods joining each pair in `ends`, of `radius`, in `colour`.
#[must_use]
fn rods_piece(ends: &[([f32; 3], [f32; 3])], radius: f32, colour: Colour) -> Model {
    let mut model = Model::new();
    for &(a, b) in ends {
        let solid = rod(a, b, radius, 6);
        if solid.tris() > 0 {
            model.add(solid, colour, Look::Flat);
        }
    }
    model
}

/// `p.trim`'s colour, or `fallback` when the row gives no trim.
fn trim_colour(p: &Params, fallback: Colour) -> Colour {
    p.trim.map_or(fallback, Paint::colour)
}

/// Whether the row names `feature`.
fn has(p: &Params, feature: Feature) -> bool {
    p.features.contains(&feature)
}

/// A speedboat: a two-band hull, a deck, a raked windscreen, a cabin top, seats, and bow rails
/// with lamps.
fn speedboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let lower_colour = trim_colour(p, paint.darker(0.3));
    let lower = [
        sec(0.0, 0.0, 0.14, 0.20, 0.50, 0.92, 0.94),
        sec(0.55, 0.0, 0.14, 0.20, 0.44, 1.0, 1.0),
        sec(0.85, 0.04, 0.18, 0.24, 0.12, 0.70, 0.72),
        sec(1.0, 0.14, 0.22, 0.26, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &lower, lower_colour));
    let upper = [
        sec(0.0, 0.20, 0.30, 0.40, 0.50, 0.92, 0.94),
        sec(0.55, 0.20, 0.30, 0.40, 0.44, 1.0, 1.0),
        sec(0.85, 0.20, 0.30, 0.40, 0.12, 0.70, 0.72),
        sec(1.0, 0.40, 0.40, 0.40, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &upper, paint));
    built.try_add(
        budget,
        box_piece(
            b,
            0.12,
            0.88,
            0.40,
            0.42,
            0.02,
            0.82,
            swatch::WHITE.darker(0.08),
        ),
    );
    // The windscreen is the raked `+z` side of a tapered box, drawn with both windings.
    let screen = match share_box(b, 0.12, 0.88, 0.40, 0.56, 0.52, 0.60) {
        Some(s) => {
            let [_, _, _, front, _, _] = taper_sides([0.0, 0.0, 0.0, 0.5], false);
            single(both_windings(front.fit_box(s)), swatch::GLASS)
        }
        None => Model::new(),
    };
    built.try_add(budget, screen);
    built.try_add(
        budget,
        taper_piece(
            b,
            0.18,
            0.82,
            0.40,
            0.58,
            0.30,
            0.52,
            [0.1, 0.1, 0.0, 0.3],
            trim_colour(p, paint),
        ),
    );
    let mut seats = box_piece(
        b,
        0.20,
        0.44,
        0.42,
        0.50,
        0.18,
        0.30,
        swatch::WHITE.darker(0.2),
    );
    seats.push(box_piece(
        b,
        0.56,
        0.80,
        0.42,
        0.50,
        0.18,
        0.30,
        swatch::WHITE.darker(0.2),
    ));
    built.try_add(budget, seats);
    let bow = [
        at(b, 0.15, 0.42, 0.55),
        at(b, 0.08, 0.42, 0.82),
        at(b, 0.50, 0.42, 0.95),
        at(b, 0.92, 0.42, 0.82),
        at(b, 0.85, 0.42, 0.55),
    ];
    let mut rails = railing::railing(
        Path::new(&bow),
        Railing {
            post_spacing: 0.3 * b.width(),
            rails: 1,
            ..Railing::new(0.12 * b.height())
        },
        swatch::CHROME,
    );
    rails.lamp(at(b, 0.30, 0.46, 0.88), LAMP_INDEX);
    rails.lamp(at(b, 0.70, 0.46, 0.88), LAMP_INDEX);
    built.try_add(budget, rails);
}

/// A gunboat: a full hull, a green deck, a stepped bridge, a funnel, a mast, two turrets, deck
/// rails, portholes and a masthead lamp.
fn gunboat(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let hull = [
        sec(0.0, 0.0, 0.10, 0.16, 0.55, 0.96, 0.96),
        sec(0.70, 0.0, 0.10, 0.16, 0.55, 1.0, 1.0),
        sec(0.92, 0.02, 0.12, 0.18, 0.18, 0.64, 0.70),
        sec(1.0, 0.17, 0.17, 0.17, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    built.try_add(
        budget,
        box_piece(
            b,
            0.06,
            0.94,
            0.16,
            0.17,
            0.03,
            0.78,
            trim_colour(p, paint).darker(0.2),
        ),
    );
    let bridge_colour = swatch::WHITE.darker(0.1);
    let bridge = share_box(b, 0.25, 0.75, 0.17, 0.42, 0.42, 0.66).map_or_else(Model::new, |s| {
        tiers::tiers(s, Side::N, 3, None, bridge_colour)
    });
    built.try_add(budget, bridge);
    built.try_add(
        budget,
        taper_piece(
            b,
            0.38,
            0.62,
            0.17,
            0.46,
            0.30,
            0.40,
            [0.15, 0.15, 0.2, 0.0],
            paint.darker(0.2),
        ),
    );
    let radius = 0.012 * b.width();
    let mast = [
        (at(b, 0.5, 0.42, 0.56), at(b, 0.5, 1.0, 0.56)),
        (at(b, 0.18, 0.84, 0.56), at(b, 0.82, 0.84, 0.56)),
        (at(b, 0.5, 0.84, 0.44), at(b, 0.5, 0.84, 0.68)),
    ];
    built.try_add(budget, rods_piece(&mast, radius, swatch::WHITE));
    let gun_radius = 0.02 * b.width();
    let mut turrets = taper_piece(
        b,
        0.32,
        0.68,
        0.17,
        0.28,
        0.72,
        0.86,
        [0.2, 0.2, 0.2, 0.2],
        paint.lighter(0.1),
    );
    turrets.push(rods_piece(
        &[(at(b, 0.5, 0.24, 0.86), at(b, 0.5, 0.24, 1.0))],
        gun_radius,
        paint.lighter(0.1),
    ));
    turrets.push(taper_piece(
        b,
        0.32,
        0.68,
        0.17,
        0.28,
        0.08,
        0.20,
        [0.2, 0.2, 0.2, 0.2],
        paint.lighter(0.1),
    ));
    turrets.push(rods_piece(
        &[(at(b, 0.5, 0.24, 0.20), at(b, 0.5, 0.24, 0.30))],
        gun_radius,
        paint.lighter(0.1),
    ));
    built.try_add(budget, turrets);
    if has(p, Feature::Rails) {
        let left = [at(b, 0.06, 0.17, 0.05), at(b, 0.06, 0.17, 0.85)];
        let right = [at(b, 0.94, 0.17, 0.05), at(b, 0.94, 0.17, 0.85)];
        let spec = Railing::new(0.12 * b.height());
        let mut rails = railing::railing(Path::new(&left), spec, swatch::WHITE);
        rails.push(railing::railing(Path::new(&right), spec, swatch::WHITE));
        built.try_add(budget, rails);
    }
    built.try_add(budget, portholes(b, bridge_colour));
    let mut lamp = Model::new();
    lamp.lamp(at(b, 0.5, 1.0, 0.56), LAMP_INDEX);
    built.try_add(budget, lamp);
}

/// Portholes in one row on each long side of the gunboat's superstructure block.
#[must_use]
fn portholes(b: Box3, base: Colour) -> Model {
    let y0 = at(b, 0.5, 0.17, 0.5)[1];
    let y1 = at(b, 0.5, 0.42, 0.5)[1];
    let z0 = at(b, 0.5, 0.5, 0.42)[2];
    let z1 = at(b, 0.5, 0.5, 0.66)[2];
    let east = FaceFrame {
        o: [at(b, 0.752, 0.17, 0.66)[0], y0, z1],
        u: [0.0, 0.0, z0 - z1],
        v: [0.0, y1 - y0, 0.0],
    };
    let west = FaceFrame {
        o: [at(b, 0.248, 0.17, 0.42)[0], y0, z0],
        u: [0.0, 0.0, z1 - z0],
        v: [0.0, y1 - y0, 0.0],
    };
    let patches = bands::windows(swatch::BLACK, 1, 5, 0.08);
    let mut model = bands::paint(&east, base, &patches);
    model.push(bands::paint(&west, base, &patches));
    model
}

/// A junk: a hull with raised ends, a stern castle, a bow post, two masts and battened sails, and
/// a rudder.
fn junk(p: &Params, b: Box3, budget: &mut Budget, built: &mut Model) {
    let paint = p.paint.colour();
    let trim = trim_colour(p, paint);
    let hull = [
        sec(0.0, 0.02, 0.10, 0.16, 0.40, 0.90, 0.90),
        sec(0.18, 0.0, 0.07, 0.10, 0.55, 1.0, 1.0),
        sec(0.80, 0.0, 0.07, 0.10, 0.55, 1.0, 1.0),
        sec(1.0, 0.05, 0.12, 0.14, 0.0, 0.0, 0.0),
    ];
    built.try_add(budget, body::body(b, &hull, paint));
    built.try_add(
        budget,
        taper_piece(
            b,
            0.1,
            0.9,
            0.10,
            0.22,
            0.0,
            0.20,
            [0.1, 0.1, 0.3, 0.0],
            trim,
        ),
    );
    built.try_add(
        budget,
        taper_piece(
            b,
            0.3,
            0.7,
            0.10,
            0.18,
            0.88,
            1.0,
            [0.3, 0.3, 0.0, 0.0],
            trim,
        ),
    );
    let radius = 0.015 * b.width();
    let masts = [
        (at(b, 0.5, 0.10, 0.35), at(b, 0.5, 0.95, 0.35)),
        (at(b, 0.5, 0.10, 0.68), at(b, 0.5, 0.80, 0.68)),
    ];
    built.try_add(budget, rods_piece(&masts, radius, swatch::DARK_WOOD));
    if has(p, Feature::Sails) {
        let sail_colour = swatch::BLUE.lighter(0.45);
        let mut sails = sail(b, 0.12, 0.42, 0.20, 0.38, 0.25, 0.92, sail_colour);
        sails.push(sail(b, 0.52, 0.80, 0.60, 0.76, 0.22, 0.76, sail_colour));
        built.try_add(budget, sails);
        let mut strips = battens(b, 0.12, 0.42, 0.20, 0.38, 0.25, 0.92);
        strips.push(battens(b, 0.52, 0.80, 0.60, 0.76, 0.22, 0.76));
        built.try_add(budget, strips);
    }
    built.try_add(
        budget,
        taper_piece(
            b,
            0.4,
            0.6,
            0.0,
            0.14,
            0.0,
            0.06,
            [0.2, 0.2, 0.0, 0.3],
            swatch::DARK_WOOD,
        ),
    );
}

/// One battened lug sail as a trapezoid in the `x = .5` plane, drawn with both windings.
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "the sail corners are the caller's contract"
)]
fn sail(
    b: Box3,
    z_aft_bottom: f32,
    z_fore_bottom: f32,
    z_aft_top: f32,
    z_fore_top: f32,
    y_bottom: f32,
    y_top: f32,
    colour: Colour,
) -> Model {
    let quad = [
        at(b, 0.5, y_bottom, z_aft_bottom),
        at(b, 0.5, y_bottom, z_fore_bottom),
        at(b, 0.5, y_top, z_fore_top),
        at(b, 0.5, y_top, z_aft_top),
    ];
    let mut solid = facing(&quad, [1.0, 0.0, 0.0]);
    solid.append(facing(&quad, [-1.0, 0.0, 0.0]));
    single(solid, colour)
}

/// Five thin horizontal batten strips across one sail.
#[must_use]
fn battens(
    b: Box3,
    z_aft_bottom: f32,
    z_fore_bottom: f32,
    z_aft_top: f32,
    z_fore_top: f32,
    y_bottom: f32,
    y_top: f32,
) -> Model {
    let mut model = Model::new();
    for k in 0u8..5 {
        let t = f32::from(k + 1) / 6.0;
        let y = y_bottom + t * (y_top - y_bottom);
        let za = z_aft_bottom + t * (z_aft_top - z_aft_bottom);
        let zf = z_fore_bottom + t * (z_fore_top - z_fore_bottom);
        model.push(box_piece(
            b,
            0.485,
            0.515,
            y - 0.008,
            y + 0.008,
            za,
            zf,
            swatch::DARK_WOOD,
        ));
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::{dot, facet};
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    /// The rows [`check_recipe`] and the focused tests build.
    fn cases() -> [(&'static str, Params, Colour); 3] {
        [
            (
                "speedboat",
                Params {
                    kind: Kind::Speedboat,
                    paint: Paint::White,
                    trim: Some(Paint::Red),
                    front: None,
                    features: Vec::new(),
                },
                Paint::White.colour(),
            ),
            (
                "gunboat",
                Params {
                    kind: Kind::Gunboat,
                    paint: Paint::NavyGrey,
                    trim: Some(Paint::Green),
                    front: None,
                    features: vec![Feature::Rails],
                },
                Paint::NavyGrey.colour(),
            ),
            (
                "junk",
                Params {
                    kind: Kind::Junk,
                    paint: Paint::Black,
                    trim: Some(Paint::Tan),
                    front: None,
                    features: vec![Feature::Sails],
                },
                Paint::Black.colour(),
            ),
        ]
    }

    /// Builds `p` at `size` into a finished mesh.
    fn mesh_for(p: &Params, size: [f32; 3]) -> OpenModelMesh {
        let site = Site {
            size,
            seed: 0,
            budget: 2500,
        };
        let mut m = Model::new();
        Vessel::build(p, &site, &mut m);
        m.finish_with(size, Vessel::FIT)
    }

    /// Widths across `across` in ten bins along `along`, from the mesh's vertices.
    fn width_profile(mesh: &OpenModelMesh, along: usize, across: usize) -> Vec<f32> {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for (corners, _) in &mesh.triangles {
            for p in corners {
                for a in 0..3 {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
            }
        }
        let span = hi[along] - lo[along];
        let mut mins = [f32::INFINITY; 10];
        let mut maxs = [f32::NEG_INFINITY; 10];
        if span <= 0.0 {
            return vec![0.0; 10];
        }
        for (corners, _) in &mesh.triangles {
            for p in corners {
                let t = ((p[along] - lo[along]) / span * 10.0).clamp(0.0, 9.999);
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "clamped to 0..10 first"
                )]
                let bin = t as usize;
                if let Some(slot) = mins.get_mut(bin) {
                    *slot = slot.min(p[across]);
                }
                if let Some(slot) = maxs.get_mut(bin) {
                    *slot = slot.max(p[across]);
                }
            }
        }
        mins.iter()
            .zip(&maxs)
            .map(|(&a, &b)| if b >= a { b - a } else { 0.0 })
            .collect()
    }

    #[test]
    fn vessel_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case(
                "speedboat",
                r#"{ kind = "speedboat", paint = "white", trim = "red" }"#,
            ),
            recipe_case(
                "gunboat",
                r#"{ kind = "gunboat", paint = "navy_grey", trim = "green", features = ["rails"] }"#,
            ),
            recipe_case(
                "junk",
                r#"{ kind = "junk", paint = "black", trim = "tan", features = ["sails"] }"#,
            ),
        ];
        check_recipe::<Vessel>(
            &cases,
            &[(95, 0), (244, 0), (69, 0), (950, 1), (2000, 1), (2500, 1)],
            CheckOpts {
                fit: Vessel::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn the_bow_faces_plus_z() {
        for (label, params, _) in cases() {
            let mesh = mesh_for(&params, [4.0, 6.0, 16.0]);
            let widths = width_profile(&mesh, 2, 0);
            let stern = widths.first().copied().unwrap_or_default();
            let bow = widths.last().copied().unwrap_or_default();
            let widest = widths
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .map_or(0, |(i, _)| i);
            assert!(
                bow < stern,
                "{label}: bow width {bow} is not narrower than the stern width {stern}: {widths:?}"
            );
            assert!(
                widest < 9,
                "{label}: the widest section is in the bow bin: {widths:?}"
            );
        }
    }

    #[test]
    fn front_e_turns_the_bow_to_plus_x() {
        for (label, mut params, _) in cases() {
            params.front = Some(Side::E);
            let mesh = mesh_for(&params, [16.0, 6.0, 4.0]);
            let widths = width_profile(&mesh, 0, 2);
            let stern = widths.first().copied().unwrap_or_default();
            let bow = widths.last().copied().unwrap_or_default();
            assert!(
                bow < stern,
                "{label}: with front e the +x (bow) end width {bow} is not narrower than the \
                 stern end {stern}: {widths:?}"
            );
        }
    }

    #[test]
    fn the_hull_is_narrower_at_the_keel_than_the_deck() {
        for (label, params, hull_colour) in cases() {
            let mesh = mesh_for(&params, [4.0, 6.0, 16.0]);
            let mut ymin = f32::INFINITY;
            let mut ymax = f32::NEG_INFINITY;
            for (corners, _) in &mesh.triangles {
                for p in corners {
                    ymin = ymin.min(p[1]);
                    ymax = ymax.max(p[1]);
                }
            }
            let tol = 0.02 * (ymax - ymin);
            let mut keel = (f32::INFINITY, f32::NEG_INFINITY);
            let mut hull_top = f32::NEG_INFINITY;
            for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
                let paint = colours.first().copied().unwrap_or_default();
                for p in corners {
                    if p[1] <= ymin + tol {
                        keel.0 = keel.0.min(p[0]);
                        keel.1 = keel.1.max(p[0]);
                    }
                    if paint == hull_colour.0 {
                        hull_top = hull_top.max(p[1]);
                    }
                }
            }
            let mut deck = (f32::INFINITY, f32::NEG_INFINITY);
            for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
                if colours.first().copied().unwrap_or_default() != hull_colour.0 {
                    continue;
                }
                for p in corners {
                    if p[1] >= hull_top - tol {
                        deck.0 = deck.0.min(p[0]);
                        deck.1 = deck.1.max(p[0]);
                    }
                }
            }
            let keel_width = keel.1 - keel.0;
            let deck_width = deck.1 - deck.0;
            assert!(
                keel_width < deck_width,
                "{label}: keel width {keel_width} is not narrower than the hull top width {deck_width}"
            );
        }
    }

    #[test]
    fn sails_show_from_both_sides() {
        let Some((_, params, _)) = cases().into_iter().nth(2) else {
            panic!("the junk case exists");
        };
        let mesh = mesh_for(&params, [4.0, 6.0, 16.0]);
        let sail_colour = swatch::BLUE.lighter(0.45).0;
        let (mut plus, mut minus) = (false, false);
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            if colours.first().copied().unwrap_or_default() != sail_colour {
                continue;
            }
            let n = facet(*corners);
            if n[0] > 0.0 {
                plus = true;
            } else if n[0] < 0.0 {
                minus = true;
            }
        }
        assert!(plus, "a sail triangle faces +x");
        assert!(minus, "a sail triangle faces -x");
    }

    #[test]
    fn no_level_face_is_water_blue() {
        for (label, params, _) in cases() {
            let mesh = mesh_for(&params, [4.0, 6.0, 16.0]);
            for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
                let n = facet(*corners);
                let upward = n[1] > 0.0 && n[1] * n[1] > 0.5 * dot(n, n);
                if !upward {
                    continue;
                }
                let [r, g, b] = colours.first().copied().unwrap_or_default();
                let (r, g, b) = (i32::from(r), i32::from(g), i32::from(b));
                assert!(
                    !(b > r + 30 && b > g),
                    "{label}: level face colour [{r}, {g}, {b}] is water blue"
                );
            }
        }
    }
}
