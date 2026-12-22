//! Draft shapes for #2838, drawn to agree the look before each kind moves into its own recipe.

use serde::Deserialize;

use crate::parts::bands::{self, Patch};
use crate::parts::body::{self, Section};
use crate::parts::symbol::{self, Symbol};
use crate::parts::wheel::{self, Wheel};
use crate::prelude::*;
use crate::solid::{SideShading, facing, rod, taper_box, tube};
use crate::space::BoxFace;

/// The draft recipe.
#[derive(Clone, Copy, Debug)]
pub struct Draft2838;

/// Which draft shape a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A tracked anti-air vehicle with four slim raised barrels and a round radar dish.
    AaTank,
    /// A tracked gun carrier with two thick barrels and a radar dish at the tail.
    TwinGun,
    /// A mortar on a bipod with ammunition crates.
    Mortar,
    /// A five-axle carrier with one large missile in a split cab.
    MissileCarrier,
    /// A half-cab dump truck.
    Dumper,
    /// A windowed passenger rail coach.
    Coach,
    /// One missile raised on a four-footed launcher.
    StaticLauncher,
    /// A flat-hulled tank with a wedge bow.
    WedgeTank,
    /// A small minesweeper with a side boom.
    Minesweeper,
    /// A street sweeper with gutter brushes and a rear broom.
    StreetSweeper,
    /// An aircraft carrier with an angled landing strip.
    AngledCarrier,
    /// A two-stage missile with an exhaust flame.
    StagedMissile,
    /// A hipped tent with a red cross.
    MedicTent,
    /// A fuel tanker with an orange line and a fire diamond.
    GasTruck,
    /// An open wooden wagon with a tongue.
    HorseWagon,
    /// A flatbed truck stacked with framed crates.
    CrateTruck,
    /// A rounded delivery step van.
    StepVan,
}

/// What a draft row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which shape it is.
    pub kind: Kind,
    /// The side the nose faces; the longer horizontal side when absent.
    #[serde(default)]
    pub front: Option<Side>,
}

const OLIVE: Colour = swatch::OLIVE_DRAB;
const ORANGE: Colour = Colour::rgb(252, 128, 0);

/// The pieces of one shape in the local box, nose `+z`, spent in order.
struct Draft {
    b: Box3,
    detail: Detail,
    budget_tris: u32,
    pieces: Vec<Model>,
}

fn sec(at: f32, y: [f32; 3], half: [f32; 3]) -> Section {
    Section {
        at,
        y0: y[0],
        belt: y[1],
        y1: y[2],
        bottom: half[0],
        shoulder: half[1],
        top: half[2],
    }
}

impl Draft {
    fn sub(&self, x: [f32; 2], y: [f32; 2], z: [f32; 2]) -> Box3 {
        Box3::from_min_max(
            self.b.point_at([x[0], y[0], z[0]]),
            self.b.point_at([x[1], y[1], z[1]]),
        )
        .unwrap_or_else(|_| Box3::unit())
    }

    fn solid(&mut self, solid: Solid, colour: Colour) {
        let mut model = Model::new();
        model.add(solid, colour, Look::Flat);
        self.pieces.push(model);
    }

    fn cuboid(&mut self, x: [f32; 2], y: [f32; 2], z: [f32; 2], colour: Colour) {
        self.solid(Solid::box_(self.sub(x, y, z)), colour);
    }

    fn taper(&mut self, x: [f32; 2], y: [f32; 2], z: [f32; 2], insets: [f32; 4], colour: Colour) {
        self.solid(taper_box(insets, true).fit_box(self.sub(x, y, z)), colour);
    }

    /// A rod between share points, `radius` in metres.
    fn rod(&mut self, a: [f32; 3], b: [f32; 3], radius: f32, sides: usize, colour: Colour) {
        self.solid(
            rod(self.b.point_at(a), self.b.point_at(b), radius, sides),
            colour,
        );
    }

    fn body(&mut self, x: [f32; 2], y: [f32; 2], z: [f32; 2], s: &[Section], colour: Colour) {
        self.pieces.push(body::body(self.sub(x, y, z), s, colour));
    }

    /// A flat-lying slab whose plan is a rectangle with cut corners, its top pulled in.
    ///
    /// `cut` is the corner cut and `inset` the top's pull, both as shares of the plan.
    fn plate(
        &mut self,
        x: [f32; 2],
        y: [f32; 2],
        z: [f32; 2],
        cut: f32,
        inset: [f32; 2],
        colour: Colour,
    ) {
        let b = self.sub(x, y, z);
        let ring = |t: f32, pull: [f32; 2]| -> Vec<[f32; 3]> {
            let (a, c) = (pull[0], pull[1]);
            [
                [cut, 0.0],
                [1.0 - cut, 0.0],
                [1.0, cut],
                [1.0, 1.0 - cut],
                [1.0 - cut, 1.0],
                [cut, 1.0],
                [0.0, 1.0 - cut],
                [0.0, cut],
            ]
            .map(|[u, w]| b.point_at([a + u * (1.0 - 2.0 * a), t, c + w * (1.0 - 2.0 * c)]))
            .to_vec()
        };
        if let Ok(solid) = Solid::loft(
            &[ring(0.0, [0.0; 2]), ring(1.0, inset)],
            Caps::Both,
            SideShading::Faceted,
        ) {
            self.solid(solid, colour);
        }
    }

    /// A lengthwise tank of eight-sided rings: `[z, half width, half height]` about share `c`.
    fn drum(&mut self, c: [f32; 2], rings: &[[f32; 3]], colour: Colour) {
        let k = 0.45;
        let rings: Vec<Vec<[f32; 3]>> = rings
            .iter()
            .map(|&[z, w, h]| {
                [
                    [k, 1.0],
                    [1.0, k],
                    [1.0, -k],
                    [k, -1.0],
                    [-k, -1.0],
                    [-1.0, -k],
                    [-1.0, k],
                    [-k, 1.0],
                ]
                .map(|[u, v]| self.b.point_at([c[0] + u * w, c[1] + v * h, z]))
                .to_vec()
            })
            .collect();
        if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
            self.solid(solid, colour);
        }
    }

    fn axles(&mut self, x: [f32; 2], y0: f32, z: &[f32], radius: f32, width: f32, hub: Colour) {
        let b = self.sub(x, [y0, 1.0], [0.0, 1.0]);
        let w = Wheel::for_detail(radius, width, 0.5, self.detail);
        for &at in z {
            self.pieces.push(wheel::axle(b, at, w, swatch::TYRE, hub));
        }
    }

    fn tracks(
        &mut self,
        width: f32,
        y: [f32; 2],
        z: [f32; 2],
        wheels: u8,
        belt: Colour,
        hub: Colour,
    ) {
        for (x, side) in [([0.0, width], Side::W), ([1.0 - width, 1.0], Side::E)] {
            let b = self.sub(x, y, z);
            self.pieces
                .push(wheel::track_run(b, wheels, side, belt, hub));
        }
    }

    /// Paint on the side planes `x0` and `x1`, a hair proud.
    fn sides(&mut self, x: [f32; 2], y: [f32; 2], z: [f32; 2], base: Colour, patches: &[Patch]) {
        let b = self.sub(x, y, z);
        for face in [BoxFace::E, BoxFace::W] {
            self.pieces
                .push(bands::paint(&b.face_frame(face), base, patches));
        }
    }

    /// A round dish at `c`, facing up and toward the nose by `tilt` degrees above level.
    fn dish(&mut self, c: [f32; 3], radius: f32, tilt: f32, sides: usize, colour: Colour) {
        let shape = tube(
            &[
                ([0.0, 0.0, 0.0], 0.35 * radius),
                ([0.0, 0.22 * radius, 0.0], 0.8 * radius),
                ([0.0, 0.34 * radius, 0.0], radius),
            ],
            sides,
            0.0,
        );
        let turn = |s: Solid| {
            s.rotate_deg(Axis::X, 90.0 - tilt)
                .translate(self.b.point_at(c))
        };
        let shape = turn(shape);
        let horn = turn(rod(
            [0.0, 0.3 * radius, 0.0],
            [0.0, 0.8 * radius, 0.0],
            0.08 * radius,
            4,
        ));
        self.solid(shape, colour);
        self.solid(horn, swatch::BLACK);
    }

    fn aa_tank(&mut self) {
        let (h, far, farthest) = (
            self.b.height(),
            self.budget_tris < 500,
            self.budget_tris < 250,
        );
        let hull = [
            sec(0.0, [0.17, 0.27, 0.36], [0.42, 0.70, 0.60]),
            sec(0.10, [0.09, 0.27, 0.41], [0.50, 0.96, 0.80]),
            sec(0.76, [0.09, 0.27, 0.41], [0.50, 0.96, 0.80]),
            sec(1.0, [0.20, 0.25, 0.28], [0.42, 0.70, 0.62]),
        ];
        self.body(
            [0.0, 1.0],
            [0.0, 1.0],
            [0.0, 1.0],
            &hull,
            OLIVE.darker(0.10),
        );
        if far {
            // The running gear as one dark sloped band under the hull.
            let gear = [
                sec(0.02, [0.12, 0.20, 0.26], [0.86, 0.94, 0.90]),
                sec(0.14, [0.0, 0.18, 0.26], [0.90, 1.0, 0.94]),
                sec(0.86, [0.0, 0.18, 0.26], [0.90, 1.0, 0.94]),
                sec(0.98, [0.12, 0.20, 0.26], [0.86, 0.94, 0.90]),
            ];
            self.body(
                [0.0, 1.0],
                [0.0, 1.0],
                [0.0, 1.0],
                &gear,
                swatch::TYRE.lighter(0.08),
            );
        }
        // The turret: wide, low and eight-sided, over most of the hull.
        self.plate(
            [0.10, 0.90],
            [0.41, 0.60],
            [0.10, 0.66],
            0.24,
            [0.13, 0.11],
            OLIVE.lighter(0.12),
        );
        let gun = swatch::NAVY_GREY.darker(0.35);
        let pairs: &[(f32, f32)] = if farthest {
            &[(0.0, 0.0)]
        } else {
            &[(0.0, 0.0), (0.12, -0.035)]
        };
        let r = if farthest { 0.045 } else { 0.026 };
        for &(up, back) in pairs {
            for x in [0.33, 0.67] {
                let (a, b) = ([x, 0.46 + up, 0.54 + back], [x, 0.84 + up, 0.985 + back]);
                self.rod(a, b, r, if far { 4 } else { 8 }, gun);
            }
        }
        // The radar dish on its post at the turret's tail.
        self.rod(
            [0.5, 0.56, 0.20],
            [0.5, 0.78, 0.20],
            0.035,
            4,
            OLIVE.darker(0.35),
        );
        self.dish(
            [0.5, 0.80, 0.19],
            0.155 * h,
            25.0,
            if far { 6 } else { 12 },
            swatch::GREY.lighter(0.25),
        );
        if far {
            return;
        }
        self.tracks(
            0.25,
            [0.0, 0.31],
            [0.03, 0.97],
            6,
            swatch::TYRE.lighter(0.08),
            OLIVE.darker(0.3),
        );
        // Gun cradle: two cheeks and a sloped shield between the pairs.
        for x in [[0.20, 0.28], [0.72, 0.80]] {
            self.taper(
                x,
                [0.42, 0.72],
                [0.48, 0.66],
                [0.0, 0.0, 0.25, 0.35],
                OLIVE.darker(0.2),
            );
        }
        self.taper(
            [0.41, 0.59],
            [0.42, 0.68],
            [0.48, 0.67],
            [0.15, 0.15, 0.1, 0.55],
            OLIVE.darker(0.12),
        );
        // Thick cooling jackets and muzzle collars on the barrels.
        for &(up, back) in pairs {
            for x in [0.33, 0.67] {
                let p = |t: f32| [x, 0.46 + up + 0.38 * t, 0.54 + back + 0.445 * t];
                self.rod(p(0.0), p(0.45), 0.044, 8, gun.lighter(0.12));
                self.rod(p(0.93), p(1.0), 0.036, 8, swatch::BLACK);
            }
        }
        self.plate(
            [0.40, 0.60],
            [0.60, 0.635],
            [0.31, 0.45],
            0.3,
            [0.1, 0.1],
            OLIVE.darker(0.2),
        );
        self.taper(
            [0.30, 0.70],
            [0.40, 0.45],
            [0.02, 0.09],
            [0.1; 4],
            swatch::BLACK,
        );
        for x in [[0.22, 0.30], [0.70, 0.78]] {
            self.taper(x, [0.28, 0.34], [0.94, 0.985], [0.1; 4], swatch::YELLOW);
        }
    }

    fn twin_gun(&mut self) {
        let dark = OLIVE.darker(0.12);
        let hull = [
            sec(0.0, [0.16, 0.30, 0.40], [0.45, 0.86, 0.72]),
            sec(0.08, [0.10, 0.30, 0.45], [0.5, 1.0, 0.84]),
            sec(0.72, [0.10, 0.30, 0.45], [0.5, 1.0, 0.84]),
            sec(0.86, [0.22, 0.27, 0.31], [0.45, 0.80, 0.70]),
        ];
        self.body([0.0, 1.0], [0.0, 1.0], [0.0, 1.0], &hull, dark);
        self.tracks(
            0.23,
            [0.0, 0.32],
            [0.02, 0.84],
            7,
            swatch::TYRE,
            swatch::GREY.darker(0.4),
        );
        self.plate(
            [0.09, 0.91],
            [0.45, 0.60],
            [0.08, 0.68],
            0.22,
            [0.12, 0.09],
            OLIVE.lighter(0.05),
        );
        self.plate(
            [0.36, 0.64],
            [0.60, 0.65],
            [0.38, 0.52],
            0.3,
            [0.12, 0.12],
            OLIVE.darker(0.2),
        );
        let gun = swatch::NAVY_GREY.darker(0.3);
        for x in [0.24, 0.76] {
            self.taper(
                [x - 0.10, x + 0.10],
                [0.40, 0.58],
                [0.60, 0.74],
                [0.15, 0.15, 0.1, 0.4],
                OLIVE.darker(0.25),
            );
            self.rod([x, 0.50, 0.64], [x, 0.71, 0.99], 0.045, 10, gun);
            self.rod(
                [x, 0.50, 0.64],
                [x, 0.59, 0.79],
                0.068,
                10,
                gun.lighter(0.1),
            );
            self.rod([x, 0.692, 0.96], [x, 0.716, 1.0], 0.06, 10, swatch::BLACK);
        }
        self.rod([0.5, 0.58, 0.14], [0.5, 0.82, 0.14], 0.03, 6, swatch::BLACK);
        self.dish([0.5, 0.83, 0.13], 0.21, 20.0, 12, swatch::GREY.lighter(0.2));
        for x in [[0.14, 0.24], [0.76, 0.86]] {
            self.taper(x, [0.33, 0.39], [0.78, 0.82], [0.1; 4], swatch::YELLOW);
        }
    }

    fn mortar(&mut self) {
        self.plate(
            [0.0, 1.0],
            [0.0, 0.05],
            [0.0, 1.0],
            0.14,
            [0.02, 0.02],
            OLIVE.darker(0.35),
        );
        self.plate(
            [0.32, 0.68],
            [0.05, 0.14],
            [0.08, 0.36],
            0.28,
            [0.15, 0.15],
            swatch::BLACK,
        );
        let tube_at = |t: f32| [0.5, 0.10 + 0.86 * t, 0.22 + 0.50 * t];
        self.rod(tube_at(0.0), tube_at(1.0), 0.026, 10, OLIVE);
        self.rod(tube_at(0.93), tube_at(1.02), 0.031, 10, swatch::BLACK);
        self.rod(tube_at(0.58), tube_at(0.68), 0.034, 10, OLIVE.darker(0.3));
        for x in [0.26, 0.74] {
            self.rod(tube_at(0.63), [x, 0.05, 0.80], 0.009, 6, OLIVE.darker(0.3));
        }
        self.rod(
            [0.31, 0.22, 0.76],
            [0.69, 0.22, 0.76],
            0.006,
            4,
            swatch::BLACK,
        );
        for (x, z) in [(0.80, 0.80), (0.80, 0.55), (0.04, 0.82)] {
            self.taper(
                [x, x + 0.16],
                [0.05, 0.24],
                [z, z + 0.15],
                [0.06; 4],
                swatch::DARK_WOOD,
            );
            for dz in [0.045, 0.105] {
                let (a, b) = ([x + 0.08, 0.22, z + dz], [x + 0.08, 0.36, z + dz]);
                let (a, b) = (self.b.point_at(a), self.b.point_at(b));
                self.solid(tube(&[(a, 0.018), (b, 0.002)], 6, 0.0), swatch::OCHRE);
            }
        }
    }

    fn missile_carrier(&mut self) {
        let dark = OLIVE.darker(0.12);
        self.taper(
            [0.14, 0.86],
            [0.20, 0.36],
            [0.02, 0.96],
            [0.0, 0.0, 0.02, 0.02],
            swatch::BLACK,
        );
        self.axles(
            [0.0, 1.0],
            0.0,
            &[0.11, 0.30, 0.49, 0.72, 0.90],
            0.20,
            0.20,
            OLIVE.darker(0.3),
        );
        let bed = [
            sec(0.0, [0.34, 0.42, 0.50], [0.80, 0.94, 0.86]),
            sec(0.74, [0.34, 0.42, 0.50], [0.80, 0.94, 0.86]),
        ];
        self.body([0.0, 1.0], [0.0, 1.0], [0.01, 1.0], &bed, dark);
        // The missile, its dark nose between the cabs.
        let c = [0.5, 0.71];
        self.drum(
            c,
            &[
                [0.02, 0.18, 0.18],
                [0.05, 0.27, 0.27],
                [0.74, 0.27, 0.27],
                [0.83, 0.21, 0.21],
            ],
            OLIVE.lighter(0.12),
        );
        self.drum(
            c,
            &[
                [0.83, 0.205, 0.205],
                [0.91, 0.14, 0.14],
                [0.975, 0.035, 0.035],
            ],
            swatch::NAVY_GREY.darker(0.4),
        );
        for z in [0.16, 0.42, 0.66] {
            self.drum(
                c,
                &[[z, 0.285, 0.285], [z + 0.02, 0.285, 0.285]],
                OLIVE.darker(0.35),
            );
            self.taper(
                [0.12, 0.88],
                [0.48, 0.60],
                [z - 0.02, z + 0.04],
                [0.12, 0.12, 0.1, 0.1],
                OLIVE.darker(0.3),
            );
        }
        // The split cab and its joining nose.
        let nose = [
            sec(0.0, [0.0, 0.5, 1.0], [0.92, 1.0, 0.96]),
            sec(0.72, [0.0, 0.5, 1.0], [0.92, 1.0, 0.96]),
            sec(1.0, [0.14, 0.45, 0.72], [0.80, 0.92, 0.84]),
        ];
        self.body([0.0, 1.0], [0.28, 0.56], [0.79, 1.0], &nose, dark);
        for x in [[0.02, 0.28], [0.72, 0.98]] {
            let b = self.sub(x, [0.54, 0.88], [0.79, 0.965]);
            self.pieces.push(body::cab(b, 0.38, dark, swatch::GLASS));
        }
        for x in [[0.08, 0.20], [0.80, 0.92]] {
            self.taper(x, [0.36, 0.43], [0.97, 1.006], [0.1; 4], swatch::YELLOW);
        }
    }

    fn dumper(&mut self) {
        let body_green = swatch::OLIVE_DRAB.lighter(0.12);
        let green = Colour::rgb(112, 132, 112);
        self.taper(
            [0.16, 0.84],
            [0.22, 0.42],
            [0.02, 0.96],
            [0.1, 0.1, 0.0, 0.04],
            swatch::NAVY_GREY.darker(0.3),
        );
        self.axles([0.0, 1.0], 0.0, &[0.16, 0.84], 0.30, 0.30, swatch::OCHRE);
        // The bin: four flared walls round a heaped load.
        let bin = [
            sec(0.0, [0.52, 0.66, 0.84], [0.62, 0.84, 0.94]),
            sec(0.10, [0.34, 0.62, 0.84], [0.62, 0.86, 0.96]),
            sec(0.60, [0.34, 0.62, 0.84], [0.62, 0.86, 0.96]),
            sec(0.70, [0.62, 0.72, 0.84], [0.62, 0.86, 0.94]),
        ];
        self.body([0.0, 1.0], [0.0, 1.0], [0.0, 1.0], &bin, green);
        self.plate(
            [0.07, 0.93],
            [0.82, 1.0],
            [0.03, 0.62],
            0.2,
            [0.40, 0.34],
            Colour::rgb(120, 84, 52),
        );
        for z in [0.18, 0.36, 0.54] {
            for x in [[0.015, 0.06], [0.94, 0.985]] {
                self.taper(
                    x,
                    [0.42, 0.86],
                    [z, z + 0.035],
                    [0.0; 4],
                    green.darker(0.25),
                );
            }
        }
        // The spill guard over the hood, the low hood and the one-sided cab.
        self.taper(
            [0.10, 0.90],
            [0.84, 0.90],
            [0.62, 0.725],
            [0.0, 0.0, 0.0, 0.1],
            green.darker(0.15),
        );
        let hood = [
            sec(0.70, [0.30, 0.40, 0.52], [0.60, 0.72, 0.64]),
            sec(0.93, [0.30, 0.40, 0.50], [0.60, 0.72, 0.62]),
            sec(1.0, [0.33, 0.39, 0.44], [0.52, 0.62, 0.54]),
        ];
        self.body(
            [0.0, 1.0],
            [0.0, 1.0],
            [0.0, 1.0],
            &hood,
            green.lighter(0.08),
        );
        self.taper(
            [0.30, 0.44],
            [0.36, 0.50],
            [0.965, 0.995],
            [0.05; 4],
            swatch::BLACK,
        );
        let cab = self.sub([0.16, 0.46], [0.49, 0.90], [0.74, 0.95]);
        self.pieces
            .push(body::cab(cab, 0.36, body_green, swatch::BLUE));
        for x in [0.30, 0.70] {
            self.taper(
                [x - 0.04, x + 0.04],
                [0.355, 0.425],
                [0.97, 1.015],
                [0.1; 4],
                swatch::YELLOW,
            );
        }
        self.rod(
            [0.78, 0.48, 0.76],
            [0.78, 0.86, 0.76],
            0.05,
            8,
            swatch::BLACK,
        );
    }

    fn coach(&mut self) {
        let side = OLIVE.darker(0.05);
        let shell = [
            sec(0.0, [0.24, 0.55, 0.80], [0.84, 0.90, 0.80]),
            sec(0.03, [0.20, 0.55, 0.83], [0.92, 0.97, 0.92]),
            sec(0.97, [0.20, 0.55, 0.83], [0.92, 0.97, 0.92]),
            sec(1.0, [0.24, 0.55, 0.80], [0.84, 0.90, 0.80]),
        ];
        self.body([0.0, 1.0], [0.0, 1.0], [0.0, 1.0], &shell, side);
        let roof = [
            sec(0.0, [0.78, 0.84, 0.90], [0.80, 0.66, 0.34]),
            sec(0.04, [0.81, 0.91, 1.0], [0.96, 0.78, 0.36]),
            sec(0.96, [0.81, 0.91, 1.0], [0.96, 0.78, 0.36]),
            sec(1.0, [0.78, 0.84, 0.90], [0.80, 0.66, 0.34]),
        ];
        self.body(
            [0.0, 1.0],
            [0.0, 1.0],
            [0.0, 1.0],
            &roof,
            OLIVE.lighter(0.12),
        );
        let glass = Colour::rgb(104, 130, 116);
        let size = [0.72 * self.b.length(), 0.24 * self.b.height()];
        let mut patches: Vec<Patch> = (0_u8..8)
            .map(|k| {
                let s = 0.03 + 0.093 * f32::from(k);
                Patch::new([s, 0.12, s + 0.07, 0.88], glass)
            })
            .collect();
        patches.extend(symbol::symbols(
            Symbol::Star,
            1,
            swatch::RED,
            [0.80, 0.0, 1.0, 1.0],
            size,
        ));
        // Each side reads tail to nose the same way round, so the star is at both ends' tails.
        self.sides([0.012, 0.988], [0.51, 0.75], [0.17, 0.89], side, &patches);
        for x in [[0.0, 0.03], [0.97, 1.0]] {
            self.taper(
                x,
                [0.24, 0.76],
                [0.06, 0.13],
                [0.0; 4],
                swatch::GREY.darker(0.1),
            );
        }
        for z in [[0.08, 0.26], [0.74, 0.92]] {
            let b = self.sub([0.10, 0.90], [0.0, 0.22], z);
            let w = Wheel::for_detail(0.075 * self.b.height(), 0.05, 0.5, self.detail);
            self.pieces.push(wheel::bogie(
                b,
                w,
                swatch::BLACK,
                swatch::TYRE,
                swatch::GREY,
            ));
        }
        self.taper(
            [0.2, 0.8],
            [0.10, 0.20],
            [0.36, 0.64],
            [0.0, 0.0, 0.1, 0.1],
            swatch::BLACK,
        );
        for z in [0.25, 0.5, 0.75] {
            self.plate(
                [0.40, 0.60],
                [0.99, 1.03],
                [z - 0.03, z + 0.03],
                0.25,
                [0.1, 0.1],
                swatch::BLACK,
            );
        }
    }

    fn static_launcher(&mut self) {
        let tan = swatch::OCHRE;
        for (a, b) in [
            ([0.5, 0.03, 0.5], [0.5, 0.0, 0.0]),
            ([0.5, 0.03, 0.5], [0.5, 0.0, 1.0]),
            ([0.5, 0.03, 0.5], [0.0, 0.0, 0.5]),
            ([0.5, 0.03, 0.5], [1.0, 0.0, 0.5]),
        ] {
            // A flat splayed foot, wider at its end.
            let long = b[0] == a[0];
            let wide = if long { [0.10, 0.0] } else { [0.0, 0.07] };
            let slim = [wide[0] * 0.4, wide[1] * 0.4];
            let ring = |p: [f32; 3], w: [f32; 2], y0: f32, y1: f32| {
                vec![
                    [p[0] - w[0], y0, p[2] - w[1]],
                    [p[0] + w[0], y0, p[2] + w[1]],
                    [p[0] + w[0], y1, p[2] + w[1]],
                    [p[0] - w[0], y1, p[2] - w[1]],
                ]
                .into_iter()
                .map(|q| self.b.point_at(q))
                .collect::<Vec<_>>()
            };
            if let Ok(foot) = Solid::loft(
                &[ring(a, slim, 0.0, 0.12), ring(b, wide, 0.0, 0.035)],
                Caps::Both,
                SideShading::Faceted,
            ) {
                self.solid(foot, swatch::DARK_WOOD);
            }
        }
        self.plate(
            [0.38, 0.62],
            [0.05, 0.22],
            [0.42, 0.58],
            0.28,
            [0.15, 0.15],
            swatch::DARK_WOOD.lighter(0.1),
        );
        self.plate(
            [0.26, 0.74],
            [0.20, 0.40],
            [0.26, 0.74],
            0.22,
            [0.12, 0.06],
            tan,
        );
        // The launch rail and its missile, raised toward the nose.
        let p = |t: f32, up: f32| [0.5, 0.40 + 0.46 * t + up, 0.24 + 0.52 * t];
        self.rod(p(0.0, 0.0), p(0.86, 0.0), 0.035, 6, tan.darker(0.35));
        for x in [0.38, 0.62] {
            self.rod([x, 0.38, 0.62], p(0.62, 0.0), 0.018, 6, tan.darker(0.35));
        }
        let pale = swatch::WHITE.darker(0.08);
        self.rod(p(0.02, 0.07), p(0.86, 0.07), 0.055, 10, pale);
        let (a, b) = (
            self.b.point_at(p(0.86, 0.07)),
            self.b.point_at(p(1.02, 0.07)),
        );
        self.cone(a, b, 0.055, 10, swatch::RED);
        for (dx, dy) in [(0.12, 0.0), (-0.12, 0.0), (0.0, 0.16)] {
            let (root0, root1) = (p(0.03, 0.07), p(0.24, 0.07));
            let tip = [root0[0] + dx, root0[1] + dy, root0[2]];
            self.fin([root0, root1, tip], pale.darker(0.25));
        }
    }

    /// A cone from the centre `a` of its base to its point `b`, in metres.
    fn cone(&mut self, a: [f32; 3], b: [f32; 3], radius: f32, sides: usize, colour: Colour) {
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        // Only noses that point along the length are asked for, so `x` is always square to them.
        let n = crate::solid::unit(crate::solid::cross(d, [1.0, 0.0, 0.0]));
        let base: Vec<[f32; 3]> = (0..sides)
            .map(|k| {
                let t = std::f32::consts::TAU * k as f32 / sides as f32;
                let (s, c) = t.sin_cos();
                [
                    a[0] + radius * c,
                    a[1] + radius * s * n[1],
                    a[2] + radius * s * n[2],
                ]
            })
            .collect();
        if let Ok(solid) = Solid::loft(&[base, vec![b; sides]], Caps::Both, SideShading::Faceted) {
            self.solid(solid, colour);
        }
    }

    /// A thin two-sided triangle between share points.
    fn fin(&mut self, corners: [[f32; 3]; 3], colour: Colour) {
        let c = corners.map(|p| self.b.point_at(p));
        let n = crate::solid::facet(c);
        let back = [-n[0], -n[1], -n[2]];
        let mut solid = facing(&c, n);
        solid.append(facing(&c, back));
        self.solid(solid, colour);
    }

    fn wedge_tank(&mut self) {
        let dark = OLIVE.darker(0.22);
        let hull = [
            sec(0.0, [0.30, 0.50, 0.66], [0.70, 0.90, 0.72]),
            sec(0.12, [0.06, 0.46, 0.76], [0.72, 1.0, 0.76]),
            sec(0.72, [0.06, 0.46, 0.76], [0.72, 1.0, 0.76]),
            sec(1.0, [0.50, 0.53, 0.56], [0.62, 0.74, 0.62]),
        ];
        self.body([0.0, 1.0], [0.0, 1.0], [0.0, 1.0], &hull, dark);
        self.tracks(
            0.16,
            [0.0, 0.40],
            [0.10, 0.78],
            6,
            swatch::TYRE,
            Colour::rgb(122, 72, 36),
        );
        self.plate(
            [0.24, 0.76],
            [0.75, 0.98],
            [0.36, 0.62],
            0.29,
            [0.16, 0.16],
            OLIVE.darker(0.05),
        );
        self.plate(
            [0.40, 0.60],
            [0.97, 1.02],
            [0.43, 0.53],
            0.29,
            [0.1, 0.1],
            OLIVE.darker(0.3),
        );
        self.rod(
            [0.5, 0.87, 0.56],
            [0.5, 0.89, 0.76],
            0.075,
            10,
            swatch::NAVY_GREY.darker(0.35),
        );
        self.rod([0.5, 0.888, 0.74], [0.5, 0.89, 0.775], 0.09, 10, ORANGE);
        self.taper(
            [0.42, 0.58],
            [0.80, 0.94],
            [0.58, 0.64],
            [0.1; 4],
            OLIVE.darker(0.3),
        );
        self.taper(
            [0.22, 0.78],
            [0.72, 0.80],
            [0.12, 0.26],
            [0.1, 0.1, 0.3, 0.1],
            swatch::BLACK,
        );
        for x in [[0.20, 0.27], [0.73, 0.80]] {
            self.taper(x, [0.56, 0.66], [0.88, 0.92], [0.1; 4], swatch::YELLOW);
        }
    }

    fn minesweeper(&mut self) {
        let grey = swatch::GREY.lighter(0.02);
        // The hull keeps to the `+x` side; the boom swings out to `-x`.
        let x = [0.44, 1.0];
        let hull = |y: [f32; 3], top: f32| {
            [
                sec(0.0, y, [0.70 * top, 0.88 * top, 0.92 * top]),
                sec(0.10, y, [0.80 * top, 0.96 * top, top]),
                sec(0.62, y, [0.74 * top, 0.96 * top, top]),
                sec(
                    0.86,
                    [y[0], y[1], y[2] + 0.02],
                    [0.34 * top, 0.56 * top, 0.66 * top],
                ),
                sec(1.0, [y[2] + 0.04, y[2] + 0.05, y[2] + 0.06], [0.0; 3]),
            ]
        };
        self.body(
            x,
            [0.0, 1.0],
            [0.0, 0.94],
            &hull([0.0, 0.07, 0.13], 0.90),
            swatch::BLACK,
        );
        self.body(
            x,
            [0.0, 1.0],
            [0.0, 1.0],
            &hull([0.13, 0.22, 0.29], 1.0),
            grey,
        );
        let house = |a: f32, b: f32| [x[0] + a * (x[1] - x[0]), x[0] + b * (x[1] - x[0])];
        self.taper(
            house(0.14, 0.86),
            [0.28, 0.42],
            [0.18, 0.44],
            [0.08, 0.08, 0.06, 0.0],
            grey.darker(0.12),
        );
        self.taper(
            house(0.10, 0.90),
            [0.28, 0.46],
            [0.40, 0.66],
            [0.06, 0.06, 0.0, 0.18],
            grey,
        );
        self.taper(
            house(0.16, 0.84),
            [0.46, 0.52],
            [0.41, 0.615],
            [0.0, 0.0, 0.0, 0.10],
            swatch::DARK_BLUE,
        );
        self.taper(
            house(0.13, 0.87),
            [0.52, 0.57],
            [0.40, 0.60],
            [0.10, 0.10, 0.08, 0.08],
            swatch::WHITE.darker(0.08),
        );
        self.plate(
            house(0.34, 0.66),
            [0.42, 0.58],
            [0.22, 0.34],
            0.25,
            [0.10, 0.22],
            swatch::NAVY_GREY.darker(0.4),
        );
        // The lattice mast: four leaning legs with two braced stages.
        let mast = |t: f32, sx: f32, sz: f32| {
            let s = 1.0 - 0.75 * t;
            [
                house(0.5, 0.5)[0] + sx * s * 0.045,
                0.57 + 0.33 * t,
                0.45 + sz * s * 0.035,
            ]
        };
        let steel = swatch::NAVY_GREY;
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        for k in 0..4 {
            let ((ax, az), (bx, bz)) = (corners[k], corners[(k + 1) % 4]);
            self.rod(mast(0.0, ax, az), mast(1.0, ax, az), 0.05, 4, steel);
            for (t0, t1) in [(0.0, 0.5), (0.5, 1.0)] {
                self.rod(mast(t0, ax, az), mast(t1, bx, bz), 0.035, 4, steel);
            }
        }
        let top = house(0.5, 0.5)[0];
        self.rod([top, 0.90, 0.45], [top, 1.0, 0.45], 0.04, 4, steel);
        self.taper(
            [top - 0.09, top + 0.09],
            [0.90, 0.93],
            [0.44, 0.46],
            [0.0; 4],
            steel.darker(0.3),
        );
        // The side crane: a cone post, a cranked arm and the float on its wire.
        let foot = 0.49;
        let (a, b) = (
            self.b.point_at([foot, 0.29, 0.09]),
            self.b.point_at([foot, 0.44, 0.09]),
        );
        self.solid(tube(&[(a, 0.75), (b, 0.12)], 8, 0.0), steel.darker(0.25));
        self.rod([foot, 0.42, 0.09], [0.34, 0.70, 0.09], 0.09, 6, ORANGE);
        self.rod([0.34, 0.70, 0.09], [0.07, 0.72, 0.09], 0.09, 6, ORANGE);
        self.rod(
            [0.07, 0.72, 0.09],
            [0.07, 0.34, 0.09],
            0.03,
            4,
            swatch::BLACK,
        );
        let ball = crate::solid::ball(BallTier::Fine);
        let c = self.b.point_at([0.07, 0.31, 0.09]);
        self.solid(ball.scale([0.62; 3]).translate(c), swatch::BLACK);
        // A gun tub on the foredeck.
        self.plate(
            house(0.36, 0.64),
            [0.30, 0.36],
            [0.72, 0.80],
            0.28,
            [0.15, 0.15],
            grey.darker(0.2),
        );
    }

    fn street_sweeper(&mut self) {
        let tan = Colour::rgb(196, 150, 122);
        let grey = swatch::GREY;
        self.taper(
            [0.16, 0.84],
            [0.18, 0.32],
            [0.14, 0.98],
            [0.0; 4],
            swatch::BLACK,
        );
        let hopper = [
            sec(0.15, [0.28, 0.55, 0.90], [0.72, 0.80, 0.62]),
            sec(0.38, [0.24, 0.55, 1.0], [0.74, 0.82, 0.60]),
            sec(0.63, [0.24, 0.55, 0.92], [0.74, 0.82, 0.62]),
            sec(0.74, [0.24, 0.50, 0.78], [0.74, 0.80, 0.66]),
        ];
        self.body([0.0, 1.0], [0.0, 1.0], [0.0, 1.0], &hopper, tan);
        let cab = self.sub([0.10, 0.90], [0.30, 0.82], [0.735, 0.985]);
        self.pieces
            .push(body::cab(cab, 0.34, grey.lighter(0.1), swatch::GLASS));
        self.taper(
            [0.10, 0.90],
            [0.18, 0.36],
            [0.92, 1.0],
            [0.04, 0.04, 0.0, 0.2],
            grey.darker(0.1),
        );
        self.axles([0.12, 0.88], 0.0, &[0.40, 0.89], 0.13, 0.12, grey);
        // The gutter brushes: round, bristles flaring to the ground, one under each side.
        for (x, side) in [(0.12, 0.30), (0.88, 0.70)] {
            let p = |y: f32| self.b.point_at([x, y, 0.68]);
            let brush = tube(&[(p(0.0), 0.12), (p(0.12), 0.075)], 10, 0.0);
            let hub = tube(&[(p(0.12), 0.08), (p(0.18), 0.05)], 10, 0.0);
            self.solid(brush, OLIVE.darker(0.1));
            self.solid(hub, ORANGE);
            self.rod([x, 0.17, 0.68], [side, 0.32, 0.66], 0.018, 6, swatch::BLACK);
        }
        // The rear broom roller on its two arms.
        self.rod(
            [0.10, 0.14, 0.06],
            [0.90, 0.14, 0.06],
            0.105,
            12,
            OLIVE.darker(0.1),
        );
        for x in [0.08, 0.92] {
            self.rod([x, 0.14, 0.06], [x, 0.40, 0.20], 0.02, 6, ORANGE);
        }
        self.body(
            [0.12, 0.88],
            [0.0, 0.42],
            [0.0, 1.0],
            &[
                sec(0.03, [0.62, 0.68, 0.74], [0.9, 1.0, 0.9]),
                sec(0.16, [0.72, 0.86, 1.0], [0.9, 1.0, 0.9]),
            ],
            tan.darker(0.15),
        );
        self.plate(
            [0.40, 0.60],
            [0.82, 0.90],
            [0.78, 0.84],
            0.28,
            [0.12, 0.12],
            ORANGE,
        );
    }

    fn angled_carrier(&mut self) {
        // The hull is centred on the ship; the island's outrigger takes the last of `-x`.
        let cx = 0.572;
        let grey = swatch::ROCK.darker(0.25);
        let ship = [cx - 0.428, 1.0];
        let lower = |y: [f32; 3], w: f32| {
            [
                sec(0.0, y, [0.50 * w, 0.62 * w, 0.66 * w]),
                sec(0.08, y, [0.58 * w, 0.70 * w, 0.76 * w]),
                sec(0.72, y, [0.56 * w, 0.68 * w, 0.76 * w]),
                sec(0.90, y, [0.22 * w, 0.34 * w, 0.46 * w]),
                sec(1.0, [y[1], y[2] - 0.01, y[2]], [0.0, 0.02, 0.10]),
            ]
        };
        self.body(
            ship,
            [0.0, 1.0],
            [0.0, 0.97],
            &lower([0.0, 0.06, 0.13], 0.92),
            swatch::ROOF_BROWN,
        );
        self.body(
            ship,
            [0.0, 1.0],
            [0.0, 0.99],
            &lower([0.13, 0.26, 0.41], 1.0),
            grey,
        );
        // The deck outline: narrow bow, port sponson for the angled strip, starboard bulge.
        let deck = [
            [cx - 0.10, 1.0],
            [cx - 0.20, 0.76],
            [0.19, 0.70],
            [0.17, 0.26],
            [0.30, 0.02],
            [cx + 0.26, 0.0],
            [0.90, 0.20],
            [1.0, 0.34],
            [1.0, 0.68],
            [cx + 0.20, 0.80],
            [cx + 0.10, 1.0],
        ];
        let b = self.b;
        let slab = |d: &[[f32; 2]], y0: f32, y1: f32| {
            let pts: Vec<[f32; 2]> = d
                .iter()
                .map(|&[x, z]| {
                    let p = b.point_at([x, 0.0, z]);
                    [p[0], p[2]]
                })
                .collect();
            let span = b.point_at([0.0, y0, 0.0])[1]..b.point_at([0.0, y1, 0.0])[1];
            Profile::poly(&pts)
                .ok()
                .and_then(|p| Solid::extrude(&p, Axis::Y, span, Caps::Both).ok())
        };
        if let Some(s) = slab(&deck, 0.40, 0.45) {
            self.solid(s, swatch::NAVY_GREY.darker(0.35));
        }
        // The angled landing strip: from the stern across to the port bow side.
        let line = |t: f32, off: f32| [0.52 + 0.38 * t + off, 0.02 + 0.64 * t];
        let stripe = |t0: f32, t1: f32, off: f32, w: f32| {
            let (a, c) = (line(t0, off), line(t1, off));
            [
                [a[0] - w, a[1]],
                [a[0] + w, a[1]],
                [c[0] + w, c[1]],
                [c[0] - w, c[1]],
            ]
        };
        let mut marks = Vec::new();
        for off in [-0.115, 0.095] {
            marks.push((stripe(0.0, 1.0, off, 0.007), swatch::WHITE));
        }
        for k in 0_u8..8 {
            let t = 0.03 + 0.12 * f32::from(k);
            marks.push((stripe(t, t + 0.075, -0.01, 0.010), swatch::YELLOW));
        }
        // The bow catapults.
        for x in [cx - 0.055, cx + 0.055] {
            marks.push((
                [
                    [x - 0.007, 0.74],
                    [x + 0.007, 0.74],
                    [x + 0.007, 0.97],
                    [x - 0.007, 0.97],
                ],
                swatch::RED,
            ));
        }
        for (mark, ink) in marks {
            if let Some(s) = slab(&mark, 0.448, 0.456) {
                self.solid(s, ink);
            }
        }
        // The island on `-x`: stepped, sloped blocks, a glazed band, a radar and a mast.
        let light = swatch::ROCK.lighter(0.12);
        let isle = [0.16, 0.36];
        self.taper(
            isle,
            [0.45, 0.62],
            [0.34, 0.50],
            [0.08, 0.08, 0.06, 0.10],
            grey,
        );
        self.taper([0.10, 0.38], [0.62, 0.68], [0.36, 0.48], [0.05; 4], light);
        self.taper(
            [0.12, 0.36],
            [0.68, 0.72],
            [0.365, 0.475],
            [0.0; 4],
            swatch::BLACK,
        );
        self.taper(
            [0.10, 0.38],
            [0.72, 0.78],
            [0.36, 0.48],
            [0.15, 0.15, 0.10, 0.10],
            light,
        );
        self.taper([0.0, 0.14], [0.63, 0.67], [0.40, 0.44], [0.0; 4], grey);
        self.rod(
            [0.24, 0.76, 0.42],
            [0.24, 1.0, 0.42],
            0.5,
            6,
            swatch::NAVY_GREY,
        );
        self.rod(
            [0.17, 0.92, 0.42],
            [0.31, 0.92, 0.42],
            0.3,
            6,
            swatch::NAVY_GREY,
        );
        self.dish([0.24, 0.80, 0.45], 2.6, 15.0, 8, swatch::WHITE.darker(0.1));
        // Three parked aircraft, wedges with swept wings.
        for (x, z) in [(0.26, 0.60), (0.26, 0.66), (0.26, 0.26)] {
            let jet = [
                [x, z + 0.028],
                [x - 0.045, z - 0.012],
                [x - 0.012, z - 0.010],
                [x - 0.024, z - 0.026],
                [x + 0.024, z - 0.026],
                [x + 0.012, z - 0.010],
                [x + 0.045, z - 0.012],
            ];
            if let Some(s) = slab(&jet, 0.46, 0.485) {
                self.solid(s, swatch::GREY.lighter(0.2));
            }
        }
    }

    /// A round body along the length: `[z, radius in metres]` rings.
    fn round(&mut self, rings: &[[f32; 2]], sides: usize, colour: Colour) {
        let rings: Vec<Vec<[f32; 3]>> = rings
            .iter()
            .map(|&[z, r]| {
                let c = self.b.point_at([0.5, 0.5, z]);
                (0..sides)
                    .map(|k| {
                        let (s, o) = (std::f32::consts::TAU * k as f32 / sides as f32).sin_cos();
                        [c[0] + r * o, c[1] + r * s, c[2]]
                    })
                    .collect()
            })
            .collect();
        if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
            self.solid(solid, colour);
        }
    }

    /// Four swept fins at 45 degrees: root from `z0` to `z1`, tip chord `t0` to `t1`.
    fn cross_fins(&mut self, root: [f32; 2], tip: [f32; 2], reach: f32, colour: Colour) {
        for (sx, sy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let at = |r: f32, z: f32| [0.5 + sx * r, 0.5 + sy * r, z];
            self.fin(
                [at(0.05, root[0]), at(0.05, root[1]), at(reach, tip[1])],
                colour,
            );
            self.fin(
                [at(0.05, root[0]), at(reach, tip[1]), at(reach, tip[0])],
                colour,
            );
        }
    }

    fn staged_missile(&mut self) {
        let w = self.b.width();
        let pale = swatch::WHITE.darker(0.10);
        let rust = Colour::rgb(150, 74, 40);
        self.round(
            &[[0.11, 0.13 * w], [0.14, 0.16 * w], [0.38, 0.16 * w]],
            12,
            pale,
        );
        self.round(
            &[[0.38, 0.16 * w], [0.44, 0.15 * w], [0.50, 0.08 * w]],
            12,
            swatch::NAVY_GREY,
        );
        self.round(&[[0.48, 0.085 * w], [0.88, 0.085 * w]], 12, pale);
        self.round(&[[0.88, 0.086 * w], [0.95, 0.05 * w], [1.0, 0.0]], 12, rust);
        self.cross_fins([0.12, 0.40], [0.12, 0.22], 0.36, rust.lighter(0.35));
        self.cross_fins([0.56, 0.74], [0.56, 0.62], 0.30, rust.lighter(0.35));
        self.round(&[[0.51, 0.095 * w], [0.53, 0.095 * w]], 12, swatch::BLACK);
        for (rings, ink) in [
            (&[[0.115, 0.11 * w], [0.08, 0.13 * w], [0.0, 0.0]], ORANGE),
            (
                &[[0.112, 0.07 * w], [0.085, 0.135 * w], [0.04, 0.0]],
                swatch::YELLOW,
            ),
        ] {
            let mut flame = Draft {
                b: self.b,
                detail: self.detail,
                budget_tris: 0,
                pieces: Vec::new(),
            };
            flame.round(rings, 8, ink);
            self.pieces.append(&mut flame.pieces);
        }
        let mut glow = Model::new();
        glow.lamp(self.b.point_at([0.5, 0.5, 0.05]), 218);
        self.pieces.push(glow);
    }

    fn medic_tent(&mut self) {
        let (x, z) = ([0.25, 0.75], [0.17, 0.83]);
        let canvas = OLIVE.darker(0.08);
        self.taper(
            x,
            [0.0, 0.50],
            z,
            [0.03, 0.03, 0.02, 0.02],
            canvas.darker(0.2),
        );
        // The hipped roof overhangs the walls a little.
        let (rx, rz) = ([0.235, 0.765], [0.155, 0.845]);
        self.taper(rx, [0.48, 1.0], rz, [0.46, 0.46, 0.24, 0.24], canvas);
        // The white patch and red cross lie on both long slopes.
        for side in [1.0, -1.0] {
            let edge = if side > 0.0 { rx[1] } else { rx[0] };
            let run = -side * 0.46 * (rx[1] - rx[0]);
            let slope = |t: f32, z: f32| [edge + run * t + side * 0.008, 0.48 + 0.52 * t + 0.02, z];
            let (z0, z1) = if side > 0.0 {
                (0.61, 0.39)
            } else {
                (0.39, 0.61)
            };
            let o = self.b.point_at(slope(0.18, z0));
            let (s, t) = (
                self.b.point_at(slope(0.18, z1)),
                self.b.point_at(slope(0.82, z0)),
            );
            let sub = |a: [f32; 3]| [a[0] - o[0], a[1] - o[1], a[2] - o[2]];
            let face = FaceFrame {
                o,
                u: sub(s),
                v: sub(t),
            };
            self.pieces.push(bands::paint(
                &face,
                swatch::WHITE,
                &[
                    Patch::new([0.40, 0.12, 0.60, 0.88], swatch::RED),
                    Patch::new([0.12, 0.40, 0.88, 0.60], swatch::RED),
                ],
            ));
        }
        for (sx, sz) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            let from = [
                rx[0] + sx * (rx[1] - rx[0]),
                0.49,
                rz[0] + sz * (rz[1] - rz[0]),
            ];
            self.rod(from, [sx, 0.0, sz], 0.03, 3, swatch::OCHRE);
        }
        // The open door: two flaps folded back over a dark gap.
        let b = self.sub([0.43, 0.57], [0.0, 0.42], [0.82, 0.834]);
        self.solid(bands::rect_solid(&b.face_frame(BoxFace::N)), swatch::BLACK);
        for (x, fold) in [
            ([0.57, 0.63], [0.0, 0.8, 0.0, 0.0]),
            ([0.37, 0.43], [0.8, 0.0, 0.0, 0.0]),
        ] {
            self.taper(x, [0.0, 0.42], [0.825, 0.845], fold, canvas.lighter(0.15));
        }
    }

    fn gas_truck(&mut self) {
        let red = Colour::rgb(190, 40, 52);
        self.taper(
            [0.16, 0.84],
            [0.20, 0.34],
            [0.01, 0.97],
            [0.0; 4],
            swatch::BLACK,
        );
        self.axles(
            [0.02, 0.98],
            0.0,
            &[0.13, 0.25, 0.85],
            0.165,
            0.15,
            swatch::GREY,
        );
        // The tank: eight-sided, dished ends, with a hatch and a catwalk.
        let pale = swatch::WHITE.darker(0.06);
        self.drum(
            [0.5, 0.60],
            &[
                [0.0, 0.30, 0.18],
                [0.035, 0.46, 0.27],
                [0.565, 0.46, 0.27],
                [0.60, 0.30, 0.18],
            ],
            pale,
        );
        self.drum(
            [0.5, 0.60],
            &[[0.19, 0.466, 0.275], [0.205, 0.466, 0.275]],
            swatch::GREY,
        );
        self.drum(
            [0.5, 0.60],
            &[[0.395, 0.466, 0.275], [0.41, 0.466, 0.275]],
            swatch::GREY,
        );
        self.plate(
            [0.38, 0.62],
            [0.86, 0.93],
            [0.26, 0.34],
            0.28,
            [0.1, 0.1],
            swatch::GREY,
        );
        for x in [[0.02, 0.12], [0.88, 0.98]] {
            self.taper(
                x,
                [0.33, 0.38],
                [0.03, 0.57],
                [0.0; 4],
                swatch::GREY.darker(0.4),
            );
        }
        // The orange line and the fire diamond on each side of the tank.
        for (x, out) in [(0.963, 1.0), (0.037, -1.0)] {
            let at = |z: f32, y: f32, lift: f32| self.b.point_at([x + out * lift, y, z]);
            let quad = |z: [f32; 2], y: [f32; 2]| {
                facing(
                    &[
                        at(z[0], y[0], 0.0),
                        at(z[1], y[0], 0.0),
                        at(z[1], y[1], 0.0),
                        at(z[0], y[1], 0.0),
                    ],
                    [out, 0.0, 0.0],
                )
            };
            let line = quad([0.04, 0.56], [0.565, 0.635]);
            // `s` along the length and `t` up, in metres about the diamond's centre.
            let (zc, yc) = (0.30, 0.60);
            let (lz, ly) = (self.b.length(), self.b.height());
            let poly = |pts: &[[f32; 2]], lift: f32| {
                let ring: Vec<[f32; 3]> = pts
                    .iter()
                    .map(|&[s, t]| at(zc + s / lz, yc + t / ly, lift))
                    .collect();
                facing(&ring, [out, 0.0, 0.0])
            };
            let d = 0.225;
            let border = poly(&[[0.0, -d], [d, 0.0], [0.0, d], [-d, 0.0]], 0.006);
            let e = 0.195;
            let field = poly(&[[0.0, -e], [e, 0.0], [0.0, e], [-e, 0.0]], 0.010);
            let mut flame = poly(
                &[
                    [-0.055, -0.085],
                    [0.055, -0.085],
                    [0.080, -0.02],
                    [-0.080, -0.02],
                ],
                0.014,
            );
            flame.append(poly(
                &[[-0.080, -0.02], [-0.020, -0.02], [-0.070, 0.055]],
                0.014,
            ));
            flame.append(poly(
                &[[-0.045, -0.02], [0.045, -0.02], [0.005, 0.115]],
                0.014,
            ));
            flame.append(poly(
                &[[0.020, -0.02], [0.080, -0.02], [0.065, 0.065]],
                0.014,
            ));
            self.solid(line, ORANGE);
            self.solid(border, swatch::WHITE);
            self.solid(field, swatch::RED);
            self.solid(flame, swatch::WHITE);
        }
        // The cab, bonnet and wings.
        let cab = self.sub([0.06, 0.94], [0.34, 1.0], [0.62, 0.815]);
        self.pieces.push(body::cab(cab, 0.22, red, swatch::GLASS));
        let bonnet = [
            sec(0.0, [0.0, 0.55, 1.0], [0.82, 0.86, 0.66]),
            sec(0.85, [0.0, 0.55, 0.86], [0.80, 0.82, 0.60]),
            sec(1.0, [0.05, 0.45, 0.70], [0.70, 0.72, 0.52]),
        ];
        self.body([0.0, 1.0], [0.30, 0.68], [0.80, 0.985], &bonnet, red);
        for x in [[0.02, 0.24], [0.76, 0.98]] {
            self.taper(
                x,
                [0.32, 0.45],
                [0.76, 0.95],
                [0.1, 0.1, 0.25, 0.25],
                red.darker(0.15),
            );
        }
        self.taper(
            [0.32, 0.68],
            [0.34, 0.56],
            [0.975, 0.995],
            [0.04; 4],
            swatch::CHROME,
        );
        self.taper(
            [0.06, 0.94],
            [0.22, 0.31],
            [0.97, 1.0],
            [0.04; 4],
            swatch::CHROME.darker(0.2),
        );
        for x in [[0.13, 0.25], [0.75, 0.87]] {
            self.taper(x, [0.41, 0.50], [0.965, 0.998], [0.1; 4], swatch::YELLOW);
        }
        self.rod(
            [0.90, 0.36, 0.612],
            [0.90, 1.0, 0.612],
            0.022,
            6,
            swatch::CHROME,
        );
    }

    fn crate_truck(&mut self) {
        let red = Colour::rgb(190, 40, 52);
        self.taper(
            [0.16, 0.84],
            [0.16, 0.28],
            [0.02, 0.98],
            [0.0; 4],
            swatch::BLACK,
        );
        self.axles([0.02, 0.98], 0.0, &[0.19, 0.83], 0.18, 0.16, swatch::OCHRE);
        let deck = [
            sec(0.0, [0.26, 0.32, 0.37], [0.88, 0.96, 0.92]),
            sec(0.62, [0.26, 0.32, 0.37], [0.88, 0.96, 0.92]),
        ];
        self.body([0.0, 1.0], [0.0, 1.0], [0.0, 1.0], &deck, red.darker(0.1));
        // Four chamfered crates, each with a dark frame of straps.
        for z in [0.025, 0.315] {
            for y in [0.37, 0.685] {
                let (y1, z1) = (y + 0.31, z + 0.275);
                let nudge = if y > 0.5 { 0.02 } else { 0.0 };
                let x = [0.09 + nudge, 0.91 - nudge];
                self.plate(x, [y, y1], [z, z1], 0.07, [0.025, 0.03], swatch::OCHRE);
                for k in [0.04, 0.205] {
                    self.plate(
                        [x[0] - 0.012, x[1] + 0.012],
                        [y + 0.01, y1 + 0.006],
                        [z + k, z + k + 0.03],
                        0.02,
                        [0.02, 0.0],
                        swatch::DARK_WOOD,
                    );
                }
                self.sides(
                    [x[0] - 0.008, x[1] + 0.008],
                    [y + 0.12, y + 0.18],
                    [z + 0.03, z1 - 0.03],
                    swatch::DARK_WOOD,
                    &[],
                );
            }
        }
        let cab = self.sub([0.05, 0.95], [0.34, 0.90], [0.61, 0.875]);
        self.pieces.push(body::cab(cab, 0.46, red, swatch::GLASS));
        self.plate(
            [0.10, 0.90],
            [0.88, 0.93],
            [0.62, 0.75],
            0.2,
            [0.08, 0.16],
            red.lighter(0.12),
        );
        let nose = [
            sec(0.0, [0.0, 0.5, 1.0], [0.94, 1.0, 0.90]),
            sec(0.72, [0.0, 0.5, 0.88], [0.92, 0.98, 0.84]),
            sec(1.0, [0.06, 0.45, 0.66], [0.80, 0.86, 0.72]),
        ];
        self.body([0.03, 0.97], [0.24, 0.62], [0.62, 0.99], &nose, red);
        self.taper(
            [0.32, 0.68],
            [0.29, 0.46],
            [0.965, 0.995],
            [0.06; 4],
            swatch::BLACK,
        );
        for x in [0.22, 0.78] {
            self.rod([x, 0.40, 0.95], [x, 0.40, 0.995], 0.05, 8, swatch::YELLOW);
        }
        self.taper(
            [0.02, 0.98],
            [0.19, 0.25],
            [0.97, 1.0],
            [0.03; 4],
            swatch::CHROME,
        );
        self.taper(
            [0.04, 0.96],
            [0.22, 0.28],
            [0.0, 0.015],
            [0.03; 4],
            swatch::CHROME,
        );
    }

    fn step_van(&mut self) {
        let brown = Colour::rgb(112, 80, 54);
        let pale = Colour::rgb(150, 172, 160);
        self.taper(
            [0.16, 0.84],
            [0.12, 0.20],
            [0.02, 0.98],
            [0.0; 4],
            swatch::BLACK,
        );
        self.axles([0.03, 0.97], 0.0, &[0.24, 0.77], 0.20, 0.15, swatch::GREY);
        // One body with a rounded roof edge, sloping down over the windscreen to a snub nose.
        let shell = |z: f32, y1: f32, w: f32| {
            let half = [
                [0.94 * w, 0.17],
                [w, 0.30],
                [w, 0.17 + 0.78 * (y1 - 0.17)],
                [0.84 * w, 0.17 + 0.95 * (y1 - 0.17)],
                [0.58 * w, y1],
            ];
            let mut ring: Vec<[f32; 3]> = half
                .iter()
                .map(|&[x, y]| self.b.point_at([0.5 + x / 2.0, y, z]))
                .collect();
            ring.extend(
                half.iter()
                    .rev()
                    .map(|&[x, y]| self.b.point_at([0.5 - x / 2.0, y, z])),
            );
            ring
        };
        let rings = [
            shell(0.0, 0.94, 0.88),
            shell(0.03, 0.98, 0.94),
            shell(0.62, 1.0, 0.94),
            shell(0.72, 0.96, 0.92),
            shell(0.885, 0.52, 0.90),
            shell(0.97, 0.47, 0.84),
            shell(1.0, 0.38, 0.76),
        ];
        if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
            self.solid(solid, brown);
        }
        // The split windscreen on the slope, and the door windows beside it.
        let on = |x: f32, t: f32| [x, 0.96 - 0.44 * t + 0.008, 0.72 + 0.165 * t + 0.006];
        for (a, c) in [(0.17, 0.485), (0.515, 0.83)] {
            let ring = [
                on(a + 0.03, 0.14),
                on(c - 0.03, 0.14),
                on(c, 0.90),
                on(a, 0.90),
            ]
            .map(|p| self.b.point_at(p));
            self.solid(facing(&ring, [0.0, 0.4, 1.0]), pale);
        }
        for (x, out) in [(0.972, 1.0), (0.028, -1.0)] {
            let ring = [
                [x, 0.52, 0.64],
                [x, 0.52, 0.85],
                [x, 0.76, 0.755],
                [x, 0.76, 0.64],
            ]
            .map(|p| self.b.point_at(p));
            self.solid(facing(&ring, [out, 0.0, 0.0]), pale);
            let rail = [
                [x, 0.60, 0.10],
                [x, 0.60, 0.56],
                [x, 0.625, 0.56],
                [x, 0.625, 0.10],
            ]
            .map(|p| self.b.point_at(p));
            self.solid(facing(&rail, [out, 0.0, 0.0]), swatch::GREY);
        }
        self.taper(
            [0.34, 0.66],
            [0.22, 0.36],
            [0.985, 1.005],
            [0.05; 4],
            swatch::GREY,
        );
        for x in [0.23, 0.77] {
            self.rod([x, 0.31, 0.96], [x, 0.31, 1.012], 0.05, 8, swatch::WHITE);
        }
        self.taper(
            [0.02, 0.98],
            [0.13, 0.18],
            [0.98, 1.01],
            [0.03; 4],
            swatch::CHROME,
        );
        self.taper(
            [0.04, 0.96],
            [0.13, 0.18],
            [0.0, 0.015],
            [0.03; 4],
            swatch::CHROME,
        );
    }

    /// A wooden wagon wheel at share `(x, z)`: a flat eight-sided rim and four spokes across it.
    fn spoked_wheel(&mut self, x: f32, z: f32, radius: f32) {
        let c = self.b.point_at([x, 0.0, z]);
        let c = [c[0], c[1] + radius * 0.96, c[2]];
        let ring = |r: f32, x: f32| -> Vec<[f32; 3]> {
            (0..8_u8)
                .map(|k| {
                    let (s, o) = (std::f32::consts::TAU * (f32::from(k) + 0.5) / 8.0).sin_cos();
                    [x, c[1] + r * s, c[2] + r * o]
                })
                .collect()
        };
        let (x0, x1) = (c[0] - 0.012, c[0] + 0.012);
        let rings = [
            ring(0.80 * radius, x0),
            ring(radius, x0),
            ring(radius, x1),
            ring(0.80 * radius, x1),
        ];
        let mut solid = Solid::default();
        for pair in rings.windows(2) {
            let outward = |k: usize, j: usize| {
                let quad = [pair[0][k], pair[0][j], pair[1][j], pair[1][k]];
                let mid = [0, 1, 2].map(|a| quad.iter().map(|p| p[a]).sum::<f32>() / 4.0);
                (
                    quad,
                    [
                        (mid[0] - c[0]) * 1000.0,
                        (mid[1] - c[1]) * 0.1,
                        (mid[2] - c[2]) * 0.1,
                    ],
                )
            };
            for k in 0..8 {
                let (quad, out) = outward(k, (k + 1) % 8);
                solid.append(facing(&quad, out));
            }
        }
        for k in 0_u8..2 {
            let (s, o) = (std::f32::consts::FRAC_PI_2 * f32::from(k)).sin_cos();
            let r = 0.86 * radius;
            solid.append(rod(
                [c[0], c[1] - r * s, c[2] - r * o],
                [c[0], c[1] + r * s, c[2] + r * o],
                0.009,
                3,
            ));
        }
        self.solid(solid, swatch::DARK_WOOD);
    }

    fn horse_wagon(&mut self) {
        let wood = swatch::WOOD;
        self.cuboid([0.12, 0.88], [0.52, 0.58], [0.02, 0.56], wood.darker(0.1));
        // Flared side, tail and foot boards.
        for (x0, x1) in [(0.12, 0.03), (0.88, 0.97)] {
            let p = |x: f32, y: f32, z: f32| self.b.point_at([x, y, z]);
            let quad = [
                p(x0, 0.56, 0.02),
                p(x0, 0.56, 0.56),
                p(x1, 0.94, 0.59),
                p(x1, 0.94, 0.0),
            ];
            let n = [x1 - x0, -0.02, 0.0];
            let mut board = facing(&quad, n);
            board.append(facing(
                &quad.map(|q| [q[0] - n[0].signum() * 0.012, q[1], q[2]]),
                [-n[0], 0.02, 0.0],
            ));
            self.solid(board, wood);
        }
        for (z0, z1) in [(0.02, 0.0), (0.56, 0.59)] {
            let p = |x: f32, y: f32, z: f32| self.b.point_at([x, y, z]);
            let quad = [
                p(0.12, 0.56, z0),
                p(0.88, 0.56, z0),
                p(0.95, 0.90, z1),
                p(0.05, 0.90, z1),
            ];
            let out = [0.0, 0.0, z1 - z0];
            let mut board = facing(&quad, out);
            board.append(facing(
                &quad.map(|q| [q[0], q[1], q[2] - out[2].signum() * 0.012]),
                [0.0, 0.0, -out[2]],
            ));
            self.solid(board, wood.darker(0.12));
        }
        self.cuboid([0.06, 0.94], [0.92, 1.0], [0.40, 0.49], wood.lighter(0.15));
        // The tongue, with its crossbar for the harness.
        self.rod(
            [0.5, 0.52, 0.50],
            [0.5, 0.42, 1.0],
            0.016,
            4,
            swatch::DARK_WOOD,
        );
        self.rod(
            [0.28, 0.46, 0.82],
            [0.72, 0.46, 0.82],
            0.012,
            3,
            swatch::DARK_WOOD,
        );
        for z in [0.11, 0.46] {
            for x in [0.02, 0.98] {
                self.spoked_wheel(x, z, 0.44 * self.b.height());
            }
        }
    }
}

impl Recipe for Draft2838 {
    const NAME: &'static str = "draft2838";
    const FLOOR: u32 = 150;
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let (size, frame) = body::heading(site.size, p.front);
        let Ok(b) = Box3::from_size(size) else {
            return;
        };
        let mut d = Draft {
            b,
            detail: site.detail(),
            budget_tris: site.budget,
            pieces: Vec::new(),
        };
        match p.kind {
            Kind::AaTank => d.aa_tank(),
            Kind::TwinGun => d.twin_gun(),
            Kind::Mortar => d.mortar(),
            Kind::MissileCarrier => d.missile_carrier(),
            Kind::Dumper => d.dumper(),
            Kind::Coach => d.coach(),
            Kind::StaticLauncher => d.static_launcher(),
            Kind::WedgeTank => d.wedge_tank(),
            Kind::Minesweeper => d.minesweeper(),
            Kind::StreetSweeper => d.street_sweeper(),
            Kind::AngledCarrier => d.angled_carrier(),
            Kind::StagedMissile => d.staged_missile(),
            Kind::MedicTent => d.medic_tent(),
            Kind::GasTruck => d.gas_truck(),
            Kind::HorseWagon => d.horse_wagon(),
            Kind::CrateTruck => d.crate_truck(),
            Kind::StepVan => d.step_van(),
        }
        let mut budget = site.budget();
        let mut local = Model::new();
        let mut dropped = 0;
        for piece in d.pieces {
            let tris = piece.tris();
            if !local.try_add(&mut budget, piece) {
                dropped += tris;
            }
        }
        if dropped > 0 && std::env::var_os("DRAFT_TRACE").is_some() {
            eprintln!(
                "{:?}: {} drawn, {dropped} over budget {}",
                p.kind,
                local.tris(),
                site.budget
            );
        }
        m.place(&local, frame);
    }
}
