//! Spire crags: standing rocks by layout — a snow-capped mountain, a leaning horn, a
//! flat-topped mesa, scattered spikes, shards, twin masses, blades, a jagged group and a
//! cluster. Each piece is a [`Rock`] standing on the floor, drawn from its own stream.
//! Pieces over 0.25 high use the pointed profile, but for the flat-topped mesa; that and
//! the smaller ground rubble keep the domed profile.

use super::Layout;
use crate::parts::rock::{Profile, Rock, rock, tones};
use crate::prelude::*;

/// Snow-paints `colours` for `solid` in box `b`: a face whose middle stands above its own
/// drawn snow line (0.79..0.82 of the height) takes white. With the pointed profile's ring
/// at 0.78..0.84 of the span, only the band above that ring crosses the line, and the ring's
/// ragged heights make the snow edge ragged.
fn snowy(solid: &Solid, mut colours: Vec<[u8; 3]>, b: Box3, rng: &mut Rng) -> Vec<[u8; 3]> {
    let lo = b.min()[1];
    let span = b.height().max(f32::EPSILON);
    for (face, colour) in solid.faces.iter().zip(&mut colours) {
        let line = rng.range(0.79, 0.82);
        let corners = solid.corners(*face);
        let middle = (corners[0][1] + corners[1][1] + corners[2][1]) / 3.0;
        if (middle - lo) / span > line {
            *colour = swatch::WHITE.0;
        }
    }
    colours
}

/// The capped layout's pieces, chosen by eye: a 9-corner main mountain at full height
/// reaching the `q = 1` side and the `p = 1` side, a west shoulder at height 0.52 and a
/// south-east spur at height 0.60.
const CAPPED: &[Rock<'_>] = &[
    Rock {
        outline: &[
            [0.08, 0.55],
            [0.20, 0.85],
            [0.35, 1.00],
            [0.62, 1.00],
            [0.85, 1.00],
            [1.00, 0.68],
            [0.92, 0.35],
            [0.65, 0.12],
            [0.25, 0.08],
        ],
        peak: [0.48, 0.55],
        height: 1.0,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.02, 0.30],
            [0.16, 0.42],
            [0.30, 0.38],
            [0.28, 0.20],
            [0.10, 0.14],
        ],
        peak: [0.16, 0.28],
        height: 0.52,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.55, 0.02],
            [0.78, 0.05],
            [0.95, 0.18],
            [0.85, 0.32],
            [0.62, 0.28],
        ],
        peak: [0.76, 0.16],
        height: 0.60,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
];

/// The horn layout's pieces, chosen by eye: a 7-corner main rock at full height spanning
/// `p` 0.02..1.0 and `q` 0.02..1.0, with its off-centre summit leaning east, and a
/// 5-corner shoulder on its north-east flank at height 0.55.
const HORN: &[Rock<'_>] = &[
    Rock {
        outline: &[
            [0.02, 0.52],
            [0.25, 0.90],
            [0.55, 1.00],
            [0.85, 0.95],
            [1.00, 0.45],
            [1.00, 0.02],
            [0.35, 0.04],
        ],
        peak: [0.62, 0.48],
        height: 1.0,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.55, 0.55],
            [0.82, 0.52],
            [0.97, 0.68],
            [0.85, 0.88],
            [0.60, 0.82],
        ],
        peak: [0.76, 0.68],
        height: 0.55,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
];

/// The mesa layout's piece, chosen by eye: one 7-corner rock at full height reaching
/// `q = 1` and `p = 1`, domed sides rising to a flat top ring spanning 0.42 of
/// the outline about the peak, flat at full height.
const MESA: &[Rock<'_>] = &[Rock {
    outline: &[
        [0.05, 0.92],
        [0.45, 1.00],
        [0.80, 0.97],
        [1.00, 0.70],
        [0.92, 0.25],
        [0.45, 0.02],
        [0.08, 0.30],
    ],
    peak: [0.52, 0.55],
    height: 1.0,
    foot: 0.0,
    crown: 0.42,
    profile: Profile::Domed,
}];

/// The `scatter_a` layout's pieces, chosen by eye: four 6-corner spires standing apart at
/// heights 1.0, 0.5, 1.0 and 0.8.
const SCATTER_A: &[Rock<'_>] = &[
    Rock {
        outline: &[
            [0.0, 0.785],
            [0.065, 0.957],
            [0.196, 0.978],
            [0.25, 0.849],
            [0.152, 0.72],
            [0.022, 0.699],
        ],
        peak: [0.109, 0.839],
        height: 1.0,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.674, 0.763],
            [0.761, 0.978],
            [0.935, 1.0],
            [1.0, 0.849],
            [0.891, 0.699],
            [0.717, 0.677],
        ],
        peak: [0.837, 0.839],
        height: 0.50,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.707, 0.355],
            [0.772, 0.527],
            [0.902, 0.548],
            [0.957, 0.419],
            [0.859, 0.29],
            [0.728, 0.28],
        ],
        peak: [0.815, 0.43],
        height: 1.0,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.196, 0.075],
            [0.261, 0.226],
            [0.391, 0.247],
            [0.478, 0.129],
            [0.391, 0.011],
            [0.239, 0.0],
        ],
        peak: [0.326, 0.14],
        height: 0.80,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
];

/// The `scatter_b` layout's pieces, chosen by eye: three 6-corner spires standing apart at
/// heights 0.6, 1.0 and 0.55.
const SCATTER_B: &[Rock<'_>] = &[
    Rock {
        outline: &[
            [0.128, 0.728],
            [0.221, 0.967],
            [0.407, 1.0],
            [0.512, 0.859],
            [0.384, 0.663],
            [0.174, 0.641],
        ],
        peak: [0.302, 0.826],
        height: 0.60,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.558, 0.228],
            [0.663, 0.457],
            [0.849, 0.533],
            [1.0, 0.402],
            [0.919, 0.163],
            [0.686, 0.109],
        ],
        peak: [0.791, 0.337],
        height: 1.0,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.0, 0.098],
            [0.081, 0.293],
            [0.221, 0.337],
            [0.326, 0.207],
            [0.221, 0.022],
            [0.047, 0.0],
        ],
        peak: [0.151, 0.174],
        height: 0.55,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
];

/// The `scatter_c` layout's pieces, chosen by eye: a 7-corner spire at full height, a
/// 6-corner spire at height 0.6 and a 5-corner pebble at height 0.15 in the corner.
const SCATTER_C: &[Rock<'_>] = &[
    Rock {
        outline: &[
            [0.0, 0.619],
            [0.091, 0.887],
            [0.273, 1.0],
            [0.455, 0.907],
            [0.523, 0.722],
            [0.341, 0.526],
            [0.091, 0.515],
        ],
        peak: [0.25, 0.742],
        height: 1.0,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.523, 0.082],
            [0.614, 0.289],
            [0.773, 0.351],
            [0.886, 0.227],
            [0.795, 0.021],
            [0.591, 0.0],
        ],
        peak: [0.716, 0.175],
        height: 0.60,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.886, 0.825],
            [0.92, 0.897],
            [0.989, 0.887],
            [1.0, 0.814],
            [0.932, 0.784],
        ],
        peak: [0.943, 0.845],
        height: 0.15,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Domed,
    },
];

/// The `shards` layout's pieces, chosen by eye: a tall west shard reaching `p = 0` at full
/// height, a north-east rock at height 0.55 reaching `p = 1` and `q = 1`, and a small
/// south rock at height 0.25 reaching `q = 0`.
const SHARDS: &[Rock<'_>] = &[
    Rock {
        outline: &[
            [0.00, 0.30],
            [0.18, 0.52],
            [0.42, 0.68],
            [0.50, 0.45],
            [0.28, 0.24],
            [0.08, 0.20],
        ],
        peak: [0.12, 0.40],
        height: 1.0,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.58, 0.55],
            [0.70, 0.85],
            [0.88, 1.00],
            [1.00, 0.80],
            [0.95, 0.58],
            [0.75, 0.48],
        ],
        peak: [0.87, 0.80],
        height: 0.55,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.48, 0.02],
            [0.60, 0.16],
            [0.74, 0.20],
            [0.76, 0.05],
            [0.62, 0.00],
        ],
        peak: [0.62, 0.10],
        height: 0.25,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Domed,
    },
];

/// The `twin` layout's pieces, chosen by eye: an east massif at full height reaching
/// `p = 1`, `q = 0` and `q = 1`, a west massif at height 0.75, and a small south-west stone
/// at height 0.25 reaching `p = 0`.
const TWIN: &[Rock<'_>] = &[
    Rock {
        outline: &[
            [0.58, 0.00],
            [0.78, 0.04],
            [1.00, 0.10],
            [1.00, 0.90],
            [0.85, 1.00],
            [0.62, 0.92],
            [0.55, 0.50],
        ],
        peak: [0.83, 0.48],
        height: 1.0,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.12, 0.10],
            [0.38, 0.06],
            [0.62, 0.22],
            [0.65, 0.68],
            [0.45, 0.92],
            [0.18, 0.85],
        ],
        peak: [0.52, 0.50],
        height: 0.75,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.00, 0.05],
            [0.16, 0.02],
            [0.22, 0.12],
            [0.12, 0.28],
            [0.00, 0.22],
        ],
        peak: [0.09, 0.14],
        height: 0.25,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Domed,
    },
];

/// The `blades` layout's pieces, chosen by eye: a tall east blade at full height reaching
/// `p = 1` and `q = 1`, a south-west rock at height 0.30 reaching `p = 0`, and a middle
/// rock at height 0.35.
const BLADES: &[Rock<'_>] = &[
    Rock {
        outline: &[
            [0.32, 0.52],
            [0.55, 0.92],
            [0.82, 1.00],
            [1.00, 0.85],
            [1.00, 0.30],
            [0.72, 0.18],
        ],
        peak: [0.92, 0.55],
        height: 1.0,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.00, 0.04],
            [0.20, 0.02],
            [0.32, 0.14],
            [0.22, 0.30],
            [0.05, 0.24],
        ],
        peak: [0.15, 0.15],
        height: 0.30,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.58, 0.14],
            [0.72, 0.20],
            [0.82, 0.32],
            [0.74, 0.40],
            [0.60, 0.28],
        ],
        peak: [0.70, 0.28],
        height: 0.35,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
];

/// The `jagged` layout's pieces, chosen by eye: a tall west rock at full height reaching
/// `p = 0`, a north-east rock at height 0.25 reaching `q = 1` and `p = 1`, and a small
/// east rock at height 0.15 reaching `p = 1`.
const JAGGED: &[Rock<'_>] = &[
    Rock {
        outline: &[
            [0.00, 0.30],
            [0.18, 0.62],
            [0.42, 0.75],
            [0.62, 0.55],
            [0.45, 0.18],
            [0.15, 0.05],
        ],
        peak: [0.22, 0.42],
        height: 1.0,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.68, 0.82],
            [0.82, 1.00],
            [1.00, 0.92],
            [0.95, 0.78],
            [0.75, 0.75],
        ],
        peak: [0.84, 0.88],
        height: 0.25,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Domed,
    },
    Rock {
        outline: &[
            [0.85, 0.32],
            [0.94, 0.48],
            [1.00, 0.40],
            [0.98, 0.28],
            [0.88, 0.26],
        ],
        peak: [0.94, 0.37],
        height: 0.15,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Domed,
    },
];

/// The `cluster` layout's pieces, chosen by eye: a central 8-corner massif at full height
/// reaching `q = 1`, a south-central rock at height 0.70, a small west rock at height 0.20
/// reaching `p = 0`, and a small north-east rock at height 0.35 reaching `p = 1` and
/// `q = 1`.
const CLUSTER: &[Rock<'_>] = &[
    Rock {
        outline: &[
            [0.12, 0.45],
            [0.28, 0.85],
            [0.48, 1.00],
            [0.72, 0.92],
            [0.90, 0.65],
            [0.78, 0.38],
            [0.45, 0.20],
            [0.20, 0.28],
        ],
        peak: [0.50, 0.62],
        height: 1.0,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.22, 0.08],
            [0.42, 0.02],
            [0.62, 0.15],
            [0.66, 0.42],
            [0.45, 0.55],
            [0.25, 0.38],
        ],
        peak: [0.44, 0.30],
        height: 0.70,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
    Rock {
        outline: &[
            [0.00, 0.62],
            [0.06, 0.78],
            [0.13, 0.80],
            [0.14, 0.66],
            [0.05, 0.58],
        ],
        peak: [0.07, 0.70],
        height: 0.20,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Domed,
    },
    Rock {
        outline: &[
            [0.85, 0.78],
            [0.92, 1.00],
            [1.00, 0.92],
            [1.00, 0.72],
            [0.90, 0.68],
        ],
        peak: [0.94, 0.86],
        height: 0.35,
        foot: 0.0,
        crown: 0.0,
        profile: Profile::Pointed,
    },
];

/// Every layout's pieces, in build order.
pub(super) fn pieces(layout: Layout) -> &'static [Rock<'static>] {
    match layout {
        Layout::Capped => CAPPED,
        Layout::Horn => HORN,
        Layout::Mesa => MESA,
        Layout::ScatterA => SCATTER_A,
        Layout::ScatterB => SCATTER_B,
        Layout::ScatterC => SCATTER_C,
        Layout::Shards => SHARDS,
        Layout::Twin => TWIN,
        Layout::Blades => BLADES,
        Layout::Jagged => JAGGED,
        Layout::Cluster => CLUSTER,
        Layout::Slab
        | Layout::TurfEnd
        | Layout::TurfBank
        | Layout::Plateau
        | Layout::Wall
        | Layout::Strip
        | Layout::Spine
        | Layout::Vee
        | Layout::SeaWall
        | Layout::Slope
        | Layout::Spur
        | Layout::Fin
        | Layout::Pair
        | Layout::Straight
        | Layout::Portal => &[],
    }
}

/// Draws `layout`'s pieces biggest first, each from its own stream
/// (`spires-<layout>-<index>`), snow-painted when `snow`.
pub(super) fn build(
    layout: Layout,
    snow: bool,
    site: &Site,
    bounds: Box3,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    for (i, r) in pieces(layout).iter().enumerate() {
        let stream = format!("spires-{}-{i}", layout.name());
        let mut rng = site.rng(&stream);
        let solid = rock(bounds, r, &mut rng);
        let mut colours = tones(&solid, base, &mut rng);
        if snow {
            colours = snowy(&solid, colours, bounds, &mut rng);
        }
        let mut child = Model::new();
        child.add_painted(solid, colours, Look::Flat);
        m.try_add(budget, child);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipes::crag::Crag;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    #[test]
    fn spires_rows_fill_their_boxes_within_their_budgets() {
        let cases = [
            recipe_case(
                "capped-0x0213",
                r#"{ kind = "spires", layout = "capped", stone = "brown", features = ["snow"] }"#,
            ),
            recipe_case(
                "capped-0x0214",
                r#"{ kind = "spires", layout = "capped", stone = "brown", features = ["snow"] }"#,
            ),
            recipe_case(
                "capped-0x0215",
                r#"{ kind = "spires", layout = "capped", stone = "brown", features = ["snow"] }"#,
            ),
            recipe_case(
                "horn-0x02a0",
                r#"{ kind = "spires", layout = "horn", stone = "brown" }"#,
            ),
            recipe_case(
                "mesa-0x02a1",
                r#"{ kind = "spires", layout = "mesa", stone = "brown" }"#,
            ),
            recipe_case(
                "scatter-a-0x02a2",
                r#"{ kind = "spires", layout = "scatter_a", stone = "brown" }"#,
            ),
            recipe_case(
                "scatter-b-0x02a3",
                r#"{ kind = "spires", layout = "scatter_b", stone = "brown" }"#,
            ),
            recipe_case(
                "scatter-c-0x02a4",
                r#"{ kind = "spires", layout = "scatter_c", stone = "brown" }"#,
            ),
            recipe_case(
                "shards-0x0645",
                r#"{ kind = "spires", layout = "shards", stone = "grey" }"#,
            ),
            recipe_case(
                "twin-0x03d4",
                r#"{ kind = "spires", layout = "twin", stone = "grey" }"#,
            ),
            recipe_case(
                "blades-0x03d6",
                r#"{ kind = "spires", layout = "blades", stone = "grey" }"#,
            ),
            recipe_case(
                "jagged-0x03da",
                r#"{ kind = "spires", layout = "jagged", stone = "grey" }"#,
            ),
            recipe_case(
                "cluster-0x063b",
                r#"{ kind = "spires", layout = "cluster", stone = "grey" }"#,
            ),
        ];
        check_recipe::<Crag>(
            &cases,
            &[(16, 0)],
            CheckOpts {
                fit: Crag::FIT,
                closed_solids: false,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn snow_covers_only_the_capped_mountains_top_band() {
        let size = [16.0, 8.0, 16.0];
        let site = Site {
            size,
            seed: 0,
            budget: 2000,
        };
        let mut m = Model::new();
        Crag::build(
            &super::super::Params {
                kind: super::super::Kind::Spires,
                layout: Some(Layout::Capped),
                stone: super::super::Stone::Brown,
                features: vec![super::super::Feature::Snow],
            },
            &site,
            &mut m,
        );
        let mesh = m.finish_with(size, Crag::FIT);
        let white = mesh
            .corner_colours
            .iter()
            .filter(|colours| colours.iter().all(|rgb| *rgb == swatch::WHITE.0))
            .count();
        assert!(
            white * 4 <= mesh.triangles.len(),
            "snow covers {white} of {} faces, over a quarter",
            mesh.triangles.len()
        );
    }
}
