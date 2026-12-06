//! Reads the clean-room stand-in island (`data/island/features.toml`) and actor boxes
//! (`data/island/props.toml`), issue #1846.

use std::path::{Path, PathBuf};

use serde::Deserialize;
use stunt_core::world::{
    Axis, CityGrid, Coast, IslandFeatures, PlaneKind, PlaneSpec, PropClass, PropStandIn, Rail,
    Runway, StandInBox, class_colour, generator_mesh,
};

/// Palette index of a stand-in tunnel's walls (`[I3]`).
const TUNNEL_COLOUR: u8 = 13;

/// The stand-in island and the actor boxes that fill in for missing shapes.
#[derive(Clone, Debug)]
pub(crate) struct StandIn {
    pub(crate) features: IslandFeatures,
    pub(crate) props: Vec<PropStandIn>,
}

/// The committed stand-in directory: the first `data/island` holding `features.toml` above
/// the working directory or the executable, else `data/island` as given.
pub(crate) fn default_dir() -> PathBuf {
    let relative = Path::new("data/island");
    let starts = [std::env::current_dir().ok(), std::env::current_exe().ok()];
    starts
        .iter()
        .flatten()
        .flat_map(|start| start.ancestors())
        .map(|dir| dir.join(relative))
        .find(|dir| dir.join("features.toml").is_file())
        .unwrap_or_else(|| relative.to_path_buf())
}

/// Reads `features.toml` and `props.toml` from `dir`, applying `planes.toml`'s plane specs when
/// present, and giving props and city grids the pack
/// models `prop_assets.toml` maps them to, read from `assets/packs` two levels above `dir`.
pub(crate) fn read_stand_in(dir: &Path) -> Result<StandIn, String> {
    let mut props = read_props(&dir.join("props.toml"))?;
    let planes = dir.join("planes.toml");
    if planes.is_file() {
        apply_planes(&mut props, &read_text(&planes)?)
            .map_err(|e| format!("{}: {e}", planes.display()))?;
    }
    let mut features = read_island_features(&dir.join("features.toml"))?;
    crate::prop_assets::apply_prop_assets(
        &mut props,
        &mut features,
        &dir.join("prop_assets.toml"),
        &dir.join("../../assets/packs"),
    )?;
    Ok(StandIn { features, props })
}

/// Gives each prop that a `planes.toml` row names that row's plane spec (issue #1884), replacing its `plane`
/// preset; rejects a row whose id has no prop or appears twice, or an unknown field.
pub(crate) fn apply_planes(props: &mut [PropStandIn], text: &str) -> Result<(), String> {
    #[derive(Deserialize)]
    struct PlanesFile {
        #[serde(default)]
        plane: Vec<toml::Table>,
    }
    let file: PlanesFile = toml::from_str(text).map_err(|e| e.to_string())?;
    let mut seen = std::collections::BTreeSet::new();
    for mut row in file.plane {
        let id = row
            .remove("id")
            .and_then(|v| v.as_integer())
            .and_then(|v| u16::try_from(v).ok())
            .ok_or("a plane row needs an integer `id`")?;
        // `aircraft` names what the row was modelled on; it is for people, not the builder.
        row.remove("aircraft");
        if !seen.insert(id) {
            return Err(format!("plane {id:#06x} appears twice"));
        }
        let spec: PlaneSpec = row
            .try_into()
            .map_err(|e: toml::de::Error| format!("plane {id:#06x}: {e}"))?;
        let prop = props
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| format!("plane {id:#06x} has no prop in props.toml"))?;
        prop.plane = Some(spec);
    }
    Ok(())
}

fn read_text(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FeaturesFile {
    coast: CoastRow,
    #[serde(default)]
    grid: Vec<GridRow>,
    #[serde(default)]
    runway: Vec<RunwayRow>,
    #[serde(default)]
    rail: Vec<RailRow>,
    #[serde(default)]
    road: Vec<RailRow>,
    #[serde(default)]
    lot: Vec<RunwayRow>,
    #[serde(default)]
    water: Vec<RailRow>,
    #[serde(default, rename = "box")]
    boxes: Vec<BoxRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CoastRow {
    centre: [f32; 2],
    radius: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GridRow {
    corner: [f32; 2],
    size: [f32; 2],
    #[serde(default)]
    offset: [f32; 2],
    #[serde(default)]
    heading: f32,
    block: f32,
    road_width: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RunwayRow {
    ends: [[f32; 2]; 2],
    width: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RailRow {
    points: Vec<[f32; 2]>,
    width: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BoxRow {
    class: String,
    min: [f32; 3],
    max: [f32; 3],
    open: Option<String>,
    #[serde(default)]
    wall: f32,
}

fn positive(value: f32, what: &str) -> Result<f32, String> {
    if value > 0.0 {
        Ok(value)
    } else {
        Err(format!("{what} must be positive, is {value}"))
    }
}

fn ordered(min: [f32; 3], max: [f32; 3], what: &str) -> Result<(), String> {
    if min.iter().zip(max).all(|(lo, hi)| *lo <= hi) {
        Ok(())
    } else {
        Err(format!("{what}: min {min:?} exceeds max {max:?}"))
    }
}

fn axis(open: Option<&str>, what: &str) -> Result<Option<Axis>, String> {
    match open {
        None => Ok(None),
        Some("x") => Ok(Some(Axis::X)),
        Some("z") => Ok(Some(Axis::Z)),
        Some(other) => Err(format!("{what}: open must be \"x\" or \"z\", is {other:?}")),
    }
}

/// Parses the stand-in island's features, rejecting a non-positive width (of a runway, lot, rail,
/// road or water), radius or block, a rail, road or water line of fewer than 2 points and a box
/// whose `min` exceeds its `max`.
pub(crate) fn parse_island_features(text: &str) -> Result<IslandFeatures, String> {
    let file: FeaturesFile = toml::from_str(text).map_err(|e| e.to_string())?;
    let coast = Coast {
        centre: file.coast.centre,
        radius: positive(file.coast.radius, "coast radius")?,
    };
    let grids = file
        .grid
        .into_iter()
        .map(|g| {
            Ok(CityGrid {
                corner: g.corner,
                size: g.size,
                offset: g.offset,
                heading_deg: g.heading,
                block: positive(g.block, "grid block")?,
                road_width: positive(g.road_width, "grid road_width")?,
            })
        })
        .collect::<Result<_, String>>()?;
    let runways = file
        .runway
        .into_iter()
        .map(|r| {
            Ok(Runway {
                ends: r.ends,
                width: positive(r.width, "runway width")?,
            })
        })
        .collect::<Result<_, String>>()?;
    let rails = file
        .rail
        .into_iter()
        .map(|r| {
            if r.points.len() < 2 {
                return Err(format!("rail needs 2 points, has {}", r.points.len()));
            }
            Ok(Rail {
                width: positive(r.width, "rail width")?,
                points: r.points,
            })
        })
        .collect::<Result<_, String>>()?;
    let roads = file
        .road
        .into_iter()
        .map(|r| {
            if r.points.len() < 2 {
                return Err(format!("road needs 2 points, has {}", r.points.len()));
            }
            Ok(Rail {
                width: positive(r.width, "road width")?,
                points: r.points,
            })
        })
        .collect::<Result<_, String>>()?;
    let water = file
        .water
        .into_iter()
        .map(|r| {
            if r.points.len() < 2 {
                return Err(format!("water needs 2 points, has {}", r.points.len()));
            }
            Ok(Rail {
                width: positive(r.width, "water width")?,
                points: r.points,
            })
        })
        .collect::<Result<_, String>>()?;
    let lots = file
        .lot
        .into_iter()
        .map(|r| {
            Ok(Runway {
                ends: r.ends,
                width: positive(r.width, "lot width")?,
            })
        })
        .collect::<Result<_, String>>()?;
    let boxes = file
        .boxes
        .into_iter()
        .map(|b| {
            ordered(b.min, b.max, "box")?;
            if b.wall < 0.0 {
                return Err(format!("box wall must not be negative, is {}", b.wall));
            }
            let colour = match b.class.as_str() {
                "tunnel" => TUNNEL_COLOUR,
                other => class_colour(prop_class(other)?),
            };
            Ok(StandInBox {
                min: b.min,
                max: b.max,
                open: axis(b.open.as_deref(), "box")?,
                wall: b.wall,
                colour,
            })
        })
        .collect::<Result<_, String>>()?;
    Ok(IslandFeatures {
        coast,
        grids,
        runways,
        lots,
        water,
        rails,
        boxes,
        districts: Vec::new(),
        roads,
    })
}

/// Reads [`parse_island_features`] from `path`.
pub(crate) fn read_island_features(path: &Path) -> Result<IslandFeatures, String> {
    parse_island_features(&read_text(path)?).map_err(|e| format!("{}: {e}", path.display()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PropsFile {
    #[serde(default)]
    prop: Vec<PropRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "mirrors the file's flag columns"
)]
struct PropRow {
    id: u16,
    min: [f32; 3],
    max: [f32; 3],
    class: String,
    solid: bool,
    pass_through: bool,
    flat: bool,
    sprite: bool,
    #[serde(default)]
    plane: Option<String>,
    #[serde(default)]
    generator: Option<String>,
}

fn prop_class(word: &str) -> Result<PropClass, String> {
    Ok(match word {
        "plane" => PropClass::Plane,
        "car" => PropClass::Car,
        "train" => PropClass::Train,
        "boat" => PropClass::Boat,
        "building" => PropClass::Building,
        "ramp" => PropClass::Ramp,
        "person" => PropClass::Person,
        "tile" => PropClass::Tile,
        "other" => PropClass::Other,
        other => return Err(format!("unknown class {other:?}")),
    })
}

fn plane_kind(word: &str) -> Result<PlaneKind, String> {
    Ok(match word {
        "prop" => PlaneKind::Prop,
        "jet" => PlaneKind::Jet,
        other => return Err(format!("unknown plane {other:?}")),
    })
}

/// Parses the actor boxes, rejecting an unknown class, plane kind or generator and a `min` exceeding its `max`.
pub(crate) fn parse_props(text: &str) -> Result<Vec<PropStandIn>, String> {
    let file: PropsFile = toml::from_str(text).map_err(|e| e.to_string())?;
    file.prop
        .into_iter()
        .map(|p| {
            ordered(p.min, p.max, &format!("prop {:#06x}", p.id))?;
            Ok(PropStandIn {
                id: p.id,
                min: p.min,
                max: p.max,
                class: prop_class(&p.class)?,
                solid: p.solid,
                pass_through: p.pass_through,
                flat: p.flat,
                sprite: p.sprite,
                plane: p
                    .plane
                    .as_deref()
                    .map(plane_kind)
                    .transpose()?
                    .map(PlaneKind::spec),
                mesh: p
                    .generator
                    .as_deref()
                    .map(|name| {
                        generator_mesh(name).ok_or_else(|| format!("unknown generator {name:?}"))
                    })
                    .transpose()?,
            })
        })
        .collect()
}

/// Reads [`parse_props`] from `path`.
pub(crate) fn read_props(path: &Path) -> Result<Vec<PropStandIn>, String> {
    parse_props(&read_text(path)?).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_committed_files_parse() {
        let stand_in = read_stand_in(&default_dir()).expect("committed stand-in");
        let f = &stand_in.features;
        assert_eq!(
            (f.grids.len(), f.runways.len(), f.rails.len(), f.boxes.len()),
            (2, 4, 2, 2)
        );
        assert!(
            f.roads.len() > 100 && f.lots.len() > 10,
            "layer 1 (#1894) is present"
        );
        assert!((f.coast.radius - 9200.0).abs() < f32::EPSILON);
        assert!(stand_in.props.len() > 50);
    }

    #[test]
    fn water_parses_as_polylines() {
        let text = "[coast]\ncentre = [0, 0]\nradius = 10\n[[water]]\npoints = [[0, 0], [10, 0]]\nwidth = 12\n";
        let f = parse_island_features(text).expect("parses");
        assert_eq!(f.water.len(), 1);
        let one =
            "[coast]\ncentre = [0, 0]\nradius = 10\n[[water]]\npoints = [[0, 0]]\nwidth = 12\n";
        let err = parse_island_features(one).expect_err("one point");
        assert!(err.contains("water needs 2 points"), "{err}");
    }

    #[test]
    fn a_zero_width_is_refused_by_name() {
        let text = "[coast]\ncentre = [0, 0]\nradius = 10\n[[runway]]\nends = [[0, 0], [1, 0]]\nwidth = 0\n";
        let err = parse_island_features(text).unwrap_err();
        assert!(err.contains("runway width"), "{err}");
    }

    #[test]
    fn a_road_and_a_lot_parse() {
        let text = "[coast]\ncentre = [0, 0]\nradius = 10\n[[road]]\npoints = [[0, 0], [10, 0], [20, 5]]\nwidth = 4\n[[lot]]\nends = [[0, 0], [20, 0]]\nwidth = 30\n";
        let f = parse_island_features(text).expect("road and lot parse");
        assert_eq!(f.roads.len(), 1);
        assert_eq!(f.roads[0].points.len(), 3);
        assert_eq!(f.roads[0].width, 4.0);
        assert_eq!(f.lots.len(), 1);
        assert_eq!(f.lots[0].ends, [[0.0, 0.0], [20.0, 0.0]]);
        assert_eq!(f.lots[0].width, 30.0);
    }

    #[test]
    fn a_road_needs_two_points() {
        let text =
            "[coast]\ncentre = [0, 0]\nradius = 10\n[[road]]\npoints = [[0, 0]]\nwidth = 4\n";
        let err = parse_island_features(text).unwrap_err();
        assert!(err.contains("road needs 2 points"), "{err}");
    }

    #[test]
    fn a_zero_lot_width_is_refused_by_name() {
        let text =
            "[coast]\ncentre = [0, 0]\nradius = 10\n[[lot]]\nends = [[0, 0], [1, 0]]\nwidth = 0\n";
        let err = parse_island_features(text).unwrap_err();
        assert!(err.contains("lot width"), "{err}");
    }

    #[test]
    fn a_prop_with_min_over_max_is_refused() {
        let text = "[[prop]]\nid = 1\nmin = [1, 0, 0]\nmax = [0, 1, 1]\nclass = \"car\"\nsolid = false\npass_through = false\nflat = false\nsprite = false\n";
        let err = parse_props(text).unwrap_err();
        assert!(err.contains("exceeds"), "{err}");
    }

    #[test]
    fn a_plane_kind_parses_and_an_unknown_one_is_refused() {
        let row = |plane: &str| {
            format!(
                "[[prop]]\nid = 1\nmin = [0, 0, 0]\nmax = [1, 1, 1]\nclass = \"plane\"\nsolid = false\npass_through = false\nflat = false\nsprite = false\nplane = \"{plane}\"\n"
            )
        };
        let props = parse_props(&row("prop")).expect("prop parses");
        assert_eq!(
            props.first().and_then(|p| p.plane.clone()),
            Some(PlaneKind::Prop.spec())
        );
        let err = parse_props(&row("glider")).unwrap_err();
        assert!(err.contains("unknown plane"), "{err}");
    }

    #[test]
    fn a_plane_row_replaces_its_props_preset() {
        let row = "[[prop]]\nid = 0x7F04\nmin = [0, 0, 0]\nmax = [1, 1, 1]\nclass = \"plane\"\nsolid = false\npass_through = false\nflat = false\nsprite = false\nplane = \"prop\"\n";
        let mut props = parse_props(row).expect("prop parses");
        let planes = "[[plane]]\nid = 0x7F04\naircraft = \"triplane\"\ngear = \"none\"\n[[plane.wings]]\ny = 0.5\nz = 0.7\nspan = 1.0\nchord = [0.2, 0.2]\n";
        apply_planes(&mut props, planes).expect("plane row parses");
        let spec = props[0].plane.as_ref().expect("a spec");
        assert_eq!(spec.wings.len(), 1);
        assert!(spec.fuselage.is_none());
        let err = apply_planes(&mut props, "[[plane]]\nid = 9\n").unwrap_err();
        assert!(err.contains("no prop"), "{err}");
        let err = apply_planes(&mut props, "[[plane]]\nid = 0x7F04\nwingz = 1\n").unwrap_err();
        assert!(err.contains("unknown field"), "{err}");
        let err = apply_planes(
            &mut props,
            "[[plane]]\nid = 0x7F04\n[[plane]]\nid = 0x7F04\n",
        )
        .unwrap_err();
        assert!(err.contains("twice"), "{err}");
    }

    #[test]
    fn every_committed_plane_fits_its_box() {
        let stand_in = read_stand_in(&default_dir()).expect("committed stand-ins load");
        let planes: Vec<_> = stand_in
            .props
            .iter()
            .filter(|p| p.plane.is_some())
            .collect();
        assert!(planes.len() >= 45, "{}", planes.len());
        for p in planes {
            let shape = stunt_core::world::stand_in_shape(p);
            for v in &shape.vertices {
                let inside = (0..3)
                    .all(|i| p.min[i] - 1e-3 <= v.position[i] && v.position[i] <= p.max[i] + 1e-3);
                assert!(
                    inside,
                    "{:#06x}: {:?} outside {:?}..{:?}",
                    p.id, v.position, p.min, p.max
                );
            }
        }
    }

    #[test]
    fn a_generator_parses_and_an_unknown_one_is_refused() {
        let row = |generator: &str| {
            format!(
                "[[prop]]\nid = 1\nmin = [0, 0, 0]\nmax = [1, 1, 1]\nclass = \"other\"\nsolid = false\npass_through = false\nflat = false\nsprite = false\ngenerator = \"{generator}\"\n"
            )
        };
        let props = parse_props(&row("balloon")).expect("balloon parses");
        assert!(
            props.first().is_some_and(|p| p.mesh.is_some()),
            "balloon has a mesh"
        );
        let err = parse_props(&row("nope")).unwrap_err();
        assert!(err.contains("unknown generator"), "{err}");
    }
}
