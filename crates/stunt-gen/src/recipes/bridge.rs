//! Bridge structures (#2331): a road truss deck, a pair of pillar footings and a rope footbridge.
//!
//! Each kind builds in the final box orientation: the truss deck runs along `z` with two Warren
//! truss panels either side of the slab, the pillar pair stands two separate posts on footings at
//! the `z` ends, and the rope footbridge hangs separate boards on a sagging curve between four
//! corner posts with two hand ropes. Kind is the only row parameter.

use serde::Deserialize;

use crate::parts::cable::{cable, sag_curve};
use crate::parts::planks::BOARD_TRIS;
use crate::parts::post::{post, post_row};
use crate::parts::truss::{Pattern, truss};
use crate::prelude::*;

/// The bridge recipe.
#[derive(Clone, Copy, Debug)]
pub struct Bridge;

/// Which bridge structure a row names.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A road deck along `z` between two Warren lattice truss side panels.
    TrussDeck,
    /// A light-grey pair of end posts, each standing on a wider footing block.
    PillarPair,
    /// A brown plank footbridge sagging between four corner posts with two hand ropes.
    RopeFootbridge,
}

/// What a bridge row says.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Params {
    /// Which bridge structure it is.
    pub kind: Kind,
}

/// The truss deck's grey road slab.
const DECK: Colour = Colour::rgb(126, 108, 108);
/// The truss deck's light centre lane strip.
const LANE: Colour = Colour::rgb(200, 200, 190);
/// The truss deck's ochre lattice trusses.
const LATTICE: Colour = Colour::rgb(190, 150, 60);
/// The pillar pair's light-grey posts and footings.
const PILLAR: Colour = Colour::rgb(170, 148, 146);
/// The rope footbridge's brown deck boards.
const BOARD: Colour = Colour::rgb(150, 110, 60);
/// The rope footbridge's darker posts and hand ropes.
const ROPE: Colour = Colour::rgb(110, 80, 45);

/// Truss deck slab extents, as shares of width, height and length.
const DECK_X0: f32 = 0.06;
const DECK_X1: f32 = 0.94;
const DECK_TOP: f32 = 0.30;
/// Truss deck lane strip extents, as shares of width, height and length.
const LANE_X0: f32 = 0.46;
const LANE_X1: f32 = 0.54;
const LANE_TOP: f32 = 0.34;
const LANE_Z0: f32 = 0.02;
const LANE_Z1: f32 = 0.98;
/// Truss panel `x` centres, as shares of width, and member half-thickness as a share of width.
const PANEL_X0: f32 = 0.06;
const PANEL_X1: f32 = 0.94;
const PANEL_HALF: f32 = 0.012;
/// Truss lower and upper chord heights, as shares of height.
const PANEL_LOWER: f32 = 0.30;
const PANEL_UPPER: f32 = 1.0;
/// Truss bays attempted before reducing for the budget, down to the chords-and-ends floor.
const PANEL_BAYS: usize = 4;

/// Pillar post `z` centres, as shares of length.
const PILLAR_Z0: f32 = 0.10;
const PILLAR_Z1: f32 = 0.90;
/// Pillar post base and height, as shares of height.
const PILLAR_BASE: f32 = 0.08;
const PILLAR_HEIGHT: f32 = 0.92;
/// Pillar post half-width, as a share of width.
const PILLAR_HALF: f32 = 0.40;
/// Pillar footing extents, as shares of width, height and length.
const FOOT_HALF_W: f32 = 0.50;
const FOOT_TOP: f32 = 0.08;
const FOOT_HALF_D: f32 = 0.10;

/// Rope footbridge post `x` centres, as shares of width, and post half-width, as a share of width.
const ROPE_POST_X0: f32 = 0.10;
const ROPE_POST_X1: f32 = 0.90;
const ROPE_POST_HALF: f32 = 0.06;
/// Rope footbridge deck station span, as shares of length.
const ROPE_DECK_Z0: f32 = 0.05;
const ROPE_DECK_Z1: f32 = 0.95;
/// Rope footbridge deck level and sag, as shares of height.
const ROPE_DECK_LEVEL: f32 = 0.35;
const ROPE_DECK_SAG: f32 = 0.25;
/// Rope footbridge deck board count, and the fewest stations kept when the budget is short.
const ROPE_STATIONS: usize = 10;
const ROPE_MIN_STATIONS: usize = 3;
/// Rope footbridge board extents, as shares of width, height and station spacing.
const ROPE_BOARD_WIDTH: f32 = 0.80;
const ROPE_BOARD_THICK: f32 = 0.06;
const ROPE_BOARD_LENGTH: f32 = 0.60;
/// Rope hand rope sag and half-thickness, as shares of height and width.
const ROPE_CABLE_SAG: f32 = 0.20;
const ROPE_CABLE_HALF: f32 = 0.02;

impl Recipe for Bridge {
    const NAME: &'static str = "bridge";
    /// The smallest budget `check_recipe` accepts for all three kinds.
    const FLOOR: u32 = 12;
    const FIT: FitMode = FitMode::Stretch;
    type Params = Params;

    fn build(p: &Params, site: &Site, m: &mut Model) {
        let Ok(bounds) = site.box3() else {
            return;
        };
        let mut budget = site.budget();
        match p.kind {
            Kind::TrussDeck => truss_deck(bounds, &mut budget, m),
            Kind::PillarPair => pillar_pair(bounds, &mut budget, m),
            Kind::RopeFootbridge => rope_footbridge(bounds, site.detail(), &mut budget, m),
        }
    }
}

/// Adds a closed flat-shaded box from `lo` to `hi` when `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) -> bool {
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return false;
    };
    let mut child = Model::new();
    child.add(Solid::box_(bounds), colour, Look::Flat);
    m.try_add(budget, child)
}

/// A box inside `bounds` between normalized fractions `x`, `y` and `z`.
fn sub_box(bounds: Box3, x: [f32; 2], y: [f32; 2], z: [f32; 2]) -> ([f32; 3], [f32; 3]) {
    let lo = bounds.point_at([x[0], y[0], z[0]]);
    let hi = bounds.point_at([x[1], y[1], z[1]]);
    (lo, hi)
}

/// Builds the truss deck: slab, the two side truss panels, then the optional lane strip.
fn truss_deck(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let (lo, hi) = sub_box(bounds, [DECK_X0, DECK_X1], [0.0, DECK_TOP], [0.0, 1.0]);
    add_box(m, budget, lo, hi, DECK);

    let [width, height, _] = bounds.size();
    let min = bounds.min();
    let max = bounds.max();
    let left_x = min[0] + width * PANEL_X0;
    let right_x = min[0] + width * PANEL_X1;
    let lower_y = min[1] + height * PANEL_LOWER;
    let upper_y = min[1] + height * PANEL_UPPER;
    let half = width * PANEL_HALF;
    let build_panel = |x: f32, bays: usize| {
        truss(
            [[x, lower_y, min[2]], [x, lower_y, max[2]]],
            [[x, upper_y, min[2]], [x, upper_y, max[2]]],
            bays,
            Pattern::Warren,
            half,
            LATTICE,
        )
    };
    let mut chosen = None;
    for bays in (0..=PANEL_BAYS).rev() {
        let left = build_panel(left_x, bays);
        let right = build_panel(right_x, bays);
        if left.tris() + right.tris() <= budget.left() {
            chosen = Some((left, right));
            break;
        }
    }
    if let Some((left, right)) = chosen {
        m.try_add(budget, left);
        m.try_add(budget, right);
    } else {
        m.try_add(budget, build_panel(left_x, 0));
        m.try_add(budget, build_panel(right_x, 0));
    }

    let (lo, hi) = sub_box(
        bounds,
        [LANE_X0, LANE_X1],
        [DECK_TOP, LANE_TOP],
        [LANE_Z0, LANE_Z1],
    );
    add_box(m, budget, lo, hi, LANE);
}

/// Builds the pillar pair: two posts on the `z` ends, then a footing under each.
fn pillar_pair(bounds: Box3, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min = bounds.min();
    let centre = bounds.center();
    let base_y = min[1] + height * PILLAR_BASE;
    let post_height = height * PILLAR_HEIGHT;
    let z_at = |share: f32| min[2] + length * share;
    let posts = post_row(
        [centre[0], base_y, z_at(PILLAR_Z0)],
        [centre[0], base_y, z_at(PILLAR_Z1)],
        2,
        post_height,
        width * PILLAR_HALF,
        PILLAR,
    );
    m.try_add(budget, posts);
    for share in [PILLAR_Z0, PILLAR_Z1] {
        let z = z_at(share);
        add_box(
            m,
            budget,
            [
                centre[0] - width * FOOT_HALF_W,
                min[1],
                z - length * FOOT_HALF_D,
            ],
            [
                centre[0] + width * FOOT_HALF_W,
                min[1] + height * FOOT_TOP,
                z + length * FOOT_HALF_D,
            ],
            PILLAR,
        );
    }
}

/// Builds the rope footbridge: corner posts, sagging deck boards, then the hand ropes.
fn rope_footbridge(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let min = bounds.min();
    let max = bounds.max();
    let centre = bounds.center();
    let post_half = width * ROPE_POST_HALF;
    let post_x = [min[0] + width * ROPE_POST_X0, min[0] + width * ROPE_POST_X1];
    let post_z = [min[2] + post_half, max[2] - post_half];
    for x in post_x {
        for z in post_z {
            let child = post([x, min[1], z], height, post_half, ROPE);
            m.try_add(budget, child);
        }
    }

    let deck_y = min[1] + height * ROPE_DECK_LEVEL;
    let a = [centre[0], deck_y, min[2] + length * ROPE_DECK_Z0];
    let b = [centre[0], deck_y, min[2] + length * ROPE_DECK_Z1];
    let affordable = usize::try_from(budget.left() / BOARD_TRIS).unwrap_or(usize::MAX);
    let count = ROPE_STATIONS.min(affordable.max(ROPE_MIN_STATIONS));
    let stations = sag_curve(a, b, height * ROPE_DECK_SAG, count - 1);
    let spacing = (b[2] - a[2]) / (count - 1) as f32;
    let board_len = ROPE_BOARD_LENGTH * spacing;
    let board_half_w = width * ROPE_BOARD_WIDTH * 0.5;
    let board_half_h = height * ROPE_BOARD_THICK * 0.5;
    for p in stations {
        let lo = [
            p[0] - board_half_w,
            p[1] - board_half_h,
            p[2] - board_len * 0.5,
        ];
        let hi = [
            p[0] + board_half_w,
            p[1] + board_half_h,
            p[2] + board_len * 0.5,
        ];
        if !add_box(m, budget, lo, hi, BOARD) {
            break;
        }
    }

    let sag = height * ROPE_CABLE_SAG;
    let cable_half = width * ROPE_CABLE_HALF;
    for x in post_x {
        let child = cable(
            [x, max[1], post_z[0]],
            [x, max[1], post_z[1]],
            sag,
            cable_half,
            detail,
            ROPE,
        );
        m.try_add(budget, child);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CheckOpts, RecipeCase, check_recipe};
    use std::collections::BTreeMap;

    const TRUSS_DECK_ROW: &str = r#"{ kind = "truss_deck" }"#;
    const PILLAR_PAIR_ROW: &str = r#"{ kind = "pillar_pair" }"#;
    const ROPE_FOOTBRIDGE_ROW: &str = r#"{ kind = "rope_footbridge" }"#;

    fn row(text: &str) -> toml::Value {
        let doc: toml::Value = toml::from_str(&format!("p = {text}")).expect("TOML row");
        doc.get("p").cloned().expect("row value")
    }

    fn case(label: &'static str, text: &'static str) -> RecipeCase<'static, Params> {
        let params: Params = row(text).try_into().expect("params");
        RecipeCase {
            label,
            params,
            toml: text,
            flat: false,
        }
    }

    fn site(size: [f32; 3], budget: u32) -> Site {
        Site {
            size,
            seed: 0,
            budget,
        }
    }

    /// One connected triangle component of a finished mesh.
    struct Component {
        lo: [f32; 3],
        hi: [f32; 3],
    }

    impl Component {
        fn size(&self) -> [f32; 3] {
            [0, 1, 2].map(|a| self.hi[a] - self.lo[a])
        }

        fn centre(&self) -> [f32; 3] {
            [0, 1, 2].map(|a| f32::midpoint(self.lo[a], self.hi[a]))
        }
    }

    fn components(mesh: &stunt_core::world::OpenModelMesh) -> Vec<Component> {
        fn find(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        let n = mesh.triangles.len();
        let mut parent: Vec<usize> = (0..n).collect();
        let mut owners: BTreeMap<[u32; 3], usize> = BTreeMap::new();
        for (i, (corners, _)) in mesh.triangles.iter().enumerate() {
            for p in corners {
                let key = p.map(|v| if v.abs() > 0.0 { v.to_bits() } else { 0 });
                if let Some(&other) = owners.get(&key) {
                    let a = find(&mut parent, i);
                    let b = find(&mut parent, other);
                    if a != b {
                        parent[b] = a;
                    }
                } else {
                    owners.insert(key, i);
                }
            }
        }
        let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for i in 0..n {
            let root = find(&mut parent, i);
            groups.entry(root).or_default().push(i);
        }
        groups
            .into_values()
            .map(|triangles| {
                let mut lo = [f32::INFINITY; 3];
                let mut hi = [f32::NEG_INFINITY; 3];
                for &i in &triangles {
                    if let Some((corners, _)) = mesh.triangles.get(i) {
                        for p in corners {
                            for (axis, value) in p.iter().enumerate() {
                                lo[axis] = lo[axis].min(*value);
                                hi[axis] = hi[axis].max(*value);
                            }
                        }
                    }
                }
                Component { lo, hi }
            })
            .collect()
    }

    #[test]
    fn rows_fill_their_boxes_with_closed_outward_solids() {
        let cases = [
            case("truss-deck", TRUSS_DECK_ROW),
            case("pillar-pair", PILLAR_PAIR_ROW),
            case("rope-footbridge", ROPE_FOOTBRIDGE_ROW),
        ];
        check_recipe::<Bridge>(
            &cases,
            &[(12, 40), (20, 2), (68, 0)],
            CheckOpts {
                fit: Bridge::FIT,
                closed_solids: true,
                allow_empty: false,
            },
        );
    }

    #[test]
    fn kind_is_the_only_required_parameter() {
        for text in [TRUSS_DECK_ROW, PILLAR_PAIR_ROW, ROPE_FOOTBRIDGE_ROW] {
            check_row(Bridge::NAME, row(text)).unwrap_or_else(|err| panic!("{text}: {err}"));
        }
        for bad in [
            "{}",
            r#"{ kind = "arch" }"#,
            r#"{ kind = "truss_deck", bays = 4 }"#,
        ] {
            let err = check_row(Bridge::NAME, row(bad)).expect_err(bad);
            assert!(err.to_string().contains(Bridge::NAME), "{bad}: {err}");
        }
    }

    #[test]
    fn rope_footbridge_has_separate_short_boards_with_distinct_centres() {
        let size = [0.5, 0.6, 3.0];
        let mesh = build_row(Bridge::NAME, row(ROPE_FOOTBRIDGE_ROW), &site(size, 2000))
            .expect("rope footbridge builds");
        let boards: Vec<Component> = components(&mesh)
            .into_iter()
            .filter(|c| c.size()[0] > size[0] * 0.5)
            .collect();
        let mut zs: Vec<f32> = boards.iter().map(|c| c.centre()[2]).collect();
        zs.sort_by(f32::total_cmp);
        assert!(boards.len() >= 6, "boards: {}", boards.len());
        for board in &boards {
            assert!(
                board.size()[2] <= size[2] * 0.2,
                "board z length {} over 0.2 of {}",
                board.size()[2],
                size[2]
            );
        }
        zs.dedup_by(|a, b| (*a - *b).abs() < size[2] * 1e-3);
        assert!(zs.len() >= 6, "distinct board z centres: {}", zs.len());
        assert!(
            !boards.iter().any(|b| b.size()[2] > size[2] * 0.2),
            "no full-width slab spans the deck"
        );
    }

    #[test]
    fn pillar_pair_has_two_disjoint_posts_at_the_z_ends() {
        let size = [1.0, 8.0, 18.0];
        let mesh = build_row(Bridge::NAME, row(PILLAR_PAIR_ROW), &site(size, 2000))
            .expect("pillar pair builds");
        let posts: Vec<Component> = components(&mesh)
            .into_iter()
            .filter(|c| c.size()[1] > size[1] * 0.5)
            .collect();
        assert_eq!(posts.len(), 2, "two posts");
        let mut zs: Vec<f32> = posts
            .iter()
            .map(|c| (c.centre()[2] + size[2] / 2.0) / size[2])
            .collect();
        zs.sort_by(f32::total_cmp);
        for (got, want) in zs.iter().zip([PILLAR_Z0, PILLAR_Z1]) {
            assert!((got - want).abs() < 1e-3, "post z share {got} != {want}");
        }
        let mut ranges: Vec<(f32, f32)> = posts
            .iter()
            .map(|c| {
                (
                    (c.lo[2] + size[2] / 2.0) / size[2],
                    (c.hi[2] + size[2] / 2.0) / size[2],
                )
            })
            .collect();
        ranges.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(
            ranges[0].1 < ranges[1].0,
            "posts disjoint: {}..{} and {}..{}",
            ranges[0].0,
            ranges[0].1,
            ranges[1].0,
            ranges[1].1
        );
    }

    #[test]
    fn truss_deck_stays_within_budget_with_lattice_along_z() {
        let size = [8.0, 1.0, 8.0];
        let mesh = build_row(Bridge::NAME, row(TRUSS_DECK_ROW), &site(size, 200))
            .expect("truss deck builds");
        assert!(
            mesh.triangles.len() <= 200,
            "within budget: {}",
            mesh.triangles.len()
        );
        let ochre = LATTICE.0;
        let mut points = Vec::new();
        for (i, (corners, _)) in mesh.triangles.iter().enumerate() {
            if mesh.corner_colours.get(i) == Some(&[ochre; 3]) {
                points.extend_from_slice(corners);
            }
        }
        assert!(!points.is_empty(), "ochre lattice present");
        let z_lo = points.iter().map(|p| p[2]).fold(f32::INFINITY, f32::min);
        let z_hi = points
            .iter()
            .map(|p| p[2])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            z_lo <= -size[2] / 2.0 + 1e-3 && z_hi >= size[2] / 2.0 - 1e-3,
            "lattice spans z: {z_lo}..{z_hi}"
        );
        let x_limit = size[0] * 0.4;
        assert!(
            points.iter().all(|p| p[0].abs() >= x_limit),
            "lattice stays near the two sides"
        );
        let x_lo = points.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
        let x_hi = points
            .iter()
            .map(|p| p[0])
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            x_lo <= -x_limit && x_hi >= x_limit,
            "both side panels present: {x_lo}..{x_hi}"
        );
    }
}
