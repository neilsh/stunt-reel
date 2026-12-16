//! What the player's debug inspector shows of a picked object (#2249): its shape id, archive
//! line, role and how many island placements carry its shape.
//!
//! No game shape name: names come from the game's archives, which public pages do not show.

use stunt_core::scene::{FilmScene, ShapeNames, label_lines};
use stunt_core::world::PlacementRecords;
use stunt_render::pick::{Pick, PickedObject};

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
    /// [`Pick::rect`].
    pub rect: [f32; 4],
}

impl Inspection {
    /// The inspection of `pick` in `scene`, the scene it was picked from.
    #[must_use]
    pub fn of(scene: &FilmScene, pick: &Pick) -> Self {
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
            rect: pick.rect,
        }
    }

    /// One JSON object: `shape` (`"0x02A7"`), `archive`, `role`, `placements` and `rect`
    /// (`[x, y, width, height]`).
    #[must_use]
    pub fn to_json(&self) -> String {
        let [x, y, width, height] = self.rect.map(finite);
        format!(
            r#"{{"shape":"0x{:04X}","archive":{},"role":{},"placements":{},"rect":[{x},{y},{width},{height}]}}"#,
            self.shape,
            json_string(&self.archive),
            json_string(self.role),
            self.placements
        )
    }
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

    use stunt_core::flm::FilmTimeline;
    use stunt_core::scene::DrawSource;
    use stunt_core::world::{PlacementRecord, ScnNode};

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

    #[test]
    fn an_inspection_is_one_json_object_without_a_name() {
        let pick = Pick {
            shape: 0x02A7,
            object: PickedObject::Placement(4),
            rect: [10.0, 20.5, 30.0, f32::NAN],
        };
        let inspection = Inspection::of(&empty_scene(), &pick);
        assert_eq!(inspection.archive, "SCENERY1 #166");
        assert_eq!(
            inspection.to_json(),
            r#"{"shape":"0x02A7","archive":"SCENERY1 #166","role":"scenery","placements":0,"rect":[10,20.5,30,0]}"#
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
            rect: [0.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN],
        };
        assert_eq!(
            inspection.to_json(),
            "{\"shape\":\"0x02A7\",\"archive\":\"SCENERY \\\"1\\\" \\\\ #166\\n\",\"role\":\"role\\t\\\"x\\\"\",\"placements\":2,\"rect\":[0,0,0,0]}"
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
            Inspection::of(&empty_scene(), &pick).role
        };
        assert_eq!(role(PickedObject::Actor(DrawSource::Actor(0))), "actor");
        assert_eq!(
            role(PickedObject::ViewFacing(DrawSource::ViewFacing(0))),
            "prop"
        );
        assert_eq!(role(PickedObject::Placement(0)), "scenery");
    }
}
