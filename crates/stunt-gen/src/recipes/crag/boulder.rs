//! Boulder crags: the sample three-stone boulder and the wide `slab` layout boulder.

use super::stone;
use crate::parts::rock::{Profile, Rock};
use crate::prelude::*;

/// The sample boulder's main stone, chosen by eye: 7 corners over most of the box, the full
/// height.
pub(super) const BOULDER_MAIN: Rock<'_> = Rock {
    outline: &[
        [0.25, 0.12],
        [0.75, 0.32],
        [0.85, 0.70],
        [0.58, 0.97],
        [0.30, 1.00],
        [0.08, 0.75],
        [0.00, 0.35],
    ],
    peak: [0.42, 0.62],
    height: 1.0,
    foot: 0.0,
    crown: 0.0,
    profile: Profile::Domed,
};

/// The sample boulder's smaller stone leaning into the main one, chosen by eye: 5 corners at
/// the `p = 1` side, just over half height.
pub(super) const BOULDER_LEAN: Rock<'_> = Rock {
    outline: &[
        [0.70, 0.25],
        [1.00, 0.38],
        [0.96, 0.62],
        [0.78, 0.70],
        [0.62, 0.48],
    ],
    peak: [0.80, 0.48],
    height: 0.55,
    foot: 0.0,
    crown: 0.0,
    profile: Profile::Domed,
};

/// The sample boulder's low flat stone in front, chosen by eye: 5 corners at the `q = 0`
/// side, under a third of the height.
pub(super) const BOULDER_LOW: Rock<'_> = Rock {
    outline: &[
        [0.38, 0.00],
        [0.66, 0.04],
        [0.72, 0.18],
        [0.58, 0.30],
        [0.34, 0.24],
    ],
    peak: [0.51, 0.15],
    height: 0.3,
    foot: 0.0,
    crown: 0.0,
    profile: Profile::Domed,
};

/// The `slab` layout's wide stone, chosen by eye: 7 corners over most of the box at full
/// height, its jittered rings breaking the top.
pub(super) const SLAB_MAIN: Rock<'_> = Rock {
    outline: &[
        [0.0, 0.149],
        [0.261, 1.0],
        [0.609, 0.915],
        [0.891, 0.543],
        [0.804, 0.085],
        [0.424, 0.0],
        [0.098, 0.021],
    ],
    peak: [0.457, 0.489],
    height: 1.0,
    foot: 0.0,
    crown: 0.0,
    profile: Profile::Domed,
};

/// The `slab` layout's small stone beside the wide one, chosen by eye: 5 corners at the
/// `p = 1` side, just over half height.
pub(super) const SLAB_SMALL: Rock<'_> = Rock {
    outline: &[
        [0.674, 0.043],
        [0.935, 0.064],
        [1.0, 0.255],
        [0.859, 0.362],
        [0.696, 0.223],
    ],
    peak: [0.848, 0.191],
    height: 0.545,
    foot: 0.0,
    crown: 0.0,
    profile: Profile::Domed,
};

/// The sample boulder: a main stone with a smaller stone leaning into it and a low flat
/// stone in front.
///
/// Outlines, peaks and heights are picked by eye; together their feet reach every side of
/// the box (`p = 0` and `p = 1` by the main and leaning stones, `q = 0` by the low stone
/// and `q = 1` by the main stone).
pub(super) fn sample(site: &Site, bounds: Box3, base: Colour, budget: &mut Budget, m: &mut Model) {
    stone(site, bounds, &BOULDER_MAIN, "boulder-main", base, budget, m);
    stone(site, bounds, &BOULDER_LEAN, "boulder-lean", base, budget, m);
    stone(site, bounds, &BOULDER_LOW, "boulder-low", base, budget, m);
}

/// The `slab` layout boulder: one wide low stone over most of the box with a broken top,
/// and one small stone beside it at the `p = 1` side, both standing on the floor inside the
/// box.
pub(super) fn slab_boulder(
    site: &Site,
    bounds: Box3,
    base: Colour,
    budget: &mut Budget,
    m: &mut Model,
) {
    stone(
        site,
        bounds,
        &SLAB_MAIN,
        "boulder-slab-main",
        base,
        budget,
        m,
    );
    stone(
        site,
        bounds,
        &SLAB_SMALL,
        "boulder-slab-small",
        base,
        budget,
        m,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipes::crag::Crag;
    use crate::testing::{CheckOpts, check_recipe, recipe_case};

    #[test]
    fn boulder_fills_its_box_within_its_budget() {
        let cases = [recipe_case(
            "boulder",
            r#"{ kind = "boulder", stone = "grey" }"#,
        )];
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
    fn slab_boulder_fills_its_box_within_its_budget() {
        let cases = [
            recipe_case(
                "slab-0x3f0a",
                r#"{ kind = "boulder", layout = "slab", stone = "grey" }"#,
            ),
            recipe_case(
                "slab-0x3f0b",
                r#"{ kind = "boulder", layout = "slab", stone = "grey" }"#,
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
}
