//! The military recipe (#2524): a desert 4x4 with a roof gun, a turretless tracked hull and a
//! rocket-launcher truck, each built at yaw 0 with its nose on `+z` in the box's own orientation.
//!
//! A row names the kind, its paint and trim, the side its front faces and its features.
//! The recipe decides every size and place inside the box.
//! Pieces are spent in table order, so a short budget drops the later pieces first.

mod armour;

use serde::Deserialize;

use crate::parts::body;
use crate::parts::paint::Paint;
use crate::prelude::*;
use crate::solid::Solid;

/// The military recipe.
#[derive(Clone, Copy, Debug)]
pub struct Military;

/// Which military vehicle a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A desert-camouflage 4x4 with a cabin and, with `roof_gun`, a gun ring and gun.
    Humvee,
    /// A turretless tracked hull: painted tracks, a sloped hull and a striped deck.
    TankHull,
    /// A launcher truck: a low cab-over chassis carrying a hinged rocket rack.
    LauncherTruck,
}

/// What a military row adds to its kind.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// The humvee's roof gun ring and gun.
    RoofGun,
    /// Blotches of two darker shades over the vehicle's paint.
    Camo,
    /// The launcher truck's rack raised toward the nose; absent lays it flat on the bed.
    RackRaised,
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

/// One camouflage slab: its `[z0, y0, z1, y1]` rectangle on its panel and its model.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "panel and rect are read by the camo tests, which prove the slabs do not overlap"
    )
)]
struct Slab {
    panel: usize,
    rect: [f32; 4],
    model: Model,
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

/// The camouflage patches of `panels`, one triangle per kept grid cell.
///
/// Each patch is a triangular plate inside its own cell, one cell edge as its base and its
/// apex anywhere on the opposite side, so no two patches of a panel overlap and none is a
/// box: the blotches read as the angular splinters a desert scheme is painted in.
/// A patch sinks `thick` metres into the face and stands proud of it by `proud` metres, so no
/// face of a patch shares a plane with the face it blotches.
/// Colours alternate between a darker shade of the paint and olive drab by cell.
fn camo_slabs(panels: &[Panel], paint: Colour, rng: &mut Rng, thick: f32, proud: f32) -> Vec<Slab> {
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
                // The cell, shrunk a little so neighbours never touch.
                let (cz0, cy0) = (
                    panel.along[0] + col as f32 * cell_z + 0.02 * cell_z,
                    panel.span[0] + row as f32 * cell_y + 0.02 * cell_y,
                );
                let (cz1, cy1) = (cz0 + 0.96 * cell_z, cy0 + 0.96 * cell_y);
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
                let (d0, d1) = if panel.outward > 0.0 {
                    (panel.plane - thick, panel.plane + proud)
                } else {
                    (panel.plane - proud, panel.plane + thick)
                };
                let axis = if panel.up { Axis::Y } else { Axis::X };
                let Ok(profile) = Profile::poly(&points) else {
                    continue;
                };
                let Ok(plate) = Solid::extrude(&profile, axis, d0..d1, Caps::Both) else {
                    continue;
                };
                let ink = if (col + row + panel_index) % 2 == 0 {
                    paint.darker(0.35)
                } else {
                    swatch::OLIVE_DRAB
                };
                let mut model = Model::new();
                model.add(plate, ink, Look::Flat);
                out.push(Slab {
                    panel: panel_index,
                    rect: [cz0, cy0, cz1, cy1],
                    model,
                });
            }
        }
    }
    out
}

impl Recipe for Military {
    const NAME: &'static str = "military";
    // The launcher truck's core at the 8-facet tier this budget selects (site.detail):
    // chassis 12 tris + cab about 36 + five axles of 128 tris each (two 8-side wheels at
    // 4*8-4 = 28 tris a rod, tyre and hub, plus a 16-tri axle rod) + rack 12 is about 700.
    const FLOOR: u32 = 700;
    const FIT: FitMode = FitMode::Stretch;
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
            Kind::TankHull => armour::tank_hull(p, site, local_box, &mut budget, &mut local),
            Kind::LauncherTruck => {
                armour::launcher_truck(p, site, local_box, &mut budget, &mut local);
            }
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
        let misplaced = |feature: Feature, only: Kind, name: &str| {
            if p.kind != only && has(p, feature) {
                return Some(RecipeError::invalid(format!(
                    "{name} is only for the {only_name}",
                    only_name = match only {
                        Kind::Humvee => "humvee",
                        Kind::TankHull => "tank_hull",
                        Kind::LauncherTruck => "launcher_truck",
                    }
                )));
            }
            None
        };
        if let Some(err) = misplaced(Feature::RoofGun, Kind::Humvee, "roof_gun") {
            return Err(err);
        }
        if let Some(err) = misplaced(Feature::RackRaised, Kind::LauncherTruck, "rack_raised") {
            return Err(err);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};
    use stunt_core::world::OpenModelMesh;

    /// The 0x3E13 humvee row.
    const HUMVEE_ROW: &str =
        r#"{ kind = "humvee", paint = "desert", features = ["roof_gun", "camo"] }"#;
    /// The 0x3E1C launcher truck row.
    const LAUNCHER_ROW: &str =
        r#"{ kind = "launcher_truck", paint = "desert", features = ["rack_raised", "camo"] }"#;
    /// The 0x3E2A tank hull row.
    const HULL_ROW: &str = r#"{ kind = "tank_hull", paint = "brown", trim = "olive" }"#;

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
    fn military_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case::<Params>("humvee-3E13", HUMVEE_ROW),
            recipe_case::<Params>("launcher-truck-3E1C", LAUNCHER_ROW),
            recipe_case::<Params>("tank-hull-3E2A", HULL_ROW),
        ];
        check_recipe::<Military>(
            &cases,
            &[(1186, 0), (879, 0), (124, 0)],
            CheckOpts {
                fit: Military::FIT,
                // Bands-painted faces are sheets whose rims lie on neighbouring solids, and
                // the gun tube is open at the bottom where it sits on the roof, so the
                // whole mesh's edges cannot pair up (verified: true fails on the humvee).
                closed_solids: false,
                allow_empty: false,
            },
        );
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
    }

    #[test]
    fn a_raised_rack_rises_toward_the_nose() {
        let size = [0.96, 3.64, 6.36];
        let raised = row(Kind::LauncherTruck, &[Feature::RackRaised, Feature::Camo]);
        let stowed = row(Kind::LauncherTruck, &[Feature::Camo]);
        let raised_mesh = mesh_of(&raised, size, 2000, FitMode::Exact);
        let stowed_mesh = mesh_of(&stowed, size, 2000, FitMode::Exact);
        let pivot_z = -size[2] / 2.0 + 0.20 * size[2];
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
            (top_share - 0.96).abs() <= 0.04,
            "raised rack top at {top_share} of the box height"
        );
        assert!(
            top_z > pivot_z,
            "raised rack's highest vertex at z {top_z}, pivot at {pivot_z}"
        );
        let (_, stowed_hi) = extents(&stowed_mesh);
        assert!(
            stowed_hi[1] < 0.60 * size[1],
            "stowed top at {} of the box height",
            stowed_hi[1] / size[1]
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
        let slabs = camo_slabs(&panels, swatch::DESERT, &mut rng, 0.013, 0.004);
        assert!(!slabs.is_empty(), "camo drew no slabs");
        assert!(
            slabs.iter().all(|s| s.model.tris() == 8),
            "every patch is an 8-triangle triangular plate"
        );
        for (i, a) in slabs.iter().enumerate() {
            for b in slabs.iter().skip(i + 1) {
                if a.panel != b.panel {
                    continue;
                }
                let overlap = a.rect[0] < b.rect[2]
                    && b.rect[0] < a.rect[2]
                    && a.rect[1] < b.rect[3]
                    && b.rect[1] < a.rect[3];
                assert!(
                    !overlap,
                    "panel {} slabs {:?} and {:?} overlap",
                    a.panel, a.rect, b.rect
                );
            }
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
    fn a_feature_a_kind_does_not_use_is_rejected() {
        for (params, name) in [
            (row(Kind::TankHull, &[Feature::RoofGun]), "roof_gun"),
            (row(Kind::Humvee, &[Feature::RackRaised]), "rack_raised"),
            (row(Kind::LauncherTruck, &[Feature::RoofGun]), "roof_gun"),
            (row(Kind::TankHull, &[Feature::RackRaised]), "rack_raised"),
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
        // Camo is allowed on all three kinds.
        for kind in [Kind::Humvee, Kind::TankHull, Kind::LauncherTruck] {
            Military::check(&row(kind, &[Feature::Camo])).expect("camo is allowed");
        }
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
