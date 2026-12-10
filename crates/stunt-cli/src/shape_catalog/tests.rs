use std::collections::BTreeMap;

use stunt_core::contracts::{NodeKind, SodModelIr, SodVertex, VisibilityCondition};
use stunt_core::sod::{
    OP_BLOCK, OP_DOT, OP_GOSUB, OP_GVPOLY, OP_GVPOLY16, OP_PERFDISK, OP_POLYZ, OP_SHADE1,
    OP_SHADE216, OP_SHADES, OP_SPHERE, OP_ZLINETO, SodTrace, TraceStep,
};
use stunt_core::vfs::res_regions;

use super::census::{Geometry, KindCounts, census, family_of};
use super::report::{FilmEntry, FilmResult, Page, assemble, markdown};
use super::screen::{Bounds, FilmTally, PeakPage, Role};

fn trace(opcodes: &[u16]) -> SodTrace {
    SodTrace {
        steps: opcodes
            .iter()
            .enumerate()
            .map(|(offset, &opcode)| TraceStep {
                offset,
                opcode,
                operands: Vec::new(),
                branch: None,
            })
            .collect(),
        stop: None,
        error: None,
    }
}

#[test]
fn kinds_count_each_polygon_instruction_and_nothing_else() {
    let counts = KindCounts::of(&trace(&[
        OP_POLYZ,
        OP_POLYZ,
        OP_GVPOLY,
        OP_GVPOLY16,
        OP_SHADE1,
        OP_SHADES,
        OP_SHADE216,
        OP_SPHERE,
        OP_PERFDISK,
        OP_BLOCK,
        OP_ZLINETO,
        OP_DOT,
        OP_GOSUB,
        0x0002,
    ]));
    assert_eq!(
        counts,
        KindCounts {
            polyz: 2,
            gvpoly: 1,
            gvpoly16: 1,
            shade: 3,
            sphere: 1,
            disc: 1,
            block: 1,
            line: 2,
        }
    );
}

#[test]
fn families_follow_the_palette_groups_with_composite_ramps_whole() {
    assert_eq!(family_of(0), "shadow");
    assert_eq!(family_of(31), "crimson");
    assert_eq!(family_of(32), "gray");
    assert_eq!(family_of(63), "gray");
    assert_eq!(family_of(143), "twilight");
    assert_eq!(family_of(239), "sky-water");
    assert_eq!(family_of(255), "system");
}

fn vertex(palette_index: u8) -> SodVertex {
    SodVertex {
        position: [0.0; 3],
        normal: [0.0, 1.0, 0.0],
        palette_index,
        flags: 0,
        scenery_class: 0,
        decal_tie: 0,
        list_rank: 0,
        floor_bias: 0.0,
        true_colour: [0; 4],
        smooth_normal: [0; 4],
    }
}

/// A shape with one plain and one decal slice, `plain` and `decal` triangles each in
/// palette index order, one vertex per triangle repeated three times.
fn shape(plain: &[u8], decal: &[u8]) -> SodModelIr {
    let mut ir = SodModelIr::new("TEST");
    for (colours, is_decal) in [(plain, false), (decal, true)] {
        let vertex_offset = u32::try_from(ir.vertices.len()).expect("small");
        let index_offset = u32::try_from(ir.indices.len()).expect("small");
        for &colour in colours {
            let first = u32::try_from(ir.vertices.len()).expect("small");
            ir.vertices.push(vertex(colour));
            ir.indices.extend([first, first, first]);
        }
        let count = u32::try_from(colours.len()).expect("small");
        ir.allocate_node(
            "SLICE",
            None,
            glam::Mat4::IDENTITY.to_cols_array(),
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset,
                vertex_count: count,
                index_offset,
                index_count: count * 3,
                is_decal,
            },
        );
    }
    ir
}

#[test]
fn geometry_counts_triangles_decals_and_families_above_the_floor() {
    // 20 triangles: 12 gray, 6 crimson (one a decal), 1 grass, 1 sand.
    let mut plain = vec![40u8; 12];
    plain.extend([20; 5]);
    plain.extend([170, 70]);
    let geometry = Geometry::of(&shape(&plain, &[20]));
    assert_eq!(geometry.triangles, 20);
    assert_eq!(geometry.decal_triangles, 1);
    let families: Vec<(&str, f64)> = geometry
        .families
        .iter()
        .map(|f| (f.family, f.share))
        .collect();
    // Grass and sand hold 5 % each, at the floor, and are kept; nothing under it exists.
    assert_eq!(
        families,
        [
            ("gray", 0.6),
            ("crimson", 0.3),
            ("sand", 0.05),
            ("grass", 0.05)
        ]
    );
    let thin = Geometry::of(&shape(&[40; 21], &[20]));
    assert_eq!(
        thin.families.iter().map(|f| f.family).collect::<Vec<_>>(),
        ["gray"],
        "1 of 22 is under 5 %"
    );
}

fn sod_bytes() -> Vec<u8> {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let path = std::path::Path::new(&manifest).join("../../tests/fixtures/synthetic_minimal.sod");
    std::fs::read(path).expect("synthetic_minimal.sod")
}

/// A `.RES` file with `res_index` `index`: a name table holding `names`, then `payloads`.
fn res_file(index: u8, names: &[&str], payloads: &[&[u8]]) -> Vec<u8> {
    let mut table = Vec::new();
    for name in names {
        table.extend(name.as_bytes());
        table.push(0);
    }
    let regions: Vec<&[u8]> = std::iter::once(table.as_slice())
        .chain(payloads.iter().copied())
        .collect();
    let mut at = 4 + 4 * (regions.len() + 1);
    let mut out = vec![
        b'R',
        b'S',
        index,
        u8::try_from(payloads.len()).expect("small"),
    ];
    for region in &regions {
        out.extend(u32::try_from(at).expect("small").to_le_bytes());
        at += region.len();
    }
    out.extend(u32::try_from(at).expect("small").to_le_bytes());
    for region in regions {
        out.extend(region);
    }
    out
}

#[test]
fn census_names_prop_items_by_region_and_leaves_scenery_unnamed() {
    let sod = sod_bytes();
    let props = res_file(
        0x40,
        &["Buildings", "Alpha", "Beta"],
        &[&sod, b"\x01\x00not a shape"],
    );
    let scenery = res_file(0x02, &[], &[&sod]);
    let regions = [
        res_regions(&props).expect("props split"),
        res_regions(&scenery).expect("scenery split"),
    ];
    let rows = census(&regions, &[], |_| None).expect("census");
    let found: Vec<(u16, &str, u16, Option<&str>)> = rows
        .iter()
        .map(|r| (r.id, r.file.as_str(), r.region, r.name.as_deref()))
        .collect();
    // Region 2 of the props file is no shape; the scenery file has no name table.
    assert_eq!(
        found,
        [
            (0x0202, "SCENERY1", 1, None),
            (0x4002, "STRUCTUR", 1, Some("Alpha"))
        ]
    );
    assert!(
        rows.iter()
            .all(|r| r.kinds.polyz + r.kinds.gvpoly > 0 || r.stop.is_some()),
        "each walk counted something or says why it stopped: {rows:?}"
    );
}

#[test]
fn a_page_credits_props_by_shape_word_and_actors_by_their_draw() {
    // 4x2 page: a prop (shape 0x0102), actor draw 1 (shape 0x7F04) and its shadow, a
    // terrain pixel and a prop pixel with no shape word.
    let layers = [3, 3, 17, 17, 2, 17, 3, 16];
    let shapes = [0x0103, 0x0103, 0, 0, 0, 0, 0, 0];
    let indices = [40, 41, 20, 21, 170, 0, 9, 50];
    let actors = [0x7F37, 0x7F04];
    let mut tally = FilmTally::default();
    tally.add_page(0, 4, &layers, &shapes, &indices, &actors);
    // The second page shows only the actor's shadow.
    tally.add_page(1, 4, &[17, 0, 0, 0, 0, 0, 0, 0], &[0; 8], &[0; 8], &actors);
    let prop = tally.seen[&(0x0102, Role::Scenery)];
    assert_eq!((prop.ticks, prop.pixel_ticks, prop.peak_pixels), (1, 2, 2));
    assert_eq!(
        prop.bounds,
        Some(Bounds {
            x0: 0,
            y0: 0,
            x1: 1,
            y1: 0
        })
    );
    let actor = tally.seen[&(0x7F04, Role::Actor)];
    assert_eq!(
        (actor.ticks, actor.pixel_ticks, actor.shadow_pixel_ticks),
        (1, 2, 2),
        "the shadow-only page is no visible tick"
    );
    assert_eq!(
        actor.bounds,
        Some(Bounds {
            x0: 2,
            y0: 0,
            x1: 3,
            y1: 0
        })
    );
    let first = tally.seen[&(0x7F37, Role::Actor)];
    assert_eq!((first.ticks, first.pixel_ticks), (1, 1));
    assert_eq!(first.bounds.map(|b| (b.x0, b.y0)), Some((3, 1)));
    assert_eq!(tally.unnamed_prop_pixel_ticks, 1);
    assert_eq!(tally.pages, 2);
}

#[test]
fn the_shown_page_prefers_a_whole_view_then_more_pixels_and_a_tie_keeps_the_first() {
    // 5x4 pages of one prop (shape 0x0102, word 0x0103) with 3 viewport rows: a cut-off view of
    // 4 pixels at tick 2 (touching the left edge), whole views of 1 pixel at tick 0, 2 at tick 5
    // and 2 again at tick 9, and a 6-pixel cut-off view at tick 12.
    let page = |on: &[usize]| -> ([u32; 20], [u32; 20]) {
        let mut layers = [0; 20];
        let mut shapes = [0; 20];
        for &i in on {
            layers[i] = 3;
            shapes[i] = 0x0103;
        }
        (layers, shapes)
    };
    let mut tally = FilmTally {
        viewport_rows: 3,
        ..FilmTally::default()
    };
    for (tick, on) in [
        (0, &[6][..]),
        (2, &[5, 6, 10, 11][..]),
        (5, &[7, 8][..]),
        (9, &[6, 7][..]),
        (12, &[0, 1, 2, 5, 6, 7][..]),
    ] {
        let (layers, shapes) = page(on);
        tally.add_page(tick, 5, &layers, &shapes, &[1; 20], &[]);
    }
    let prop = tally.seen[&(0x0102, Role::Scenery)];
    assert_eq!(prop.peak_pixels, 6, "the peak counts every page");
    let shown = prop.peak_page.expect("seen");
    assert_eq!((shown.tick, shown.pixels, shown.whole), (5, 2, true));
    assert_eq!(
        shown.bounds,
        Bounds {
            x0: 2,
            y0: 1,
            x1: 3,
            y1: 1
        }
    );

    // With no whole view, the page with most pixels is shown.
    let mut cut = FilmTally {
        viewport_rows: 3,
        ..FilmTally::default()
    };
    for (tick, on) in [(1, &[0][..]), (4, &[0, 1, 10][..])] {
        let (layers, shapes) = page(on);
        cut.add_page(tick, 5, &layers, &shapes, &[1; 20], &[]);
    }
    let shown = cut.seen[&(0x0102, Role::Scenery)].peak_page.expect("seen");
    assert_eq!((shown.tick, shown.whole), (4, false));
}

fn film(name: &str, seen: &[(u16, Role, u64)], placed: &[(u16, Role)]) -> FilmResult {
    let mut tally = FilmTally::default();
    for &(id, role, pixels) in seen {
        let entry = tally.seen.entry((id, role)).or_default();
        entry.ticks = 1;
        entry.pixel_ticks = pixels;
        entry.peak_pixels = u32::try_from(pixels).expect("small");
        entry.peak_page = Some(PeakPage {
            tick: 7,
            pixels: 3,
            bounds: Bounds {
                x0: 1,
                y0: 2,
                x1: 3,
                y1: 4,
            },
            whole: true,
        });
    }
    FilmResult {
        entry: FilmEntry {
            name: name.to_string(),
            path: format!("films/{name}"),
            sha256: String::new(),
            ticks: 10,
            pages: 5,
            unnamed_prop_pixel_ticks: 0,
        },
        tally,
        placed: placed.to_vec(),
    }
}

#[test]
fn shapes_rank_by_pixels_over_every_film_ties_by_id() {
    let sod = sod_bytes();
    let props = res_file(
        0x40,
        &["Buildings", "A", "B", "C", "D"],
        &[&sod, &sod, &sod, &sod],
    );
    let regions = [res_regions(&props).expect("split")];
    let statics = census(&regions, &[], |_| None).expect("census");
    let films = vec![
        film(
            "ONE.FLM",
            &[(0x4003, Role::Actor, 30), (0x4004, Role::Scenery, 20)],
            &[(0x4003, Role::Actor), (0x4005, Role::Scenery)],
        ),
        film(
            "TWO.FLM",
            &[(0x4002, Role::Scenery, 25), (0x4004, Role::Actor, 5)],
            &[],
        ),
    ];
    let page = Page {
        width: 320,
        height: 200,
        viewport_rows: 185,
    };
    let catalog = assemble(statics, films, 2, page, BTreeMap::new(), None);
    let ranks: Vec<(&str, Option<u32>, u64)> = catalog
        .shapes
        .iter()
        .map(|r| (r.id.as_str(), r.rank, r.pixel_ticks))
        .collect();
    // 0x4002 and 0x4004 tie at 50 (frame step 2); the lower id ranks first.
    assert_eq!(
        ranks,
        [
            ("0x4002", Some(2), 50),
            ("0x4003", Some(1), 60),
            ("0x4004", Some(3), 50),
            ("0x4005", None, 0),
        ]
    );
    let placed_unseen = &catalog.shapes[3].films;
    assert_eq!(placed_unseen.len(), 1);
    assert!(placed_unseen[0].placed && placed_unseen[0].pixel_ticks == 0);
    assert_eq!(catalog.pixel_ticks, 160);

    let text = markdown(&catalog, 2);
    assert!(text.contains("| 1 | 0x4003 | STRUCTUR #2 | B | 60 | 37.5 | 37.5 | ONE actor |"));
    assert!(text.contains("| 2 | 0x4002 | STRUCTUR #1 | A | 50 | 31.2 | 68.8 | TWO scenery |"));
    assert!(!text.contains("| 3 | 0x4004"), "the ranking stops at --top");
    let json = serde_json::to_value(&catalog).expect("serialize");
    assert_eq!(json["shapes"][0]["id"], "0x4002");
    assert_eq!(json["shapes"][0]["name"], "A");
    assert_eq!(json["schema"], 2);
    assert_eq!(json["films"][1]["path"], "films/TWO.FLM");
    let two = &json["shapes"][0]["films"][0];
    assert_eq!(
        (two["peak_tick"].clone(), two["peak_bounds"].clone()),
        (serde_json::json!(7), serde_json::json!([1, 2, 3, 4]))
    );
    let unseen = &json["shapes"][3]["films"][0];
    assert_eq!(
        (two["peak_tick_pixels"].clone(), two["peak_whole"].clone()),
        (serde_json::json!(3), serde_json::json!(true))
    );
    assert!(unseen["peak_tick"].is_null() && unseen["peak_bounds"].is_null());
}
