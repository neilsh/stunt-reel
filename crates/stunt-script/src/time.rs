//! Times, and values that change with time.

use std::borrow::Cow;
use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::{Deserialize, Deserializer, Error, SeqAccess, Visitor};

/// Seconds or a mark's name.
#[derive(Clone, Debug, PartialEq)]
pub enum Time {
    /// Seconds from the start of the scene.
    Seconds(f64),
    /// The name of one of the scene's marks.
    Mark(String),
}

/// A number, or rows of a time and a value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// The same for the whole scene.
    Constant(f64),
    /// `[t, value]` rows.
    Rows(Vec<(Time, f64)>),
}

/// An angle that may also be the direction of travel: only `heading` takes `"path"`.
#[derive(Clone, Debug, PartialEq)]
pub enum Heading {
    /// The direction of travel.
    Path,
    /// Degrees, as a number or rows.
    Value(Value),
}

impl JsonSchema for Time {
    fn schema_name() -> Cow<'static, str> {
        "Time".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "Seconds from the start of the scene, or a mark's name.",
            "type": ["number", "string"],
        })
    }
}

impl JsonSchema for Value {
    fn schema_name() -> Cow<'static, str> {
        "Value".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "A number, or rows of [time, value].",
            "anyOf": [
                { "type": "number" },
                { "type": "array", "items": generator.subschema_for::<(Time, f64)>() },
            ],
        })
    }
}

impl JsonSchema for Heading {
    fn schema_name() -> Cow<'static, str> {
        "Heading".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "description": "Degrees, rows of [time, degrees] or \"path\".",
            "anyOf": [generator.subschema_for::<Value>(), { "const": "path" }],
        })
    }
}

/// A TOML integer as the number it stands for.
#[expect(
    clippy::cast_precision_loss,
    reason = "a script's integers are small; a huge one fails a range check either way"
)]
const fn integer(n: i64) -> f64 {
    n as f64
}

struct TimeVisitor;

impl Visitor<'_> for TimeVisitor {
    type Value = Time;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a time is seconds or a mark's name")
    }

    fn visit_i64<E: Error>(self, v: i64) -> Result<Time, E> {
        Ok(Time::Seconds(integer(v)))
    }

    fn visit_f64<E: Error>(self, v: f64) -> Result<Time, E> {
        Ok(Time::Seconds(v))
    }

    fn visit_str<E: Error>(self, v: &str) -> Result<Time, E> {
        Ok(Time::Mark(v.to_owned()))
    }
}

impl<'de> Deserialize<'de> for Time {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(TimeVisitor)
    }
}

fn rows<'de, A: SeqAccess<'de>>(mut seq: A) -> Result<Vec<(Time, f64)>, A::Error> {
    let mut rows = Vec::new();
    while let Some(row) = seq.next_element::<Row>()? {
        rows.push((row.0, row.1));
    }
    Ok(rows)
}

/// One `[t, value]` row, refusing a third entry.
struct Row(Time, f64);

impl<'de> Deserialize<'de> for Row {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RowVisitor;
        impl<'de> Visitor<'de> for RowVisitor {
            type Value = Row;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a row is [time, value]")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Row, A::Error> {
                let short = || A::Error::custom("a row is [time, value]");
                let t = seq.next_element()?.ok_or_else(short)?;
                let v = seq.next_element()?.ok_or_else(short)?;
                if seq.next_element::<serde::de::IgnoredAny>()?.is_some() {
                    return Err(short());
                }
                Ok(Row(t, v))
            }
        }
        deserializer.deserialize_seq(RowVisitor)
    }
}

struct ValueVisitor;

impl<'de> Visitor<'de> for ValueVisitor {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a number, or rows of [time, value]")
    }

    fn visit_i64<E: Error>(self, v: i64) -> Result<Value, E> {
        Ok(Value::Constant(integer(v)))
    }

    fn visit_f64<E: Error>(self, v: f64) -> Result<Value, E> {
        Ok(Value::Constant(v))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Value, A::Error> {
        rows(seq).map(Value::Rows)
    }
}

impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ValueVisitor)
    }
}

impl<'de> Deserialize<'de> for Heading {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct HeadingVisitor;
        impl<'de> Visitor<'de> for HeadingVisitor {
            type Value = Heading;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a heading is degrees, rows of [time, degrees] or \"path\"")
            }

            fn visit_i64<E: Error>(self, v: i64) -> Result<Heading, E> {
                ValueVisitor.visit_i64(v).map(Heading::Value)
            }

            fn visit_f64<E: Error>(self, v: f64) -> Result<Heading, E> {
                ValueVisitor.visit_f64(v).map(Heading::Value)
            }

            fn visit_str<E: Error>(self, v: &str) -> Result<Heading, E> {
                if v == "path" {
                    Ok(Heading::Path)
                } else {
                    Err(E::invalid_value(serde::de::Unexpected::Str(v), &self))
                }
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Heading, A::Error> {
                ValueVisitor.visit_seq(seq).map(Heading::Value)
            }
        }
        deserializer.deserialize_any(HeadingVisitor)
    }
}
