//! What the player's debug inspector shows of a picked object (#2249).
//!
//! That is its shape id, archive line, role, how many island placements carry its shape and,
//! from the open models, how many catalogued films create it and which table row draws it,
//! and whether it can be swapped to the other version of its shape (#2280).
//!
//! No game shape name: names come from the game's archives, which public pages do not show.

use stunt_core::scene::{FilmScene, ShapeNames, label_lines};
use stunt_core::world::PlacementRecords;
use stunt_render::pick::{Pick, PickedObject};
use stunt_scene::island_features::OpenModels;
use stunt_scene::provenance::Origin;

/// Whether a picked object can be drawn in the other version of its shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swap {
    /// The version the film draws it in as loaded, `game` or `open`.
    pub shows: &'static str,
    /// Whether the other version is drawn in its place now.
    pub swapped: bool,
    /// Why the other version cannot be drawn; empty when it can.
    pub refusal: &'static str,
}

/// A picked object as the inspector panel shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Inspection {
    /// The shape id.
    pub shape: u16,
    /// The archive and region number, such as `SCENERY1 #166` ([`label_lines`]).
    pub archive: String,
    /// `actor` (a film actor), `prop` (a view-facing prop) or `scenery` (an island placement).
    pub role: &'static str,
    /// How many of the scene's world placements carry [`Self::shape`].
    pub placements: usize,
    /// Whether open models were given, so [`Self::films`] and [`Self::open_model`] were looked
    /// up in them.
    pub models: bool,
    /// How many distinct catalogued films create the shape id; `None` when not known.
    pub films: Option<u32>,
    /// The row that draws the shape's open model; `None` when none covers it.
    pub open_model: Option<Origin>,
    /// Whether it can be swapped.
    pub swap: Swap,
    /// [`Pick::rect`].
    pub rect: [f32; 4],
}

impl Inspection {
    /// The inspection of `pick` in `scene`, the scene it was picked from, against the open
    /// `models`, when the page has them.
    #[must_use]
    pub fn of(scene: &FilmScene, pick: &Pick, models: Option<&OpenModels>, swap: Swap) -> Self {
        let (_, archive) = label_lines(pick.shape, &ShapeNames::default());
        Self {
            shape: pick.shape,
            archive,
            role: match pick.object {
                PickedObject::Actor(_) => "actor",
                PickedObject::ViewFacing(_) => "prop",
                PickedObject::Placement(_) => "scenery",
            },
            placements: placement_count(scene, pick.shape),
            models: models.is_some(),
            films: models
                .and_then(|m| m.shapes.iter().find(|row| row.id == pick.shape))
                .and_then(|row| row.films_create),
            open_model: models.and_then(|m| m.origin(pick.shape)),
            swap,
            rect: pick.rect,
        }
    }

    /// One JSON object: `shape` (`"0x02A7"`), `archive`, `role`, `placements`, `models`,
    /// `films` (or `null`), `openModel` (`null`, or `pack`, `draws`, `file`, `line`, `viaFile`
    /// and `viaLine`), `shows`, `swapped`, `swapReason` (empty when the other version can be drawn) and `rect`
    /// (`[x, y, width, height]`).
    #[must_use]
    pub fn to_json(&self) -> String {
        let [x, y, width, height] = self.rect.map(finite);
        format!(
            r#"{{"shape":"0x{:04X}","archive":{},"role":{},"placements":{},"models":{},"films":{},"openModel":{},"shows":{},"swapped":{},"swapReason":{},"rect":[{x},{y},{width},{height}]}}"#,
            self.shape,
            json_string(&self.archive),
            json_string(self.role),
            self.placements,
            self.models,
            json_number(self.films),
            self.open_model
                .as_ref()
                .map_or_else(|| "null".to_owned(), origin_json),
            json_string(self.swap.shows),
            self.swap.swapped,
            json_string(self.swap.refusal)
        )
    }
}

/// `value` as a JSON number, or `null`.
fn json_number(value: Option<u32>) -> String {
    value.map_or_else(|| "null".to_owned(), |n| n.to_string())
}

/// `origin` as the JSON object [`Inspection::to_json`] holds.
fn origin_json(origin: &Origin) -> String {
    let via = origin.via.as_ref();
    format!(
        r#"{{"pack":{},"draws":{},"file":{},"line":{},"viaFile":{},"viaLine":{}}}"#,
        json_string(&origin.pack),
        json_string(&origin.draws),
        json_string(&origin.row.file),
        json_number(origin.row.line),
        via.map_or_else(|| "null".to_owned(), |v| json_string(&v.file)),
        json_number(via.and_then(|v| v.line))
    )
}

/// `value`, or 0 when it is not finite, which JSON cannot write.
fn finite(value: f32) -> f32 {
    if value.is_finite() { value } else { 0.0 }
}

/// `text` as a JSON string (RFC 8259): quoted, with `"`, `\` and the control
/// characters escaped; every other character goes through as itself.
fn json_string(text: &str) -> String {
    use std::fmt::Write as _;

    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('"');
    for ch in text.chars() {
        match ch {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            '\u{8}' => quoted.push_str("\\b"),
            '\u{c}' => quoted.push_str("\\f"),
            ch if ch < ' ' => write!(quoted, "\\u{:04x}", u32::from(ch)).unwrap_or_default(),
            ch => quoted.push(ch),
        }
    }
    quoted.push('"');
    quoted
}

/// How many of `scene`'s world placements carry `shape`; 0 without a world.
#[must_use]
pub fn placement_count(scene: &FilmScene, shape: u16) -> usize {
    scene
        .world()
        .map_or(0, |world| placements_of(&world.placements, shape))
}

/// How many of `records` place `shape`.
fn placements_of(records: &PlacementRecords, shape: u16) -> usize {
    records
        .records
        .iter()
        .filter(|record| record.shape == shape)
        .count()
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::fmt::Write as _;

    use stunt_core::flm::FilmTimeline;
    use stunt_core::scene::DrawSource;
    use stunt_core::world::{PlacementRecord, ScnNode};
    use stunt_scene::island_features::{parse_island_features, parse_shapes};
    use stunt_scene::provenance::RowRef;

    use super::*;

    fn empty_scene() -> FilmScene {
        FilmScene::new(
            FilmTimeline::new(Vec::new(), Vec::new()),
            HashMap::new(),
            None,
        )
    }

    fn record(shape: u16) -> PlacementRecord {
        PlacementRecord {
            shape,
            position: [0.0; 3],
            raw: [0; 3],
            node: ScnNode(0),
            stand_in: false,
            path: None,
            collision: None,
            drawn: true,
            mesh: None,
        }
    }

    #[test]
    fn a_scene_without_a_world_has_no_placements() {
        assert_eq!(placement_count(&empty_scene(), 0x02A7), 0);
    }

    #[test]
    fn placements_count_their_shape_only() {
        let records = PlacementRecords {
            records: vec![record(0x02A7), record(0x0302), record(0x02A7)],
            ..PlacementRecords::default()
        };
        assert_eq!(placements_of(&records, 0x02A7), 2);
        assert_eq!(placements_of(&records, 0x0302), 1);
        assert_eq!(placements_of(&records, 0x0303), 0);
    }

    /// Bare open models over `shapes.csv` rows `rows` (`id,films_create`, each with a box).
    fn open_models(rows: &[(&str, &str)]) -> OpenModels {
        let mut table =
            "id,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,films_create\n".to_owned();
        for (id, films) in rows {
            writeln!(table, "{id},-1,0,-1,1,1,1,0,gray,{films}").expect("a String takes it");
        }
        OpenModels {
            features: parse_island_features("[coast]\ncentre = [0, 0]\nradius = 10\n")
                .expect("features"),
            props: Vec::new(),
            shapes: parse_shapes(&table).expect("shapes"),
            hills: Vec::new(),
            cels: HashMap::new(),
            palette: None,
            origins: Vec::new(),
        }
    }

    fn pick_of(shape: u16) -> Pick {
        Pick {
            shape,
            object: PickedObject::Placement(4),
            rect: [10.0, 20.5, 30.0, f32::NAN],
        }
    }

    const SWAP: Swap = Swap {
        shows: "game",
        swapped: false,
        refusal: "",
    };

    fn inspect(shape: u16, models: Option<&OpenModels>) -> Inspection {
        Inspection::of(&empty_scene(), &pick_of(shape), models, SWAP)
    }

    fn json(shape: u16, models: Option<&OpenModels>) -> String {
        inspect(shape, models).to_json()
    }

    /// The fixed head and tail of every JSON line below.
    fn line(shape: &str, archive: &str, middle: &str) -> String {
        format!(
            r#"{{"shape":"{shape}","archive":"{archive}","role":"scenery","placements":0,{middle},"shows":"game","swapped":false,"swapReason":"","rect":[10,20.5,30,0]}}"#
        )
    }

    #[test]
    fn an_inspection_is_one_json_object_without_a_name() {
        let inspection = inspect(0x02A7, None);
        assert_eq!(inspection.archive, "SCENERY1 #166");
        assert_eq!(
            inspection.to_json(),
            line(
                "0x02A7",
                "SCENERY1 #166",
                r#""models":false,"films":null,"openModel":null"#
            )
        );
    }

    /// A `0` count is a count, not the unknown `null` of a blank field or an unlisted id.
    #[test]
    fn the_film_count_tells_zero_from_unknown() {
        let models = open_models(&[("0x02A7", "0"), ("0x02A8", "")]);
        let films = |shape| inspect(shape, Some(&models)).films;
        assert_eq!(
            (films(0x02A7), films(0x02A8), films(0x7777)),
            (Some(0), None, None)
        );
        assert_eq!(
            json(0x02A7, Some(&models)),
            line(
                "0x02A7",
                "SCENERY1 #166",
                r#""models":true,"films":0,"openModel":{"pack":"","draws":"catch-all box","file":"shapes.csv","line":2,"viaFile":null,"viaLine":null}"#
            )
        );
    }

    #[test]
    fn a_row_and_what_it_leads_to_are_both_written() {
        let mut models = open_models(&[("0x02A7", "202")]);
        models.origins = vec![(
            0x02A7,
            Origin {
                pack: "picks".to_owned(),
                row: RowRef {
                    file: "packs/picks.toml".to_owned(),
                    line: Some(12),
                },
                via: Some(RowRef {
                    file: "packs/picks.toml".to_owned(),
                    line: None,
                }),
                draws: "composite:pair".to_owned(),
            },
        )];
        assert_eq!(
            json(0x02A7, Some(&models)),
            line(
                "0x02A7",
                "SCENERY1 #166",
                r#""models":true,"films":202,"openModel":{"pack":"picks","draws":"composite:pair","file":"packs/picks.toml","line":12,"viaFile":"packs/picks.toml","viaLine":null}"#
            )
        );
    }

    #[test]
    fn an_uncovered_shape_has_no_open_model() {
        let models = open_models(&[]);
        let inspection = inspect(0x02A7, Some(&models));
        assert_eq!(
            (inspection.models, inspection.open_model.clone()),
            (true, None)
        );
        assert!(
            inspection
                .to_json()
                .contains(r#""models":true,"films":null,"openModel":null"#)
        );
    }

    #[test]
    fn json_strings_are_escaped_per_rfc_8259() {
        assert_eq!(json_string("plain"), "\"plain\"");
        assert_eq!(
            json_string("a\"b\\c\nd\re\tf\u{8}g\u{c}h\u{0}\u{1}\u{1f} \u{7f}ié🛫"),
            "\"a\\\"b\\\\c\\nd\\re\\tf\\bg\\fh\\u0000\\u0001\\u001f \u{7f}ié🛫\""
        );
        let inspection = Inspection {
            shape: 0x02A7,
            archive: "SCENERY \"1\" \\ #166\n".to_owned(),
            role: "role\t\"x\"",
            placements: 2,
            models: false,
            films: None,
            open_model: None,
            swap: Swap {
                shows: "open",
                swapped: true,
                refusal: "a \"b\"",
            },
            rect: [0.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN],
        };
        assert_eq!(
            inspection.to_json(),
            "{\"shape\":\"0x02A7\",\"archive\":\"SCENERY \\\"1\\\" \\\\ #166\\n\",\"role\":\"role\\t\\\"x\\\"\",\"placements\":2,\"models\":false,\"films\":null,\"openModel\":null,\"shows\":\"open\",\"swapped\":true,\"swapReason\":\"a \\\"b\\\"\",\"rect\":[0,0,0,0]}"
        );
    }

    #[test]
    fn roles_follow_the_picked_object() {
        let role = |object| {
            let pick = Pick {
                shape: 1,
                object,
                rect: [0.0; 4],
            };
            Inspection::of(&empty_scene(), &pick, None, SWAP).role
        };
        assert_eq!(role(PickedObject::Actor(DrawSource::Actor(0))), "actor");
        assert_eq!(
            role(PickedObject::ViewFacing(DrawSource::ViewFacing(0))),
            "prop"
        );
        assert_eq!(role(PickedObject::Placement(0)), "scenery");
    }
}
