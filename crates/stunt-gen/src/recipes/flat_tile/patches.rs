//! Tiles laid out as their own areas and lines, in shares of the box: strips of water, cut
//! corners, paved roundabouts and the thin roads of far views. A row names its layout.

use serde::Deserialize;

use super::bands::BandColour;
use super::plan;
use crate::prelude::*;

/// Which layout a `patches` tile draws.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    /// A field triangle cut across the tile.
    FieldWedge,
    /// A dark green field with one side slanted.
    DarkShoulder,
    /// Two short roads along opposite sides.
    TwoStrips,
    /// The paved roundabout, its arms and island.
    Roundabout,
    /// Two diagonal roads with a slight bend.
    BentDiagonals,
    /// Two roads bending from the top to a side.
    BentRoads,
    /// Two roads bending more sharply near the corner.
    SteepBends,
    /// One road from corner to corner.
    Diagonal,
    /// A brown earth cut, its point to the right.
    EarthRight,
    /// A brown earth cut, its point to the left.
    EarthLeft,
    /// A thin stream from corner to corner.
    StreamFalling,
    /// A wide stream from corner to corner.
    WideStreamFalling,
    /// A thin stream from the other corners.
    StreamRising,
    /// A wide stream from the other corners.
    WideStreamRising,
    /// A thin stream, as `StreamFalling` wound the other way.
    StreamReturning,
    /// A narrower stream from corner to corner.
    NarrowStreamFalling,
    /// A narrower stream from the other corners.
    NarrowStreamRising,
    /// A thick stream with blunt corner ends.
    CornerStreamFalling,
    /// The same from the other corners.
    CornerStreamRising,
    /// A khaki field with one side slanted.
    KhakiCorner,
}

impl Layout {
    /// The layout's patches, each `<colour> <u>,<v> <u>,<v> <u>,<v>...`: a polygon whose sides do
    /// not cross, `u` and `v` being shares of the box's `x` and `z`.
    fn patches(self) -> &'static [&'static str] {
        match self {
            Self::FieldWedge => &["field 0,0 0.5,0 1,0.5 1,1 1,1 0,0"],
            Self::DarkShoulder => &["dark 0,0 0,0 1,0.5 1,0.5 0.5,1 0,1"],
            Self::TwoStrips => &["road 0,0 0.12,0 0.12,1 0,1", "road 0.88,0 1,0 1,1 0.88,1"],
            Self::Roundabout => &[
                "road 0.3,0.8 0,0.8 0,0.6 0.3,0.6",
                "road 1,0.8 0.8,0.8 0.8,0.6 1,0.6",
                "road 0.29,0.42 0,0 0.19,0 0.36,0.2",
                "road 0.43,0.13 0.37,0.11 0.31,0 0.43,0",
                "road 0.85,0.7 0.67,1 0.43,1 0.25,0.7 0.25,0.3 0.43,0 0.67,0 0.85,0.3",
                "field 0.74,0.623 0.6279,0.8 0.4721,0.8 0.36,0.623 0.36,0.377 0.4721,0.2 0.6279,0.2 0.74,0.377",
            ],
            Self::BentDiagonals => &[
                "road 1,0.9958 0.4865,0.4048 0.4818,0.4088 0.9952,0.9999",
                "road 0.4862,0.4044 0.0041,0 0.0001,0.0047 0.4821,0.4092",
                "road 0.7589,0.9957 0.4864,0.7157 0.4819,0.72 0.7543,1",
                "road 0.4862,0.7155 0.0042,0.2904 0,0.295 0.482,0.7202",
            ],
            Self::BentRoads => &[
                "road 1,0.915 0.5629,0.0556 0.4652,0.2104 0.867,1 1,1",
                "road 0.5629,0.0556 0,0 0,0.1612 0.4652,0.2104",
                "road 0.686,1 0.4482,0.6303 0.3468,0.7644 0.4983,1",
                "road 0.4482,0.6303 0,0.4433 0,0.6198 0.3468,0.7644",
            ],
            Self::SteepBends => &[
                "road 1,0.9941 0.5176,0.8055 0.5153,0.8114 0.9977,1",
                "road 0.5191,0.8068 0.0053,0 0,0.0034 0.5138,0.8102",
            ],
            Self::Diagonal => &[
                "road 1,0.9955 0.5022,0.5184 0.4979,0.5229 0.9957,1",
                "road 0.5023,0.5185 0.0045,0 0,0.0043 0.4978,0.5229",
            ],
            Self::EarthRight => &["earth 0,0 0.5,0 1,1 1,1 0.5,1 0,0"],
            Self::EarthLeft => &["earth 0,1 0.5,0 1,0 1,0 0.5,1 0,1"],
            Self::StreamFalling => &["water 0,0.0042 0.9958,1 1,0.9958 0.0042,0"],
            Self::WideStreamFalling => &["water 1,1 0.7292,1 0,0 0.2708,0"],
            Self::StreamRising => &["water 0.9958,0 0,0.9958 0.0042,1 1,0.0042"],
            Self::WideStreamRising => &["water 0.2813,1 0,1 0.7188,0 1,0"],
            Self::StreamReturning => &["water 1,0.9958 0.0042,0 0,0.0042 0.9958,1"],
            Self::NarrowStreamFalling => &["water 1,1 0.8542,1 0,0 0.1458,0"],
            Self::NarrowStreamRising => &["water 0.16,1 0,1 0.85,0 1,0"],
            Self::CornerStreamFalling => &["water 1,1 0.95,1 0,0.1 0,0 0.05,0 1,0.9"],
            Self::CornerStreamRising => &["water 1,0.1 0.05,1 0,1 0,0.9 0.95,0 1,0"],
            Self::KhakiCorner => &["khaki 0,0 1,0 1,1 0.5,1 0,0"],
        }
    }
}

/// One area of a layout: its colour and corners.
pub(super) struct Patch {
    pub(super) colour: BandColour,
    pub(super) points: Vec<[f32; 2]>,
}

impl Patch {
    pub(super) fn parse(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace();
        let colour = BandColour::deserialize(serde::de::value::StrDeserializer::<
            serde::de::value::Error,
        >::new(words.next()?))
        .ok()?;
        let points = words
            .map(|word| {
                let (u, v) = word.split_once(',')?;
                let (u, v): (f32, f32) = (u.parse().ok()?, v.parse().ok()?);
                ((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v)).then_some([u, v])
            })
            .collect::<Option<Vec<_>>>()?;
        (points.len() >= 3).then_some(Self { colour, points })
    }
}

/// Paints each patch of `layout` over those before it.
pub(super) fn paint(bounds: Box3, layout: Layout) -> Model {
    let mut c = Canvas::blank(bounds);
    for patch in layout
        .patches()
        .iter()
        .filter_map(|text| Patch::parse(text))
    {
        let outline: Vec<[f32; 2]> = patch
            .points
            .iter()
            .map(|&[u, v]| super::at(bounds, u, v))
            .collect();
        let Ok(profile) = Profile::poly(&outline) else {
            continue;
        };
        match patch.colour.colour() {
            Some(colour) => c.paint_profile(&profile, colour),
            None => c.cut(&profile),
        };
    }
    c.min_width(plan::HAIRLINE_M);
    let mut m = c.into_model();
    plan::mark_ground(&mut m);
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_layout_patch_parses() {
        let layouts = [
            Layout::FieldWedge,
            Layout::DarkShoulder,
            Layout::TwoStrips,
            Layout::Roundabout,
            Layout::BentDiagonals,
            Layout::BentRoads,
            Layout::SteepBends,
            Layout::Diagonal,
            Layout::EarthRight,
            Layout::EarthLeft,
            Layout::StreamFalling,
            Layout::WideStreamFalling,
            Layout::StreamRising,
            Layout::WideStreamRising,
            Layout::StreamReturning,
            Layout::NarrowStreamFalling,
            Layout::NarrowStreamRising,
            Layout::CornerStreamFalling,
            Layout::CornerStreamRising,
            Layout::KhakiCorner,
        ];
        for layout in layouts {
            for text in layout.patches() {
                assert!(Patch::parse(text).is_some(), "{layout:?}: {text:?}");
            }
        }
    }
}
