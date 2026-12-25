//! Ground vehicles, guns, ordnance and installations in the military catalog (#2524), built with
//! their nose on `+z` in the box's own orientation.
//!
//! A row names the kind, its paint and trim, the side its front faces and its features.
//! The recipe decides every size and place inside the box.
//! Pieces are spent in table order, so a short budget drops the later pieces first.

mod armour;
mod ordnance;
mod sites;

use serde::Deserialize;

use crate::parts::body;
use crate::parts::paint::Paint;
use crate::prelude::*;

/// The military recipe.
#[derive(Clone, Copy, Debug)]
pub struct Military;

/// Which military vehicle a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A desert-camouflage 4x4 with a cabin and, with `roof_gun`, a gun ring and gun.
    Humvee,
    /// An eight-wheeled armoured car with a low, sloped hull.
    ArmouredCar,
    /// A tracked tank hull with a turret and long gun.
    Tank,
    /// A turretless tracked hull: painted tracks, a sloped hull and a striped deck.
    TankHull,
    /// A standalone turret on a ring, with hatch and gun.
    Turret,
    /// A low tracked personnel carrier, optionally carrying a small turret.
    Apc,
    /// A tracked self-propelled howitzer with an elevated barrel and rear spade.
    SpGun,
    /// A field gun on a split trail and two wheels.
    TowedGun,
    /// An older wheeled cannon with solid dark wheels and wooden trail.
    Cannon,
    /// A launcher truck: a low cab-over chassis carrying a hinged rocket rack.
    LauncherTruck,
    /// A tracked vehicle carrying a six-cell launcher rack.
    TrackedLauncher,
    /// A stationary fortress gun on a base plate with a crew booth.
    EmplacedGun,
    /// A medieval catapult's wheeled carriage with a posted cradle.
    CatapultBase,
    /// A medieval catapult's throwing arm with a basket at the nose and a counterweight at the tail.
    CatapultArm,
    /// A free-fall bomb with tail fins and a tail ring.
    Bomb,
    /// A winged missile with a rounded nose in the trim colour.
    CruiseMissile,
    /// A tilted dish on a pedestal.
    RadarDish,
    /// A tilted dish on a mast over a low square equipment hut.
    RadarStation,
    /// A thin missile with two sets of fins, lying along the box.
    Missile,
    /// A missile resting on a launcher with a rail bed and legs.
    RailMissile,
    /// A missile standing on end.
    StandingMissile,
    /// A flat landmine.
    Mine,
    /// A round in flight, pointed at the nose, glowing by day and night.
    Bullet,
    /// A sloped bunker with slits, a door and aerials.
    Bunker,
    /// A tracked anti-air vehicle with four slim raised barrels and a radar dish.
    AaTank,
    /// A tracked carrier with a cab and a raised radar reflector on two leaning legs.
    RadarTruck,
    /// A ridge tent with an entrance awning and guy lines.
    Tent,
    /// A static gun mount holding an empty launch rail or a mortar.
    GunMount,
}

/// What a military row adds to its kind.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// The humvee's roof gun ring and gun, or an APC's roof cupola and gun.
    RoofGun,
    /// Blotches of two darker shades over the vehicle's paint.
    Camo,
    /// The launcher truck's rack raised toward the nose; absent lays it flat on the bed.
    RackRaised,
    /// A turret ring and faceted roof on the armoured-car base variant.
    Base,
    /// A red bar wrapping over the rear edge of a tank turret, or a red square on a turret's rear slope.
    Mark,
    /// A second barrel beside the tank's main gun, or twin barrels on a self-propelled gun.
    TwinGun,
    /// A small turret and short gun on an APC.
    Turret,
    /// Two angled shield panels on a towed gun.
    Shield,
    /// Two missiles carried on a launcher truck.
    Pods,
    /// A two-axle trailer carrying an erector rail.
    TrailerRail,
    /// Two raised cab blocks at an armoured carrier's nose corners.
    SplitCab,
    /// A missile lying along an armoured carrier's centre line, or a long missile on a launcher truck.
    Missile,
    /// A bomb's fins and tail ring in the trim colour.
    RedFins,
    /// A bomb's shoulder band in the trim colour, or a missile's three trim bands and nose.
    Banded,
    /// A bomb standing nose up on its fins.
    Upright,
    /// A missile tilted nose-up.
    Pitched,
    /// A glowing exhaust flame at a missile's tail.
    Flame,
    /// A black octagonal pit under a standing missile.
    Pit,
    /// A standing missile's casing left as an open launch tube.
    Tube,
    /// A short fat standing missile with a flared fin skirt.
    Skirt,
    /// An open well in a tank hull's deck.
    OpenTop,
    /// A white patch with a red cross on a tent's roof.
    Medic,
    /// An empty launch rail raised toward the nose on a gun mount.
    LaunchRail,
    /// A mortar tube on a bipod in a sandbag horseshoe, with an ammunition box and shells.
    Mortar,
    /// A radar dish on a post at the self-propelled gun's tail.
    Radar,
    /// A missile's staged booster casing.
    Booster,
    /// A standing missile without fins or its raceway, with a plain tapered tip.
    Finless,
    /// A standing missile with three tapering stages and a pointed tip.
    Staged,
    /// A tank's wedge bow hull with a short stub gun.
    Wedge,
    /// A tank's gun overhanging the hull from a broad turret with a cupola and roof gun.
    LongGun,
    /// An APC's raised sloped superstructure behind a stepped front, with two thin guns.
    Casemate,
}

/// What a military row says.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which vehicle it is.
    pub kind: Kind,
    /// The vehicle's paint.
    pub paint: Paint,
    /// The second colour, where the kind uses one; defaults to `paint`.
    #[serde(default)]
    pub trim: Option<Paint>,
    /// The side the nose faces; the longer horizontal side when absent.
    #[serde(default)]
    pub front: Option<Side>,
    /// What the vehicle carries.
    #[serde(default)]
    pub features: Vec<Feature>,
}

/// A flat face to blotch: a vertical side face on the plane `x = plane` facing `outward`
/// (`+1` or `-1`), or, with `up`, a level face on the plane `y = plane` facing up.
///
/// `along` is its `z` span in metres and `span` its `y` span (a side face) or `x` span (a
/// level face); `cols` by `rows` is its grid of cells, `cols` along `along`.
struct Panel {
    plane: f32,
    outward: f32,
    up: bool,
    along: [f32; 2],
    span: [f32; 2],
    cols: usize,
    rows: usize,
}

/// One camouflage patch: a triangle of `[across, along]` metres on its panel, in one colour.
struct Slab {
    panel: usize,
    ring: [[f32; 2]; 3],
    colour: Colour,
}

impl Slab {
    /// Lays the patch on the faces of `model` within `reach` metres of its panel's plane, as
    /// [`Model::try_decal`] does.
    fn lay(&self, panels: &[Panel], model: &mut Model, budget: &mut Budget, reach: f32) -> bool {
        let Some(panel) = panels.get(self.panel) else {
            return false;
        };
        // The frame's `u` cross `v` points out of the face; `(s, t)` are metres.
        let (o, u, v) = if panel.up {
            ([0.0, panel.plane, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0])
        } else {
            let along = [0.0, 0.0, -panel.outward];
            ([panel.plane, 0.0, 0.0], along, [0.0, 1.0, 0.0])
        };
        let ring = self.ring.map(|[across, along]| {
            if panel.up {
                [across, -along]
            } else {
                [-panel.outward * along, across]
            }
        });
        model.try_decal(budget, &FaceFrame { o, u, v }, reach, &ring, self.colour)
    }
}

/// The paint and trim colours of `p`: trim defaults to paint.
fn colours(p: &Params) -> (Colour, Colour) {
    let paint = p.paint.colour();
    (paint, p.trim.unwrap_or(p.paint).colour())
}

/// Whether `p` carries `feature`.
fn has(p: &Params, feature: Feature) -> bool {
    p.features.contains(&feature)
}

/// The camouflage patches of `panels`, one irregular triangle per kept grid cell.
///
/// Each patch is a triangle inside its own cell, one cell edge as its base and its apex anywhere
/// on the opposite side, so no two patches of a panel overlap and none is a box: the blotches
/// read as angular splinters.
/// Each patch is leaf green or brown, by a coin toss.
fn camo_slabs(panels: &[Panel], rng: &mut Rng) -> Vec<Slab> {
    let mut out = Vec::new();
    for (panel_index, panel) in panels.iter().enumerate() {
        let cell_z = (panel.along[1] - panel.along[0]) / panel.cols.max(1) as f32;
        let cell_y = (panel.span[1] - panel.span[0]) / panel.rows.max(1) as f32;
        if cell_z <= 0.0 || cell_y <= 0.0 {
            continue;
        }
        for row in 0..panel.rows.max(1) {
            for col in 0..panel.cols.max(1) {
                if rng.chance(0.1) {
                    continue;
                }
                // Vary the size and placement within the cell so the paint does not form a
                // regular grid. The margins keep neighbouring patches apart.
                let patch_z = cell_z * rng.range(0.82, 0.98);
                let patch_y = cell_y * rng.range(0.82, 0.98);
                let cell_z0 = panel.along[0] + col as f32 * cell_z;
                let cell_y0 = panel.span[0] + row as f32 * cell_y;
                let (cz0, cy0) = (
                    cell_z0 + rng.range(0.0, cell_z - patch_z),
                    cell_y0 + rng.range(0.0, cell_y - patch_y),
                );
                let (cz1, cy1) = (cz0 + patch_z, cy0 + patch_y);
                // The base along one of the four edges (its ends pulled in at random), the
                // apex on the opposite edge, as (y, z) points.
                let near = rng.range(0.0, 0.2);
                let far = rng.range(0.8, 1.0);
                let apex = rng.range(0.1, 0.9);
                let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
                let edge = 2 * usize::from(rng.chance(0.5)) + usize::from(rng.chance(0.5));
                let points = match edge {
                    0 => [
                        [cy0, lerp(cz0, cz1, near)],
                        [cy0, lerp(cz0, cz1, far)],
                        [cy1, lerp(cz0, cz1, apex)],
                    ],
                    1 => [
                        [cy1, lerp(cz0, cz1, near)],
                        [cy1, lerp(cz0, cz1, far)],
                        [cy0, lerp(cz0, cz1, apex)],
                    ],
                    2 => [
                        [lerp(cy0, cy1, near), cz0],
                        [lerp(cy0, cy1, far), cz0],
                        [lerp(cy0, cy1, apex), cz1],
                    ],
                    _ => [
                        [lerp(cy0, cy1, near), cz1],
                        [lerp(cy0, cy1, far), cz1],
                        [lerp(cy0, cy1, apex), cz0],
                    ],
                };
                let colour = if rng.chance(0.5) {
                    swatch::FOLIAGE
                } else {
                    swatch::ROOF_WOOD
                };
                out.push(Slab {
                    panel: panel_index,
                    ring: points,
                    colour,
                });
            }
        }
    }
    out
}

/// The row name of `kind`.
fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Humvee => "humvee",
        Kind::ArmouredCar => "armoured_car",
        Kind::Tank => "tank",
        Kind::TankHull => "tank_hull",
        Kind::Turret => "turret",
        Kind::Apc => "apc",
        Kind::SpGun => "sp_gun",
        Kind::TowedGun => "towed_gun",
        Kind::Cannon => "cannon",
        Kind::LauncherTruck => "launcher_truck",
        Kind::TrackedLauncher => "tracked_launcher",
        Kind::EmplacedGun => "emplaced_gun",
        Kind::CatapultBase => "catapult_base",
        Kind::CatapultArm => "catapult_arm",
        Kind::Bomb => "bomb",
        Kind::CruiseMissile => "cruise_missile",
        Kind::RadarDish => "radar_dish",
        Kind::RadarStation => "radar_station",
        Kind::Missile => "missile",
        Kind::RailMissile => "rail_missile",
        Kind::StandingMissile => "standing_missile",
        Kind::Mine => "mine",
        Kind::Bullet => "bullet",
        Kind::Bunker => "bunker",
        Kind::AaTank => "aa_tank",
        Kind::RadarTruck => "radar_truck",
        Kind::Tent => "tent",
        Kind::GunMount => "gun_mount",
    }
}

impl Recipe for Military {
    const NAME: &'static str = "military";
    // The launcher truck's core at the 8-facet tier this budget selects (site.detail):
    // chassis 12 tris + cab about 36 + five axles of 128 tris each (two 8-side wheels at
    // 4*8-4 = 28 tris a rod, tyre and hub, plus a 16-tri axle rod) + rack 12 is about 700.
    const FLOOR: u32 = 700;
    const FIT: FitMode = FitMode::Exact;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let (local_size, frame) = body::heading(site.size, p.front);
        let Ok(local_box) = Box3::from_size(local_size) else {
            return;
        };
        let mut budget = site.budget();
        let mut local = Model::new();
        match p.kind {
            Kind::Humvee => armour::humvee(p, site, local_box, &mut budget, &mut local),
            Kind::ArmouredCar => {
                armour::armoured_car(p, site, local_box, &mut budget, &mut local);
            }
            Kind::Tank => armour::tank(p, site, local_box, &mut budget, &mut local),
            Kind::TankHull => armour::tank_hull(p, site, local_box, &mut budget, &mut local),
            Kind::Turret => armour::turret(p, site, local_box, &mut budget, &mut local),
            Kind::Apc => armour::apc(p, site, local_box, &mut budget, &mut local),
            Kind::SpGun => armour::sp_gun(p, site, local_box, &mut budget, &mut local),
            Kind::TowedGun => armour::towed_gun(p, site, local_box, &mut budget, &mut local),
            Kind::Cannon => armour::cannon(p, site, local_box, &mut budget, &mut local),
            Kind::LauncherTruck => {
                armour::launcher_truck(p, site, local_box, &mut budget, &mut local);
            }
            Kind::TrackedLauncher => {
                armour::tracked_launcher(p, site, local_box, &mut budget, &mut local);
            }
            Kind::EmplacedGun => {
                armour::emplaced_gun(p, site, local_box, &mut budget, &mut local);
            }
            Kind::CatapultBase => {
                armour::catapult_base(p, site, local_box, &mut budget, &mut local);
            }
            Kind::CatapultArm => {
                armour::catapult_arm(p, site, local_box, &mut budget, &mut local);
            }
            Kind::Bomb => ordnance::bomb(p, local_box, &mut budget, &mut local),
            Kind::CruiseMissile => {
                ordnance::cruise_missile(p, local_box, &mut budget, &mut local);
            }
            Kind::RadarDish => sites::radar_dish(p, site, local_box, &mut budget, &mut local),
            Kind::RadarStation => sites::radar_station(p, local_box, &mut budget, &mut local),
            Kind::Missile => ordnance::missile(p, local_box, &mut budget, &mut local),
            Kind::RailMissile => ordnance::rail_missile(p, local_box, &mut budget, &mut local),
            Kind::StandingMissile => {
                ordnance::standing_missile(p, local_box, &mut budget, &mut local);
            }
            Kind::Mine => ordnance::mine(p, local_box, &mut budget, &mut local),
            Kind::Bullet => ordnance::bullet(p, local_box, &mut budget, &mut local),
            Kind::Bunker => sites::bunker(p, local_box, &mut budget, &mut local),
            Kind::AaTank => armour::aa_tank(p, site, local_box, &mut budget, &mut local),
            Kind::RadarTruck => {
                armour::radar_truck(p, site, local_box, &mut budget, &mut local);
            }
            Kind::Tent => sites::tent(p, local_box, &mut budget, &mut local),
            Kind::GunMount => sites::gun_mount(p, site, local_box, &mut budget, &mut local),
        }
        m.place(&local, frame);
    }

    fn check(p: &Params) -> Result<(), RecipeError> {
        let mut seen: Vec<Feature> = Vec::new();
        for feature in &p.features {
            if seen.contains(feature) {
                return Err(RecipeError::invalid("a feature is given twice"));
            }
            seen.push(*feature);
        }
        let misplaced = |feature: Feature, only: &[Kind], name: &str| {
            if !only.contains(&p.kind) && has(p, feature) {
                let names: Vec<&str> = only.iter().map(|&kind| kind_name(kind)).collect();
                return Some(RecipeError::invalid(format!(
                    "{name} is only for the {}",
                    names.join(" or ")
                )));
            }
            None
        };
        for (feature, only, name) in [
            (Feature::RoofGun, &[Kind::Humvee, Kind::Apc][..], "roof_gun"),
            (Feature::RackRaised, &[Kind::LauncherTruck], "rack_raised"),
            (Feature::Base, &[Kind::ArmouredCar], "base"),
            (Feature::SplitCab, &[Kind::ArmouredCar], "split_cab"),
            (
                Feature::Missile,
                &[Kind::ArmouredCar, Kind::LauncherTruck],
                "missile",
            ),
            (Feature::Mark, &[Kind::Tank, Kind::Turret], "mark"),
            (Feature::TwinGun, &[Kind::Tank, Kind::SpGun], "twin_gun"),
            (Feature::Turret, &[Kind::Apc], "turret"),
            (Feature::Shield, &[Kind::TowedGun], "shield"),
            (Feature::Pods, &[Kind::LauncherTruck], "pods"),
            (Feature::TrailerRail, &[Kind::LauncherTruck], "trailer_rail"),
            (Feature::RedFins, &[Kind::Bomb], "red_fins"),
            (Feature::Banded, &[Kind::Bomb, Kind::Missile], "banded"),
            (Feature::Upright, &[Kind::Bomb], "upright"),
            (Feature::Pitched, &[Kind::Missile], "pitched"),
            (Feature::Flame, &[Kind::Missile], "flame"),
            (Feature::Pit, &[Kind::StandingMissile], "pit"),
            (Feature::Tube, &[Kind::StandingMissile], "tube"),
            (Feature::Skirt, &[Kind::StandingMissile], "skirt"),
            (Feature::Medic, &[Kind::Tent], "medic"),
            (Feature::LaunchRail, &[Kind::GunMount], "launch_rail"),
            (Feature::Mortar, &[Kind::GunMount], "mortar"),
            (Feature::Radar, &[Kind::SpGun], "radar"),
            (Feature::Booster, &[Kind::Missile], "booster"),
            (Feature::Finless, &[Kind::StandingMissile], "finless"),
            (Feature::Staged, &[Kind::StandingMissile], "staged"),
            (Feature::Wedge, &[Kind::Tank], "wedge"),
            (Feature::LongGun, &[Kind::Tank], "long_gun"),
            (Feature::Casemate, &[Kind::Apc], "casemate"),
            (Feature::OpenTop, &[Kind::TankHull], "open_top"),
        ] {
            if let Some(err) = misplaced(feature, only, name) {
                return Err(err);
            }
        }
        if p.kind == Kind::GunMount {
            let (rail, mortar) = (has(p, Feature::LaunchRail), has(p, Feature::Mortar));
            if rail && mortar {
                return Err(RecipeError::invalid(
                    "launch_rail and mortar are different gun mounts",
                ));
            }
            if !rail && !mortar {
                return Err(RecipeError::invalid(
                    "gun_mount needs one of launch_rail and mortar",
                ));
            }
        }
        if p.kind == Kind::LauncherTruck && has(p, Feature::Missile) {
            for (other, name) in [
                (Feature::RackRaised, "rack_raised"),
                (Feature::Pods, "pods"),
                (Feature::TrailerRail, "trailer_rail"),
            ] {
                if has(p, other) {
                    return Err(RecipeError::invalid(format!("missile cannot join {name}")));
                }
            }
        }
        if p.kind == Kind::Missile {
            let (booster, banded, flame) = (
                has(p, Feature::Booster),
                has(p, Feature::Banded),
                has(p, Feature::Flame),
            );
            if booster && banded {
                return Err(RecipeError::invalid(
                    "booster and banded cannot join on a missile",
                ));
            }
            if booster && has(p, Feature::Pitched) {
                return Err(RecipeError::invalid(
                    "booster and pitched cannot join on a missile",
                ));
            }
            if banded && has(p, Feature::Pitched) {
                return Err(RecipeError::invalid(
                    "banded and pitched cannot join on a missile",
                ));
            }
            if booster && !flame {
                return Err(RecipeError::invalid("booster needs flame"));
            }
            if banded && !flame {
                return Err(RecipeError::invalid("banded needs flame"));
            }
        }
        if p.kind == Kind::Tank && has(p, Feature::Wedge) {
            if has(p, Feature::TwinGun) {
                return Err(RecipeError::invalid(
                    "wedge and twin_gun cannot join on a tank",
                ));
            }
            if has(p, Feature::Mark) {
                return Err(RecipeError::invalid("wedge and mark cannot join on a tank"));
            }
        }
        if has(p, Feature::LongGun) {
            for (other, name) in [
                (Feature::Wedge, "wedge"),
                (Feature::TwinGun, "twin_gun"),
                (Feature::Mark, "mark"),
            ] {
                if has(p, other) {
                    return Err(RecipeError::invalid(format!("long_gun cannot join {name}")));
                }
            }
        }
        if has(p, Feature::Casemate) {
            for (other, name) in [(Feature::Turret, "turret"), (Feature::RoofGun, "roof_gun")] {
                if has(p, other) {
                    return Err(RecipeError::invalid(format!("casemate cannot join {name}")));
                }
            }
        }
        if p.kind == Kind::SpGun && has(p, Feature::Radar) && !has(p, Feature::TwinGun) {
            return Err(RecipeError::invalid("radar needs twin_gun"));
        }
        if p.kind == Kind::StandingMissile {
            if has(p, Feature::Staged) && !has(p, Feature::Finless) {
                return Err(RecipeError::invalid("staged needs finless"));
            }
            if has(p, Feature::Finless) {
                for (other, name) in [
                    (Feature::Pit, "pit"),
                    (Feature::Tube, "tube"),
                    (Feature::Skirt, "skirt"),
                ] {
                    if has(p, other) {
                        return Err(RecipeError::invalid(format!("finless cannot join {name}")));
                    }
                }
            }
        }
        if has(p, Feature::RackRaised) && has(p, Feature::Pods) {
            return Err(RecipeError::invalid(
                "rack_raised and pods describe different launcher truck loads",
            ));
        }
        if has(p, Feature::Pods) && has(p, Feature::TrailerRail) {
            return Err(RecipeError::invalid(
                "pods and trailer_rail describe different launcher truck loads",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solid::Solid;
    use crate::test_overlap::coplanar_colour_overlaps;
    use crate::testing::{CheckOpts, RowSite, check_rows, recipe_case};
    use stunt_core::world::OpenModelMesh;

    /// An ordnance row: id, parameters, box and `(tris, placed)`.
    type OrdnanceRow = (&'static str, &'static str, [f32; 3], (u32, u32));

    /// The ordnance and site rows, as committed, in their own boxes.
    const ORDNANCE_ROWS: &[OrdnanceRow] = &[
        (
            "0101",
            r#"{ kind = "bullet", paint = "orange" }"#,
            [0.10, 0.10, 0.73],
            (0, 0),
        ),
        (
            "3E02",
            r#"{ kind = "missile", paint = "grey", trim = "dark_red", features = ["flame"] }"#,
            [0.24, 0.24, 1.46],
            (80, 0),
        ),
        (
            "3E07",
            r#"{ kind = "bomb", paint = "grey", trim = "red" }"#,
            [0.48, 0.48, 1.70],
            (74, 0),
        ),
        (
            "3E08",
            r#"{ kind = "bomb", paint = "grey", trim = "red", features = ["red_fins"] }"#,
            [0.14, 0.14, 0.50],
            (60, 0),
        ),
        (
            "3E09",
            r#"{ kind = "bomb", paint = "grey", trim = "red" }"#,
            [0.12, 0.12, 0.40],
            (74, 0),
        ),
        (
            "3E0A",
            r#"{ kind = "bomb", paint = "grey", trim = "olive", features = ["banded"] }"#,
            [1.96, 1.96, 5.86],
            (52, 0),
        ),
        (
            "3E0F",
            r#"{ kind = "missile", paint = "grey", trim = "brown", features = ["flame", "booster"] }"#,
            [0.24, 0.24, 1.65],
            (93, 0),
        ),
        (
            "3E11",
            r#"{ kind = "missile", paint = "maroon", trim = "grey", features = ["pitched"] }"#,
            [0.66, 0.87, 1.92],
            (26, 0),
        ),
        (
            "3E15",
            r#"{ kind = "gun_mount", paint = "ochre", features = ["launch_rail"] }"#,
            [1.26, 0.94, 2.10],
            (48, 0),
        ),
        (
            "3E16",
            r#"{ kind = "tent", paint = "olive", front = "n", features = ["medic"] }"#,
            [9.34, 2.66, 9.00],
            (35, 0),
        ),
        (
            "3E18",
            r#"{ kind = "rail_missile", paint = "red", trim = "tan" }"#,
            [1.24, 1.24, 2.06],
            (74, 0),
        ),
        (
            "3E1A",
            r#"{ kind = "gun_mount", paint = "olive", features = ["mortar"] }"#,
            [0.42, 0.28, 0.54],
            (81, 0),
        ),
        (
            "3E21",
            r#"{ kind = "bomb", paint = "olive", trim = "tan", features = ["upright"] }"#,
            [0.36, 1.34, 0.36],
            (76, 0),
        ),
        (
            "3E22",
            r#"{ kind = "missile", paint = "white", trim = "dark_red", features = ["flame", "banded"] }"#,
            [0.18, 0.18, 1.22],
            (90, 0),
        ),
        (
            "3E23",
            r#"{ kind = "standing_missile", paint = "navy_grey", trim = "dark_red", features = ["finless", "staged"] }"#,
            [0.14, 0.78, 0.14],
            (120, 0),
        ),
        (
            "3E24",
            r#"{ kind = "missile", paint = "dark_red", trim = "grey", features = ["flame"] }"#,
            [0.24, 0.24, 1.46],
            (80, 0),
        ),
        (
            "3E2C",
            r#"{ kind = "cruise_missile", paint = "olive", trim = "grey" }"#,
            [1.52, 0.45, 2.57],
            (74, 0),
        ),
        (
            "3E2D",
            r#"{ kind = "cruise_missile", paint = "olive", trim = "red" }"#,
            [1.52, 0.45, 2.57],
            (74, 0),
        ),
        (
            "3E2E",
            r#"{ kind = "standing_missile", paint = "olive", features = ["tube", "pit"] }"#,
            [0.30, 3.42, 0.30],
            (152, 0),
        ),
        (
            "3E2F",
            r#"{ kind = "standing_missile", paint = "olive" }"#,
            [0.30, 3.66, 0.30],
            (54, 0),
        ),
        (
            "3E30",
            r#"{ kind = "standing_missile", paint = "olive" }"#,
            [0.30, 3.66, 0.30],
            (54, 0),
        ),
        (
            "3E31",
            r#"{ kind = "standing_missile", paint = "navy_grey", trim = "dark_red", features = ["finless"] }"#,
            [0.14, 0.75, 0.14],
            (70, 0),
        ),
        (
            "3E3D",
            r#"{ kind = "standing_missile", paint = "grey", trim = "red", features = ["skirt"] }"#,
            [2.44, 4.27, 2.44],
            (74, 0),
        ),
        (
            "3E41",
            r#"{ kind = "bunker", paint = "olive" }"#,
            [2.14, 1.60, 2.71],
            (150, 0),
        ),
        (
            "3E46",
            r#"{ kind = "radar_dish", paint = "grey" }"#,
            [6.84, 9.50, 7.13],
            (554, 0),
        ),
        (
            "3E49",
            r#"{ kind = "mine", paint = "black", trim = "mauve" }"#,
            [0.36, 0.09, 0.36],
            (37, 0),
        ),
        (
            "3E55",
            r#"{ kind = "cruise_missile", paint = "white" }"#,
            [0.90, 0.27, 1.56],
            (80, 0),
        ),
        (
            "3F36",
            r#"{ kind = "radar_station", paint = "grey" }"#,
            [3.42, 3.90, 3.42],
            (77, 0),
        ),
    ];

    /// An armoured row: id, parameters, box and `(tris, placed)`.
    type ArmourRow = (&'static str, &'static str, [f32; 3], (u32, u32));

    /// The armoured rows.
    const ARMOUR_ROWS: &[ArmourRow] = &[
        (
            "05F9",
            r#"{ kind = "armoured_car", paint = "olive", features = ["split_cab", "missile"] }"#,
            [1.26, 1.10, 6.32],
            (54, 3),
        ),
        (
            "05FA",
            r#"{ kind = "armoured_car", paint = "olive" }"#,
            [1.26, 1.10, 6.32],
            (10, 3),
        ),
        (
            "05FB",
            r#"{ kind = "armoured_car", paint = "olive", features = ["split_cab", "missile"] }"#,
            [1.24, 1.42, 6.10],
            (2093, 3),
        ),
        (
            "07B9",
            r#"{ kind = "aa_tank", paint = "olive", front = "s" }"#,
            [1.20, 1.42, 2.70],
            (2100, 1),
        ),
        (
            "07BA",
            r#"{ kind = "aa_tank", paint = "olive", front = "s" }"#,
            [1.20, 1.50, 2.70],
            (36, 1),
        ),
        (
            "07BB",
            r#"{ kind = "aa_tank", paint = "olive", front = "s" }"#,
            [1.00, 1.50, 2.00],
            (18, 1),
        ),
        (
            "3E05",
            r#"{ kind = "towed_gun", paint = "tan", features = ["shield"] }"#,
            [0.62, 0.85, 2.57],
            (546, 0),
        ),
        (
            "3E0B",
            r#"{ kind = "cannon", paint = "black", trim = "tan", front = "s" }"#,
            [0.40, 0.56, 1.22],
            (872, 0),
        ),
        (
            "3E0C",
            r#"{ kind = "catapult_base", paint = "olive", trim = "tan", front = "w" }"#,
            [2.34, 0.80, 1.32],
            (292, 0),
        ),
        (
            "3E0D",
            r#"{ kind = "catapult_arm", paint = "olive", trim = "black", front = "w" }"#,
            [2.09, 0.11, 0.32],
            (60, 0),
        ),
        (
            "3E13",
            r#"{ kind = "humvee", paint = "desert", features = ["roof_gun", "camo"] }"#,
            [0.86, 1.03, 2.20],
            (1186, 0),
        ),
        (
            "3E1B",
            r#"{ kind = "launcher_truck", paint = "desert", features = ["camo"] }"#,
            [0.96, 1.82, 5.92],
            (385, 0),
        ),
        (
            "3E1C",
            r#"{ kind = "launcher_truck", paint = "desert", features = ["rack_raised", "camo"] }"#,
            [0.96, 3.64, 6.36],
            (879, 0),
        ),
        (
            "3E1E",
            r#"{ kind = "tank_hull", paint = "olive" }"#,
            [1.22, 0.55, 2.92],
            (147, 0),
        ),
        (
            "3E1F",
            r#"{ kind = "turret", paint = "desert", trim = "grey" }"#,
            [0.60, 0.19, 1.10],
            (40, 0),
        ),
        (
            "3E20",
            r#"{ kind = "armoured_car", paint = "olive", features = ["base", "split_cab", "missile"] }"#,
            [0.92, 1.07, 4.58],
            (2093, 0),
        ),
        (
            "3E27",
            r#"{ kind = "tank", paint = "olive", features = ["wedge"] }"#,
            [1.78, 1.06, 4.26],
            (193, 0),
        ),
        (
            "3E28",
            r#"{ kind = "tank", paint = "desert", features = ["mark"] }"#,
            [1.22, 0.74, 2.19],
            (148, 0),
        ),
        (
            "3E29",
            r#"{ kind = "tank", paint = "grey", features = ["twin_gun"] }"#,
            [1.66, 0.75, 2.50],
            (134, 0),
        ),
        (
            "3E2A",
            r#"{ kind = "tank_hull", paint = "olive", features = ["open_top"] }"#,
            [1.22, 0.55, 1.83],
            (124, 0),
        ),
        (
            "3E2B",
            r#"{ kind = "turret", paint = "olive", features = ["mark"] }"#,
            [0.62, 0.19, 1.83],
            (22, 0),
        ),
        (
            "3E32",
            r#"{ kind = "launcher_truck", paint = "olive", features = ["pods"] }"#,
            [0.90, 1.51, 4.44],
            (2182, 0),
        ),
        (
            "3E33",
            r#"{ kind = "tank", paint = "olive" }"#,
            [1.00, 0.80, 2.37],
            (2769, 0),
        ),
        (
            "3E34",
            r#"{ kind = "apc", paint = "olive", features = ["casemate"] }"#,
            [1.00, 0.76, 2.32],
            (2574, 0),
        ),
        (
            "3E35",
            r#"{ kind = "sp_gun", paint = "grey" }"#,
            [1.00, 1.65, 2.53],
            (3470, 0),
        ),
        (
            "3E37",
            r#"{ kind = "radar_truck", paint = "olive" }"#,
            [0.90, 1.15, 1.92],
            (2596, 0),
        ),
        (
            "3E38",
            r#"{ kind = "launcher_truck", paint = "olive", features = ["trailer_rail"] }"#,
            [0.78, 1.07, 3.05],
            (2778, 0),
        ),
        (
            "3E39",
            r#"{ kind = "launcher_truck", paint = "olive", features = ["missile"] }"#,
            [1.00, 1.00, 4.22],
            (3014, 0),
        ),
        (
            "3E3B",
            r#"{ kind = "tank", paint = "olive", features = ["long_gun"] }"#,
            [1.38, 0.75, 3.52],
            (2671, 0),
        ),
        (
            "3E3F",
            r#"{ kind = "apc", paint = "brown" }"#,
            [0.84, 0.53, 1.80],
            (1554, 0),
        ),
        (
            "3E40",
            r#"{ kind = "apc", paint = "olive", trim = "khaki", features = ["turret"] }"#,
            [1.18, 0.83, 2.54],
            (2612, 0),
        ),
        (
            "3E4B",
            r#"{ kind = "tank", paint = "olive", features = ["long_gun"] }"#,
            [1.10, 0.76, 3.29],
            (2423, 0),
        ),
        (
            "3E4D",
            r#"{ kind = "sp_gun", paint = "olive", features = ["twin_gun", "radar"] }"#,
            [1.20, 1.28, 3.22],
            (2506, 0),
        ),
        (
            "3E4E",
            r#"{ kind = "emplaced_gun", paint = "grey" }"#,
            [0.99, 1.41, 2.48],
            (914, 0),
        ),
        (
            "3E51",
            r#"{ kind = "apc", paint = "olive", features = ["roof_gun"] }"#,
            [0.70, 0.64, 1.75],
            (2601, 0),
        ),
        (
            "3E52",
            r#"{ kind = "tank", paint = "olive", features = ["long_gun"] }"#,
            [1.20, 1.04, 3.78],
            (2380, 0),
        ),
        (
            "3E56",
            r#"{ kind = "tracked_launcher", paint = "desert", features = ["camo"] }"#,
            [1.20, 0.99, 2.84],
            (3340, 0),
        ),
        (
            "416E",
            r#"{ kind = "launcher_truck", paint = "olive", features = ["trailer_rail"] }"#,
            [0.78, 1.07, 3.05],
            (2778, 0),
        ),
    ];

    #[test]
    fn armoured_rows_fill_their_own_boxes_within_their_budgets() {
        let sites: Vec<[RowSite; 1]> = ARMOUR_ROWS
            .iter()
            .map(|&(_, _, size, budget)| [(size, budget)])
            .collect();
        let cases: Vec<_> = ARMOUR_ROWS
            .iter()
            .zip(&sites)
            .map(|(&(id, row, ..), site)| (recipe_case::<Params>(id, row), site.as_slice()))
            .collect();
        check_rows::<Military>(
            &cases,
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// The colours of `mesh`'s decals, or of all its triangles.
    fn colours_of(mesh: &OpenModelMesh, decals_only: bool) -> Vec<[u8; 3]> {
        let skip = if decals_only {
            mesh.triangles.len() - mesh.decals
        } else {
            0
        };
        let mut colours: Vec<[u8; 3]> = mesh
            .corner_colours
            .iter()
            .skip(skip)
            .map(|c| c[0])
            .collect();
        colours.sort_unstable();
        colours.dedup();
        colours
    }

    /// The black triangles of each gun-bearing row in desert paint: its muzzle collar, roof gun or
    /// casemate barrels among them, so a gun that stops drawing changes the count. The other
    /// anti-aircraft rows' barrels have their own tests.
    const GUN_BLACK: &[(&str, usize)] = &[
        ("3E05", 44),
        ("3E0B", 132),
        ("3E13", 114),
        ("3E1F", 50),
        ("3E27", 56),
        ("3E28", 440),
        ("3E29", 484),
        ("3E2B", 22),
        ("3E33", 440),
        ("3E34", 368),
        ("3E35", 44),
        ("3E3B", 528),
        ("3E40", 324),
        ("3E4B", 528),
        ("3E4D", 144),
        ("3E4E", 44),
        ("3E51", 336),
        ("3E52", 528),
    ];

    #[test]
    fn every_armoured_row_keeps_its_marks_gun_and_missile_at_its_own_budget() {
        for &(id, row, size, (tris, placed)) in ARMOUR_ROWS {
            let params: Params = recipe_case::<Params>(id, row).params;
            let own = mesh_of(&params, size, budget(tris, placed), FitMode::Exact);
            let full = mesh_of(&params, size, 100_000, FitMode::Exact);
            let drawn = colours_of(&own, true);
            for colour in colours_of(&full, true) {
                assert!(drawn.contains(&colour), "{id} lacks a mark of {colour:?}");
            }
            let drawn = colours_of(&own, false);
            let paint = params.paint.colour();
            // The armoured car's missile, and the pale cone of its nose.
            if params.kind == Kind::ArmouredCar && has(&params, Feature::Missile) {
                for colour in [paint.darker(0.25), swatch::ROCK.darker(0.12)] {
                    assert!(drawn.contains(&colour.0), "{id} lacks its missile");
                }
            }
            if let Some(&(_, black)) = GUN_BLACK.iter().find(|(gun, _)| *gun == id) {
                let mut plain = params;
                (plain.paint, plain.trim) = (Paint::Desert, None);
                let mesh = mesh_of(&plain, size, budget(tris, placed), FitMode::Exact);
                let drawn = mesh
                    .corner_colours
                    .iter()
                    .take(mesh.triangles.len() - mesh.decals)
                    .filter(|corners| corners[0] == swatch::BLACK.0)
                    .count();
                assert_eq!(drawn, black, "{id} lacks part of its gun");
                // The wedge tank's own barrel is dark navy, not black.
                if id == "3E27" {
                    let barrel = swatch::NAVY_GREY.darker(0.35).0;
                    assert!(
                        colours_of(&mesh, false).contains(&barrel),
                        "{id} lacks its barrel"
                    );
                }
            }
        }
    }

    /// Params of a row with `kind`, no trim or front, and `features`.
    fn row(kind: Kind, features: &[Feature]) -> Params {
        Params {
            kind,
            paint: Paint::Desert,
            trim: None,
            front: None,
            features: features.to_vec(),
        }
    }

    /// The mesh of `params` built directly at `size` with `budget` triangles.
    fn mesh_of(params: &Params, size: [f32; 3], budget: u32, fit: FitMode) -> OpenModelMesh {
        let site = Site {
            size,
            seed: 0,
            budget,
        };
        let mut m = Model::new();
        Military::build(params, &site, &mut m);
        m.finish_with(size, fit)
    }

    /// The least and greatest corners of `mesh`.
    fn extents(mesh: &OpenModelMesh) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for (corners, _) in &mesh.triangles {
            for p in corners {
                for axis in 0..3 {
                    lo[axis] = lo[axis].min(p[axis]);
                    hi[axis] = hi[axis].max(p[axis]);
                }
            }
        }
        (lo, hi)
    }

    #[test]
    fn ordnance_rows_fill_their_own_boxes_within_their_budgets() {
        let sites: Vec<[RowSite; 1]> = ORDNANCE_ROWS
            .iter()
            .map(|&(_, _, size, budget)| [(size, budget)])
            .collect();
        let cases: Vec<_> = ORDNANCE_ROWS
            .iter()
            .zip(&sites)
            .map(|(&(id, row, ..), site)| (recipe_case::<Params>(id, row), site.as_slice()))
            .collect();
        check_rows::<Military>(
            &cases,
            CheckOpts {
                fit: FitMode::Exact,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    /// How many triangles of `mesh` are all of `colour`, among its decals or its other faces.
    fn colour_count(mesh: &OpenModelMesh, decals_only: bool, colour: Colour) -> usize {
        let painted = mesh.triangles.len() - mesh.decals;
        let range = if decals_only {
            painted..mesh.triangles.len()
        } else {
            0..painted
        };
        range
            .filter(|&i| mesh.corner_colours[i].iter().all(|c| *c == colour.0))
            .count()
    }

    /// Triangles wanted of each colour.
    type Counts<'a> = &'a [(Colour, usize)];

    #[test]
    fn every_ordnance_row_keeps_its_bands_and_marks_at_its_own_budget() {
        let dark = swatch::BLACK.lighter(0.12);
        let black = swatch::BLACK.lighter(0.1);
        for &(id, row, size, (tris, placed)) in ORDNANCE_ROWS {
            let params: Params = recipe_case::<Params>(id, row).params;
            let (_, trim) = colours(&params);
            // Triangles per colour, counted so that a lost band or slit shows even where another
            // part shares its colour: faces first, then decals.
            let (face, decals): (Counts<'_>, Counts<'_>) = match id {
                "3E02" | "3E24" => (&[(swatch::OCHRE, 16), (dark, 64)], &[]),
                "3E07" | "3E09" | "3E21" => (&[(swatch::OCHRE, 24)], &[]),
                "3E08" => (&[(dark, 72), (trim, 72)], &[]),
                "3E0A" => (&[(trim, 48)], &[]),
                "3E0F" => (&[(dark, 24)], &[]),
                "3E11" | "3E18" => (&[(dark, 32)], &[]),
                "3E16" => (
                    &[],
                    &[
                        (swatch::WHITE.darker(0.15), 4),
                        (swatch::RED, 8),
                        (swatch::BLACK, 2),
                        (swatch::GLASS, 8),
                    ],
                ),
                "3E22" => (&[(trim, 188)], &[]),
                "3E23" | "3E31" => (&[(trim, 44)], &[]),
                "3E2C" | "3E2D" | "3E55" => (&[(dark, 36)], &[(swatch::OCHRE, 10)]),
                "3E2E" => (
                    &[(swatch::OCHRE, 24), (dark, 24)],
                    &[(swatch::ROOF_BROWN.darker(0.45), 7)],
                ),
                "3E2F" | "3E30" => (&[(swatch::OCHRE, 24), (dark, 24)], &[]),
                "3E3D" => (&[(swatch::OCHRE, 24), (dark, 24)], &[(swatch::OCHRE, 7)]),
                "3E41" => (&[], &[(black, 6), (swatch::ROOF_WOOD.darker(0.3), 2)]),
                "3E46" => (&[], &[(black, 2)]),
                "3F36" => (
                    &[],
                    &[
                        (swatch::WALL, 2),
                        (black, 2),
                        (swatch::GLASS, 2),
                        (swatch::RED, 2),
                        (swatch::GOLD, 2),
                    ],
                ),
                _ => continue,
            };
            let mesh = mesh_of(&params, size, budget(tris, placed), FitMode::Exact);
            for &(colour, count) in face {
                assert_eq!(
                    colour_count(&mesh, false, colour),
                    count,
                    "{id}: faces of {colour:?}"
                );
            }
            for &(colour, count) in decals {
                assert_eq!(
                    colour_count(&mesh, true, colour),
                    count,
                    "{id}: decals of {colour:?}"
                );
            }
        }
    }

    #[test]
    fn a_humvee_is_longer_than_wide_and_its_wheels_touch_the_ground() {
        let params = row(Kind::Humvee, &[Feature::RoofGun, Feature::Camo]);
        let size = [0.86, 1.03, 2.2];
        let mesh = mesh_of(&params, size, 2000, FitMode::Exact);
        let (lo, hi) = extents(&mesh);
        let (width, length) = (hi[0] - lo[0], hi[2] - lo[2]);
        assert!(length > width, "humvee is {width} wide and {length} long");
        assert!(
            lo[1].abs() <= 1e-3,
            "humvee's lowest corner is at {}",
            lo[1]
        );
    }

    #[test]
    fn a_bullet_points_plus_z_and_always_glows() {
        let params = Params {
            paint: Paint::Orange,
            ..row(Kind::Bullet, &[])
        };
        let mesh = mesh_of(&params, [0.1, 0.1, 0.73], 200, FitMode::Exact);
        let (lo, hi) = extents(&mesh);
        let width_at = |z: f32| {
            mesh.triangles
                .iter()
                .flat_map(|(corners, _)| corners.iter())
                .filter(|p| (p[2] - z).abs() < 1e-4)
                .map(|p| p[0].abs())
                .fold(0.0, f32::max)
        };
        assert!(width_at(hi[2]) < 1e-4, "a point at the nose");
        assert!(width_at(lo[2]) > 0.02, "a flat base at the back");
        assert!(width_at(lo[2]) < hi[0], "narrower at the back");
        assert!(mesh.triangles.len() <= 40, "{}", mesh.triangles.len());
        let table: Vec<_> = mesh.materials.slots().copied().collect();
        assert!(
            (0..mesh.triangles.len()).all(|i| {
                table[usize::from(mesh.material_slot(i))].activation
                    == stunt_core::contracts::Activation::Always
            }),
            "every face glows day and night"
        );
    }

    #[test]
    fn a_bomb_is_round_in_section_and_points_plus_z() {
        let mut params = row(Kind::Bomb, &[]);
        params.paint = Paint::Grey;
        params.trim = Some(Paint::Red);
        let mesh = mesh_of(&params, [0.48, 0.48, 1.7], 740, FitMode::Exact);
        let (lo, hi) = extents(&mesh);
        assert!(((hi[0] - lo[0]) - (hi[1] - lo[1])).abs() <= 1e-3);
        let red = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| colours.iter().all(|colour| *colour == swatch::RED.0))
            .flat_map(|((corners, _), _)| corners.iter());
        assert!(red.clone().count() > 0, "the bomb has a red nose tip");
        assert!(red.clone().all(|p| p[2] > 0.0), "the tip is at the nose");
    }

    #[test]
    fn round_ordnance_is_gouraud_shaded_and_its_fins_are_not() {
        let mut params = row(Kind::Bomb, &[]);
        params.paint = Paint::Grey;
        let mesh = mesh_of(&params, [0.48, 0.48, 1.7], 740, FitMode::Exact);
        assert!(!mesh.smooth.is_empty(), "the body shades smoothly");
        for s in &mesh.smooth {
            let colours = mesh.corner_colours.get(s.triangle);
            assert!(
                colours.is_some_and(|c| c[0] != swatch::BLACK.0),
                "a fin is flat"
            );
            for n in s.normals {
                let length = n.iter().map(|part| part * part).sum::<f32>().sqrt();
                assert!((length - 1.0).abs() < 1e-3, "normal {n:?}");
            }
        }
        for (label, params, size, budget) in [
            (
                "staged missile",
                Params {
                    kind: Kind::Missile,
                    paint: Paint::Grey,
                    trim: Some(Paint::Brown),
                    front: None,
                    features: vec![Feature::Flame, Feature::Booster],
                },
                [0.24, 0.24, 1.65],
                930,
            ),
            (
                "banded missile",
                Params {
                    kind: Kind::Missile,
                    paint: Paint::White,
                    trim: Some(Paint::DarkRed),
                    front: None,
                    features: vec![Feature::Flame, Feature::Banded],
                },
                [0.18, 0.18, 1.22],
                900,
            ),
            (
                "finless standing missile",
                Params {
                    kind: Kind::StandingMissile,
                    paint: Paint::Brown,
                    trim: None,
                    front: None,
                    features: vec![Feature::Finless],
                },
                [0.14, 0.75, 0.14],
                700,
            ),
            (
                "staged standing missile",
                Params {
                    kind: Kind::StandingMissile,
                    paint: Paint::Brown,
                    trim: None,
                    front: None,
                    features: vec![Feature::Finless, Feature::Staged],
                },
                [0.14, 0.78, 0.14],
                1200,
            ),
            (
                "carried missile",
                Params {
                    kind: Kind::LauncherTruck,
                    paint: Paint::Olive,
                    trim: None,
                    front: None,
                    features: vec![Feature::Missile],
                },
                [1.0, 1.0, 4.22],
                2000,
            ),
        ] {
            let mesh = mesh_of(&params, size, budget, FitMode::Exact);
            assert!(!mesh.smooth.is_empty(), "{label}: the body shades smoothly");
            for s in &mesh.smooth {
                let colours = mesh.corner_colours.get(s.triangle);
                assert!(
                    colours.is_some_and(|c| c[0] != swatch::BLACK.0),
                    "{label}: a fin is flat"
                );
                for n in s.normals {
                    let length = n.iter().map(|part| part * part).sum::<f32>().sqrt();
                    assert!((length - 1.0).abs() < 1e-3, "{label}: normal {n:?}");
                }
            }
        }
    }

    #[test]
    fn a_finned_missiles_round_parts_stay_inside_its_fins() {
        // The farthest any smooth face may stand from the axis, as a share of the width.
        for (label, trim, feature, size, budget, limit) in [
            (
                "staged missile",
                Paint::Brown,
                Feature::Booster,
                [0.24, 0.24, 1.65],
                930,
                0.215,
            ),
            (
                "banded missile",
                Paint::DarkRed,
                Feature::Banded,
                [0.18, 0.18, 1.22],
                900,
                0.2,
            ),
        ] {
            let params = Params {
                trim: Some(trim),
                ..row(Kind::Missile, &[Feature::Flame, feature])
            };
            let mesh = mesh_of(&params, size, budget, FitMode::Exact);
            for s in &mesh.smooth {
                for p in mesh.triangles[s.triangle].0 {
                    let reach = p[0].hypot(p[1] - size[1] / 2.0) / size[0];
                    assert!(reach <= limit, "{label}: a smooth face reaches {reach}");
                }
            }
        }
    }

    #[test]
    fn the_far_aa_tanks_keep_the_hull_and_the_barrels() {
        let params = Params {
            paint: Paint::Olive,
            front: Some(Side::S),
            ..row(Kind::AaTank, &[])
        };
        let gun = swatch::NAVY_GREY.darker(0.35).0;
        for (budget, size) in [(360u32, [1.2, 1.5, 2.7]), (200, [1.0, 1.5, 2.0])] {
            let mesh = mesh_of(&params, size, budget, FitMode::Exact);
            assert!(
                mesh.triangles.len() <= budget as usize,
                "budget {budget}: {} triangles",
                mesh.triangles.len()
            );
            let above = mesh
                .triangles
                .iter()
                .zip(&mesh.corner_colours)
                .filter(|(_, colours)| colours.iter().all(|colour| *colour == gun))
                .flat_map(|((corners, _), _)| *corners)
                .filter(|p| p[1] > 0.6 * size[1])
                .count();
            assert!(above > 0, "budget {budget}: no gun corner above the turret");
        }
    }

    #[test]
    fn an_empty_launcher_has_a_raised_rail_and_no_missile() {
        let params = Params {
            kind: Kind::GunMount,
            paint: Paint::Ochre,
            trim: None,
            front: None,
            features: vec![Feature::LaunchRail],
        };
        let size = [1.26, 0.94, 2.1];
        let mesh = mesh_of(&params, size, 480, FitMode::Exact);
        assert!(
            mesh.smooth.is_empty(),
            "the empty launcher draws a smooth round face"
        );
        let points: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| *corners)
            .collect();
        let mid = f32::midpoint(
            points.iter().map(|p| p[2]).fold(f32::INFINITY, f32::min),
            points
                .iter()
                .map(|p| p[2])
                .fold(f32::NEG_INFINITY, f32::max),
        );
        let highest = |front: bool| {
            points
                .iter()
                .filter(|p| (p[2] > mid) == front)
                .map(|p| p[1])
                .fold(f32::NEG_INFINITY, f32::max)
        };
        assert!(
            highest(true) > highest(false) + 0.05 * size[1],
            "the rail rises toward the nose: back {} front {}",
            highest(false),
            highest(true)
        );
    }

    #[test]
    fn a_finless_missile_has_no_corner_outside_its_casing() {
        for (features, size) in [
            (vec![Feature::Finless], [0.14, 0.75, 0.14]),
            (vec![Feature::Finless, Feature::Staged], [0.14, 0.78, 0.14]),
        ] {
            let params = Params {
                kind: Kind::StandingMissile,
                paint: Paint::Brown,
                trim: None,
                front: None,
                features,
            };
            let mesh = mesh_of(&params, size, 1200, FitMode::Exact);
            let radius = 0.5 * size[0];
            for p in mesh.triangles.iter().flat_map(|(corners, _)| *corners) {
                let r = (p[0] * p[0] + p[2] * p[2]).sqrt();
                assert!(
                    r <= radius + 1e-3,
                    "corner {p:?} lies {r} from the axis, casing radius {radius}"
                );
            }
        }
    }

    #[test]
    fn the_turret_mark_faces_the_tail() {
        let params = Params {
            kind: Kind::Turret,
            paint: Paint::Olive,
            trim: None,
            front: None,
            features: vec![Feature::Mark],
        };
        let size = [0.62, 0.19, 1.83];
        let mesh = mesh_of(&params, size, 220, FitMode::Exact);
        let red: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| colours.iter().all(|colour| *colour == swatch::RED.0))
            .flat_map(|((corners, _), _)| *corners)
            .collect();
        assert!(!red.is_empty(), "the turret has a red mark");
        let (lo, hi) = extents(&mesh);
        let tail_third = lo[2] + (hi[2] - lo[2]) / 3.0;
        assert!(
            red.iter().all(|p| p[2] <= tail_third + 1e-3),
            "the red mark is not in the lowest-z third: {red:?} against {tail_third}"
        );
    }

    #[test]
    fn the_dish_faces_plus_z_and_up() {
        let params = Params {
            kind: Kind::RadarDish,
            paint: Paint::Grey,
            trim: None,
            front: None,
            features: Vec::new(),
        };
        let mesh = mesh_of(&params, [6.84, 9.5, 7.13], 2000, FitMode::Exact);
        let face = Paint::Grey.colour().lighter(0.15).0;
        let mut sum = [0.0f32; 3];
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            if colours.iter().all(|colour| *colour == face) {
                let normal = crate::solid::facet(*corners);
                for axis in 0..3 {
                    sum[axis] += normal[axis];
                }
            }
        }
        assert!(sum[1] > 0.0 && sum[2] > 0.0, "the face looks along {sum:?}");
    }

    #[test]
    fn the_radar_station_shows_no_mast_through_its_dish_and_no_flickering_faces() {
        let params = Params {
            kind: Kind::RadarStation,
            paint: Paint::Grey,
            trim: None,
            front: None,
            features: Vec::new(),
        };
        let size = [3.42, 3.90, 3.42];
        let mesh = mesh_of(&params, size, 700, FitMode::Exact);
        assert_eq!(coplanar_colour_overlaps(&mesh, 1e-4), Vec::<String>::new());
        // The dish is tilted 35 degrees, its highest point the box top. Its face is a bowl:
        // `depth` radii forward of the centre plane at `r` radii from the axis.
        let (sin, cos) = 35.0f32.to_radians().sin_cos();
        let radius = 1.65;
        let centre_y = 3.90 - radius * (75.0f32.to_radians().sin() * cos + 0.28 * sin);
        let face = |r: f32| {
            if r < 0.55 {
                0.09 * ((r - 0.12) / 0.43).max(0.0)
            } else {
                0.19f32.mul_add((r - 0.55) / 0.45, 0.09)
            }
        };
        let behind = |p: [f32; 3]| {
            let (y, z) = (p[1] - centre_y, p[2]);
            let depth = y.mul_add(sin, z * cos) / radius;
            let up = y.mul_add(cos, -(z * sin));
            let r = p[0].hypot(up) / radius;
            r > 1.0 || depth <= face(r)
        };
        let mast = colours(&params).0.darker(0.5).0;
        for ((corners, _), colour) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            if colour.first() != Some(&mast) {
                continue;
            }
            let [a, b, c] = *corners;
            let mid = |p: [f32; 3], q: [f32; 3]| [0, 1, 2].map(|i| f32::midpoint(p[i], q[i]));
            for p in [a, b, c, mid(a, b), mid(b, c), mid(c, a)] {
                assert!(behind(p), "the mast shows through the dish at {p:?}");
            }
        }
    }

    #[test]
    fn the_radar_station_dish_faces_plus_z_and_up() {
        let params = Params {
            kind: Kind::RadarStation,
            paint: Paint::Grey,
            trim: None,
            front: None,
            features: Vec::new(),
        };
        let size = [3.42, 3.90, 3.42];
        let mesh = mesh_of(&params, size, 700, FitMode::Exact);
        assert!(!mesh.triangles.is_empty(), "the radar station");
        let face_colours = [swatch::WHITE.0, swatch::CHROME.0];
        let mut highest = [0.0, f32::NEG_INFINITY, 0.0];
        let mut feed_tip_z = f32::NEG_INFINITY;
        for ((corners, _), colours) in mesh.triangles.iter().zip(&mesh.corner_colours) {
            for (p, colour) in corners.iter().zip(colours) {
                if face_colours.contains(colour) && p[1] > highest[1] {
                    highest = *p;
                }
                if *colour == swatch::DARK_BLUE.0 {
                    feed_tip_z = feed_tip_z.max(p[2]);
                }
            }
        }
        assert!(
            highest[2] < 0.0,
            "the highest dish vertex is on the -z side of the centre: {highest:?}"
        );
        assert!(
            feed_tip_z > 0.0,
            "the feed tip is on the +z side of the centre: {feed_tip_z}"
        );
        let generous = mesh_of(&params, size, 2000, FitMode::Exact);
        assert_eq!(
            mesh.triangles.len(),
            generous.triangles.len(),
            "every piece is drawn at budget 700"
        );
    }

    /// The height where a vertical ray down at `[x, z]` first meets `mesh`, if any.
    fn ray_down(mesh: &OpenModelMesh, at: [f32; 2]) -> Option<f32> {
        let mut hit: Option<f32> = None;
        for (corners, _) in &mesh.triangles {
            let [[x0, y0, z0], [x1, y1, z1], [x2, y2, z2]] = *corners;
            let det = (x1 - x0) * (z2 - z0) - (x2 - x0) * (z1 - z0);
            if det.abs() < 1e-12 {
                continue;
            }
            let px = at[0] - x0;
            let pz = at[1] - z0;
            let u = (px * (z2 - z0) - (x2 - x0) * pz) / det;
            let v = ((x1 - x0) * pz - px * (z1 - z0)) / det;
            if u < -1e-6 || v < -1e-6 || u + v > 1.0 + 1e-6 {
                continue;
            }
            let y = y0 + u * (y1 - y0) + v * (y2 - y0);
            if hit.is_none_or(|top| y > top) {
                hit = Some(y);
            }
        }
        hit
    }

    #[test]
    fn an_open_top_hull_has_a_well_in_its_deck() {
        let size = [1.22, 0.55, 1.83];
        let mut open = row(Kind::TankHull, &[Feature::OpenTop]);
        open.paint = Paint::Olive;
        let mut closed = open.clone();
        closed.features.clear();
        let open_mesh = mesh_of(&open, size, 3000, FitMode::Exact);
        let closed_mesh = mesh_of(&closed, size, 3000, FitMode::Exact);
        let middle = [0.0, 0.0];
        let well_stop =
            ray_down(&open_mesh, middle).expect("the open hull has a face in its middle");
        // An open hull's rim tops its box.
        assert!(
            well_stop < 0.7 * size[1],
            "the open well stops the ray at {well_stop}, too near the rim"
        );
        let deck =
            ray_down(&closed_mesh, middle).expect("the closed deck covers the hull's middle");
        assert!(
            (deck - 0.929 * size[1]).abs() < 0.01 * size[1],
            "the closed hull's deck is at {deck}, not 0.929 of the box height"
        );
        assert!(
            deck > well_stop,
            "the deck {deck} stands above the well stop {well_stop}"
        );
    }

    #[test]
    fn tracks_touch_the_ground() {
        let params = Params {
            kind: Kind::TankHull,
            paint: Paint::Brown,
            trim: Some(Paint::Olive),
            front: None,
            features: Vec::new(),
        };
        let mesh = mesh_of(&params, [1.22, 0.55, 1.83], 1240, FitMode::Exact);
        let (lo, _) = extents(&mesh);
        assert!(lo[1].abs() <= 1e-3, "hull's lowest corner is at {}", lo[1]);
        for (kind, features, size) in [
            (Kind::AaTank, &[][..], [1.2, 1.42, 2.7]),
            (Kind::RadarTruck, &[][..], [0.9, 1.15, 1.92]),
            (Kind::Tank, &[Feature::Wedge][..], [1.78, 1.06, 4.26]),
        ] {
            let mesh = mesh_of(&row(kind, features), size, 2100, FitMode::Exact);
            let (lo, _) = extents(&mesh);
            assert!(
                lo[1].abs() <= 1e-3,
                "{kind:?}'s lowest corner is at {}",
                lo[1]
            );
        }
    }

    #[test]
    fn the_tent_ridge_runs_along_the_long_axis() {
        let params = Params {
            front: Some(Side::N),
            ..row(Kind::Tent, &[Feature::Medic])
        };
        let mesh = mesh_of(&params, [9.34, 2.66, 9.0], 350, FitMode::Exact);
        let (_, hi) = extents(&mesh);
        let ridge: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| *corners)
            .filter(|p| p[1] > hi[1] - 1e-3)
            .collect();
        let span = |axis: usize| {
            let values = ridge.iter().map(|p| p[axis]);
            values.clone().fold(f32::NEG_INFINITY, f32::max) - values.fold(f32::INFINITY, f32::min)
        };
        assert!(
            span(2) > span(0),
            "ridge spans x {} and z {}",
            span(0),
            span(2)
        );
    }

    #[test]
    fn the_aa_tank_has_four_separate_raised_barrels() {
        let [w, h, l] = [1.2, 1.42, 2.7];
        let params = Params {
            paint: Paint::Olive,
            ..row(Kind::AaTank, &[])
        };
        let mesh = mesh_of(&params, [w, h, l], 2100, FitMode::Exact);
        let gun = swatch::NAVY_GREY.darker(0.35).0;
        let corners: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| colours.iter().all(|colour| *colour == gun))
            .flat_map(|((corners, _), _)| *corners)
            .collect();
        // A barrel rises 0.38 h over 0.445 l, so height less that slope tells the lower pair
        // from the upper one.
        let residual = |p: &[f32; 3]| p[1] - p[2] * (0.38 * h) / (0.445 * l);
        let least = corners.iter().map(residual).fold(f32::INFINITY, f32::min);
        let most = corners
            .iter()
            .map(residual)
            .fold(f32::NEG_INFINITY, f32::max);
        let middle = f32::midpoint(least, most);
        for (east, upper) in [(false, false), (false, true), (true, false), (true, true)] {
            let barrel: Vec<_> = corners
                .iter()
                .filter(|p| (p[0] > 0.0) == east && (residual(p) > middle) == upper)
                .collect();
            assert!(barrel.len() >= 16, "barrel east {east} upper {upper}");
            let end = |sign: f32| {
                barrel
                    .iter()
                    .copied()
                    .max_by(|a, b| (sign * a[2]).total_cmp(&(sign * b[2])))
                    .expect("corners")
            };
            assert!(
                end(1.0)[1] > end(-1.0)[1] + 0.2 * h,
                "rises toward the nose"
            );
            assert!(
                barrel.iter().all(|p| p[0].abs() > 0.1 * w),
                "clear of the middle"
            );
        }
        let between = corners
            .iter()
            .filter(|p| (residual(p) - middle).abs() < 0.01 * h)
            .count();
        assert_eq!(between, 0, "a gap between the lower and upper barrels");
    }

    #[test]
    fn the_radar_panel_stands_above_a_tracked_hull() {
        let [w, h, l] = [0.9, 1.15, 1.92];
        let params = row(Kind::RadarTruck, &[]);
        let mesh = mesh_of(&params, [w, h, l], 2596, FitMode::Exact);
        let (lo, hi) = extents(&mesh);
        assert!(lo[1].abs() <= 1e-3, "the belts touch the ground");
        // The cab roof is at 0.64 of the height; only the panel and strut stand above it.
        let above: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| *corners)
            .filter(|p| p[1] > 0.66 * h)
            .collect();
        assert!(!above.is_empty(), "something stands above the cab");
        assert!((hi[1] - h).abs() <= 0.01 * h, "the panel reaches the top");
        let nose = f32::midpoint(lo[2], hi[2]) + 0.18 * l;
        assert!(above.iter().all(|p| p[2] < nose), "behind the cab roof");
    }

    #[test]
    fn a_long_gun_overhangs_the_hull() {
        let size = [1.72, 1.2, 4.26];
        let mesh = mesh_of(
            &row(Kind::Tank, &[Feature::LongGun]),
            size,
            2000,
            FitMode::Exact,
        );
        // The hull and tracks stop at 0.74 of the length; only the gun goes on to the nose.
        let beyond: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| *corners)
            .filter(|p| p[2] > -size[2] / 2.0 + 0.75 * size[2])
            .collect();
        assert!(!beyond.is_empty(), "the gun passes the hull");
        assert!(
            beyond.iter().all(|p| p[0].abs() <= 0.06 * size[0]),
            "only the gun passes the hull"
        );
    }

    #[test]
    fn a_raised_rack_rises_toward_the_nose() {
        let size = [0.96, 3.64, 6.36];
        let raised = row(Kind::LauncherTruck, &[Feature::RackRaised, Feature::Camo]);
        let stowed = row(Kind::LauncherTruck, &[Feature::Camo]);
        let raised_mesh = mesh_of(&raised, size, 2000, FitMode::Exact);
        let stowed_size = [0.96, 1.82, 5.92];
        let stowed_mesh = mesh_of(&stowed, stowed_size, 2000, FitMode::Exact);
        let pivot_z = -size[2] / 2.0 + 0.184 * size[2];
        let mut top = f32::NEG_INFINITY;
        let mut top_z = f32::NEG_INFINITY;
        for (corners, _) in &raised_mesh.triangles {
            for p in corners {
                if p[1] > top {
                    top = p[1];
                    top_z = p[2];
                }
            }
        }
        let top_share = top / size[1];
        assert!(
            (top_share - 1.0).abs() <= 0.01,
            "raised rack top at {top_share} of the box height"
        );
        assert!(
            top_z > pivot_z,
            "raised rack's highest vertex at z {top_z}, pivot at {pivot_z}"
        );
        let (_, stowed_hi) = extents(&stowed_mesh);
        assert!(
            (stowed_hi[1] / stowed_size[1] - 1.0).abs() <= 0.01,
            "stowed top at {} of its box height",
            stowed_hi[1] / stowed_size[1]
        );
    }

    #[test]
    fn camo_patches_do_not_overlap_and_add_triangles() {
        let panels = [
            Panel {
                plane: 0.43,
                outward: 1.0,
                up: false,
                along: [0.0, 1.8],
                span: [0.3, 0.9],
                cols: 3,
                rows: 2,
            },
            Panel {
                plane: -0.43,
                outward: -1.0,
                up: false,
                along: [0.0, 1.8],
                span: [0.3, 0.9],
                cols: 3,
                rows: 2,
            },
        ];
        let mut rng = Rng::new(7, "camo");
        let slabs = camo_slabs(&panels, &mut rng);
        assert!(!slabs.is_empty(), "camo drew no patches");
        // Each patch keeps to its own cell of its panel, so no two overlap.
        let mut cells = Vec::new();
        for slab in &slabs {
            let panel = &panels[slab.panel];
            let cell = [0, 1].map(|k| {
                let (range, count) = if k == 0 {
                    (panel.span, panel.rows)
                } else {
                    (panel.along, panel.cols)
                };
                let step = (range[1] - range[0]) / count as f32;
                let at = slab.ring.map(|p| (p[k] - range[0]) / step);
                let low = at.iter().copied().fold(f32::MAX, f32::min);
                let high = at.iter().copied().fold(f32::MIN, f32::max);
                let cell = f32::midpoint(low, high).floor();
                assert!(
                    low >= cell - 1e-4 && high <= cell + 1.0 + 1e-4,
                    "{low}..{high}"
                );
                cell
            });
            assert!(
                !cells.contains(&(slab.panel, cell)),
                "two patches in a cell"
            );
            cells.push((slab.panel, cell));
        }
        let mut model = Model::new();
        model.add(
            Solid::box_(Box3::from_min_max([-0.43, 0.3, 0.0], [0.43, 0.9, 1.8]).expect("a box")),
            swatch::DESERT,
            Look::Flat,
        );
        let mut budget = Budget(u32::MAX);
        for slab in &slabs {
            assert!(slab.lay(&panels, &mut model, &mut budget, 0.005));
        }
        let size = [0.86, 1.03, 2.2];
        let camo = mesh_of(
            &row(Kind::Humvee, &[Feature::Camo]),
            size,
            2000,
            FitMode::Exact,
        );
        let plain = mesh_of(&row(Kind::Humvee, &[]), size, 2000, FitMode::Exact);
        assert!(
            camo.triangles.len() > plain.triangles.len(),
            "camo adds triangles ({} with, {} without)",
            camo.triangles.len(),
            plain.triangles.len()
        );
    }

    #[test]
    fn desert_camo_covers_the_sides_and_top_of_each_vehicle() {
        let rows = [
            row(Kind::Humvee, &[Feature::RoofGun, Feature::Camo]),
            row(Kind::TankHull, &[Feature::Camo]),
            row(Kind::LauncherTruck, &[Feature::Camo]),
            row(Kind::LauncherTruck, &[Feature::RackRaised, Feature::Camo]),
        ];
        let size = [1.0, 1.4, 2.5];
        let axis_face_count = |mesh: &OpenModelMesh, axis: usize| {
            mesh.triangles
                .iter()
                .filter(|(corners, _)| {
                    let normal = crate::solid::facet(*corners);
                    let length = normal.iter().map(|part| part * part).sum::<f32>().sqrt();
                    length > 0.0 && normal[axis].abs() / length > 0.9
                })
                .count()
        };
        for params in rows {
            let mut plain = params.clone();
            plain.features.retain(|feature| *feature != Feature::Camo);
            let mesh = mesh_of(&params, size, 3000, FitMode::Exact);
            let plain_mesh = mesh_of(&plain, size, 3000, FitMode::Exact);
            // A stowed rack's sides lie among the wheels.
            let stowed = params.kind == Kind::LauncherTruck && !has(&params, Feature::RackRaised);
            assert!(
                stowed || axis_face_count(&mesh, 0) > axis_face_count(&plain_mesh, 0),
                "{params:?} adds camouflage faces facing the sides"
            );
            assert!(
                axis_face_count(&mesh, 1) > axis_face_count(&plain_mesh, 1),
                "{params:?} adds camouflage faces facing upward"
            );
        }
    }

    #[test]
    fn tank_mark_wraps_from_the_rear_face_onto_the_roof() {
        let size = [1.0, 1.4, 2.5];
        let mesh = mesh_of(
            &row(Kind::Tank, &[Feature::Mark]),
            size,
            3000,
            FitMode::Exact,
        );
        let red_normals: Vec<_> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| colours.iter().all(|colour| *colour == swatch::RED.0))
            .map(|((corners, _), _)| {
                let normal = crate::solid::facet(*corners);
                let length = normal.iter().map(|part| part * part).sum::<f32>().sqrt();
                normal.map(|part| part / length)
            })
            .collect();
        assert_eq!(red_normals.len(), 4, "the wrap has two two-triangle faces");
        assert!(
            red_normals.iter().all(|normal| normal[0].abs() < 0.1),
            "the mark stays off the turret's side walls"
        );
        assert!(
            red_normals.iter().filter(|normal| normal[1] > 0.9).count() == 2,
            "the mark continues onto the turret roof"
        );
        assert!(
            red_normals.iter().filter(|normal| normal[2] < -0.8).count() == 2,
            "the mark covers the rear sloped turret face"
        );
    }

    #[test]
    fn north_facing_field_gun_uses_a_thinner_barrel_and_trail() {
        let mut params = row(Kind::TowedGun, &[Feature::Shield]);
        params.paint = Paint::Olive;
        params.trim = Some(Paint::Grey);
        params.front = Some(Side::N);
        let size = [2.34, 0.80, 1.32];
        let mesh = mesh_of(&params, size, 3000, FitMode::Exact);
        let barrel_points: Vec<_> = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| {
                colours
                    .iter()
                    .all(|colour| *colour == Paint::Grey.colour().0)
            })
            .flat_map(|((corners, _), _)| corners.iter())
            // The mesh is centred, so this keeps the front quarter.
            .filter(|point| point[2] > 0.25 * size[2])
            .collect();
        let barrel_height = barrel_points
            .iter()
            .map(|point| point[1])
            .fold(f32::NEG_INFINITY, f32::max)
            - barrel_points
                .iter()
                .map(|point| point[1])
                .fold(f32::INFINITY, f32::min);
        assert!(
            !barrel_points.is_empty() && barrel_height < 0.15 * size[1],
            "the north-facing barrel stays slender after fit (height {barrel_height})"
        );
    }

    #[test]
    fn upright_ordnance_stands_nose_up_from_the_bottom_of_its_box() {
        for (kind, features) in [
            (Kind::StandingMissile, &[][..]),
            (Kind::Bomb, &[Feature::Upright][..]),
        ] {
            let mesh = mesh_of(&row(kind, features), [0.3, 3.6, 0.3], 1000, FitMode::Exact);
            let (lo, hi) = extents(&mesh);
            let points = mesh.triangles.iter().flat_map(|(corners, _)| corners);
            let tip: Vec<_> = points.filter(|p| p[1] > hi[1] - 1e-3).collect();
            assert!((hi[1] - lo[1] - 3.6).abs() <= 1e-3);
            assert!(!tip.is_empty());
            assert!(tip.iter().all(|p| p[0].abs() < 0.05 && p[2].abs() < 0.05));
        }
    }

    #[test]
    fn the_mine_is_flat() {
        let size = [0.36, 0.09, 0.36];
        // Unfitted, so the box cannot flatten a tall model.
        let mesh = mesh_of(&row(Kind::Mine, &[]), size, 370, FitMode::Exact);
        let (lo, hi) = extents(&mesh);
        assert!(hi[1] - lo[1] <= size[1] + 1e-3);
        assert!(hi[0] - lo[0] >= 3.0 * (hi[1] - lo[1]));
        assert!(mesh.smooth.is_empty(), "the mine is faceted");
    }

    #[test]
    fn a_pitched_missile_has_its_nose_above_its_tail() {
        let height_at = |features: &[Feature]| {
            let mesh = mesh_of(
                &row(Kind::Missile, features),
                [0.66, 0.87, 1.92],
                260,
                FitMode::Exact,
            );
            // The ends of the round body: its smooth faces.
            let points: Vec<_> = mesh
                .smooth
                .iter()
                .flat_map(|s| mesh.triangles[s.triangle].0)
                .collect();
            // The mean height of the points furthest along `sign * z`.
            let end = |sign: f32| {
                let far = points
                    .iter()
                    .map(|p| sign * p[2])
                    .fold(f32::NEG_INFINITY, f32::max);
                let ys: Vec<f32> = points
                    .iter()
                    .filter(|p| sign * p[2] > far - 1e-3)
                    .map(|p| p[1])
                    .collect();
                ys.iter().sum::<f32>() / ys.len() as f32
            };
            end(1.0) - end(-1.0)
        };
        assert!(height_at(&[Feature::Pitched]) > 0.2);
        assert!(height_at(&[]).abs() < 0.2);
    }

    #[test]
    fn a_feature_a_kind_does_not_use_is_rejected() {
        for (params, name) in [
            (row(Kind::TankHull, &[Feature::RoofGun]), "roof_gun"),
            (row(Kind::Humvee, &[Feature::RackRaised]), "rack_raised"),
            (row(Kind::LauncherTruck, &[Feature::RoofGun]), "roof_gun"),
            (row(Kind::TankHull, &[Feature::RackRaised]), "rack_raised"),
            (row(Kind::Humvee, &[Feature::Pods]), "pods"),
            (row(Kind::Tank, &[Feature::Shield]), "shield"),
            (row(Kind::Apc, &[Feature::Base]), "base"),
            (row(Kind::Missile, &[Feature::Upright]), "upright"),
            (row(Kind::Bomb, &[Feature::Skirt]), "skirt"),
            (row(Kind::CruiseMissile, &[Feature::Flame]), "flame"),
            (row(Kind::RadarTruck, &[Feature::Medic]), "medic"),
            (row(Kind::Tank, &[Feature::LaunchRail]), "launch_rail"),
            (row(Kind::Tank, &[Feature::Mortar]), "mortar"),
            (row(Kind::Tank, &[Feature::Radar]), "radar"),
            (row(Kind::Tank, &[Feature::Booster]), "booster"),
            (row(Kind::Tank, &[Feature::Finless]), "finless"),
            (row(Kind::Tank, &[Feature::Staged]), "staged"),
            (row(Kind::TankHull, &[Feature::Wedge]), "wedge"),
            (row(Kind::TankHull, &[Feature::LongGun]), "long_gun"),
            (row(Kind::Tank, &[Feature::Casemate]), "casemate"),
        ] {
            let err = Military::check(&params).expect_err("the feature must be refused");
            assert!(err.to_string().contains(name), "{name} refusal says: {err}");
        }
        let dup = row(Kind::Humvee, &[Feature::Camo, Feature::Camo]);
        let err = Military::check(&dup).expect_err("a duplicate feature must be refused");
        assert!(
            err.to_string().contains("twice"),
            "duplicate refusal says: {err}"
        );
        // Camo is allowed on the vehicle kinds that carry painted panels.
        for kind in [
            Kind::Humvee,
            Kind::TankHull,
            Kind::LauncherTruck,
            Kind::TrackedLauncher,
        ] {
            Military::check(&row(kind, &[Feature::Camo])).expect("camo is allowed");
        }
        for (params, names) in [
            (row(Kind::GunMount, &[]), &["launch_rail", "mortar"][..]),
            (
                row(Kind::Apc, &[Feature::Casemate, Feature::Turret]),
                &["casemate", "turret"][..],
            ),
            (
                row(Kind::Apc, &[Feature::Casemate, Feature::RoofGun]),
                &["casemate", "roof_gun"][..],
            ),
            (
                row(Kind::GunMount, &[Feature::LaunchRail, Feature::Mortar]),
                &["launch_rail", "mortar"][..],
            ),
            (
                row(
                    Kind::LauncherTruck,
                    &[Feature::Missile, Feature::RackRaised],
                ),
                &["missile", "rack_raised"][..],
            ),
            (
                row(Kind::LauncherTruck, &[Feature::Missile, Feature::Pods]),
                &["missile", "pods"][..],
            ),
            (
                row(
                    Kind::LauncherTruck,
                    &[Feature::Missile, Feature::TrailerRail],
                ),
                &["missile", "trailer_rail"][..],
            ),
            (
                row(Kind::Missile, &[Feature::Booster]),
                &["booster", "flame"][..],
            ),
            (
                row(Kind::Missile, &[Feature::Banded]),
                &["banded", "flame"][..],
            ),
            (
                row(
                    Kind::Missile,
                    &[Feature::Booster, Feature::Banded, Feature::Flame],
                ),
                &["booster", "banded"][..],
            ),
            (
                row(
                    Kind::Missile,
                    &[Feature::Booster, Feature::Flame, Feature::Pitched],
                ),
                &["booster", "pitched"][..],
            ),
            (
                row(
                    Kind::Missile,
                    &[Feature::Banded, Feature::Flame, Feature::Pitched],
                ),
                &["banded", "pitched"][..],
            ),
            (
                row(Kind::Tank, &[Feature::Wedge, Feature::TwinGun]),
                &["wedge", "twin_gun"][..],
            ),
            (
                row(Kind::Tank, &[Feature::Wedge, Feature::Mark]),
                &["wedge", "mark"][..],
            ),
            (
                row(Kind::Tank, &[Feature::LongGun, Feature::Wedge]),
                &["long_gun", "wedge"][..],
            ),
            (
                row(Kind::Tank, &[Feature::LongGun, Feature::TwinGun]),
                &["long_gun", "twin_gun"][..],
            ),
            (
                row(Kind::Tank, &[Feature::LongGun, Feature::Mark]),
                &["long_gun", "mark"][..],
            ),
            (
                row(Kind::SpGun, &[Feature::Radar]),
                &["radar", "twin_gun"][..],
            ),
            (
                row(Kind::StandingMissile, &[Feature::Staged]),
                &["staged", "finless"][..],
            ),
            (
                row(Kind::StandingMissile, &[Feature::Finless, Feature::Pit]),
                &["finless", "pit"][..],
            ),
            (
                row(Kind::StandingMissile, &[Feature::Finless, Feature::Tube]),
                &["finless", "tube"][..],
            ),
            (
                row(Kind::StandingMissile, &[Feature::Finless, Feature::Skirt]),
                &["finless", "skirt"][..],
            ),
            (
                row(Kind::LauncherTruck, &[Feature::RackRaised, Feature::Pods]),
                &["rack_raised", "pods"][..],
            ),
            (
                row(Kind::LauncherTruck, &[Feature::Pods, Feature::TrailerRail]),
                &["pods", "trailer_rail"][..],
            ),
        ] {
            let err = Military::check(&params).expect_err("the pair must be refused");
            let text = err.to_string();
            for name in names {
                assert!(text.contains(name), "{names:?} refusal says: {text}");
            }
        }
    }

    #[test]
    fn a_tank_gun_points_plus_z() {
        let size = [0.9, 0.8, 2.6];
        let mesh = mesh_of(&row(Kind::Tank, &[]), size, 4000, FitMode::Exact);
        let (lo, hi) = extents(&mesh);
        let high = lo[1] + 0.55 * (hi[1] - lo[1]);
        // The vertex furthest along +z is the muzzle, high on the turret; the one furthest
        // along -z is the hull's tail, low.
        let mut points: Vec<[f32; 3]> = mesh.triangles.iter().flat_map(|(c, _)| *c).collect();
        points.sort_by(|a, b| a[2].total_cmp(&b[2]));
        let (tail, nose) = (points[0], points[points.len() - 1]);
        assert!(
            nose[1] > high,
            "the +z end of a tank is its gun (y {})",
            nose[1]
        );
        assert!(
            tail[1] < high,
            "the -z end of a tank is its low hull (y {})",
            tail[1]
        );
    }

    #[test]
    fn heading_turns_a_front_n_row_to_its_box() {
        // An x-long site with front `e`: the local box is [z, y, x] and the nose turns to +x.
        let mut params = row(Kind::Humvee, &[Feature::RoofGun]);
        params.front = Some(Side::E);
        let size = [2.2, 1.03, 0.86];
        let mesh = mesh_of(&params, size, 2000, FitMode::Exact);
        let (lo, hi) = extents(&mesh);
        assert!(
            hi[0] - lo[0] > hi[2] - lo[2],
            "the vehicle runs along x ({} by {})",
            hi[0] - lo[0],
            hi[2] - lo[2]
        );
        // The black grille sits on the nose face, so a black corner reaches the +x end.
        let nose = mesh
            .triangles
            .iter()
            .zip(&mesh.corner_colours)
            .filter(|(_, colours)| colours.contains(&swatch::BLACK.0))
            .flat_map(|((corners, _), _)| corners.iter())
            .map(|p| p[0])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            nose > 0.95 * size[0] / 2.0,
            "a black grille corner reaches x {nose} of {}",
            size[0] / 2.0
        );
    }
}
