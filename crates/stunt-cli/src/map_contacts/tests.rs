//! Offline tests for the contact kinds, subject boxes, ground runs, framing and documents.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use stunt_core::contracts::ShapeExtent;

use super::geometry::{
    Aabb, Contact, FRAMED_MAX_PX, FrameState, GroundRun, GroundSample, Kind, Target, TickHit,
    contact, framed_px, ground_runs,
};
use super::report::{FilmResult, FilmRow, WorldReport, assemble, depends, tier};

/// A 2 m cube by centre.
fn cube(centre: [f32; 3], side: f32) -> Aabb {
    let [x, y, z] = centre;
    let half = side * 0.5;
    Aabb {
        min: [x - half, y - half, z - half],
        max: [x + half, y + half, z + half],
    }
}

/// A target with no collision lists unless `solids` is given.
fn target(extent: Aabb, solids: Vec<Aabb>) -> Target {
    Target {
        index: 0,
        placement: 0,
        shape: 0,
        node: 0,
        position: [0.0; 3],
        extent,
        solids,
        tops: 0,
        centre: extent.centre(),
        radius: extent.half_diagonal(),
    }
}

fn ground_run(path_m: f32) -> GroundRun {
    GroundRun {
        slot: Some(0),
        first_tick: 0,
        last_tick: 1,
        path_m,
        start: [0.0; 3],
        end: [0.0; 3],
        ground_min_m: 0.0,
        ground_max_m: 0.0,
        on_map_ticks: 2,
    }
}

#[test]
fn kinds_follow_solids_extent_and_near_distance() {
    let extent = Aabb {
        min: [0.0, 0.0, 0.0],
        max: [10.0, 5.0, 10.0],
    };
    let solid = Aabb {
        min: [0.0, 0.0, 0.0],
        max: [10.0, 5.0, 2.0],
    };
    let target = target(extent, vec![solid]);
    let kind = |centre| contact(cube(centre, 2.0), &target).map(|hit| hit.kind);
    assert_eq!(kind([5.0, 2.0, 1.0]), Some(Kind::Solid));
    assert_eq!(kind([5.0, 2.0, 6.0]), Some(Kind::Box));
    assert_eq!(kind([5.0, 2.0, 11.5]), Some(Kind::Box));
    assert_eq!(kind([5.0, 2.0, 16.0]), Some(Kind::Near));
    assert_eq!(kind([5.0, 2.0, 30.0]), None);
}

#[test]
fn a_flat_tile_with_no_solid_is_a_box_contact() {
    let target = target(
        Aabb {
            min: [0.0, 0.0, 0.0],
            max: [10.0, 0.0, 10.0],
        },
        Vec::new(),
    );
    let subject = Aabb {
        min: [4.0, 0.4, 4.0],
        max: [6.0, 2.4, 6.0],
    };
    assert_eq!(
        contact(subject, &target).map(|hit| hit.kind),
        Some(Kind::Box)
    );
}

#[test]
fn a_point_subject_is_a_box_contact_clear_of_the_solid() {
    let target = target(
        Aabb {
            min: [0.0, 0.0, 0.0],
            max: [10.0, 5.0, 10.0],
        },
        vec![Aabb {
            min: [0.0, 0.0, 0.0],
            max: [10.0, 5.0, 2.0],
        }],
    );
    assert_eq!(
        contact(Aabb::point([5.0, 2.0, 6.0]), &target).map(|hit| hit.kind),
        Some(Kind::Box)
    );
}

#[test]
fn an_actor_box_is_the_eight_corners_through_its_matrix() {
    let extent = ShapeExtent {
        min: [-1.0, -1.0, -5.0],
        max: [1.0, 1.0, 5.0],
        radius: 5.0,
    };
    // 90 degrees about +Y, then translated by [100, 0, 0], column-major.
    let matrix = [
        0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 100.0, 0.0, 0.0, 1.0,
    ];
    let box_ = Aabb::from_extent([0.0; 3], &extent).transformed(&matrix);
    let [min_x, min_y, min_z] = box_.min;
    let [max_x, max_y, max_z] = box_.max;
    for (actual, expected) in [
        (min_x, 95.0),
        (min_y, -1.0),
        (min_z, -1.0),
        (max_x, 105.0),
        (max_y, 1.0),
        (max_z, 1.0),
    ] {
        assert!(
            (actual - expected).abs() < 1e-4,
            "{actual} should be {expected}"
        );
    }
}

#[test]
fn the_strongest_kind_wins_one_tick_and_every_slot_is_kept() {
    let mut hit = TickHit::default();
    hit.add(
        Some(1),
        Contact {
            kind: Kind::Near,
            gap: 5.0,
        },
    );
    hit.add(
        Some(2),
        Contact {
            kind: Kind::Solid,
            gap: 0.0,
        },
    );
    let mut row = FilmRow::new(0);
    row.record_hit(7, &hit);
    assert_eq!(row.solid_ticks, 1);
    assert_eq!(row.near_ticks, 0);
    assert_eq!(row.box_ticks, 0);
    assert_eq!(row.slots, BTreeSet::from([1, 2]));
}

#[test]
fn ground_runs_split_at_a_clearance_over_the_threshold() {
    let samples = vec![
        GroundSample {
            tick: 0,
            origin: [0.0, 0.0, 0.0],
            ground_y: 1.0,
            on_map: true,
            clearance: 0.5,
        },
        GroundSample {
            tick: 1,
            origin: [3.0, 0.0, 0.0],
            ground_y: 1.0,
            on_map: true,
            clearance: 0.5,
        },
        GroundSample {
            tick: 2,
            origin: [6.0, 0.0, 0.0],
            ground_y: 1.0,
            on_map: true,
            clearance: 5.0,
        },
        GroundSample {
            tick: 3,
            origin: [9.0, 0.0, 0.0],
            ground_y: 1.0,
            on_map: true,
            clearance: 0.5,
        },
    ];
    let mut by_slot = BTreeMap::new();
    by_slot.insert(Some(0), samples);
    let runs = ground_runs(&by_slot);
    assert_eq!(runs.len(), 2);
    let first = runs.first().expect("a run");
    assert_eq!((first.first_tick, first.last_tick), (0, 1));
    assert!((first.path_m - 3.0).abs() < 1e-5);
    let second = runs.get(1).expect("a run");
    assert_eq!((second.first_tick, second.last_tick), (3, 3));
}

#[test]
fn framing_follows_the_bounding_sphere_and_the_frame_shape() {
    let fov = 2.0 * (100.0f32 / 256.0).atan().to_degrees();
    let eye = [0.0; 3];
    let forward = [0.0, 0.0, -1.0];
    let px = framed_px(eye, forward, fov, [0.0, 0.0, -100.0], 10.0).expect("framed");
    assert!((px - 51.2).abs() < 1e-4, "{px}");
    assert_eq!(framed_px(eye, forward, fov, [0.0, 0.0, 100.0], 10.0), None);
    assert_eq!(
        framed_px(eye, forward, fov, [200.0, 0.0, -100.0], 10.0),
        None
    );
    assert_eq!(
        framed_px(eye, forward, fov, [0.0, 0.0, -5.0], 10.0),
        Some(FRAMED_MAX_PX)
    );
}

#[test]
fn tiers_and_depends_follow_the_strongest_evidence() {
    assert_eq!(tier(1, 0, 1), "contact");
    assert_eq!(tier(0, 1, 1), "contact");
    assert_eq!(tier(0, 0, 1), "near");
    assert_eq!(tier(0, 0, 0), "framed");

    let mut contact_row = FilmRow::new(0);
    contact_row.solid_ticks = 1;
    assert_eq!(depends([&contact_row], &[]), "contact");

    let mut framed_row = FilmRow::new(1);
    framed_row.framed_ticks = 1;
    assert_eq!(depends([&framed_row], &[]), "framed");
    assert_eq!(depends([&framed_row], &[ground_run(25.0)]), "ground");
    assert_eq!(depends([&framed_row], &[ground_run(19.0)]), "framed");
    assert_eq!(depends([], &[ground_run(25.0)]), "ground");
    assert_eq!(depends([], &[ground_run(19.0)]), "free");

    let target = target(
        Aabb {
            min: [0.0, 0.0, 0.0],
            max: [10.0, 5.0, 10.0],
        },
        Vec::new(),
    );
    let failed = FilmResult::failed(
        "X.FLM".to_string(),
        "X.FLM".to_string(),
        String::new(),
        "read failed".to_string(),
    );
    let document = assemble(&[target], vec![failed], WorldReport::default(), None);
    assert_eq!(document.films.first().expect("a film").depends, None);
}

fn keys(value: &Value) -> BTreeSet<String> {
    value
        .as_object()
        .expect("an object")
        .keys()
        .cloned()
        .collect()
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

#[test]
fn the_document_has_exactly_the_schema_keys_and_no_shape_names() {
    let target = target(
        Aabb {
            min: [0.0, 0.0, 0.0],
            max: [10.0, 5.0, 10.0],
        },
        vec![Aabb {
            min: [0.0, 0.0, 0.0],
            max: [10.0, 5.0, 2.0],
        }],
    );
    let mut row = FilmRow::new(0);
    let mut hit = TickHit::default();
    hit.add(
        Some(3),
        Contact {
            kind: Kind::Solid,
            gap: 0.0,
        },
    );
    row.record_hit(4, &hit);
    let mut state = FrameState::default();
    state.observe(4, 64.0);
    row.merge_frame(&state);
    let mut rows = BTreeMap::new();
    rows.insert(0, row);
    let film = FilmResult {
        name: "X.FLM".to_string(),
        path: "X.FLM".to_string(),
        sha256: "0".to_string(),
        ticks: 10,
        error: None,
        point_ticks: 0,
        rows,
        ground: vec![ground_run(25.0)],
        recall: Vec::new(),
        score: None,
    };
    let document = assemble(&[target], vec![film], WorldReport::default(), None);
    let value = serde_json::to_value(&document).expect("serialise");
    assert_eq!(
        keys(&value),
        set(&[
            "schema",
            "commit",
            "constants",
            "world",
            "placements",
            "films"
        ])
    );
    let constants = value.get("constants").expect("constants");
    assert_eq!(
        keys(constants),
        set(&[
            "touch_m",
            "near_m",
            "ground_m",
            "ground_run_min_m",
            "framed_min_px"
        ])
    );
    let world = value.get("world").expect("world");
    assert_eq!(
        keys(world),
        set(&[
            "records",
            "targets",
            "skipped_stand_in",
            "skipped_tap",
            "skipped_no_extent",
            "sidata_sha256",
            "res_sha256"
        ])
    );
    let placements = value
        .get("placements")
        .and_then(Value::as_array)
        .expect("placements");
    assert_eq!(
        keys(placements.first().expect("a placement")),
        set(&[
            "placement",
            "shape",
            "node",
            "position",
            "size",
            "flat",
            "solids",
            "tops",
            "tier",
            "films_solid",
            "films_box",
            "films_near",
            "films_framed",
            "solid_ticks",
            "box_ticks",
            "near_ticks",
            "framed_ticks",
            "peak_px"
        ])
    );
    let films = value.get("films").and_then(Value::as_array).expect("films");
    let film = films.first().expect("a film");
    assert_eq!(
        keys(film),
        set(&[
            "name",
            "path",
            "sha256",
            "ticks",
            "error",
            "point_ticks",
            "depends",
            "placements",
            "ground"
        ])
    );
    let row = film
        .get("placements")
        .and_then(Value::as_array)
        .and_then(|rows| rows.first())
        .expect("a row");
    assert_eq!(
        keys(row),
        set(&[
            "placement",
            "solid_ticks",
            "box_ticks",
            "near_ticks",
            "first_contact_tick",
            "last_contact_tick",
            "min_gap_m",
            "slots",
            "camera",
            "framed_ticks",
            "peak_px",
            "first_framed_tick",
            "last_framed_tick"
        ])
    );
    let run = film
        .get("ground")
        .and_then(Value::as_array)
        .and_then(|runs| runs.first())
        .expect("a run");
    assert_eq!(
        keys(run),
        set(&[
            "slot",
            "first_tick",
            "last_tick",
            "path_m",
            "start",
            "end",
            "ground_min_m",
            "ground_max_m",
            "on_map_ticks"
        ])
    );
    let text = serde_json::to_string(&document).expect("serialise");
    assert!(!text.contains("shape_name"));
    assert!(!text.contains("vertices"));
    assert!(!text.contains("polygons"));
}

#[test]
fn a_near_only_unframed_row_is_written() {
    let mut row = FilmRow::new(0);
    assert!(!row.is_written());
    row.near_ticks = 3;
    assert!(row.is_written());
}

fn open_model(text: &str) -> super::recall::OpenModelTargets {
    let features = crate::island_features::parse_island_features(text).expect("features parse");
    super::recall::OpenModelTargets::new(&features)
}

const RUNWAY_AND_SHED: &str = "[coast]\ncentre = [0, 0]\nradius = 1000\n\
    [[runway]]\nends = [[0, 0], [100, 0]]\nwidth = 20\n\
    [[box]]\nclass = \"building\"\nmin = [200, 0, 0]\nmax = [210, 5, 10]\n";

fn subject(x: f32, y: f32, z: f32) -> Aabb {
    Aabb {
        min: [x - 1.0, y, z - 1.0],
        max: [x + 1.0, y + 2.0, z + 1.0],
    }
}

#[test]
fn a_flat_contact_on_a_open_model_strip_is_matched_whatever_its_height() {
    let targets = open_model(RUNWAY_AND_SHED);
    let mut recall = super::recall::Recall::default();
    recall.add(Some(false), &targets, subject(50.0, 30.0, 5.0));
    recall.add(Some(false), &targets, subject(50.0, 0.0, 40.0));
    assert_eq!((recall.flat, recall.flat_matched), (2, 1));
}

#[test]
fn a_solid_contact_is_matched_only_by_a_open_model_box() {
    let targets = open_model(RUNWAY_AND_SHED);
    let mut recall = super::recall::Recall::default();
    recall.add(Some(true), &targets, subject(50.0, 0.0, 5.0));
    recall.add(Some(true), &targets, subject(205.0, 4.0, 5.0));
    assert_eq!((recall.solid, recall.solid_matched), (2, 1));
}

#[test]
fn touching_only_the_open_model_counts_as_extra() {
    let targets = open_model(RUNWAY_AND_SHED);
    let mut recall = super::recall::Recall::default();
    recall.add(None, &targets, subject(50.0, 0.0, 5.0));
    recall.add(None, &targets, subject(50.0, 30.0, 5.0));
    assert_eq!(recall.extra, 1);
}

#[test]
fn a_long_strip_is_cut_into_pieces_no_longer_than_its_width_or_16_m() {
    let pieces = super::recall::pieces([0.0, 0.0], [100.0, 0.0], 8.0);
    assert_eq!(pieces.len(), 7);
    let wide = super::recall::pieces([0.0, 0.0], [100.0, 0.0], 50.0);
    assert_eq!(wide.len(), 2);
}

/// An actor's open-model box, through the game's actor matrix (which takes the lift out),
/// lands on the game box rather than a lift below it.
#[test]
fn an_actors_open_box_lands_on_its_game_box() {
    use crate::island_features::{OpenModels, parse_island_features, parse_props, parse_shapes};
    let shapes = parse_shapes(concat!(
        "id,res,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,category\n",
        "0x4043,STRUCTUR,-1.00,-5.00,-1.00,1.00,3.00,1.00,5.00,grass,\n",
    ))
    .expect("shapes");
    let props = parse_props("[[prop]]\nid = 0x4043\nsolid = true\n", &shapes).expect("props");
    let models = OpenModels {
        features: parse_island_features("[coast]\ncentre = [0, 0]\nradius = 10\n")
            .expect("features"),
        props,
        shapes,
        hills: Vec::new(),
        cels: std::collections::HashMap::new(),
        palette: None,
        origins: Vec::new(),
    };
    // An actor at (10, 25, 0): its matrix takes out the 5 m lift the decoder adds to every
    // vertex, so the game box spans the shape's own -5..3 about the actor, 20..28.
    let mut matrix = [0.0; 16];
    for i in [0, 5, 10, 15] {
        if let Some(v) = matrix.get_mut(i) {
            *v = 1.0;
        }
    }
    if let Some(t) = matrix.get_mut(12..15) {
        t.copy_from_slice(&[10.0, 20.0, 0.0]);
    }
    let ours = super::open_actor_box(&models, 0x4043, &matrix).expect("box");
    assert_eq!((ours.min, ours.max), ([9.0, 20.0, -1.0], [11.0, 28.0, 1.0]));
}
