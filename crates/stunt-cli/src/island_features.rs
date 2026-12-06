//! Reads the clean-room stand-in island (`data/island/features.toml`) and actor boxes
//! (`data/island/props.toml`), issue #1846.

use std::path::{Path, PathBuf};

use serde::Deserialize;
use stunt_core::world::{
    Axis, CityGrid, Coast, IslandFeatures, PlaneKind, PropClass, PropStandIn, Rail, Runway,
    StandInBox, class_colour, generator_mesh,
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

/// Reads `features.toml` and `props.toml` from `dir`, giving props and city grids the pack
/// models `prop_assets.toml` maps them to, read from `assets/packs` two levels above `dir`.
pub(crate) fn read_stand_in(dir: &Path) -> Result<StandIn, String> {
    let mut props = read_props(&dir.join("props.toml"))?;
    let mut features = read_island_features(&dir.join("features.toml"))?;
    crate::prop_assets::apply_prop_assets(
        &mut props,
        &mut features,
        &dir.join("prop_assets.toml"),
        &dir.join("../../assets/packs"),
    )?;
    Ok(StandIn { features, props })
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

/// Parses the stand-in island's features, rejecting a non-positive width, radius or block,
/// a rail of fewer than 2 points and a box whose `min` exceeds its `max`.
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
        rails,
        boxes,
        districts: Vec::new(),
        roads: Vec::new(),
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
                plane: p.plane.as_deref().map(plane_kind).transpose()?,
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
        assert!((f.coast.radius - 9200.0).abs() < f32::EPSILON);
        assert!(stand_in.props.len() > 50);
    }

    #[test]
    fn a_zero_width_is_refused_by_name() {
        let text = "[coast]\ncentre = [0, 0]\nradius = 10\n[[runway]]\nends = [[0, 0], [1, 0]]\nwidth = 0\n";
        let err = parse_island_features(text).unwrap_err();
        assert!(err.contains("runway width"), "{err}");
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
        assert_eq!(props.first().and_then(|p| p.plane), Some(PlaneKind::Prop));
        let err = parse_props(&row("glider")).unwrap_err();
        assert!(err.contains("unknown plane"), "{err}");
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
