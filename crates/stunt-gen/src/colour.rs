//! True sRGB colours and the island-safe swatch palette shared by open-model recipes.

use serde::Deserialize;
use serde::de::Error as _;

/// A true sRGB colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Colour(pub [u8; 3]);

impl Colour {
    /// The colour from its red, green and blue channels.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self([r, g, b])
    }

    /// The colour from a `0xrrggbb` value.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "each shifted channel is masked to its 8 bits"
    )]
    pub const fn hex(rgb: u32) -> Self {
        Self([(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8])
    }

    /// The colour's channels scaled by `f` and clamped to the byte range.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to 0..=255 first"
    )]
    pub fn scale(self, f: f32) -> Self {
        Self(
            self.0
                .map(|c| (f32::from(c) * f).clamp(0.0, 255.0).round() as u8),
        )
    }

    /// The colour darker by `share` (`0` keeps it, `1` is black).
    #[must_use]
    pub fn darker(self, share: f32) -> Self {
        self.scale(1.0 - share.clamp(0.0, 1.0))
    }

    /// The colour lighter by `share` of the way to white.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "between the byte and 255"
    )]
    pub fn lighter(self, share: f32) -> Self {
        let s = share.clamp(0.0, 1.0);
        Self(
            self.0
                .map(|c| (f32::from(c) + (255.0 - f32::from(c)) * s).round() as u8),
        )
    }

    /// Whether the colour reads as light: its luma is above the middle.
    #[must_use]
    pub fn is_light(self) -> bool {
        let [r, g, b] = self.0.map(f32::from);
        0.299 * r + 0.587 * g + 0.114 * b > 127.5
    }

    /// A colour that reads on this one: a dark shade of a light colour, a light shade of a dark one.
    #[must_use]
    pub fn contrast(self) -> Self {
        if self.is_light() {
            self.darker(0.7)
        } else {
            self.lighter(0.75)
        }
    }
}

impl From<[u8; 3]> for Colour {
    fn from(rgb: [u8; 3]) -> Self {
        Self(rgb)
    }
}

impl From<Colour> for [u8; 3] {
    fn from(colour: Colour) -> Self {
        colour.0
    }
}

impl<'de> Deserialize<'de> for Colour {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        crate::recipe::parse_hex(&text)
            .map(Self)
            .ok_or_else(|| D::Error::custom(format!("{text:?} is not #rrggbb")))
    }
}

/// The night glow of a lighthouse's white shaft, which lamp light leaves dark.
pub(crate) const LIGHTHOUSE_SHAFT_GLOW: [u8; 3] = [122, 110, 86];

/// Named role colours for recipes: ground, materials, greys, paint and plants; a recipe takes a role's colour from here.
pub mod swatch {
    use super::Colour;

    /// Lit level lawn matching the modern-look terrain (#2520).
    pub const GRASS: Colour = Colour::rgb(57, 116, 56);
    /// Bare earth ground.
    pub const DIRT: Colour = Colour::rgb(210, 180, 130);
    /// Grey rock ground.
    pub const ROCK: Colour = Colour::rgb(150, 160, 180);
    /// Paved through roads: the grey a road takes so that it matches the next piece.
    pub const ROAD: Colour = Colour::rgb(110, 118, 140);
    /// Alias of GREY.
    pub const CONCRETE: Colour = GREY;
    /// Warm pale sand.
    pub const SAND: Colour = Colour::hex(0xe6_d4_a0);
    /// Dark paving: yards, car parks, the farm's road strip and the like.
    pub const ASPHALT: Colour = Colour::hex(0x51_55_66);
    /// Blue-green water.
    pub const WATER: Colour = Colour::hex(0x3c_6e_a0);
    /// The island's sea, palette entry 208, for coasts that meet it (#3450).
    pub const SEA: Colour = Colour::rgb(16, 72, 120);
    /// Shore sand that draws as the island's own.
    pub const BEACH: Colour = Colour::rgb(206, 176, 126);
    /// The olive-brown verge of the island's highways.
    pub const VERGE: Colour = Colour::rgb(108, 104, 60);

    /// Warm wood.
    pub const WOOD: Colour = Colour::rgb(170, 130, 95);
    /// Dark stained wood.
    pub const DARK_WOOD: Colour = Colour::rgb(130, 95, 70);
    /// Warm brick red.
    pub const BRICK: Colour = Colour::hex(0xa8_50_3c);
    /// Dark brown roof.
    pub const ROOF_BROWN: Colour = Colour::hex(0x7a_3a_1e);
    /// Brown timber roof.
    pub const ROOF_WOOD: Colour = Colour::hex(0x7a_5a_3c);
    /// Pale wall render.
    pub const WALL: Colour = Colour::hex(0xd8_d2_c4);
    /// Dark glass.
    pub const GLASS: Colour = Colour::hex(0x3a_3d_42);
    /// Black rubber.
    pub const TYRE: Colour = Colour::hex(0x1e_1a_1a);
    /// Light grey metal.
    pub const CHROME: Colour = Colour::hex(0xaa_aa_aa);

    /// White paint and trim.
    pub const WHITE: Colour = Colour::rgb(230, 235, 240);
    /// The centre dashes of a road, softer than its white edge lines.
    pub const ROAD_DASH: Colour = Colour::rgb(170, 176, 192);
    /// Black.
    pub const BLACK: Colour = Colour::hex(0x22_22_22);
    /// Mid grey.
    pub const GREY: Colour = Colour::hex(0x99_99_99);

    /// Red paint.
    pub const RED: Colour = Colour::rgb(200, 80, 75);
    /// Dark red paint.
    pub const DARK_RED: Colour = Colour::rgb(150, 60, 60);
    /// Green paint, not ground; use GRASS for lawn.
    pub const GREEN: Colour = Colour::rgb(72, 150, 70);
    /// Gold paint and trim.
    pub const GOLD: Colour = Colour::rgb(236, 200, 124);
    /// School-bus yellow approved for the 0x414F row (#2523).
    pub const YELLOW: Colour = Colour::rgb(254, 217, 99);
    /// Muted yellow-ochre.
    pub const OCHRE: Colour = Colour::hex(0xb8_9a_62);
    /// A level face in this blue draws as water unless marked ([`crate::model::Model::ground`]).
    pub const BLUE: Colour = Colour::rgb(90, 160, 220);
    /// A level face in this blue draws as water unless marked ([`crate::model::Model::ground`]).
    pub const DARK_BLUE: Colour = Colour::rgb(60, 110, 180);
    /// Olive-brown-green vehicle paint.
    pub const OLIVE_DRAB: Colour = Colour::hex(0x6b_70_40);
    /// The pennants' orange, palette entry 202 (#2952); with [`SEA`], the only swatches a recipe
    /// face draws from above the scene ramps.
    pub const SIGNAL_ORANGE: Colour = Colour::rgb(252, 128, 0);
    /// Pale warm desert tan vehicle paint.
    pub const DESERT: Colour = Colour::hex(0xc9_b4_8a);
    /// Bluish dark grey vehicle paint.
    pub const NAVY_GREY: Colour = Colour::hex(0x50_58_62);

    /// Dark bark.
    pub const TRUNK: Colour = Colour::hex(0x52_44_20);
    /// Leaf green.
    pub const FOLIAGE: Colour = Colour::hex(0x4c_6a_1e);
    /// Dark leaf green.
    pub const FOLIAGE_DARK: Colour = Colour::hex(0x3c_5a_18);
    /// Olive leaf green.
    pub const FOLIAGE_OLIVE: Colour = Colour::rgb(84, 115, 50);

    /// Brownish olive scrub, a little darker than the land round it.
    pub const SCRUB: Colour = Colour::rgb(86, 88, 32);

    /// Every named swatch, for gates that measure them against the island palette.
    pub const ALL: &[(&str, Colour)] = &[
        ("grass", GRASS),
        ("dirt", DIRT),
        ("rock", ROCK),
        ("road", ROAD),
        ("concrete", CONCRETE),
        ("sand", SAND),
        ("asphalt", ASPHALT),
        ("water", WATER),
        ("sea", SEA),
        ("beach", BEACH),
        ("verge", VERGE),
        ("wood", WOOD),
        ("dark_wood", DARK_WOOD),
        ("brick", BRICK),
        ("roof_brown", ROOF_BROWN),
        ("roof_wood", ROOF_WOOD),
        ("wall", WALL),
        ("glass", GLASS),
        ("tyre", TYRE),
        ("chrome", CHROME),
        ("white", WHITE),
        ("road_dash", ROAD_DASH),
        ("black", BLACK),
        ("grey", GREY),
        ("red", RED),
        ("dark_red", DARK_RED),
        ("green", GREEN),
        ("gold", GOLD),
        ("yellow", YELLOW),
        ("ochre", OCHRE),
        ("blue", BLUE),
        ("dark_blue", DARK_BLUE),
        ("olive_drab", OLIVE_DRAB),
        ("signal_orange", SIGNAL_ORANGE),
        ("desert", DESERT),
        ("navy_grey", NAVY_GREY),
        ("trunk", TRUNK),
        ("foliage", FOLIAGE),
        ("foliage_dark", FOLIAGE_DARK),
        ("foliage_olive", FOLIAGE_OLIVE),
        ("scrub", SCRUB),
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Row {
        ink: Colour,
        accent: Option<Colour>,
        list: Vec<Colour>,
    }

    #[test]
    fn hex_and_deserialise_read_rrggbb_only() {
        assert_eq!(Colour::hex(0x0a_1b_2c), Colour([10, 27, 44]));
        assert_eq!(Colour::rgb(1, 2, 3), Colour([1, 2, 3]));
        assert_eq!(<[u8; 3]>::from(Colour([4, 5, 6])), [4, 5, 6]);
        assert_eq!(Colour::from([7, 8, 9]), Colour([7, 8, 9]));

        let row: Row = toml::from_str(
            "ink = \"#0a1b2c\"\naccent = \"#ffffff\"\nlist = [\"#000000\", \"#ff8000\"]",
        )
        .unwrap();
        assert_eq!(row.ink, Colour([10, 27, 44]));
        assert_eq!(row.accent, Some(Colour([255, 255, 255])));
        assert_eq!(row.list, vec![Colour([0, 0, 0]), Colour([255, 128, 0])]);

        for bad in ["#gg0000", "0a1b2c", "#0a1b2", "#0a1b2cc"] {
            let text = format!("ink = \"{bad}\"\nlist = []");
            assert!(toml::from_str::<Row>(&text).is_err(), "{bad}");
        }
    }

    #[test]
    fn shades_move_the_right_way() {
        let c = Colour([100, 150, 50]);
        assert_eq!(c.darker(0.0), c);
        assert_eq!(c.darker(1.0), Colour([0, 0, 0]));
        assert_eq!(c.lighter(0.0), c);
        assert_eq!(c.lighter(1.0), Colour([255, 255, 255]));
        assert!(c.darker(0.3).0.iter().zip(c.0).all(|(d, o)| *d <= o));
        assert!(c.lighter(0.3).0.iter().zip(c.0).all(|(l, o)| *l >= o));
        assert!(c.lighter(0.3).is_light());
    }

    #[test]
    fn contrast_picks_a_readable_shade() {
        assert!(Colour([240, 240, 230]).is_light());
        assert!(!Colour([30, 30, 40]).is_light());
        assert!(!Colour([240, 240, 230]).contrast().is_light());
        assert!(Colour([30, 30, 40]).contrast().is_light());
        assert!(!Colour([128, 128, 128]).contrast().is_light());
        assert!(Colour([127, 127, 127]).contrast().is_light());
    }

    #[test]
    fn swatch_all_names_are_unique_snake_case_and_cover_values() {
        use std::collections::HashSet;

        let mut seen = HashSet::new();
        for &(name, _) in swatch::ALL {
            assert!(
                name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'),
                "{name:?} is not lowercase snake_case"
            );
            assert!(seen.insert(name), "{name:?} is listed twice");
        }
        assert_eq!(swatch::ALL.len(), 41);
        assert_eq!(swatch::CONCRETE, swatch::GREY);
    }
}
