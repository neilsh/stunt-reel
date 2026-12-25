use super::geom::{glass, light, paint_white};
use super::*;
use crate::testing::{CheckOpts, check_rows, corners_in, recipe_case, row_mesh};

const ROWS: [(&str, &str, [f32; 3], u32, u32); 28] = [
    ("0x032F", "bow", [10.0, 5.0, 8.0], 14, 0),
    ("0x0330", "stern", [12.0, 5.0, 16.0], 18, 0),
    ("0x0331", "deck", [12.0, 5.0, 16.0], 18, 0),
    ("0x0332", "island_tower_guns", [14.0, 16.25, 16.0], 111, 0),
    ("0x0333", "island_funnel_guns", [14.0, 11.25, 16.0], 89, 0),
    ("0x0334", "deck_taper", [13.5, 6.25, 16.0], 18, 0),
    ("0x0335", "bow_thin", [12.0, 5.0, 32.0], 19, 0),
    ("0x0336", "island_long", [14.0, 16.25, 32.0], 108, 0),
    ("0x0337", "stern_thin", [12.0, 5.0, 32.0], 20, 0),
    ("0x0338", "whole", [14.0, 11.25, 96.0], 61, 0),
    ("0x0339", "whole", [13.42, 10.92, 96.0], 16, 0),
    ("0x033A", "bow", [10.0, 5.0, 8.0], 28, 1),
    ("0x033B", "deck_flare", [12.0, 5.0, 8.0], 10, 0),
    ("0x033D", "deck_flare", [12.0, 5.0, 8.0], 32, 1),
    ("0x033E", "island_guns", [14.0, 7.19, 8.0], 49, 0),
    ("0x033F", "island_guns_rails", [14.0, 7.19, 8.0], 117, 1),
    ("0x0340", "island_bridge", [14.0, 16.25, 8.0], 111, 0),
    ("0x0341", "island_bridge", [14.0, 16.25, 8.0], 183, 1),
    ("0x0342", "island_funnel", [14.0, 11.25, 8.0], 86, 0),
    ("0x0343", "island_funnel", [14.0, 11.25, 8.0], 142, 1),
    ("0x0344", "island_guns", [14.0, 7.19, 8.0], 49, 0),
    ("0x0345", "island_guns_rails", [14.0, 7.19, 8.0], 117, 1),
    ("0x0346", "deck_posts", [13.5, 6.25, 8.0], 14, 0),
    ("0x0347", "deck_nets", [13.5, 6.25, 8.0], 36, 1),
    ("0x0348", "deck_end", [10.0, 5.0, 8.0], 14, 0),
    ("0x0349", "deck_end", [10.0, 5.0, 8.0], 30, 1),
    ("0x034A", "deck_hangar", [12.0, 5.0, 8.0], 30, 0),
    ("0x034B", "deck_hangar", [12.5, 5.16, 8.0], 106, 4),
];

fn row(kind: &str) -> String {
    format!(r#"{{ kind = "{kind}", deck = "brown" }}"#)
}

fn row_for(id: &str, kind: &str) -> String {
    if matches!(id, "0x0344" | "0x0345") {
        format!(r#"{{ kind = "{kind}", deck = "brown", mirror_z = true }}"#)
    } else {
        row(kind)
    }
}

#[test]
fn every_kind_fills_its_box_within_budget() {
    let case = |label: &'static str, kind: &'static str| {
        let text: &'static str = Box::leak(row(kind).into_boxed_str());
        recipe_case(label, text)
    };
    let cases = [
        case("bow", "bow"),
        case("stern", "stern"),
        case("deck", "deck"),
        case("deck_taper", "deck_taper"),
        case("bow_thin", "bow_thin"),
        case("stern_thin", "stern_thin"),
        case("deck_flare", "deck_flare"),
        case("deck_posts", "deck_posts"),
        case("deck_nets", "deck_nets"),
        case("deck_end", "deck_end"),
        case("deck_hangar", "deck_hangar"),
        case("island_funnel_guns", "island_funnel_guns"),
        case("island_guns", "island_guns"),
        case("island_guns_rails", "island_guns_rails"),
        case("island_bridge", "island_bridge"),
        case("island_funnel", "island_funnel"),
        case("whole", "whole"),
    ];
    crate::testing::check_recipe::<CarrierSection>(
        &cases,
        &[(14, 0), (49, 0), (111, 0)],
        CheckOpts {
            fit: CarrierSection::FIT,
            closed_solids: false,
            allow_empty: false,
        },
    );
}

/// Kinds too long for the made-up boxes of `check_recipe` are checked at their rows' own.
#[test]
fn the_long_islands_fill_their_rows_boxes() {
    let case = |label: &'static str| {
        let text: &'static str = Box::leak(row(label).into_boxed_str());
        recipe_case(label, text)
    };
    check_rows::<CarrierSection>(
        &[
            (
                case("island_tower_guns"),
                &[([14.0, 16.25, 16.0], (111, 0))],
            ),
            (case("island_long"), &[([14.0, 16.25, 32.0], (108, 0))]),
        ],
        CheckOpts {
            fit: CarrierSection::FIT,
            closed_solids: false,
            allow_empty: false,
        },
    );
}

#[test]
fn every_rows_deck_is_at_five_metres_after_the_fit() {
    for (id, kind, size, tris, near) in ROWS {
        let mesh = row_mesh::<CarrierSection>(&row_for(id, kind), size, 0, budget(tris, near));
        let hi = corners_in(&mesh, Paint::Brown.colour())
            .iter()
            .map(|p| p[1])
            .fold(0.0f32, f32::max);
        assert!((hi - 4.98).abs() < 0.001, "{id} {kind}: deck slab top {hi}");
        let marks = corners_in(&mesh, paint_white());
        assert!(
            marks.iter().any(|p| (p[1] - 4.98).abs() < 0.001),
            "{id} {kind}: marking top"
        );
    }
}

#[test]
fn every_row_reaches_both_z_ends_in_deck_and_hull() {
    let hull_colour = swatch::NAVY_GREY.darker(0.25);
    for (id, kind, size, tris, near) in ROWS {
        let mesh = row_mesh::<CarrierSection>(&row_for(id, kind), size, 0, budget(tris, near));
        for (what, colour) in [("deck", Paint::Brown.colour()), ("hull", hull_colour)] {
            let pts = corners_in(&mesh, colour);
            assert!(!pts.is_empty(), "{id} {kind}: no {what} corners");
            let lo = pts.iter().map(|p| p[2]).fold(f32::MAX, f32::min);
            let hi = pts.iter().map(|p| p[2]).fold(f32::MIN, f32::max);
            assert!(
                (lo + size[2] / 2.0).abs() < 0.001 && (hi - size[2] / 2.0).abs() < 0.001,
                "{id} {kind}: {what} z span {lo}..{hi} against +/-{}",
                size[2] / 2.0
            );
        }
    }
}

#[test]
fn island_superstructure_stays_at_minus_x_of_the_deck() {
    for (kind, size) in [
        ("island_bridge", [14.0, 16.25, 8.0]),
        ("island_tower_guns", [14.0, 16.25, 16.0]),
        ("island_funnel_guns", [14.0, 11.25, 16.0]),
        ("island_funnel", [14.0, 11.25, 8.0]),
        ("island_guns", [14.0, 7.19, 8.0]),
        ("island_long", [14.0, 16.25, 32.0]),
        ("whole", [14.0, 11.25, 96.0]),
    ] {
        let mesh = row_mesh::<CarrierSection>(&row(kind), size, 0, 100_000);
        let deck_left = -size[0] / 2.0 + 4.0;
        for colour in [light(), glass()] {
            let pts = corners_in(&mesh, colour);
            assert!(
                pts.iter().all(|p| p[0] <= deck_left + 0.06),
                "{kind}: superstructure past the deck edge"
            );
        }
    }
}

#[test]
fn nothing_is_dropped_at_a_rows_real_budget() {
    for (id, kind, size, tris, near) in ROWS {
        let real = budget(tris, near);
        let at_real = row_mesh::<CarrierSection>(&row_for(id, kind), size, 0, real);
        let at_full = row_mesh::<CarrierSection>(&row_for(id, kind), size, 0, 100_000);
        assert_eq!(
            at_real.triangles.len(),
            at_full.triangles.len(),
            "{id} {kind}: {} tris at budget {real} vs {} uncapped",
            at_real.triangles.len(),
            at_full.triangles.len()
        );
        assert!(
            u32::try_from(at_real.triangles.len()).unwrap_or(u32::MAX) <= real,
            "{id} {kind}: over budget"
        );
    }
}
