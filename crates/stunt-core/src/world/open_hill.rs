//! Open-model `OP_TAP` hills (issue #1928): a hill shape's corners are anchor points
//! (`research/formats/auxiliary/scenery.md` section 3.3), so its open model is drawn from the
//! anchors it taps, not from the shape.

use crate::anchor::AnchorPoint;

use super::open_model::{OpenModelMesh, PropClass, PropOpenModel};

/// Metres a tapped anchor must stand above another for a sheet to rise between them.
const MIN_RISE: f32 = 1.0;

/// A hill shape's open model: the anchors it taps and the palette index it draws in (`[I3]`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenHill {
    /// Resource ID of the hill shape.
    pub id: u16,
    /// Indices into the anchor table of the points the shape taps.
    pub anchors: Vec<u16>,
    /// Palette index of both faces of each sheet.
    pub colour: u8,
}

impl OpenHill {
    /// The hill's sheets in world `[I1]` metres: for each tapped anchor `high` standing above
    /// another `low`, the vertical triangle `low`, `high` and the point under `high` at `low`'s
    /// height. Empty when an anchor is past `table`'s end.
    #[must_use]
    pub fn triangles(&self, table: &[AnchorPoint]) -> Vec<[[f32; 3]; 3]> {
        let Some(points) = self
            .anchors
            .iter()
            .map(|&i| {
                table
                    .get(usize::from(i))
                    .map(AnchorPoint::register_position)
            })
            .collect::<Option<Vec<_>>>()
        else {
            return Vec::new();
        };
        let mut sheets = Vec::new();
        for low in &points {
            for high in &points {
                if high[1] - low[1] >= MIN_RISE {
                    sheets.push([*low, *high, [high[0], low[1], high[2]]]);
                }
            }
        }
        sheets
    }

    /// The hill as an open model standing at `position`, its sheets drawn from both sides; `None`
    /// when it has no sheet.
    #[must_use]
    pub fn placed(&self, table: &[AnchorPoint], position: [f32; 3]) -> Option<PropOpenModel> {
        let local = |q: [f32; 3]| [q[0] - position[0], q[1] - position[1], q[2] - position[2]];
        let mut triangles = Vec::new();
        for [a, b, c] in self.triangles(table) {
            let [a, b, c] = [a, b, c].map(local);
            triangles.push(([a, b, c], self.colour));
            triangles.push(([a, c, b], self.colour));
        }
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for q in triangles.iter().flat_map(|(t, _)| t.iter()) {
            for ((lo, hi), v) in min.iter_mut().zip(max.iter_mut()).zip(q) {
                *lo = lo.min(*v);
                *hi = hi.max(*v);
            }
        }
        (!triangles.is_empty()).then(|| PropOpenModel {
            id: self.id,
            min,
            max,
            class: PropClass::Other,
            solid: true,
            pass_through: false,
            flat: false,
            sprite: false,
            plane: None,
            mesh: Some(OpenModelMesh {
                triangles,
                ..OpenModelMesh::default()
            }),
            colour: Some(self.colour),
            dressing: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Raw anchors: `x`, `y` negated into `[I1]` by [`AnchorPoint::register_position`].
    fn table() -> Vec<AnchorPoint> {
        vec![
            AnchorPoint { x: 100, y: 0, z: 0 },
            AnchorPoint {
                x: 100,
                y: -50,
                z: 200,
            },
            AnchorPoint { x: 0, y: 0, z: 0 },
        ]
    }

    #[test]
    fn test_a_hill_rises_one_sheet_from_its_low_anchor_to_its_high_one() {
        let hill = OpenHill {
            id: 0x0202,
            anchors: vec![0, 1],
            colour: 194,
        };
        assert_eq!(
            hill.triangles(&table()),
            [[
                [-100.0, 0.0, 0.0],
                [-100.0, 50.0, 200.0],
                [-100.0, 0.0, 200.0]
            ]]
        );
    }

    #[test]
    fn test_two_low_anchors_give_two_sheets_and_a_missing_anchor_none() {
        let hill = OpenHill {
            id: 0x0204,
            anchors: vec![0, 1, 2],
            colour: 193,
        };
        assert_eq!(hill.triangles(&table()).len(), 2);
        let past = OpenHill {
            id: 0x0204,
            anchors: vec![0, 9],
            colour: 193,
        };
        assert!(past.triangles(&table()).is_empty());
        assert_eq!(past.placed(&table(), [0.0; 3]), None);
    }

    #[test]
    fn test_a_placed_hill_is_local_to_its_position_and_two_sided() {
        let hill = OpenHill {
            id: 0x0202,
            anchors: vec![0, 1],
            colour: 194,
        };
        let prop = hill
            .placed(&table(), [-100.0, 10.0, 100.0])
            .expect("one sheet");
        assert_eq!(prop.min, [0.0, -10.0, -100.0]);
        assert_eq!(prop.max, [0.0, 40.0, 100.0]);
        assert_eq!(prop.mesh.expect("mesh").triangles.len(), 2);
    }
}
