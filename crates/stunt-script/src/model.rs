//! The script's tables, field for field as `docs/film-script.md` names them.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::Deserialize;
use serde::de::{Deserializer, Error as _, IgnoredAny, SeqAccess, Visitor};

use crate::time::{Heading, Time, Value};

/// A whole film script.
#[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Script {
    /// The version of the script format: 1.
    #[schemars(extend("const" = crate::FORMAT_VERSION))]
    pub format_version: u32,
    /// For people: a film has no title field.
    pub title: String,
    /// Scene names, as they play.
    pub order: Vec<String>,
    /// `[east, north]` in metres from the middle of the island.
    #[serde(default, deserialize_with = "points")]
    pub places: BTreeMap<String, [f64; 2]>,
    /// Actor name to model text, ending in the model's id.
    #[serde(default)]
    pub cast: BTreeMap<String, String>,
    /// Named sounds.
    #[serde(default)]
    pub sounds: BTreeMap<String, Sound>,
    /// Named scenes.
    #[serde(default)]
    pub scenes: BTreeMap<String, Scene>,
}

/// A named sample and how it plays.
#[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Sound {
    /// Text ending in the sample's id.
    pub sample: String,
    /// 0.22, 0.36, 0.6 or 1.0.
    pub gain: Option<f64>,
    /// 0 or 1.
    pub channel: Option<i64>,
    /// Whether it loops.
    #[serde(rename = "loop")]
    pub looping: Option<bool>,
}

/// One scene, with its own clock, cameras and actors.
#[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    /// Seconds.
    pub length: f64,
    /// The place positions are measured from.
    pub origin: Option<String>,
    /// Named moments, in seconds.
    #[serde(default)]
    pub marks: BTreeMap<String, f64>,
    /// `[t, camera]` rows.
    #[serde(deserialize_with = "named_rows")]
    pub cuts: Vec<(Time, String)>,
    /// Named cameras.
    #[serde(default)]
    pub cameras: BTreeMap<String, Camera>,
    /// Actors, named as in the cast.
    #[serde(default)]
    pub actors: BTreeMap<String, Actor>,
    /// Bursts of bullets.
    #[serde(default)]
    pub guns: Vec<Gun>,
    /// Explosions.
    #[serde(default)]
    pub explosions: Vec<Explosion>,
    /// `[t, sound]` rows.
    #[serde(default, deserialize_with = "named_rows")]
    pub sounds: Vec<(Time, String)>,
    /// Caption rows.
    #[serde(default)]
    pub captions: Vec<Caption>,
    /// 0 to 1.
    pub brightness: Option<Value>,
    /// 0 to 1.
    pub colour: Option<Value>,
    /// The sun's angle from straight up, in degrees.
    pub sun: Option<Value>,
    /// Landing-gear angle in degrees.
    pub gear: Option<Value>,
    /// Propeller angle in degrees.
    pub spin: Option<Value>,
}

/// A camera: one of `at`, `path`, `on` or `follow` places it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Camera {
    /// `[east, north, up]`, standing still.
    #[serde(default, deserialize_with = "point")]
    pub at: Option<[f64; 3]>,
    /// Timed positions.
    pub path: Option<Vec<PathRow>>,
    /// Fixed to this actor and turned by all its angles.
    pub on: Option<String>,
    /// Fixed to this actor and turned by its heading.
    pub follow: Option<String>,
    /// Offset in metres, for `on` and `follow`.
    pub right: Option<f64>,
    /// Offset in metres, for `on` and `follow`.
    pub ahead: Option<f64>,
    /// Offset in metres, for `on` and `follow`.
    pub up: Option<f64>,
    /// The place `at` or `path` is measured from.
    pub origin: Option<String>,
    /// Degrees, or the direction of travel.
    pub heading: Option<Heading>,
    /// Degrees, nose up positive.
    pub pitch: Option<Value>,
    /// Degrees, right wing down positive.
    pub bank: Option<Value>,
    /// The actor the camera aims at.
    pub watch: Option<String>,
    /// 1 is the normal lens.
    pub zoom: Option<Value>,
    /// Looks out of the actor named by `on`.
    pub inside: Option<bool>,
}

/// An actor: one of `at`, `path`, `on` or `follow` places it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Actor {
    /// `[east, north, up]`, standing still.
    #[serde(default, deserialize_with = "point")]
    pub at: Option<[f64; 3]>,
    /// Timed positions.
    pub path: Option<Vec<PathRow>>,
    /// Fixed to this actor and turned by all its angles.
    pub on: Option<String>,
    /// Fixed to this actor and turned by its heading.
    pub follow: Option<String>,
    /// Offset in metres, for `on` and `follow`.
    pub right: Option<f64>,
    /// Offset in metres, for `on` and `follow`.
    pub ahead: Option<f64>,
    /// Offset in metres, for `on` and `follow`.
    pub up: Option<f64>,
    /// The place `at` or `path` is measured from.
    pub origin: Option<String>,
    /// Degrees, or the direction of travel.
    pub heading: Option<Heading>,
    /// Degrees, nose up positive.
    pub pitch: Option<Value>,
    /// Degrees, right wing down positive.
    pub bank: Option<Value>,
    /// When it appears; the scene's start when absent.
    pub enter: Option<Time>,
    /// When it is gone; the scene's end when absent.
    pub leave: Option<Time>,
}

/// Bullets from an actor's nose.
#[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Gun {
    /// The actor that fires.
    pub from: String,
    /// The first bullet's time.
    pub start: Time,
    /// No bullet leaves after this.
    pub stop: Time,
    /// Bullets a second.
    pub per_second: f64,
}

/// An explosion at a point or where an actor is.
#[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Explosion {
    /// When it starts.
    pub t: Time,
    /// 1 to 8, the game's eight explosions.
    pub size: i64,
    /// `[east, north, up]`.
    #[serde(default, deserialize_with = "point")]
    pub at: Option<[f64; 3]>,
    /// The actor whose position it takes.
    pub on: Option<String>,
    /// The place `at` is measured from.
    pub origin: Option<String>,
}

/// Exactly `N` numbers. Serde's own arrays let a longer TOML array through.
struct Numbers<const N: usize>([f64; N]);

impl<'de, const N: usize> Deserialize<'de> for Numbers<N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct NumbersVisitor<const N: usize>;
        impl<'de, const N: usize> Visitor<'de> for NumbersVisitor<N> {
            type Value = Numbers<N>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, "{N} numbers")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Numbers<N>, A::Error> {
                let wrong = || A::Error::custom(format_args!("expected {N} numbers"));
                let mut numbers = [0.0; N];
                for n in &mut numbers {
                    *n = seq.next_element()?.ok_or_else(wrong)?;
                }
                if seq.next_element::<IgnoredAny>()?.is_some() {
                    return Err(wrong());
                }
                Ok(Numbers(numbers))
            }
        }
        deserializer.deserialize_seq(NumbersVisitor)
    }
}

fn point<'de, D: Deserializer<'de>>(d: D) -> Result<Option<[f64; 3]>, D::Error> {
    Numbers::deserialize(d).map(|n| Some(n.0))
}

fn points<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<String, [f64; 2]>, D::Error> {
    let points = BTreeMap::<String, Numbers<2>>::deserialize(d)?;
    Ok(points.into_iter().map(|(name, p)| (name, p.0)).collect())
}

/// One `[time, name]` row, refusing a third entry.
struct NamedRow(Time, String);

impl<'de> Deserialize<'de> for NamedRow {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RowVisitor;
        impl<'de> Visitor<'de> for RowVisitor {
            type Value = NamedRow;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a row is [time, name]")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<NamedRow, A::Error> {
                let wrong = || A::Error::custom("a row is [time, name]");
                let t = seq.next_element()?.ok_or_else(wrong)?;
                let name = seq.next_element()?.ok_or_else(wrong)?;
                if seq.next_element::<IgnoredAny>()?.is_some() {
                    return Err(wrong());
                }
                Ok(NamedRow(t, name))
            }
        }
        deserializer.deserialize_seq(RowVisitor)
    }
}

fn named_rows<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<(Time, String)>, D::Error> {
    let rows = Vec::<NamedRow>::deserialize(d)?;
    Ok(rows.into_iter().map(|row| (row.0, row.1)).collect())
}

/// A `[t, east, north, up]` row of a path.
#[derive(Clone, Debug, PartialEq)]
pub struct PathRow {
    /// When.
    pub t: Time,
    /// `[east, north, up]`.
    pub at: [f64; 3],
}

impl JsonSchema for PathRow {
    fn schema_name() -> Cow<'static, str> {
        "PathRow".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let number = json_schema!({ "type": "number" });
        json_schema!({
            "description": "A `[t, east, north, up]` row of a path.",
            "type": "array",
            "items": [generator.subschema_for::<Time>(), number, number, number],
            "minItems": 4,
            "maxItems": 4,
        })
    }
}

impl<'de> Deserialize<'de> for PathRow {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RowVisitor;
        impl<'de> Visitor<'de> for RowVisitor {
            type Value = PathRow;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a path row is [time, east, north, up]")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<PathRow, A::Error> {
                let short = || A::Error::custom("a path row is [time, east, north, up]");
                let t = seq.next_element()?.ok_or_else(short)?;
                let mut at = [0.0; 3];
                for axis in &mut at {
                    *axis = seq.next_element()?.ok_or_else(short)?;
                }
                if seq.next_element::<IgnoredAny>()?.is_some() {
                    return Err(short());
                }
                Ok(PathRow { t, at })
            }
        }
        deserializer.deserialize_seq(RowVisitor)
    }
}

/// A `[t]`, `[t, line]` or `[t, line, line]` caption row; `[t]` clears.
#[derive(Clone, Debug, PartialEq)]
pub struct Caption {
    /// When.
    pub t: Time,
    /// Up to two lines.
    pub lines: Vec<String>,
}

impl JsonSchema for Caption {
    fn schema_name() -> Cow<'static, str> {
        "Caption".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "A `[t]`, `[t, line]` or `[t, line, line]` caption row; `[t]` clears.",
            "type": "array",
            "items": [generator.subschema_for::<Time>()],
            "additionalItems": { "type": "string" },
            "minItems": 1,
            "maxItems": 3,
        })
    }
}

impl<'de> Deserialize<'de> for Caption {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RowVisitor;
        impl<'de> Visitor<'de> for RowVisitor {
            type Value = Caption;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a caption row is [time], [time, line] or [time, line, line]")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Caption, A::Error> {
                let wrong = || {
                    A::Error::custom("a caption row is [time], [time, line] or [time, line, line]")
                };
                let t = seq.next_element()?.ok_or_else(wrong)?;
                let mut lines = Vec::new();
                while let Some(line) = seq.next_element::<String>()? {
                    if lines.len() == 2 {
                        return Err(wrong());
                    }
                    lines.push(line);
                }
                Ok(Caption { t, lines })
            }
        }
        deserializer.deserialize_seq(RowVisitor)
    }
}

/// The id at the end of a cast or sample text: `0x` and one to four hex digits, not zero.
#[must_use]
pub fn trailing_id(text: &str) -> Option<u16> {
    let (_, digits) = text.rsplit_once("0x")?;
    if digits.len() > 4 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u16::from_str_radix(digits, 16).ok().filter(|&id| id != 0)
}
