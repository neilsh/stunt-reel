//! Box-proportioned generators for the stock vehicle and military actors (issue #1928 step 8):
//! cars, trucks, trains, ships, tanks, missiles and the like, each built from boxes, lathed
//! bodies and lofted hulls in a unit box, nose toward `+z`, `y` up.
//!
//! A row names one as `vehicle:<kind>:<colour>`, such as `vehicle:sedan:red`; the open-model fit
//! stretches it to the shape's measured box.

use super::open_model::{OpenModelMesh, SmoothTriangle};
use super::open_model_gen::{area_squared, cuboid, gable_roof, loft, prism, tri};
use super::open_model_plane::{DARK, Paint};

/// The vehicle kinds a `vehicle:<kind>:<colour>` row may name.
pub const VEHICLE_KINDS: &[&str] = &[
    "sedan",
    "sports",
    "limo",
    "van",
    "bus",
    "pickup",
    "box_truck",
    "tanker_truck",
    "rig",
    "dump_truck",
    "monster_truck",
    "motorcycle",
    "tractor",
    "dozer",
    "combine",
    "wagon",
    "tank",
    "tank_hull",
    "turret",
    "apc",
    "artillery",
    "field_gun",
    "launcher",
    "missile",
    "missile_up",
    "winged_missile",
    "bomb",
    "warship",
    "liner",
    "tanker_ship",
    "carrier",
    "submarine",
    "sailboat",
    "tall_ship",
    "rowboat",
    "tugboat",
    "riverboat",
    "landing_craft",
    "hovercraft",
    "locomotive",
    "steam_locomotive",
    "box_car",
    "passenger_car",
    "tank_car",
    "flat_car",
    "log_car",
    "caboose",
    "hopper_car",
    "zeppelin",
    "ufo",
    "tent",
    "crane",
    "radar",
    "satellite",
];

/// The colours a `vehicle:<kind>:<colour>` row may name.
pub const VEHICLE_COLOURS: &[&str] = &[
    "white", "grey", "black", "red", "yellow", "tan", "olive", "blue", "green", "sky", "brown",
];

/// Wheels, tracks and tyres: the dark end of the shadow ramp.
const TYRE: Paint = Paint {
    base: 0,
    dim: 1,
    bright: 4,
};

/// Light bodywork and sails: the upper grey ramp.
const WHITE: Paint = Paint {
    base: 32,
    dim: 20,
    bright: 31,
};

/// Bare metal and warship grey.
const GREY: Paint = Paint {
    base: 32,
    dim: 8,
    bright: 20,
};

/// Funnels and stripes: the red ramp.
const RED: Paint = Paint {
    base: 16,
    dim: 5,
    bright: 13,
};

/// Wood: hulls of old ships, wagons and logs.
const BROWN: Paint = Paint {
    base: 128,
    dim: 1,
    bright: 7,
};

/// Windows: the light blue of the sky ramp, as the game's own vehicles glaze theirs.
const GLASS: Paint = Paint {
    base: 224,
    dim: 2,
    bright: 9,
};

/// The palette ramp `colour` names, or `None` for a name not in [`VEHICLE_COLOURS`].
pub(super) fn paint(colour: &str) -> Option<Paint> {
    Some(match colour {
        "white" => WHITE,
        "grey" => GREY,
        "black" => Paint {
            base: 0,
            dim: 3,
            bright: 8,
        },
        "red" => RED,
        "yellow" => Paint {
            base: 64,
            dim: 8,
            bright: 18,
        },
        "tan" => Paint {
            base: 64,
            dim: 10,
            bright: 24,
        },
        "olive" => Paint {
            base: 96,
            dim: 6,
            bright: 20,
        },
        "blue" => Paint {
            base: 136,
            dim: 0,
            bright: 7,
        },
        "green" => Paint {
            base: 168,
            dim: 1,
            bright: 7,
        },
        "sky" => Paint {
            base: 224,
            dim: 3,
            bright: 12,
        },
        "brown" => BROWN,
        _ => return None,
    })
}

/// The mesh of a `vehicle:<kind>:<colour>` name, or `None` when it names no kind or colour.
#[must_use]
pub(super) fn vehicle_mesh(name: &str) -> Option<OpenModelMesh> {
    let mut words = name.split(':');
    if words.next() != Some("vehicle") {
        return None;
    }
    let kind = words.next()?;
    let p = paint(words.next()?)?;
    if words.next().is_some() {
        return None;
    }
    let mut m = OpenModelMesh::default();
    let mesh = &mut m;
    match kind {
        "sedan" => car(mesh, p, 0.55, (0.28, 0.68)),
        "sports" => car(mesh, p, 0.45, (0.30, 0.60)),
        "limo" => car(mesh, p, 0.55, (0.20, 0.75)),
        "van" => van(mesh, p),
        "bus" => bus(mesh, p),
        "pickup" => pickup(mesh, p),
        "box_truck" => truck(mesh, p, Load::Box),
        "tanker_truck" => truck(mesh, p, Load::Tank),
        "rig" => rig(mesh, p),
        "dump_truck" => truck(mesh, p, Load::Bin),
        "monster_truck" => monster_truck(mesh, p),
        "motorcycle" => motorcycle(mesh, p),
        "tractor" => tractor(mesh, p),
        "dozer" => dozer(mesh, p),
        "combine" => combine(mesh, p),
        "wagon" => wagon(mesh, p),
        "tank" => tank(mesh, p),
        "tank_hull" => tank_hull(mesh, p),
        "turret" => turret(mesh, p),
        "apc" => apc(mesh, p),
        "artillery" => artillery(mesh, p),
        "field_gun" => field_gun(mesh, p),
        "launcher" => launcher(mesh, p),
        "missile" => missile(mesh, p, 0.26, Axis::Z),
        "missile_up" => missile(mesh, p, 0.42, Axis::Y),
        "winged_missile" => winged_missile(mesh, p),
        "bomb" => missile(mesh, p, 0.36, Axis::Z),
        "warship" => warship(mesh, p),
        "liner" => liner(mesh, p),
        "tanker_ship" => tanker_ship(mesh, p),
        "carrier" => carrier(mesh, p),
        "submarine" => submarine(mesh, p),
        "sailboat" => sailboat(mesh, p),
        "tall_ship" => tall_ship(mesh, p),
        "rowboat" => hull(mesh, 1.0, p, BROWN),
        "tugboat" => tugboat(mesh, p),
        "riverboat" => riverboat(mesh, p),
        "landing_craft" => landing_craft(mesh, p),
        "hovercraft" => hovercraft(mesh, p),
        "locomotive" => locomotive(mesh, p),
        "steam_locomotive" => steam_locomotive(mesh, p),
        "box_car" => box_car(mesh, p),
        "passenger_car" => passenger_car(mesh, p),
        "tank_car" => tank_car(mesh, p),
        "flat_car" => flat_car(mesh, p),
        "log_car" => log_car(mesh, p),
        "caboose" => caboose(mesh, p),
        "hopper_car" => hopper_car(mesh, p),
        "zeppelin" => zeppelin(mesh, p),
        "ufo" => ufo(mesh, p),
        "tent" => tent(mesh, p),
        "crane" => crane(mesh, p),
        "radar" => radar(mesh, p),
        "satellite" => satellite(mesh, p),
        _ => return None,
    }
    // The fit turns a mesh whose `x` span is not shorter than its `z` span a quarter turn, so
    // each kind is spread over the unit box with its width a little short of its length.
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for corner in m.triangles.iter().flat_map(|(corners, _)| corners) {
        for ((l, h), &v) in lo.iter_mut().zip(hi.iter_mut()).zip(corner) {
            *l = l.min(v);
            *h = h.max(v);
        }
    }
    let span = [NARROW, 1.0, 1.0];
    // A normal stretches by the inverse of its axis's scale.
    let [ix, iy, iz] = [0, 1, 2].map(|i| {
        let along = |v: [f32; 3]| v.get(i).copied().unwrap_or(1.0);
        (along(hi) - along(lo)) / along(span)
    });
    for s in &mut m.smooth {
        s.normals = s.normals.map(|[x, y, z]| unit([x * ix, y * iy, z * iz]));
    }
    for (corners, _) in &mut m.triangles {
        for corner in corners {
            for (((v, l), h), s) in corner.iter_mut().zip(lo).zip(hi).zip(span) {
                *v = (*v - l) / (h - l).max(1e-6) * s;
            }
        }
    }
    Some(m)
}

/// The share of its `z` length a vehicle's width is scaled to before the fit stretches it back.
const NARROW: f32 = 0.98;

/// The axis a lathed body runs along.
#[derive(Clone, Copy)]
enum Axis {
    Y,
    Z,
}

/// What a truck carries behind its cab.
#[derive(Clone, Copy)]
enum Load {
    Box,
    Tank,
    Bin,
}

/// Sides of a lathed body.
const SIDES: usize = 14;

/// Appends a round wheel with a hub each side, `height` across, centred at length `z`.
fn axle(mesh: &mut OpenModelMesh, z: f32, height: f32) {
    let r = height / 2.0;
    for (x0, x1) in [(0.0, 0.12), (0.88, 1.0)] {
        lathe_x(mesh, (r, z), &[(x0, r, r), (x1, r, r)], TYRE);
        lathe_x(
            mesh,
            (r, z),
            &[
                (x0 - 0.004, r * 0.45, r * 0.45),
                (x1 + 0.004, r * 0.45, r * 0.45),
            ],
            GREY,
        );
    }
}

/// Appends a track each side, the full length from `z0` to `z1`.
fn tracks(mesh: &mut OpenModelMesh, z0: f32, z1: f32, height: f32) {
    cuboid(mesh, [0.0, 0.0, z0], [0.22, height, z1], TYRE);
    cuboid(mesh, [0.78, 0.0, z0], [1.0, height, z1], TYRE);
}

/// Appends a rounded box from `min` to `max`, centred on `x = 0.5`, its edges rounded by `round`
/// of its smaller half size.
fn rbox(mesh: &mut OpenModelMesh, min: [f32; 3], max: [f32; 3], round: f32, p: Paint) {
    let hw = (max[0] - min[0]) / 2.0;
    rounded_loft(
        mesh,
        &[(min[2], hw, min[1], max[1]), (max[2], hw, min[1], max[1])],
        round,
        p,
    );
}

/// Appends a body from `z0` to `z1`, `bottom` to `top`, half width `hw`, its ends drawn in by
/// `ease` and its edges rounded, as a car's or a cab's shell.
fn shell(
    mesh: &mut OpenModelMesh,
    (z0, z1): (f32, f32),
    (bottom, top): (f32, f32),
    hw: f32,
    ease: f32,
    p: Paint,
) {
    let e = ease * (z1 - z0);
    rounded_loft(
        mesh,
        &[
            (z0, hw - 0.03, bottom + 0.02, top - 0.07),
            (z0 + e, hw, bottom, top),
            (z1 - e, hw, bottom, top),
            (z1, hw - 0.03, bottom + 0.03, top - 0.09),
        ],
        0.45,
        p,
    );
}

/// The car: round wheels, a rounded body of height `body_top`, a glasshouse from `cab.0` to
/// `cab.1` with sloped screens, and a roof.
fn car(mesh: &mut OpenModelMesh, p: Paint, body_top: f32, (z0, z1): (f32, f32)) {
    axle(mesh, 0.18, 0.3);
    axle(mesh, 0.82, 0.3);
    shell(mesh, (0.0, 1.0), (0.14, body_top), 0.44, 0.04, p);
    rounded_loft(
        mesh,
        &[
            (z0, 0.39, body_top - 0.03, body_top),
            (z0 + 0.06, 0.38, body_top - 0.03, 0.9),
            (z1 - 0.07, 0.38, body_top - 0.03, 0.9),
            (z1, 0.39, body_top - 0.03, body_top),
        ],
        0.3,
        GLASS,
    );
    rbox(
        mesh,
        [0.13, 0.88, z0 + 0.06],
        [0.87, 1.0, z1 - 0.07],
        0.6,
        p,
    );
    for x in [0.06, 0.92] {
        cuboid(
            mesh,
            [x, body_top - 0.12, 0.985],
            [x + 0.02, body_top - 0.05, 1.0],
            WHITE,
        );
    }
}

/// The van: a tall rounded body with a short bonnet, side windows and a windscreen.
fn van(mesh: &mut OpenModelMesh, p: Paint) {
    axle(mesh, 0.18, 0.3);
    axle(mesh, 0.8, 0.3);
    rounded_loft(
        mesh,
        &[
            (0.0, 0.42, 0.16, 0.94),
            (0.03, 0.44, 0.14, 1.0),
            (0.8, 0.44, 0.14, 1.0),
            (0.88, 0.44, 0.14, 0.62),
            (0.98, 0.44, 0.14, 0.55),
            (1.0, 0.41, 0.17, 0.5),
        ],
        0.35,
        p,
    );
    side_windows(mesh, 3, (0.1, 0.78), (0.6, 0.85));
    cuboid(mesh, [0.12, 0.6, 0.8], [0.88, 0.88, 0.86], GLASS);
}

/// The bus: a long rounded body with a row of windows and a windscreen.
fn bus(mesh: &mut OpenModelMesh, p: Paint) {
    for z in [0.15, 0.85] {
        axle(mesh, z, 0.22);
    }
    shell(mesh, (0.0, 0.99), (0.1, 1.0), 0.44, 0.02, p);
    side_windows(mesh, 8, (0.04, 0.96), (0.55, 0.85));
    cuboid(mesh, [0.12, 0.45, 0.975], [0.88, 0.85, 1.0], GLASS);
}

/// The pickup: a low body, a rounded cab mid-way and an open bed behind it.
fn pickup(mesh: &mut OpenModelMesh, p: Paint) {
    axle(mesh, 0.18, 0.3);
    axle(mesh, 0.82, 0.3);
    shell(mesh, (0.0, 1.0), (0.14, 0.5), 0.44, 0.03, p);
    rounded_loft(
        mesh,
        &[
            (0.45, 0.42, 0.48, 1.0),
            (0.66, 0.42, 0.48, 1.0),
            (0.74, 0.42, 0.48, 0.6),
        ],
        0.35,
        p,
    );
    cuboid(mesh, [0.12, 0.62, 0.67], [0.88, 0.9, 0.725], GLASS);
    side_windows(mesh, 1, (0.5, 0.66), (0.62, 0.88));
    cuboid(mesh, [0.12, 0.45, 0.04], [0.88, 0.52, 0.42], TYRE);
}

/// Appends a rounded truck cab from `z0` to the front, with a windscreen and side windows.
fn cab(mesh: &mut OpenModelMesh, z0: f32, top: f32, p: Paint) {
    rounded_loft(
        mesh,
        &[
            (z0, 0.44, 0.12, top),
            (0.97, 0.44, 0.12, top),
            (1.0, 0.42, 0.14, top - 0.06),
        ],
        0.3,
        p,
    );
    cuboid(mesh, [0.1, top - 0.3, 0.97], [0.9, top - 0.08, 1.0], GLASS);
    side_windows(mesh, 1, (z0 + 0.02, 0.96), (top - 0.3, top - 0.08));
}

/// The truck: a chassis, a cab at the front and `load` behind.
fn truck(mesh: &mut OpenModelMesh, p: Paint, load: Load) {
    for z in [0.12, 0.3, 0.86] {
        axle(mesh, z, 0.26);
    }
    cuboid(mesh, [0.1, 0.12, 0.0], [0.9, 0.3, 0.8], TYRE);
    cab(mesh, 0.78, 0.78, p);
    match load {
        Load::Box => rbox(mesh, [0.04, 0.28, 0.0], [0.96, 1.0, 0.75], 0.15, p),
        Load::Tank => lathe_z(
            mesh,
            (0.5, 0.62),
            &[
                (0.02, 0.3, 0.25),
                (0.05, 0.46, 0.38),
                (0.71, 0.46, 0.38),
                (0.74, 0.3, 0.25),
            ],
            WHITE,
        ),
        Load::Bin => {
            rbox(mesh, [0.04, 0.3, 0.0], [0.96, 0.9, 0.74], 0.1, GREY);
            rbox(mesh, [0.1, 0.88, 0.04], [0.9, 1.0, 0.7], 0.8, BROWN);
        }
    }
}

/// The tractor-trailer: a cab up front and a long box trailer.
fn rig(mesh: &mut OpenModelMesh, p: Paint) {
    for z in [0.05, 0.12, 0.78, 0.92] {
        axle(mesh, z, 0.22);
    }
    cab(mesh, 0.84, 0.8, p);
    cuboid(mesh, [0.1, 0.12, 0.7], [0.9, 0.3, 0.86], TYRE);
    rbox(mesh, [0.04, 0.26, 0.0], [0.96, 1.0, 0.82], 0.12, WHITE);
}

/// The monster truck: a rounded pickup body high on four big wheels.
fn monster_truck(mesh: &mut OpenModelMesh, p: Paint) {
    axle(mesh, 0.2, 0.55);
    axle(mesh, 0.8, 0.55);
    shell(mesh, (0.02, 0.98), (0.35, 0.72), 0.36, 0.04, p);
    rbox(mesh, [0.16, 0.7, 0.4], [0.84, 0.95, 0.68], 0.3, GLASS);
    rbox(mesh, [0.18, 0.93, 0.42], [0.82, 1.0, 0.66], 0.6, p);
}

/// The motorcycle and rider: two thin round wheels, a tank, a rider and wide handlebars.
fn motorcycle(mesh: &mut OpenModelMesh, p: Paint) {
    for z in [0.15, 0.85] {
        lathe_x(
            mesh,
            (0.225, z),
            &[(0.44, 0.15, 0.15), (0.56, 0.15, 0.15)],
            TYRE,
        );
        lathe_x(
            mesh,
            (0.225, z),
            &[(0.43, 0.22, 0.22), (0.57, 0.22, 0.22)],
            TYRE,
        );
    }
    lathe_z(
        mesh,
        (0.5, 0.42),
        &[(0.2, 0.06, 0.08), (0.5, 0.08, 0.12), (0.8, 0.06, 0.08)],
        p,
    );
    rbox(mesh, [0.32, 0.5, 0.3], [0.68, 0.88, 0.52], 0.5, DARK);
    lathe_y(
        mesh,
        (0.5, 0.42),
        &[(0.86, 0.06, 0.06), (0.93, 0.08, 0.08), (1.0, 0.04, 0.04)],
        DARK,
    );
    cuboid(mesh, [0.0, 0.62, 0.68], [1.0, 0.67, 0.72], TYRE);
}

/// The farm tractor: big rear wheels, small front ones, a bonnet and a glazed cab.
fn tractor(mesh: &mut OpenModelMesh, p: Paint) {
    axle(mesh, 0.22, 0.75);
    axle(mesh, 0.85, 0.4);
    shell(mesh, (0.3, 1.0), (0.22, 0.6), 0.25, 0.05, p);
    rbox(mesh, [0.2, 0.3, 0.05], [0.8, 0.95, 0.42], 0.2, GLASS);
    rbox(mesh, [0.18, 0.93, 0.03], [0.82, 1.0, 0.44], 0.6, p);
    lathe_y(
        mesh,
        (0.5, 0.8),
        &[(0.6, 0.03, 0.03), (0.9, 0.03, 0.03)],
        DARK,
    );
}

/// The bulldozer: tracks, a body, a cab and a blade at the front.
fn dozer(mesh: &mut OpenModelMesh, p: Paint) {
    tracks(mesh, 0.05, 0.82, 0.3);
    cuboid(mesh, [0.15, 0.2, 0.1], [0.85, 0.6, 0.78], p);
    cuboid(mesh, [0.25, 0.6, 0.1], [0.75, 0.94, 0.45], GLASS);
    cuboid(mesh, [0.23, 0.94, 0.08], [0.77, 1.0, 0.47], p);
    cuboid(mesh, [0.0, 0.0, 0.9], [1.0, 0.5, 1.0], DARK);
    cuboid(mesh, [0.2, 0.15, 0.78], [0.8, 0.25, 0.9], DARK);
}

/// The combine harvester: a tall body, a cab and a wide header at the front.
fn combine(mesh: &mut OpenModelMesh, p: Paint) {
    axle(mesh, 0.2, 0.4);
    axle(mesh, 0.62, 0.5);
    cuboid(mesh, [0.15, 0.2, 0.05], [0.85, 0.85, 0.75], p);
    cuboid(mesh, [0.3, 0.6, 0.62], [0.7, 1.0, 0.82], GLASS);
    cuboid(mesh, [0.0, 0.05, 0.84], [1.0, 0.35, 1.0], p);
}

/// The wagon: wheels, a wooden bed and an arched cover.
fn wagon(mesh: &mut OpenModelMesh, p: Paint) {
    axle(mesh, 0.18, 0.35);
    axle(mesh, 0.78, 0.35);
    cuboid(mesh, [0.08, 0.25, 0.0], [0.92, 0.45, 0.9], BROWN);
    cuboid(mesh, [0.45, 0.25, 0.9], [0.55, 0.32, 1.0], BROWN);
    tube_z(mesh, (0.5, 0.55), (0.42, 0.45), (0.05, 0.85), p);
}

/// The battle tank: tracks, a hull, a turret and a gun toward `+z`.
fn tank(mesh: &mut OpenModelMesh, p: Paint) {
    tracks(mesh, 0.0, 0.78, 0.35);
    cuboid(mesh, [0.1, 0.15, 0.02], [0.9, 0.55, 0.76], p);
    cuboid(mesh, [0.25, 0.55, 0.2], [0.75, 1.0, 0.58], p);
    cuboid(mesh, [0.46, 0.68, 0.58], [0.54, 0.78, 1.0], p);
}

/// The tank hull alone, for a body whose turret is its own shape: tracks and a low hull.
fn tank_hull(mesh: &mut OpenModelMesh, p: Paint) {
    tracks(mesh, 0.0, 1.0, 0.6);
    cuboid(mesh, [0.1, 0.3, 0.03], [0.9, 1.0, 0.97], p);
}

/// The turret alone, for a turret carried as its own shape: a block and a long gun toward `+z`.
fn turret(mesh: &mut OpenModelMesh, p: Paint) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 1.0, 0.4], p);
    cuboid(mesh, [0.4, 0.3, 0.4], [0.6, 0.6, 1.0], p);
}

/// The armoured carrier: tracks, a tall box hull, a small turret and gun.
fn apc(mesh: &mut OpenModelMesh, p: Paint) {
    tracks(mesh, 0.02, 0.92, 0.35);
    cuboid(mesh, [0.08, 0.15, 0.0], [0.92, 0.82, 0.94], p);
    cuboid(mesh, [0.38, 0.82, 0.45], [0.62, 1.0, 0.65], p);
    cuboid(mesh, [0.48, 0.88, 0.65], [0.52, 0.94, 1.0], DARK);
}

/// The self-propelled gun: tracks, a hull, a big turret at the back and a long gun.
fn artillery(mesh: &mut OpenModelMesh, p: Paint) {
    tracks(mesh, 0.0, 0.62, 0.35);
    cuboid(mesh, [0.1, 0.15, 0.0], [0.9, 0.5, 0.6], p);
    cuboid(mesh, [0.15, 0.5, 0.04], [0.85, 1.0, 0.45], p);
    cuboid(mesh, [0.45, 0.7, 0.45], [0.55, 0.8, 1.0], p);
}

/// The towed gun: two wheels, a trail, a shield and a barrel.
fn field_gun(mesh: &mut OpenModelMesh, p: Paint) {
    cuboid(mesh, [0.0, 0.0, 0.3], [0.15, 0.45, 0.48], TYRE);
    cuboid(mesh, [0.85, 0.0, 0.3], [1.0, 0.45, 0.48], TYRE);
    cuboid(mesh, [0.4, 0.05, 0.0], [0.6, 0.25, 0.4], p);
    cuboid(mesh, [0.12, 0.2, 0.42], [0.88, 0.8, 0.48], p);
    cuboid(mesh, [0.44, 0.45, 0.3], [0.56, 0.6, 1.0], p);
    cuboid(mesh, [0.38, 0.4, 0.3], [0.62, 1.0, 0.4], p);
}

/// The missile launcher truck: a chassis, a cab and a rack of canisters behind it.
fn launcher(mesh: &mut OpenModelMesh, p: Paint) {
    for z in [0.12, 0.32, 0.85] {
        axle(mesh, z, 0.28);
    }
    cuboid(mesh, [0.1, 0.12, 0.0], [0.9, 0.35, 0.8], p);
    cuboid(mesh, [0.06, 0.12, 0.78], [0.94, 0.7, 1.0], p);
    cuboid(mesh, [0.08, 0.45, 0.97], [0.92, 0.65, 1.0], GLASS);
    cuboid(mesh, [0.1, 0.35, 0.02], [0.9, 1.0, 0.74], GREY);
    cuboid(mesh, [0.12, 0.4, 0.74], [0.88, 0.95, 0.76], DARK);
}

/// The missile or bomb: a lathed body of `radius` with a pointed nose and cruciform fins at the
/// tail, along `axis`.
fn missile(mesh: &mut OpenModelMesh, p: Paint, radius: f32, axis: Axis) {
    let profile = [
        (0.0, 0.7),
        (0.05, 1.0),
        (0.8, 1.0),
        (0.93, 0.6),
        (1.0, 0.08),
    ]
    .map(|(t, r)| (t, radius * r, radius * r));
    let fin = |mesh: &mut OpenModelMesh, a: [f32; 3], b: [f32; 3]| match axis {
        Axis::Z => cuboid(mesh, a, b, p),
        Axis::Y => cuboid(mesh, [a[0], a[2], a[1]], [b[0], b[2], b[1]], p),
    };
    fin(mesh, [0.0, 0.47, 0.0], [1.0, 0.53, 0.16]);
    fin(mesh, [0.47, 0.0, 0.0], [0.53, 1.0, 0.16]);
    match axis {
        Axis::Z => lathe_z(mesh, (0.5, 0.5), &profile, p),
        Axis::Y => lathe_y(mesh, (0.5, 0.5), &profile, p),
    }
}

/// The winged missile: a slim body with a pointed nose, swept wings mid-way and a tail fin.
fn winged_missile(mesh: &mut OpenModelMesh, p: Paint) {
    let profile = [
        (0.0, 0.06),
        (0.04, 0.08),
        (0.82, 0.08),
        (0.95, 0.04),
        (1.0, 0.01),
    ]
    .map(|(z, r)| (z, r, r * 2.5));
    lathe_z(mesh, (0.5, 0.5), &profile, p);
    let wing = |z: f32| {
        [
            [0.0, 0.48, z],
            [1.0, 0.48, z],
            [1.0, 0.52, z],
            [0.0, 0.52, z],
        ]
    };
    loft(mesh, &[wing(0.3), wing(0.55)], p, p, p);
    cuboid(mesh, [0.49, 0.5, 0.0], [0.51, 1.0, 0.12], p);
    cuboid(mesh, [0.49, 0.0, 0.0], [0.51, 0.5, 0.08], p);
}

/// Appends a ship's hull: a pointed bow at `+z`, a flat stern, the deck at `height`.
fn hull(mesh: &mut OpenModelMesh, height: f32, side: Paint, deck: Paint) {
    let ring = |(z, bottom, top): (f32, f32, f32)| {
        [
            [0.5 - bottom, 0.0, z],
            [0.5 + bottom, 0.0, z],
            [0.5 + top, height, z],
            [0.5 - top, height, z],
        ]
    };
    let rings = [
        (0.0, 0.36, 0.44),
        (0.08, 0.4, 0.5),
        (0.7, 0.4, 0.5),
        (0.9, 0.16, 0.34),
        (1.0, 0.01, 0.05),
    ]
    .map(ring);
    loft(mesh, &rings, side, deck, side);
}

/// The warship: a grey hull, a superstructure, a funnel, a mast and fore and aft turrets.
fn warship(mesh: &mut OpenModelMesh, p: Paint) {
    hull(mesh, 0.4, p, GREY);
    cuboid(mesh, [0.32, 0.4, 0.32], [0.68, 0.62, 0.62], p);
    cuboid(mesh, [0.36, 0.62, 0.48], [0.64, 0.78, 0.6], p);
    prism(mesh, (0.5, 0.4), 0.06, 0.62, 0.82, 8, DARK);
    prism(mesh, (0.5, 0.55), 0.015, 0.78, 1.0, 6, DARK);
    for (z, dir) in [(0.72, 1.0), (0.2, -1.0)] {
        cuboid(mesh, [0.4, 0.4, z], [0.6, 0.5, z + 0.08], p);
        let tip = if dir > 0.0 { z + 0.18 } else { z - 0.1 };
        let (lo, hi) = if dir > 0.0 { (z + 0.08, tip) } else { (tip, z) };
        cuboid(mesh, [0.48, 0.43, lo], [0.52, 0.47, hi], DARK);
    }
}

/// The ocean liner: a dark hull, white decks and red funnels.
fn liner(mesh: &mut OpenModelMesh, p: Paint) {
    hull(mesh, 0.45, p, WHITE);
    cuboid(mesh, [0.12, 0.45, 0.12], [0.88, 0.72, 0.78], WHITE);
    cuboid(mesh, [0.18, 0.72, 0.18], [0.82, 0.82, 0.7], WHITE);
    for z in [0.32, 0.5] {
        prism(mesh, (0.5, z), 0.08, 0.82, 1.0, 8, RED);
    }
}

/// The oil tanker: a long low hull with its bridge and funnel at the stern.
fn tanker_ship(mesh: &mut OpenModelMesh, p: Paint) {
    hull(mesh, 0.5, p, GREY);
    cuboid(mesh, [0.2, 0.5, 0.03], [0.8, 0.85, 0.16], WHITE);
    prism(mesh, (0.5, 0.06), 0.05, 0.85, 1.0, 8, DARK);
    cuboid(mesh, [0.47, 0.5, 0.2], [0.53, 0.56, 0.92], GREY);
}

/// The aircraft carrier: a hull under a full-width flight deck and an island to starboard.
fn carrier(mesh: &mut OpenModelMesh, p: Paint) {
    hull(mesh, 0.45, p, p);
    cuboid(mesh, [0.0, 0.45, 0.0], [1.0, 0.52, 1.0], DARK);
    cuboid(mesh, [0.82, 0.52, 0.42], [0.96, 0.82, 0.6], p);
    prism(mesh, (0.89, 0.5), 0.015, 0.82, 1.0, 6, DARK);
}

/// The submarine: a lathed hull and a sail.
fn submarine(mesh: &mut OpenModelMesh, p: Paint) {
    let profile = [
        (0.0, 0.08),
        (0.1, 0.7),
        (0.25, 1.0),
        (0.85, 1.0),
        (1.0, 0.35),
    ]
    .map(|(z, r)| (z, 0.5 * r, 0.3 * r));
    lathe_z(mesh, (0.5, 0.3), &profile, p);
    cuboid(mesh, [0.44, 0.5, 0.55], [0.56, 1.0, 0.72], p);
    cuboid(mesh, [0.2, 0.28, 0.0], [0.8, 0.32, 0.06], p);
}

/// The sailboat: a small hull, a mast and a white sail.
fn sailboat(mesh: &mut OpenModelMesh, p: Paint) {
    hull(mesh, 0.18, p, BROWN);
    prism(mesh, (0.5, 0.58), 0.015, 0.18, 1.0, 6, DARK);
    cuboid(mesh, [0.49, 0.24, 0.2], [0.51, 0.95, 0.56], WHITE);
}

/// The square-rigger: a wooden hull, three masts and their sails.
fn tall_ship(mesh: &mut OpenModelMesh, p: Paint) {
    hull(mesh, 0.28, p, BROWN);
    cuboid(mesh, [0.25, 0.28, 0.0], [0.75, 0.38, 0.14], p);
    for z in [0.25, 0.5, 0.74] {
        prism(mesh, (0.5, z), 0.012, 0.28, 1.0, 6, DARK);
        for (y0, y1, half) in [(0.38, 0.6, 0.36), (0.64, 0.84, 0.28)] {
            cuboid(
                mesh,
                [0.5 - half, y0, z - 0.03],
                [0.5 + half, y1, z - 0.01],
                WHITE,
            );
        }
    }
}

/// The tugboat: a deep hull, a tall wheelhouse and a funnel.
fn tugboat(mesh: &mut OpenModelMesh, p: Paint) {
    hull(mesh, 0.4, p, BROWN);
    cuboid(mesh, [0.25, 0.4, 0.35], [0.75, 0.72, 0.7], WHITE);
    cuboid(mesh, [0.28, 0.72, 0.5], [0.72, 0.85, 0.68], GLASS);
    prism(mesh, (0.5, 0.42), 0.07, 0.72, 1.0, 8, RED);
}

/// The paddle steamer: a shallow hull, two decks, twin stacks and a stern wheel.
fn riverboat(mesh: &mut OpenModelMesh, p: Paint) {
    hull(mesh, 0.2, p, WHITE);
    cuboid(mesh, [0.1, 0.2, 0.1], [0.9, 0.45, 0.8], WHITE);
    cuboid(mesh, [0.18, 0.45, 0.25], [0.82, 0.62, 0.72], WHITE);
    for x in [0.38, 0.62] {
        prism(mesh, (x, 0.7), 0.04, 0.45, 1.0, 6, DARK);
    }
    cuboid(mesh, [0.2, 0.05, 0.0], [0.8, 0.5, 0.08], RED);
}

/// The landing craft: a box hull with high walls and a bow ramp.
fn landing_craft(mesh: &mut OpenModelMesh, p: Paint) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.45, 0.92], p);
    cuboid(mesh, [0.0, 0.45, 0.0], [0.08, 0.8, 0.92], p);
    cuboid(mesh, [0.92, 0.45, 0.0], [1.0, 0.8, 0.92], p);
    cuboid(mesh, [0.08, 0.0, 0.92], [0.92, 0.8, 1.0], p);
    cuboid(mesh, [0.3, 0.8, 0.02], [0.7, 1.0, 0.18], p);
}

/// The hovercraft: a dark skirt, a body and twin tail fins.
fn hovercraft(mesh: &mut OpenModelMesh, p: Paint) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.25, 1.0], TYRE);
    cuboid(mesh, [0.08, 0.25, 0.05], [0.92, 0.65, 0.95], p);
    cuboid(mesh, [0.2, 0.65, 0.55], [0.8, 0.8, 0.85], GLASS);
    for x in [0.2, 0.75] {
        cuboid(mesh, [x, 0.65, 0.02], [x + 0.05, 1.0, 0.18], p);
    }
}

/// Wheel radius of a rail vehicle's bogie wheels.
const RAIL_WHEEL: f32 = 0.065;

/// Appends a wheel each side, the axle along `x`, centred at height `y` and length `z`.
fn wheel_pair(mesh: &mut OpenModelMesh, (y, z): (f32, f32), radius: f32, p: Paint) {
    for (x0, x1) in [(0.06, 0.15), (0.85, 0.94)] {
        lathe_x(
            mesh,
            (y, z),
            &[(x0, radius, radius), (x1, radius, radius)],
            p,
        );
    }
}

/// Appends a two-axle bogie centred at length `z`: a dark frame and four wheels.
fn bogie(mesh: &mut OpenModelMesh, z: f32) {
    cuboid(mesh, [0.16, 0.05, z - 0.1], [0.84, 0.15, z + 0.1], DARK);
    for dz in [-0.055, 0.055] {
        wheel_pair(mesh, (RAIL_WHEEL, z + dz), RAIL_WHEEL, TYRE);
    }
}

/// Appends two bogies under a rail vehicle.
fn bogies(mesh: &mut OpenModelMesh) {
    for z in [0.15, 0.85] {
        bogie(mesh, z);
    }
}

/// Appends a smooth body lofted along `z` through `(z, half width, bottom, top)` sections
/// centred on `x = 0.5`, each a rectangle whose corners are rounded by `round` of its smaller
/// half size; both ends capped flat.
#[expect(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_precision_loss,
    reason = "ring and section indices stay below the rings' 16 corners and the sections given"
)]
fn rounded_loft(mesh: &mut OpenModelMesh, sections: &[(f32, f32, f32, f32)], round: f32, p: Paint) {
    const ARC: usize = 4;
    let ring = |&(z, half_w, y0, y1): &(f32, f32, f32, f32)| -> Vec<[f32; 3]> {
        let half_h = (y1 - y0) / 2.0;
        let r = round * half_w.min(half_h);
        let yc = y0 + half_h;
        let mut points = Vec::with_capacity(4 * ARC);
        for (corner, (sx, sy)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .into_iter()
            .enumerate()
        {
            for k in 0..ARC {
                #[expect(clippy::cast_precision_loss, reason = "corner and k are below 4")]
                let angle =
                    core::f32::consts::FRAC_PI_2 * (corner as f32 + k as f32 / (ARC - 1) as f32);
                let (sin, cos) = angle.sin_cos();
                points.push([
                    0.5 + sx * (half_w - r) + r * cos,
                    yc + sy * (half_h - r) + r * sin,
                    z,
                ]);
            }
        }
        points
    };
    let rings: Vec<Vec<[f32; 3]>> = sections.iter().map(ring).collect();
    let n = 4 * ARC;
    let at = |s: usize, i: usize| rings[s][i % n];
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let face = |s: usize, i: usize| -> [f32; 3] {
        let d1 = sub(at(s + 1, i + 1), at(s, i));
        let d2 = sub(at(s + 1, i), at(s, i + 1));
        cross(d1, d2)
    };
    let normal = |s: usize, i: usize| -> [f32; 3] {
        let mut sum = [0.0; 3];
        for fs in [s.checked_sub(1), (s + 1 < rings.len()).then_some(s)]
            .into_iter()
            .flatten()
        {
            for fi in [i + n - 1, i] {
                let f = face(fs, fi % n);
                sum = [sum[0] + f[0], sum[1] + f[1], sum[2] + f[2]];
            }
        }
        unit(sum)
    };
    for s in 0..rings.len().saturating_sub(1) {
        for i in 0..n {
            let corners = [at(s, i), at(s, i + 1), at(s + 1, i + 1), at(s + 1, i)];
            let normals = [
                normal(s, i),
                normal(s, (i + 1) % n),
                normal(s + 1, (i + 1) % n),
                normal(s + 1, i),
            ];
            smooth_quad(mesh, corners, normals, p);
        }
    }
    if let (Some(first), Some(last)) = (rings.first(), rings.last()) {
        let centre = |r: &[[f32; 3]]| {
            let k = 1.0 / r.len() as f32;
            r.iter().fold([0.0; 3], |c, q| {
                [c[0] + q[0] * k, c[1] + q[1] * k, c[2] + q[2] * k]
            })
        };
        let (c0, c1) = (centre(first), centre(last));
        for i in 0..n {
            let j = (i + 1) % n;
            if area_squared([c0, first[j], first[i]]) > 0.0 {
                tri(mesh, c0, first[j], first[i], p);
            }
            if area_squared([c1, last[i], last[j]]) > 0.0 {
                tri(mesh, c1, last[i], last[j], p);
            }
        }
    }
}

/// A rail vehicle's body between its ends, `(z, half width, bottom, top)`, with ends rounded in
/// by `nose` at the front and `tail` at the back.
fn rail_body(top: f32, nose: f32, tail: f32) -> Vec<(f32, f32, f32, f32)> {
    let (y0, hw) = (0.14, 0.47);
    let end = |z: f32, k: f32| (z, hw - 0.06 * k, y0 + 0.06 * k, top - 0.12 * k);
    vec![
        end(0.0, tail),
        end(0.015, tail * 0.45),
        (0.04, hw, y0, top),
        (0.96, hw, y0, top),
        end(0.985, nose * 0.45),
        end(1.0, nose),
    ]
}

/// Appends a row of `count` window panes each side between lengths `z0` and `z1`, from height
/// `y0` to `y1`.
fn side_windows(mesh: &mut OpenModelMesh, count: u8, (z0, z1): (f32, f32), (y0, y1): (f32, f32)) {
    let pitch = (z1 - z0) / f32::from(count);
    for k in 0..count {
        let z = z0 + pitch * f32::from(k);
        cuboid(
            mesh,
            [0.025, y0, z + pitch * 0.15],
            [0.975, y1, z + pitch * 0.85],
            GLASS,
        );
    }
}

/// The diesel or electric locomotive: a long body with a rounded cab nose, a windscreen, cab
/// windows, side grilles and a roof hatch.
fn locomotive(mesh: &mut OpenModelMesh, p: Paint) {
    bogies(mesh);
    let mut body = rail_body(0.9, 0.0, 0.5);
    body.truncate(3);
    body.extend([
        (0.84, 0.47, 0.14, 0.9),
        (0.93, 0.45, 0.14, 0.86),
        (0.98, 0.41, 0.16, 0.74),
        (0.995, 0.36, 0.2, 0.6),
    ]);
    rounded_loft(mesh, &body, 0.35, p);
    cuboid(mesh, [0.2, 0.46, 0.975], [0.8, 0.66, 0.998], GLASS);
    side_windows(mesh, 1, (0.8, 0.91), (0.56, 0.76));
    for k in 0..3u8 {
        let z = 0.2 + 0.17 * f32::from(k);
        cuboid(mesh, [0.025, 0.4, z], [0.975, 0.62, z + 0.12], DARK);
    }
    rounded_loft(
        mesh,
        &[(0.15, 0.32, 0.85, 0.94), (0.7, 0.32, 0.85, 0.94)],
        0.6,
        GREY,
    );
    cuboid(mesh, [0.44, 0.2, 0.994], [0.56, 0.28, 1.0], WHITE);
}

/// The steam locomotive: a frame, a round boiler with a smokebox front, a chimney and a dome,
/// big driving wheels and a cab at the back.
fn steam_locomotive(mesh: &mut OpenModelMesh, p: Paint) {
    cuboid(mesh, [0.12, 0.14, 0.0], [0.88, 0.3, 1.0], DARK);
    for z in [0.38, 0.56, 0.74] {
        wheel_pair(mesh, (0.14, z), 0.14, TYRE);
    }
    wheel_pair(mesh, (RAIL_WHEEL, 0.92), RAIL_WHEEL, TYRE);
    wheel_pair(mesh, (RAIL_WHEEL, 0.08), RAIL_WHEEL, TYRE);
    lathe_z(
        mesh,
        (0.5, 0.56),
        &[
            (0.28, 0.33, 0.27),
            (0.9, 0.33, 0.27),
            (0.95, 0.31, 0.25),
            (0.985, 0.22, 0.18),
        ],
        p,
    );
    lathe_y(
        mesh,
        (0.5, 0.86),
        &[(0.75, 0.07, 0.07), (0.92, 0.07, 0.07), (1.0, 0.1, 0.1)],
        DARK,
    );
    lathe_y(
        mesh,
        (0.5, 0.58),
        &[(0.78, 0.09, 0.09), (0.86, 0.07, 0.07), (0.9, 0.03, 0.03)],
        p,
    );
    rounded_loft(
        mesh,
        &[(0.02, 0.46, 0.25, 0.9), (0.3, 0.46, 0.25, 0.9)],
        0.15,
        p,
    );
    rounded_loft(
        mesh,
        &[(0.0, 0.5, 0.88, 1.0), (0.32, 0.5, 0.88, 1.0)],
        0.5,
        DARK,
    );
    for z in [0.08, 0.19] {
        cuboid(mesh, [0.03, 0.6, z], [0.97, 0.78, z + 0.08], GLASS);
    }
}

/// The goods wagon: bogies and a closed body of height `top` with rounded roof edges.
fn rail_car(mesh: &mut OpenModelMesh, p: Paint, top: f32) {
    bogies(mesh);
    rounded_loft(mesh, &rail_body(top, 0.2, 0.2), 0.25, p);
}

/// The box wagon: a closed body with a darker sliding door each side.
fn box_car(mesh: &mut OpenModelMesh, p: Paint) {
    rail_car(mesh, p, 1.0);
    cuboid(mesh, [0.025, 0.2, 0.4], [0.975, 0.85, 0.6], DARK);
}

/// The passenger coach: a rounded body with a row of windows and a grey roof.
fn passenger_car(mesh: &mut OpenModelMesh, p: Paint) {
    bogies(mesh);
    rounded_loft(mesh, &rail_body(0.86, 0.3, 0.3), 0.2, p);
    rounded_loft(
        mesh,
        &[(0.03, 0.45, 0.8, 1.0), (0.97, 0.45, 0.8, 1.0)],
        0.9,
        GREY,
    );
    side_windows(mesh, 7, (0.08, 0.92), (0.5, 0.74));
}

/// The tank wagon: a frame and a long horizontal tank with domed ends and a dome on top.
fn tank_car(mesh: &mut OpenModelMesh, p: Paint) {
    bogies(mesh);
    cuboid(mesh, [0.08, 0.12, 0.0], [0.92, 0.24, 1.0], DARK);
    lathe_z(
        mesh,
        (0.5, 0.58),
        &[
            (0.01, 0.22, 0.2),
            (0.04, 0.42, 0.37),
            (0.08, 0.46, 0.4),
            (0.92, 0.46, 0.4),
            (0.96, 0.42, 0.37),
            (0.99, 0.22, 0.2),
        ],
        p,
    );
    lathe_y(mesh, (0.5, 0.5), &[(0.9, 0.08, 0.06), (1.0, 0.06, 0.05)], p);
}

/// The flat wagon: bogies and a deck.
fn flat_car(mesh: &mut OpenModelMesh, p: Paint) {
    bogies(mesh);
    cuboid(mesh, [0.0, 0.12, 0.0], [1.0, 1.0, 1.0], p);
}

/// The log wagon: a flat deck stacked with logs.
fn log_car(mesh: &mut OpenModelMesh, p: Paint) {
    bogies(mesh);
    cuboid(mesh, [0.0, 0.12, 0.0], [1.0, 0.3, 1.0], p);
    for (x, y) in [
        (0.2, 0.45),
        (0.5, 0.45),
        (0.8, 0.45),
        (0.35, 0.8),
        (0.65, 0.8),
    ] {
        tube_z(mesh, (x, y), (0.15, 0.17), (0.02, 0.98), BROWN);
    }
}

/// The caboose: a rounded wagon with a raised, windowed cupola.
fn caboose(mesh: &mut OpenModelMesh, p: Paint) {
    bogies(mesh);
    rounded_loft(mesh, &rail_body(0.78, 0.3, 0.3), 0.2, p);
    rounded_loft(
        mesh,
        &[(0.35, 0.3, 0.72, 1.0), (0.65, 0.3, 0.72, 1.0)],
        0.3,
        p,
    );
    cuboid(mesh, [0.19, 0.84, 0.39], [0.81, 0.94, 0.61], GLASS);
    side_windows(mesh, 2, (0.1, 0.3), (0.45, 0.62));
}

/// The open hopper: a rounded wagon heaped with dark ore.
fn hopper_car(mesh: &mut OpenModelMesh, p: Paint) {
    rail_car(mesh, p, 0.85);
    rounded_loft(
        mesh,
        &[
            (0.06, 0.38, 0.8, 0.9),
            (0.5, 0.38, 0.8, 1.0),
            (0.94, 0.38, 0.8, 0.9),
        ],
        0.8,
        DARK,
    );
}

/// The airship: a lathed envelope, a gondola and cruciform tail fins.
fn zeppelin(mesh: &mut OpenModelMesh, p: Paint) {
    let profile = [
        (0.0, 0.12),
        (0.08, 0.55),
        (0.3, 1.0),
        (0.7, 1.0),
        (0.92, 0.6),
        (1.0, 0.12),
    ]
    .map(|(z, r)| (z, 0.42 * r, 0.4 * r));
    lathe_z(mesh, (0.5, 0.58), &profile, p);
    cuboid(mesh, [0.42, 0.0, 0.5], [0.58, 0.2, 0.68], DARK);
    cuboid(mesh, [0.0, 0.56, 0.04], [1.0, 0.6, 0.18], p);
    cuboid(mesh, [0.48, 0.18, 0.04], [0.52, 1.0, 0.18], p);
}

/// The flying saucer: a lathed disc under a dome.
fn ufo(mesh: &mut OpenModelMesh, p: Paint) {
    let profile = [
        (0.0, 0.18),
        (0.3, 0.5),
        (0.42, 0.5),
        (0.55, 0.3),
        (0.8, 0.22),
        (1.0, 0.06),
    ]
    .map(|(y, r)| (y, r, r));
    lathe_y(mesh, (0.5, 0.5), &profile, p);
}

/// The tent: low walls under a gable roof.
fn tent(mesh: &mut OpenModelMesh, p: Paint) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.35, 1.0], p);
    gable_roof(mesh, [0.0, 0.35, 0.0], [1.0, 1.0, 1.0], p);
}

/// The mobile crane: a tracked base, a cab and a boom raised toward `+z`.
fn crane(mesh: &mut OpenModelMesh, p: Paint) {
    tracks(mesh, 0.0, 0.35, 0.12);
    cuboid(mesh, [0.12, 0.1, 0.0], [0.88, 0.22, 0.36], p);
    cuboid(mesh, [0.2, 0.22, 0.02], [0.8, 0.34, 0.3], p);
    let ring = |z: f32, y: f32| {
        [
            [0.44, y - 0.03, z],
            [0.56, y - 0.03, z],
            [0.56, y + 0.03, z],
            [0.44, y + 0.03, z],
        ]
    };
    loft(mesh, &[ring(0.2, 0.3), ring(1.0, 0.97)], p, p, p);
}

/// The radar truck: a chassis, a cab and a raised dish.
fn radar(mesh: &mut OpenModelMesh, p: Paint) {
    for z in [0.15, 0.8] {
        axle(mesh, z, 0.3);
    }
    cuboid(mesh, [0.08, 0.12, 0.0], [0.92, 0.55, 1.0], p);
    prism(mesh, (0.5, 0.4), 0.04, 0.55, 0.7, 6, DARK);
    cuboid(mesh, [0.05, 0.7, 0.3], [0.95, 1.0, 0.36], GREY);
}

/// The satellite: a body and two wide solar panels.
fn satellite(mesh: &mut OpenModelMesh, p: Paint) {
    cuboid(mesh, [0.3, 0.25, 0.2], [0.7, 0.75, 0.8], p);
    cuboid(mesh, [0.0, 0.48, 0.42], [1.0, 0.52, 0.58], GLASS);
    prism(mesh, (0.5, 0.5), 0.03, 0.75, 1.0, 6, DARK);
    prism(mesh, (0.5, 0.5), 0.05, 0.0, 0.25, 6, DARK);
}

/// Appends a horizontal tube along `z` from `zs.0` to `zs.1`, centred on `(x, y)` with radii
/// `r`, both ends capped.
fn tube_z(
    mesh: &mut OpenModelMesh,
    centre: (f32, f32),
    (rx, ry): (f32, f32),
    (z0, z1): (f32, f32),
    p: Paint,
) {
    lathe_z(mesh, centre, &[(z0, rx, ry), (z1, rx, ry)], p);
}

/// Appends a closed body lathed along `z` about `(x, y)` through `profile`'s `(z, rx, ry)`
/// rings, `z` ascending and every radius above zero.
fn lathe_z(mesh: &mut OpenModelMesh, (x, y): (f32, f32), profile: &[(f32, f32, f32)], p: Paint) {
    // A cyclic turn of the axes keeps the winding: lathe along `y`, then send (x, y, z) to (z, x, y).
    let swapped: Vec<(f32, f32, f32)> = profile.iter().map(|&(t, rx, ry)| (t, ry, rx)).collect();
    lathe(mesh, (y, x), &swapped, p, |[a, b, c]| [c, a, b]);
}

/// Appends a closed body lathed along `x` about `(y, z)` through `profile`'s `(x, ry, rz)`
/// rings, as a wheel on its axle.
fn lathe_x(mesh: &mut OpenModelMesh, (y, z): (f32, f32), profile: &[(f32, f32, f32)], p: Paint) {
    // Lathe along `y`, then send (x, y, z) to (y, z, x), a cyclic turn that keeps the winding.
    let swapped: Vec<(f32, f32, f32)> = profile.iter().map(|&(t, ry, rz)| (t, rz, ry)).collect();
    lathe(mesh, (z, y), &swapped, p, |[a, b, c]| [b, c, a]);
}

/// Appends a closed body lathed along `y` about `(x, z)` through `profile`'s `(y, rx, rz)` rings.
fn lathe_y(mesh: &mut OpenModelMesh, centre: (f32, f32), profile: &[(f32, f32, f32)], p: Paint) {
    lathe(mesh, centre, profile, p, |q| q);
}

/// Appends a closed lathe along `y` about `(x, z)` through `(y, rx, rz)` rings, each corner sent
/// through `map` (which must keep the winding), outward counter-clockwise as `prism`'s are.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "profile indices stay below the profile's length"
)]
fn lathe(
    mesh: &mut OpenModelMesh,
    (x, z): (f32, f32),
    profile: &[(f32, f32, f32)],
    p: Paint,
    map: impl Fn([f32; 3]) -> [f32; 3],
) {
    let ring = |segment: usize, (y, rx, rz): (f32, f32, f32)| -> [f32; 3] {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a segment index below SIDES is exact in f32"
        )]
        let angle = core::f32::consts::TAU * segment as f32 / SIDES as f32;
        let (sin, cos) = angle.sin_cos();
        map([x + rx * cos, y, z + rz * sin])
    };
    // The smooth normal at ring `k`'s corner `segment`: the ellipse's outward normal, tilted by
    // the profile's slope through its neighbouring rings.
    let normal = |segment: usize, k: usize| -> [f32; 3] {
        let (Some(&(_, rx, rz)), Some(&(y0, rx0, rz0)), Some(&(y1, rx1, rz1))) = (
            profile.get(k),
            profile.get(k.saturating_sub(1)),
            profile.get((k + 1).min(profile.len().saturating_sub(1))),
        ) else {
            return [0.0, 1.0, 0.0];
        };
        #[expect(
            clippy::cast_precision_loss,
            reason = "a segment index below SIDES is exact in f32"
        )]
        let angle = core::f32::consts::TAU * segment as f32 / SIDES as f32;
        let (sin, cos) = angle.sin_cos();
        let rise = (y1 - y0).max(1e-6);
        let slope = ((rx1 - rx0) * cos.abs() + (rz1 - rz0) * sin.abs()) / rise;
        map(unit([
            cos / rx.max(1e-6),
            -slope / rx.max(rz).max(1e-6),
            sin / rz.max(1e-6),
        ]))
    };
    let around = || (0..SIDES).zip((1..SIDES).chain(core::iter::once(0)));
    for (k, (&low, &high)) in profile.iter().zip(profile.iter().skip(1)).enumerate() {
        for (segment, next) in around() {
            let corners = [
                ring(segment, low),
                ring(segment, high),
                ring(next, high),
                ring(next, low),
            ];
            let normals = [
                normal(segment, k),
                normal(segment, k + 1),
                normal(next, k + 1),
                normal(next, k),
            ];
            smooth_quad(mesh, corners, normals, p);
        }
    }
    if let (Some(&first), Some(&last)) = (profile.first(), profile.last()) {
        let low_centre = map([x, first.0, z]);
        let high_centre = map([x, last.0, z]);
        for (segment, next) in around() {
            tri(mesh, low_centre, ring(segment, first), ring(next, first), p);
            tri(mesh, high_centre, ring(next, last), ring(segment, last), p);
        }
    }
}

/// Appends the nonzero-area triangles of `corners` on `paint` as [`quad`] does, each also shaded
/// smoothly from the matching `normals`.
fn smooth_quad(mesh: &mut OpenModelMesh, corners: [[f32; 3]; 4], normals: [[f32; 3]; 4], p: Paint) {
    let [a, b, c, d] = corners;
    let [na, nb, nc, nd] = normals;
    for (triangle, normals) in [([a, b, c], [na, nb, nc]), ([a, c, d], [na, nc, nd])] {
        if area_squared(triangle) > 0.0 {
            let [x, y, z] = triangle;
            tri(mesh, x, y, z, p);
            mesh.smooth.push(SmoothTriangle {
                triangle: mesh.triangles.len().saturating_sub(1),
                normals,
                ramp: [
                    p.base.saturating_add(p.dim),
                    p.base.saturating_add(p.bright),
                ],
            });
        }
    }
}

/// `a × b`.
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// `v` scaled to unit length, or `+y` for a zero vector.
fn unit(v: [f32; 3]) -> [f32; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if length > 1e-12 {
        v.map(|c| c / length)
    } else {
        [0.0, 1.0, 0.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every kind in one colour and one kind in every colour.
    fn names() -> Vec<String> {
        let kinds = VEHICLE_KINDS.iter().map(|k| format!("vehicle:{k}:grey"));
        let colours = VEHICLE_COLOURS.iter().map(|c| format!("vehicle:sedan:{c}"));
        kinds.chain(colours).collect()
    }

    #[test]
    fn every_kind_and_colour_gives_a_mesh_in_the_unit_box() {
        for name in names() {
            let mesh = vehicle_mesh(&name).unwrap_or_else(|| panic!("{name} has a mesh"));
            assert!(mesh.triangles.len() >= 12, "{name} has triangles");
            let mut lo = [f32::INFINITY; 3];
            let mut hi = [f32::NEG_INFINITY; 3];
            for (corners, _) in &mesh.triangles {
                for corner in corners {
                    for (axis, &v) in corner.iter().enumerate() {
                        lo[axis] = lo[axis].min(v);
                        hi[axis] = hi[axis].max(v);
                    }
                }
            }
            for axis in 0..3 {
                assert!(
                    lo[axis] >= -1e-5 && hi[axis] <= 1.0 + 1e-5,
                    "{name}: inside the unit box"
                );
                assert!(hi[axis] - lo[axis] > 0.5, "{name}: spans axis {axis}");
            }
        }
    }

    #[test]
    fn green_shades_within_the_dark_green_ramp() {
        let p = paint("green").expect("green has a paint");
        assert!(
            (168..=175).contains(&(p.base + p.dim)),
            "dim end in 168..=175"
        );
        assert!(
            (168..=175).contains(&(p.base + p.bright)),
            "bright end in 168..=175"
        );
    }

    #[test]
    fn a_bad_name_has_no_mesh() {
        for name in [
            "vehicle:sedan",
            "vehicle:sedan:pink",
            "vehicle:hovertank:grey",
            "vehicle:sedan:grey:x",
            "car:sedan:grey",
        ] {
            assert!(vehicle_mesh(name).is_none(), "{name}");
        }
    }

    #[test]
    fn every_kind_is_closed() {
        use std::collections::BTreeMap;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a unit-box coordinate times 1e4 rounds into an i32"
        )]
        let round = |c: [f32; 3]| c.map(|v| (v * 10_000.0).round() as i32);
        for name in names() {
            let mesh = vehicle_mesh(&name).expect("a mesh");
            let mut edges = BTreeMap::new();
            for (corners, _) in &mesh.triangles {
                let [a, b, c] = corners.map(round);
                for (s, e) in [(a, b), (b, c), (c, a)] {
                    let count = edges
                        .entry(if s < e { (s, e) } else { (e, s) })
                        .or_insert(0u32);
                    *count = count.saturating_add(1);
                }
            }
            for (edge, count) in edges {
                assert!(
                    count.is_multiple_of(2),
                    "{name}: edge {edge:?} borders {count}"
                );
            }
        }
    }

    #[test]
    fn no_kind_runs_away_in_triangles() {
        for name in names() {
            let mesh = vehicle_mesh(&name).expect("a mesh");
            assert!(
                mesh.triangles.len() <= 2_000,
                "{name}: {} triangles",
                mesh.triangles.len()
            );
        }
    }

    #[test]
    fn smooth_corners_are_unit_and_lean_with_their_face() {
        for kind in [
            "locomotive",
            "steam_locomotive",
            "passenger_car",
            "tank_car",
            "caboose",
        ] {
            let name = format!("vehicle:{kind}:red");
            let mesh = vehicle_mesh(&name).expect("a mesh");
            assert!(!mesh.smooth.is_empty(), "{name} shades smoothly");
            let generated = super::super::generator_mesh(&name).expect("a generator");
            assert_eq!(generated.corner_normals.len(), generated.triangles.len());
            for n in generated.corner_normals.iter().flatten() {
                let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                assert!(
                    (length - 1.0).abs() < 1e-4,
                    "{name}: unit corner normal {n:?}"
                );
            }
            let mut last = None;
            for s in &mesh.smooth {
                assert!(last < Some(s.triangle), "{name}: smooth triangles ascend");
                last = Some(s.triangle);
                let (corners, _) = mesh.triangles[s.triangle];
                let [a, b, c] = corners;
                let face = cross(
                    [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
                    [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
                );
                for n in s.normals {
                    let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                    assert!((length - 1.0).abs() < 1e-4, "{name}: unit normal");
                    let along = n[0] * face[0] + n[1] * face[1] + n[2] * face[2];
                    assert!(
                        along > -1e-9,
                        "{name}: normal {n:?} faces away from {corners:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn lathed_faces_point_outward() {
        let mut mesh = OpenModelMesh::default();
        tube_z(&mut mesh, (0.5, 0.5), (0.5, 0.5), (0.0, 1.0), GREY);
        for (corners, _) in &mesh.triangles {
            let [a, b, c] = *corners;
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let n = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let mid = [0, 1, 2].map(|i| (a[i] + b[i] + c[i]) / 3.0 - 0.5);
            let out = n[0] * mid[0] + n[1] * mid[1] + n[2] * mid[2];
            assert!(out > 0.0, "{corners:?} faces outward");
        }
    }
}
