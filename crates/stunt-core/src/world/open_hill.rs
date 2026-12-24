//! Open-model `OP_TAP` hills (issue #1928): a hill shape's corners are anchor points
//! (`research/formats/auxiliary/scenery.md` section 3.3), so its open model is drawn from the
//! anchors it taps, not from the shape.

use crate::anchor::AnchorPoint;

use super::open_model::{OpenModelMesh, PropClass, PropOpenModel};

/// Metres a tapped anchor must stand above another for a sheet to rise between them.
const MIN_RISE: f32 = 1.0;

/// A hill shape's open model: the anchors it taps and the palette index it draws in (`[I3]`).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OpenHill {
    /// Resource ID of the hill shape.
    pub id: u16,
    /// Indices into the anchor table of the points the shape taps.
    pub anchors: Vec<u16>,
    /// Palette index of both faces of each sheet.
    pub colour: u8,
    /// Where each sheet's foot stands: weights on the first tapped anchor and on the point under
    /// the second, the rest on the placement origin (`research/formats/auxiliary/scenery.md` § 3.3);
    /// `None` puts it under the sheet's higher anchor.
    pub foot: Option<[f32; 2]>,
}

impl OpenHill {
    /// The hill's sheets in world `[I1]` metres: for each tapped anchor `high` standing above
    /// another `low`, the vertical triangle `low`, `high` and the foot at `low`'s height.
    /// `foot` weights where that foot stands between the first tapped anchor, the point under
    /// the second and `origin`; `None` puts it under `high`. Empty when an anchor is past
    /// `table`'s end.
    #[must_use]
    pub fn triangles(&self, table: &[AnchorPoint], origin: [f32; 3]) -> Vec<[[f32; 3]; 3]> {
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
        let foot_xz = match self.foot {
            Some([wa, wb]) => {
                let [a, b, ..] = points.as_slice() else {
                    return Vec::new();
                };
                let [ax, _, az] = *a;
                let [bx, _, bz] = *b;
                let [ox, _, oz] = origin;
                Some([
                    ox + wa * (ax - ox) + wb * (bx - ox),
                    oz + wa * (az - oz) + wb * (bz - oz),
                ])
            }
            None => None,
        };
        let mut sheets = Vec::new();
        for low in &points {
            for high in &points {
                if high[1] - low[1] >= MIN_RISE {
                    let foot = match foot_xz {
                        Some([x, z]) => [x, low[1], z],
                        None => [high[0], low[1], high[2]],
                    };
                    sheets.push([*low, *high, foot]);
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
        for [a, b, c] in self.triangles(table, position) {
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
            hide_inside: None,
            flat: false,
            sprite: false,
            plane: None,
            mesh: Some(OpenModelMesh {
                triangles,
                ..OpenModelMesh::default()
            }),
            colour: Some(self.colour),
            dressing: None,
            scatter: None,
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
            foot: None,
        };
        assert_eq!(
            hill.triangles(&table(), [0.0; 3]),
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
            foot: None,
        };
        assert_eq!(hill.triangles(&table(), [0.0; 3]).len(), 2);
        let past = OpenHill {
            id: 0x0204,
            anchors: vec![0, 9],
            colour: 193,
            foot: None,
        };
        assert!(past.triangles(&table(), [0.0; 3]).is_empty());
        assert_eq!(past.placed(&table(), [0.0; 3]), None);
    }

    #[test]
    fn test_a_placed_hill_is_local_to_its_position_and_two_sided() {
        let hill = OpenHill {
            id: 0x0202,
            anchors: vec![0, 1],
            colour: 194,
            foot: None,
        };
        let prop = hill
            .placed(&table(), [-100.0, 10.0, 100.0])
            .expect("one sheet");
        assert_eq!(prop.min, [0.0, -10.0, -100.0]);
        assert_eq!(prop.max, [0.0, 40.0, 100.0]);
        assert_eq!(prop.mesh.expect("mesh").triangles.len(), 2);
    }

    #[test]
    fn test_foot_defaults_under_the_raised_anchor() {
        let hill = OpenHill {
            id: 0x0402,
            anchors: vec![2, 1],
            colour: 194,
            foot: None,
        };
        let [_low, _high, foot] = hill.triangles(&table(), [3.0, 4.0, 5.0])[0];
        assert_eq!(foot, [-100.0, 0.0, 200.0]);
    }

    #[test]
    fn test_foot_weights_place_the_foot_part_way() {
        let hill = OpenHill {
            id: 0x0202,
            anchors: vec![2, 1],
            colour: 194,
            foot: Some([0.25, 0.75]),
        };
        let [low, _, foot] = hill.triangles(&table(), [0.0; 3])[0];
        assert_eq!(foot, [-75.0, low[1], 150.0]);
    }

    #[test]
    fn test_foot_weights_measure_from_the_origin() {
        let hill = OpenHill {
            id: 0x0204,
            anchors: vec![0, 1],
            colour: 193,
            foot: Some([0.0, 0.0]),
        };
        let [low, _, foot] = hill.triangles(&table(), [5.0, 7.0, 9.0])[0];
        assert_eq!(foot, [5.0, low[1], 9.0]);
    }
}
