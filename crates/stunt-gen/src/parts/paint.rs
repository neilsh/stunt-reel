//! Vehicle paint colours from the shared swatch roles.

use serde::Deserialize;

use crate::colour::{Colour, swatch};

/// A named vehicle paint colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Paint {
    /// Bright white.
    White,
    /// Mid grey.
    Grey,
    /// Light metallic silver.
    Silver,
    /// Near-black.
    Black,
    /// Red.
    Red,
    /// Dark red.
    DarkRed,
    /// Deep maroon.
    Maroon,
    /// Light pink-red.
    Pink,
    /// Warm tan.
    Tan,
    /// Dull khaki.
    Khaki,
    /// Muted yellow-ochre.
    Ochre,
    /// Yellow for the 0x414F school bus.
    Yellow,
    /// Dark brown.
    Brown,
    /// Warm wood brown.
    Wood,
    /// Olive drab.
    Olive,
    /// Pale sage green.
    Sage,
    /// Leaf green.
    Green,
    /// Sky blue; an unmarked level face in it draws as water ([`crate::model::Model::ground`]).
    Blue,
    /// Blue-grey slate.
    Slate,
    /// Dark navy blue; an unmarked level face in it draws as water
    /// ([`crate::model::Model::ground`]).
    Navy,
    /// Bluish dark grey.
    NavyGrey,
    /// Pale warm desert tan.
    Desert,
    /// Muted purple-mauve.
    Mauve,
    /// Signal orange ([`swatch::SIGNAL_ORANGE`]).
    Orange,
}

impl Paint {
    /// Every paint, in enum order.
    pub const ALL: [Self; 24] = [
        Self::White,
        Self::Grey,
        Self::Silver,
        Self::Black,
        Self::Red,
        Self::DarkRed,
        Self::Maroon,
        Self::Pink,
        Self::Tan,
        Self::Khaki,
        Self::Ochre,
        Self::Yellow,
        Self::Brown,
        Self::Wood,
        Self::Olive,
        Self::Sage,
        Self::Green,
        Self::Blue,
        Self::Slate,
        Self::Navy,
        Self::NavyGrey,
        Self::Desert,
        Self::Mauve,
        Self::Orange,
    ];

    /// The paint's swatch colour.
    #[must_use]
    pub fn colour(self) -> Colour {
        match self {
            Self::White => swatch::WHITE,
            Self::Grey => swatch::GREY,
            Self::Silver => swatch::CHROME.lighter(0.28),
            Self::Black => swatch::BLACK,
            Self::Red => swatch::RED,
            Self::DarkRed => swatch::DARK_RED,
            Self::Maroon => swatch::DARK_RED.darker(0.4),
            // Keep the pink-red accent saturated enough to stay visibly pink after palette snapping.
            Self::Pink => Colour::hex(0xf0_8a_b0),
            Self::Tan => swatch::DIRT,
            Self::Khaki => swatch::SAND.darker(0.4),
            Self::Ochre => swatch::OCHRE,
            Self::Yellow => swatch::YELLOW,
            Self::Brown => swatch::WOOD.darker(0.2),
            Self::Wood => swatch::WOOD,
            Self::Olive => swatch::OLIVE_DRAB,
            Self::Sage => swatch::FOLIAGE_OLIVE.lighter(0.08),
            Self::Green => swatch::GREEN,
            Self::Blue => swatch::BLUE,
            Self::Slate => swatch::ROCK.darker(0.3),
            Self::Navy => swatch::DARK_BLUE.darker(0.3),
            Self::NavyGrey => swatch::NAVY_GREY,
            Self::Desert => swatch::DESERT,
            // No swatch role is purple, so mauve mixes two.
            Self::Mauve => mix(swatch::RED, swatch::BLUE),
            Self::Orange => swatch::SIGNAL_ORANGE,
        }
    }

    /// The paint's `snake_case` name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::White => "white",
            Self::Grey => "grey",
            Self::Silver => "silver",
            Self::Black => "black",
            Self::Red => "red",
            Self::DarkRed => "dark_red",
            Self::Maroon => "maroon",
            Self::Pink => "pink",
            Self::Tan => "tan",
            Self::Khaki => "khaki",
            Self::Ochre => "ochre",
            Self::Yellow => "yellow",
            Self::Brown => "brown",
            Self::Wood => "wood",
            Self::Olive => "olive",
            Self::Sage => "sage",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::Slate => "slate",
            Self::Navy => "navy",
            Self::NavyGrey => "navy_grey",
            Self::Desert => "desert",
            Self::Mauve => "mauve",
            Self::Orange => "orange",
        }
    }
}

/// The channelwise midpoint of two colours.
fn mix(a: Colour, b: Colour) -> Colour {
    let mut out = a.0;
    for (slot, other) in out.iter_mut().zip(b.0) {
        *slot = slot.midpoint(other);
    }
    Colour(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[derive(Deserialize)]
    struct Row {
        x: Paint,
    }

    #[test]
    fn paint_names_match_serde_and_are_unique_snake_case() {
        let mut names = HashSet::new();
        for paint in Paint::ALL {
            let name = paint.name();
            let text = format!("x = \"{name}\"");
            let row: Row = toml::from_str(&text).expect("a paint name parses");
            assert_eq!(row.x, paint, "{name}");
            assert!(
                name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'),
                "{name:?} is not lowercase snake_case"
            );
            assert!(names.insert(name), "{name:?} is listed twice");
        }
        assert_eq!(names.len(), 24);
    }

    #[test]
    fn paint_all_covers_every_variant_and_every_colour_is_distinct() {
        let variants = [
            Paint::White,
            Paint::Grey,
            Paint::Silver,
            Paint::Black,
            Paint::Red,
            Paint::DarkRed,
            Paint::Maroon,
            Paint::Pink,
            Paint::Tan,
            Paint::Khaki,
            Paint::Ochre,
            Paint::Yellow,
            Paint::Brown,
            Paint::Wood,
            Paint::Olive,
            Paint::Sage,
            Paint::Green,
            Paint::Blue,
            Paint::Slate,
            Paint::Navy,
            Paint::NavyGrey,
            Paint::Desert,
            Paint::Mauve,
            Paint::Orange,
        ];
        assert_eq!(Paint::ALL.len(), 24);
        assert_eq!(variants.len(), 24);
        for paint in variants {
            assert!(Paint::ALL.contains(&paint), "{paint:?}");
        }
        let colours: HashSet<Colour> = Paint::ALL.iter().map(|paint| paint.colour()).collect();
        assert_eq!(colours.len(), 24, "every paint colour is distinct");
    }
}
