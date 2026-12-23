//! Generators for the poles, decks, signs and rubble of issue #2154, each a table of slabs laid
//! out as the prop sheet's top view shows the original (`u` across, `v` down), with heights as
//! its side view shows them. The `:z` and `:t` suffixes of [`super::scenery_ship`] orient them.

use super::scenery::{LAWN, SAGE};
use super::scenery_ship::{orient, prism, suffixes};
use super::{
    HANGAR_OLIVE, OpenModelMesh, Paint, ROOF_DARK, STEEL_RED, WALL_GREY, WALL_TAN, WALL_WHITE,
};

/// The mauve grey of the game's rubble, rails and tanks: the roof ramp's light end.
const MAUVE: Paint = Paint {
    base: 0,
    dim: 12,
    bright: 16,
};

/// The pennants' orange: the effect ramp's orange end, which the island recolour leaves alone.
pub(super) const ORANGE: Paint = Paint {
    base: 200,
    dim: 0,
    bright: 1,
};

/// The grey green of the road signs' boards.
const GREY_GREEN: Paint = Paint {
    base: 160,
    dim: 2,
    bright: 6,
};

/// One slab: its plan `[u, v]`, from `low` to `high`, its top scaled about the plan's centre.
pub(super) struct Part(
    pub(super) &'static [[f32; 2]],
    pub(super) f32,
    pub(super) f32,
    pub(super) f32,
    pub(super) Paint,
);

/// Generator names and their slabs.
const TABLE: &[(&str, &[Part])] = &[
    (
        "scenery:bridge:ramps",
        &[
            Part(
                &[[0.15, 0.44], [0.85, 0.44], [0.85, 0.56], [0.15, 0.56]],
                0.55,
                0.65,
                1.0,
                WALL_GREY,
            ),
            Part(
                &[
                    [0.0, 0.5],
                    [0.08, 0.0],
                    [0.2, 0.0],
                    [0.3, 0.5],
                    [0.2, 1.0],
                    [0.08, 1.0],
                ],
                0.0,
                0.62,
                0.5,
                HANGAR_OLIVE,
            ),
            Part(
                &[
                    [0.92, 1.0],
                    [0.8, 1.0],
                    [0.7, 0.5],
                    [0.8, 0.0],
                    [0.92, 0.0],
                    [1.0, 0.5],
                ],
                0.0,
                0.62,
                0.5,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.47, 0.46], [0.53, 0.46], [0.53, 0.54], [0.47, 0.54]],
                0.0,
                0.55,
                1.0,
                WALL_GREY,
            ),
        ],
    ),
    (
        "scenery:legs:four",
        &[
            Part(
                &[[0.12, 0.12], [0.27, 0.12], [0.12, 0.27]],
                0.0,
                0.75,
                0.3,
                WALL_GREY,
            ),
            Part(
                &[
                    [0.194, 0.151],
                    [0.151, 0.194],
                    [0.089, 0.194],
                    [0.046, 0.151],
                    [0.046, 0.089],
                    [0.089, 0.046],
                    [0.151, 0.046],
                    [0.194, 0.089],
                ],
                0.75,
                1.0,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.88, 0.12], [0.73, 0.12], [0.88, 0.27]],
                0.0,
                0.75,
                0.3,
                WALL_GREY,
            ),
            Part(
                &[
                    [0.954, 0.151],
                    [0.911, 0.194],
                    [0.849, 0.194],
                    [0.806, 0.151],
                    [0.806, 0.089],
                    [0.849, 0.046],
                    [0.911, 0.046],
                    [0.954, 0.089],
                ],
                0.75,
                1.0,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.12, 0.88], [0.27, 0.88], [0.12, 0.73]],
                0.0,
                0.75,
                0.3,
                WALL_GREY,
            ),
            Part(
                &[
                    [0.194, 0.911],
                    [0.151, 0.954],
                    [0.089, 0.954],
                    [0.046, 0.911],
                    [0.046, 0.849],
                    [0.089, 0.806],
                    [0.151, 0.806],
                    [0.194, 0.849],
                ],
                0.75,
                1.0,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.88, 0.88], [0.73, 0.88], [0.88, 0.73]],
                0.0,
                0.75,
                0.3,
                WALL_GREY,
            ),
            Part(
                &[
                    [0.954, 0.911],
                    [0.911, 0.954],
                    [0.849, 0.954],
                    [0.806, 0.911],
                    [0.806, 0.849],
                    [0.849, 0.806],
                    [0.911, 0.806],
                    [0.954, 0.849],
                ],
                0.75,
                1.0,
                1.0,
                HANGAR_OLIVE,
            ),
        ],
    ),
    (
        "scenery:board:tan",
        &[
            Part(
                &[[0.0, 0.3], [1.0, 0.3], [1.0, 0.7], [0.0, 0.7]],
                0.3,
                1.0,
                1.0,
                WALL_TAN,
            ),
            Part(
                &[[0.45, 0.3], [0.55, 0.3], [0.55, 0.7], [0.45, 0.7]],
                0.0,
                0.3,
                1.0,
                ROOF_DARK,
            ),
        ],
    ),
    (
        "scenery:mailbox:dark",
        &[
            Part(
                &[[0.4, 0.35], [0.6, 0.35], [0.6, 0.65], [0.4, 0.65]],
                0.0,
                0.75,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                0.75,
                1.0,
                0.8,
                ROOF_DARK,
            ),
        ],
    ),
    (
        "scenery:mailbox:light",
        &[
            Part(
                &[[0.4, 0.35], [0.6, 0.35], [0.6, 0.65], [0.4, 0.65]],
                0.0,
                0.75,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                0.75,
                1.0,
                0.8,
                WALL_WHITE,
            ),
        ],
    ),
    (
        "scenery:truss:twin",
        &[
            Part(
                &[[0.3, 0.0], [0.7, 0.0], [0.7, 1.0], [0.3, 1.0]],
                0.0,
                0.12,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.01], [0.6, 0.01], [0.6, 0.052], [0.4, 0.052]],
                0.12,
                0.256,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.072], [0.6, 0.072], [0.6, 0.115], [0.4, 0.115]],
                0.12,
                0.469,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.135], [0.6, 0.135], [0.6, 0.177], [0.4, 0.177]],
                0.12,
                0.681,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.198], [0.6, 0.198], [0.6, 0.24], [0.4, 0.24]],
                0.12,
                0.894,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.26], [0.6, 0.26], [0.6, 0.302], [0.4, 0.302]],
                0.12,
                0.894,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.323], [0.6, 0.323], [0.6, 0.365], [0.4, 0.365]],
                0.12,
                0.681,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.385], [0.6, 0.385], [0.6, 0.427], [0.4, 0.427]],
                0.12,
                0.469,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.448], [0.6, 0.448], [0.6, 0.49], [0.4, 0.49]],
                0.12,
                0.256,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.51], [0.6, 0.51], [0.6, 0.552], [0.4, 0.552]],
                0.12,
                0.256,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.573], [0.6, 0.573], [0.6, 0.615], [0.4, 0.615]],
                0.12,
                0.469,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.635], [0.6, 0.635], [0.6, 0.677], [0.4, 0.677]],
                0.12,
                0.681,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.698], [0.6, 0.698], [0.6, 0.74], [0.4, 0.74]],
                0.12,
                0.894,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.76], [0.6, 0.76], [0.6, 0.802], [0.4, 0.802]],
                0.12,
                0.894,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.823], [0.6, 0.823], [0.6, 0.865], [0.4, 0.865]],
                0.12,
                0.681,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.885], [0.6, 0.885], [0.6, 0.927], [0.4, 0.927]],
                0.12,
                0.469,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.948], [0.6, 0.948], [0.6, 0.99], [0.4, 0.99]],
                0.12,
                0.256,
                1.0,
                STEEL_RED,
            ),
        ],
    ),
    (
        "scenery:ramp:legs",
        &[
            Part(
                &[[0.1, 0.0], [0.9, 0.0], [0.9, 1.0], [0.1, 1.0]],
                0.8,
                0.9,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.1, 0.0], [0.9, 0.0], [0.9, 0.06], [0.1, 0.06]],
                0.0,
                0.8,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.1, 0.94], [0.9, 0.94], [0.9, 1.0], [0.1, 1.0]],
                0.0,
                0.6,
                1.0,
                HANGAR_OLIVE,
            ),
        ],
    ),
    (
        "scenery:blocks:scatter",
        &[
            Part(
                &[[0.16, 0.05], [0.23, 0.05], [0.23, 0.1], [0.16, 0.1]],
                0.0,
                0.6,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.33, 0.05], [0.4, 0.05], [0.4, 0.1], [0.33, 0.1]],
                0.0,
                0.6,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.07, 0.33], [0.14, 0.33], [0.14, 0.38], [0.07, 0.38]],
                0.0,
                0.6,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.24, 0.33], [0.31, 0.33], [0.31, 0.38], [0.24, 0.38]],
                0.0,
                0.6,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.35, 0.33], [0.42, 0.33], [0.42, 0.38], [0.35, 0.38]],
                0.0,
                0.6,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.35, 0.6], [0.42, 0.6], [0.42, 0.65], [0.35, 0.65]],
                0.0,
                0.6,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.07, 0.9], [0.14, 0.9], [0.14, 0.95], [0.07, 0.95]],
                0.0,
                0.6,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.24, 0.9], [0.31, 0.9], [0.31, 0.95], [0.24, 0.95]],
                0.0,
                0.6,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.35, 0.9], [0.42, 0.9], [0.42, 0.95], [0.35, 0.95]],
                0.0,
                0.6,
                1.0,
                ROOF_DARK,
            ),
        ],
    ),
    (
        "scenery:ramp:diag",
        &[
            Part(
                &[
                    [0.141, 0.006],
                    [0.331, 1.006],
                    [0.389, 0.994],
                    [0.199, -0.006],
                ],
                0.0,
                0.3,
                1.0,
                SAGE,
            ),
            Part(
                &[[0.12, 0.0], [0.2, 0.0], [0.2, 0.06], [0.12, 0.06]],
                0.0,
                1.0,
                1.0,
                ROOF_DARK,
            ),
        ],
    ),
    (
        "scenery:ramp:dogleg",
        &[
            Part(
                &[[0.18, 0.0], [0.33, 0.0], [0.48, 0.55], [0.33, 0.55]],
                0.0,
                0.3,
                1.0,
                SAGE,
            ),
            Part(
                &[[0.33, 0.55], [0.48, 0.55], [0.48, 1.0], [0.33, 1.0]],
                0.0,
                0.3,
                1.0,
                WALL_GREY,
            ),
            Part(
                &[[0.25, 0.55], [0.33, 0.55], [0.33, 0.62], [0.25, 0.62]],
                0.0,
                0.3,
                1.0,
                SAGE,
            ),
        ],
    ),
    (
        "scenery:ramp:slant",
        &[
            Part(
                &[[0.08, 0.0], [0.25, 0.0], [0.62, 1.0], [0.45, 1.0]],
                0.0,
                0.25,
                1.0,
                SAGE,
            ),
            Part(
                &[[0.17, 0.48], [0.2, 0.48], [0.2, 0.52], [0.17, 0.52]],
                0.25,
                0.4,
                1.0,
                ROOF_DARK,
            ),
        ],
    ),
    (
        "scenery:rubble:olive",
        &[
            Part(
                &[[0.02, 0.08], [0.1, 0.08], [0.1, 0.16], [0.02, 0.16]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.08, 0.05], [0.14, 0.05], [0.14, 0.11], [0.08, 0.11]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.15, 0.1], [0.2, 0.1], [0.2, 0.15], [0.15, 0.15]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.25, 0.1], [0.29, 0.1], [0.29, 0.14], [0.25, 0.14]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.33, 0.08], [0.37, 0.08], [0.37, 0.12], [0.33, 0.12]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.17, 0.28], [0.2, 0.28], [0.2, 0.31], [0.17, 0.31]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.24, 0.28], [0.27, 0.28], [0.27, 0.31], [0.24, 0.31]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.31, 0.28], [0.34, 0.28], [0.34, 0.31], [0.31, 0.31]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.04, 0.5], [0.08, 0.5], [0.08, 0.54], [0.04, 0.54]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.04, 0.7], [0.08, 0.7], [0.08, 0.74], [0.04, 0.74]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.12, 0.78], [0.17, 0.78], [0.17, 0.83], [0.12, 0.83]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.05, 0.9], [0.09, 0.9], [0.09, 0.94], [0.05, 0.94]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.42, 0.03], [0.47, 0.08], [0.42, 0.13], [0.37, 0.08]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.5, 0.07], [0.55, 0.12], [0.5, 0.17], [0.45, 0.12]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.45, 0.2], [0.5, 0.25], [0.45, 0.3], [0.4, 0.25]],
                0.0,
                0.35,
                1.0,
                HANGAR_OLIVE,
            ),
        ],
    ),
    (
        "scenery:blocks:pair",
        &[
            Part(
                &[[0.0, 0.25], [0.12, 0.25], [0.12, 0.75], [0.0, 0.75]],
                0.0,
                1.0,
                1.0,
                MAUVE,
            ),
            Part(
                &[[0.88, 0.25], [1.0, 0.25], [1.0, 0.75], [0.88, 0.75]],
                0.0,
                1.0,
                1.0,
                MAUVE,
            ),
        ],
    ),
    (
        "scenery:pennant:orange",
        &[
            Part(
                &[[0.4, 0.4], [0.6, 0.4], [0.6, 0.6], [0.4, 0.6]],
                0.0,
                0.75,
                1.0,
                WALL_WHITE,
            ),
            Part(
                &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                0.75,
                1.0,
                0.2,
                ORANGE,
            ),
        ],
    ),
    (
        "scenery:pennant:float",
        &[Part(
            &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            0.6,
            1.0,
            0.2,
            ORANGE,
        )],
    ),
    (
        "scenery:block:brown",
        &[Part(
            &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            0.0,
            1.0,
            1.0,
            HANGAR_OLIVE,
        )],
    ),
    (
        "scenery:posts:wires",
        &[
            Part(
                &[[0.35, 0.78], [0.48, 0.78], [0.48, 1.0], [0.35, 1.0]],
                0.0,
                0.4,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.5, 0.7], [0.62, 0.7], [0.62, 1.0], [0.5, 1.0]],
                0.0,
                0.5,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[
                    [-0.004, 0.001],
                    [0.116, 0.501],
                    [0.124, 0.499],
                    [0.004, -0.001],
                ],
                0.9,
                1.0,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[
                    [0.454, 0.552],
                    [0.754, 0.002],
                    [0.746, -0.002],
                    [0.446, 0.548],
                ],
                0.9,
                1.0,
                1.0,
                ROOF_DARK,
            ),
        ],
    ),
    (
        "scenery:rocket:cone",
        &[
            Part(
                &[[0.0, 0.38], [1.0, 0.38], [1.0, 0.62], [0.0, 0.62]],
                0.0,
                0.04,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.4], [0.6, 0.4], [0.6, 0.6], [0.4, 0.6]],
                0.04,
                1.0,
                0.05,
                WALL_WHITE,
            ),
            Part(
                &[[0.43, 0.43], [0.57, 0.43], [0.57, 0.57], [0.43, 0.57]],
                0.35,
                0.75,
                0.3,
                ORANGE,
            ),
        ],
    ),
    (
        "scenery:sign:board:sage",
        &[
            Part(
                &[[0.45, 0.0], [0.55, 0.0], [0.55, 1.0], [0.45, 1.0]],
                0.45,
                1.0,
                1.0,
                GREY_GREEN,
            ),
            Part(
                &[[0.45, 0.02], [0.55, 0.02], [0.55, 0.06], [0.45, 0.06]],
                0.0,
                0.45,
                1.0,
                WALL_GREY,
            ),
            Part(
                &[[0.45, 0.94], [0.55, 0.94], [0.55, 0.98], [0.45, 0.98]],
                0.0,
                0.45,
                1.0,
                WALL_GREY,
            ),
        ],
    ),
    (
        "scenery:sign:board:green",
        &[
            Part(
                &[[0.45, 0.0], [0.55, 0.0], [0.55, 1.0], [0.45, 1.0]],
                0.45,
                1.0,
                1.0,
                LAWN,
            ),
            Part(
                &[[0.45, 0.02], [0.55, 0.02], [0.55, 0.06], [0.45, 0.06]],
                0.0,
                0.45,
                1.0,
                WALL_GREY,
            ),
            Part(
                &[[0.45, 0.94], [0.55, 0.94], [0.55, 0.98], [0.45, 0.98]],
                0.0,
                0.45,
                1.0,
                WALL_GREY,
            ),
        ],
    ),
    (
        "scenery:trailer:flat",
        &[
            Part(
                &[[0.25, 0.0], [0.75, 0.0], [0.75, 1.0], [0.25, 1.0]],
                0.3,
                0.6,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.25, 0.04], [0.75, 0.04], [0.75, 0.12], [0.25, 0.12]],
                0.0,
                0.3,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.25, 0.15], [0.75, 0.15], [0.75, 0.23], [0.25, 0.23]],
                0.0,
                0.3,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.25, 0.75], [0.75, 0.75], [0.75, 0.83], [0.25, 0.83]],
                0.0,
                0.3,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.25, 0.86], [0.75, 0.86], [0.75, 0.94], [0.25, 0.94]],
                0.0,
                0.3,
                1.0,
                ROOF_DARK,
            ),
        ],
    ),
    (
        "scenery:trailer:legs",
        &[
            Part(
                &[[0.25, 0.0], [0.75, 0.0], [0.75, 1.0], [0.25, 1.0]],
                0.55,
                0.8,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[[0.3, 0.05], [0.7, 0.05], [0.7, 0.07], [0.3, 0.07]],
                0.0,
                0.55,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.3, 0.25], [0.7, 0.25], [0.7, 0.27], [0.3, 0.27]],
                0.0,
                0.55,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.3, 0.73], [0.7, 0.73], [0.7, 0.75], [0.3, 0.75]],
                0.0,
                0.55,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.3, 0.93], [0.7, 0.93], [0.7, 0.95], [0.3, 0.95]],
                0.0,
                0.55,
                1.0,
                ROOF_DARK,
            ),
        ],
    ),
    (
        "scenery:crate:red",
        &[
            Part(
                &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                0.0,
                0.95,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                0.95,
                1.0,
                1.0,
                GREY_GREEN,
            ),
        ],
    ),
    (
        "scenery:post:crossbar",
        &[
            Part(
                &[[0.45, 0.4], [0.55, 0.4], [0.55, 0.6], [0.45, 0.6]],
                0.0,
                0.9,
                1.0,
                WALL_TAN,
            ),
            Part(
                &[[0.0, 0.45], [1.0, 0.45], [1.0, 0.55], [0.0, 0.55]],
                0.9,
                0.95,
                1.0,
                WALL_TAN,
            ),
            Part(
                &[[0.0, 0.35], [0.06, 0.35], [0.06, 0.65], [0.0, 0.65]],
                0.85,
                1.0,
                1.0,
                WALL_TAN,
            ),
            Part(
                &[[0.94, 0.35], [1.0, 0.35], [1.0, 0.65], [0.94, 0.65]],
                0.85,
                1.0,
                1.0,
                WALL_TAN,
            ),
        ],
    ),
    (
        "scenery:lamp:street",
        &[
            Part(
                &[[0.4, 0.86], [0.6, 0.86], [0.6, 1.0], [0.4, 1.0]],
                0.0,
                1.0,
                1.0,
                WALL_WHITE,
            ),
            Part(
                &[[0.45, 0.05], [0.55, 0.05], [0.55, 0.86], [0.45, 0.86]],
                0.95,
                1.0,
                1.0,
                WALL_WHITE,
            ),
            Part(
                &[[0.38, 0.0], [0.62, 0.0], [0.62, 0.12], [0.38, 0.12]],
                0.88,
                0.97,
                1.0,
                WALL_WHITE,
            ),
        ],
    ),
    (
        "scenery:posts:wire",
        &[
            Part(
                &[[0.0, 0.45], [1.0, 0.45], [1.0, 0.55], [0.0, 0.55]],
                0.97,
                1.0,
                1.0,
                ROOF_DARK,
            ),
            Part(
                &[[0.2, 0.0], [0.21, 0.0], [0.21, 1.0], [0.2, 1.0]],
                0.0,
                0.05,
                1.0,
                ORANGE,
            ),
            Part(
                &[[0.4, 0.0], [0.41, 0.0], [0.41, 1.0], [0.4, 1.0]],
                0.0,
                0.05,
                1.0,
                ORANGE,
            ),
        ],
    ),
    (
        "scenery:posts:pair",
        &[
            Part(
                &[[0.45, 0.38], [0.55, 0.38], [0.55, 0.46], [0.45, 0.46]],
                0.0,
                1.0,
                1.0,
                WALL_GREY,
            ),
            Part(
                &[[0.45, 0.0], [0.55, 0.0], [0.55, 0.06], [0.45, 0.06]],
                0.0,
                1.0,
                1.0,
                WALL_GREY,
            ),
            Part(
                &[[0.48, 0.0], [0.52, 0.0], [0.52, 1.0], [0.48, 1.0]],
                0.5,
                0.53,
                1.0,
                ROOF_DARK,
            ),
        ],
    ),
    (
        "scenery:tank:round",
        &[Part(
            &[
                [0.962, 0.691],
                [0.691, 0.962],
                [0.309, 0.962],
                [0.038, 0.691],
                [0.038, 0.309],
                [0.309, 0.038],
                [0.691, 0.038],
                [0.962, 0.309],
            ],
            0.0,
            1.0,
            1.0,
            MAUVE,
        )],
    ),
    (
        "scenery:wire:diag",
        &[Part(
            &[
                [0.004, 1.004],
                [1.004, 0.004],
                [0.996, -0.004],
                [-0.004, 0.996],
            ],
            0.0,
            1.0,
            1.0,
            HANGAR_OLIVE,
        )],
    ),
    (
        "scenery:sign:frame",
        &[
            Part(
                &[[0.0, 0.0], [1.0, 0.0], [1.0, 0.01], [0.0, 0.01]],
                0.0,
                0.05,
                1.0,
                WALL_TAN,
            ),
            Part(
                &[[0.0, 0.99], [1.0, 0.99], [1.0, 1.0], [0.0, 1.0]],
                0.0,
                0.05,
                1.0,
                WALL_TAN,
            ),
            Part(
                &[[0.0, 0.0], [0.01, 0.0], [0.01, 1.0], [0.0, 1.0]],
                0.0,
                0.05,
                1.0,
                WALL_TAN,
            ),
            Part(
                &[[0.99, 0.0], [1.0, 0.0], [1.0, 1.0], [0.99, 1.0]],
                0.0,
                0.05,
                1.0,
                WALL_TAN,
            ),
            Part(
                &[[0.4, 0.5], [0.7, 0.5], [0.7, 1.0], [0.4, 1.0]],
                0.0,
                0.03,
                1.0,
                STEEL_RED,
            ),
            Part(
                &[[0.4, 0.5], [0.7, 0.5], [0.7, 1.0], [0.4, 1.0]],
                0.03,
                0.3,
                1.0,
                WALL_WHITE,
            ),
            Part(
                &[[0.4, 0.5], [0.7, 0.5], [0.7, 1.0], [0.4, 1.0]],
                0.3,
                0.31,
                1.0,
                STEEL_RED,
            ),
        ],
    ),
];

/// The mesh for the one-off `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    table_mesh(TABLE, name)
}

/// The mesh of the entry of `table` that `name` (less its `:z` and `:t` suffixes) names.
pub(super) fn table_mesh(table: &[(&str, &[Part])], name: &str) -> Option<OpenModelMesh> {
    let (base, long_z, half) = suffixes(name);
    let (_, parts) = table.iter().find(|(n, _)| *n == base)?;
    let mut mesh = OpenModelMesh::default();
    for &Part(points, low, high, top, paint) in *parts {
        #[expect(clippy::cast_precision_loss, reason = "a polygon has a few corners")]
        let n = points.len() as f32;
        let cu = points.iter().map(|p| p[0]).sum::<f32>() / n;
        let cv = points.iter().map(|p| p[1]).sum::<f32>() / n;
        prism(
            &mut mesh,
            points,
            |[u, v], end| {
                if end {
                    [cu + (u - cu) * top, high, cv + (v - cv) * top]
                } else {
                    [u, low, v]
                }
            },
            paint,
        );
    }
    fill_plan(&mut mesh);
    orient(&mut mesh, long_z, half);
    Some(mesh)
}

/// Stretches `mesh` in `x` and `z` to span exactly `0..1`, keeping its heights, so the
/// fitting's long-axis test sees a tie and a flat piece stays flat.
pub(super) fn fill_plan(mesh: &mut OpenModelMesh) {
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for &[x, _, z] in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
        lo = [lo[0].min(x), lo[1].min(z)];
        hi = [hi[0].max(x), hi[1].max(z)];
    }
    let f = |v: f32, l: f32, h: f32| ((v - l) / (h - l).max(f32::EPSILON)).clamp(0.0, 1.0);
    for (corners, _) in &mut mesh.triangles {
        for c in corners.iter_mut() {
            *c = [f(c[0], lo[0], hi[0]), c[1], f(c[2], lo[1], hi[1])];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::mesh;

    /// The `(min, max)` corners of `name`'s mesh.
    fn bounds(name: &str) -> ([f32; 3], [f32; 3]) {
        let mesh = mesh(name).expect("a table name has a mesh");
        assert!(!mesh.triangles.is_empty(), "{name} is empty");
        mesh.triangles.iter().flat_map(|(t, _)| t.iter()).fold(
            ([f32::MAX; 3], [f32::MIN; 3]),
            |(lo, hi), c| {
                (
                    [lo[0].min(c[0]), lo[1].min(c[1]), lo[2].min(c[2])],
                    [hi[0].max(c[0]), hi[1].max(c[1]), hi[2].max(c[2])],
                )
            },
        )
    }

    #[test]
    fn every_one_off_fills_its_plan_and_keeps_its_heights() {
        for (name, parts) in super::TABLE {
            let (lo, hi) = bounds(name);
            for (axis, (l, h)) in [(0, (lo[0], hi[0])), (2, (lo[2], hi[2]))] {
                assert!(
                    l.abs() < 1e-5 && (h - 1.0).abs() < 1e-5,
                    "{name} axis {axis}"
                );
            }
            let top = parts.iter().map(|p| p.2).fold(0.0f32, f32::max);
            assert!((hi[1] - top).abs() < 1e-5, "{name} keeps its height");
        }
    }

    #[test]
    fn the_turn_suffixes_move_an_uneven_piece() {
        let plain = mesh("scenery:ramp:slant").expect("known");
        for name in ["scenery:ramp:slant:z", "scenery:ramp:slant:t"] {
            let turned = mesh(name).expect("known");
            assert_ne!(plain.triangles, turned.triangles, "{name}");
        }
    }

    #[test]
    fn every_one_off_is_a_listed_generator() {
        for (name, _) in super::TABLE {
            assert!(super::super::GENERATORS.contains(name), "{name}");
        }
    }
}
