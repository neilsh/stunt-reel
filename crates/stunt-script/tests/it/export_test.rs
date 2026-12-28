//! Films of our own scripts, exported and built again.

#![allow(
    clippy::cast_precision_loss,
    clippy::panic,
    clippy::missing_assert_message,
    clippy::string_add,
    clippy::string_add_assign,
    reason = "scripts are put together from parts, ticks are small"
)]

use stunt_core::contracts::trajectory::TrajectoryRecord;
use stunt_core::flm::{Create, FilmTimeline, FlmDocument, Interp, Op, SIF_DRAW, SIF_EXISTS, Slice};
use stunt_script::{
    Export, ExportError, Script, Severity, Time, Value, build, check, export, load, to_toml,
};

use super::{BARN_RUN, names};

fn document(text: &str) -> FlmDocument {
    build(&load(text).expect("the script loads")).expect("the script builds")
}

/// `film` exported, the script checked, written, read back and built.
fn exported_from(film: &FlmDocument) -> (Export, FlmDocument) {
    let export = export(film, &names(), "t").expect("exports");
    let text = to_toml(&export.script, &export.notes);
    let script = load(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
    assert_eq!(script, export.script, "{text}");
    let errors: Vec<String> = check(&script, &names())
        .into_iter()
        .filter(|p| p.severity == Severity::Error)
        .map(|p| p.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?}\n{text}");
    let rebuilt = build(&script).unwrap_or_else(|e| panic!("{e}\n{text}"));
    (export, rebuilt)
}

fn exported(text: &str) -> (Export, FlmDocument) {
    exported_from(&document(text))
}

fn timeline(film: &FlmDocument) -> FilmTimeline {
    FilmTimeline::from_bytes(&film.to_bytes().expect("encodes")).expect("a film")
}

fn at(film: &FilmTimeline, tick: u32) -> TrajectoryRecord {
    film.sample(tick as f32).expect("a record")
}

/// A scene called `a` with a still camera looking north, and `items` after it.
fn scene(length: f64, items: &str) -> String {
    format!(
        "format_version = 1\ntitle = \"t\"\norder = [\"a\"]\n\
         [cast]\np = \"0x4150\"\nq = \"0x7F19\"\n\
         [scenes.a]\nlength = {length}\ncuts = [[0, \"c\"]]\n\
         [scenes.a.cameras.c]\nat = [0, -100, 10]\n{items}"
    )
}

/// The furthest any actor of `a` is from the nearest one of its shape in `b`, at any tick.
fn worst(a: &FlmDocument, b: &FlmDocument) -> f32 {
    let (a, b) = (timeline(a), timeline(b));
    assert_eq!(a.total_ticks(), b.total_ticks());
    let mut worst = 0.0f32;
    for t in 0..a.total_ticks() {
        let (from, to) = (at(&a, t), at(&b, t));
        for actor in &from.actors {
            let near = to
                .actors
                .iter()
                .filter(|o| o.shape_id == actor.shape_id)
                .map(|o| {
                    let d: f32 = (0..3)
                        .map(|k| (o.position_meters[k] - actor.position_meters[k]).powi(2))
                        .sum();
                    d.sqrt()
                })
                .fold(f32::INFINITY, f32::min);
            worst = worst.max(near);
        }
    }
    worst
}

fn only(script: &Script) -> &stunt_script::Scene {
    assert_eq!(script.order.len(), 1, "{:?}", script.order);
    &script.scenes[&script.order[0]]
}

#[test]
fn the_example_comes_back() {
    let film = document(BARN_RUN);
    let (export, rebuilt) = exported_from(&film);
    let off = worst(&film, &rebuilt);
    assert!(
        off < 1.0,
        "{off}\n{}",
        to_toml(&export.script, &export.notes)
    );
}

#[test]
fn a_path_comes_back_within_tolerance() {
    let text = scene(
        4.0,
        "[scenes.a.actors.p]\npath = [[0, -40, 0, 5], [2, 0, 20, 15], [4, 40, 0, 5]]\n",
    );
    let film = document(&text);
    let (export, rebuilt) = exported_from(&film);
    let path = only(&export.script).actors.values().next().expect("one");
    let rows = path.path.as_ref().expect("a path");
    assert!(rows.len() < 12, "{rows:?}");
    // 0.012 of the distance to the camera, at 160 m at most, and the film's own rounding.
    let off = worst(&film, &rebuilt);
    assert!(off < 2.0, "{off}");
}

#[test]
fn a_still_actor_comes_back_as_at() {
    let (export, _) = exported(&scene(1.0, "[scenes.a.actors.p]\nat = [1, 2, 3]\n"));
    let actor = &only(&export.script).actors["grey_tow_truck"];
    assert!(actor.path.is_none(), "{actor:?}");
    assert!(actor.at.is_some(), "{actor:?}");
}

#[test]
fn a_still_actors_heading_comes_back() {
    let (export, _) = exported(&scene(
        1.0,
        "[scenes.a.actors.p]\nat = [1, 2, 3]\nheading = 90\npitch = 30\nbank = -20\n",
    ));
    let actor = only(&export.script).actors.values().next().expect("one");
    for (value, wanted) in [
        (
            match &actor.heading {
                Some(stunt_script::Heading::Value(v)) => Some(v),
                _ => None,
            },
            90.0,
        ),
        (actor.pitch.as_ref(), 30.0),
        (actor.bank.as_ref(), -20.0),
    ] {
        let Some(Value::Constant(v)) = value else {
            panic!("{actor:?}");
        };
        assert!((v - wanted).abs() < 0.1, "{v}, not {wanted}");
    }
}

#[test]
fn a_camera_that_watches_comes_back_as_watch() {
    let (export, _) = exported(
        &scene(
            4.0,
            "[scenes.a.actors.p]\npath = [[0, -80, -40, 2], [4, 80, -40, 30]]\n",
        )
        .replace("at = [0, -100, 10]", "at = [0, -60, 5]\nwatch = \"p\""),
    );
    let camera = only(&export.script).cameras.values().next().expect("one");
    assert!(
        camera.watch.is_some() && camera.heading.is_none(),
        "{camera:?}"
    );
}

#[test]
fn a_rider_comes_back_as_on_and_a_wingman_as_follow() {
    // The leader banks, so the two differ.
    let (export, _) = exported(
        &scene(
            4.0,
            "[scenes.a.actors.p]\npath = [[0, -40, 0, 30], [4, 40, 20, 30]]\n\
         bank = [[0, -40], [4, 40]]\n\
         [scenes.a.actors.q]\non = \"p\"\nright = 3\n\
         [scenes.a.actors.r]\nfollow = \"p\"\nright = -4\n",
        )
        .replace("q = \"0x7F19\"", "q = \"0x7F19\"\nr = \"0x0400\""),
    );
    let actors = &only(&export.script).actors;
    let by = |shape: &str| {
        actors
            .iter()
            .find(|(n, _)| export.script.cast[*n].ends_with(shape))
            .expect("there")
            .1
    };
    assert!(by("0x7F19").on.is_some(), "{actors:?}");
    assert!(by("0x0400").follow.is_some(), "{actors:?}");
}

#[test]
fn a_heading_along_the_path_is_left_out() {
    let (export, _) = exported(&scene(
        4.0,
        "[scenes.a.actors.p]\npath = [[0, -40, 0, 5], [2, 0, 30, 5], [4, 40, 0, 5]]\n",
    ));
    let actor = only(&export.script).actors.values().next().expect("one");
    assert!(actor.heading.is_none(), "{actor:?}");
}

#[test]
fn a_cut_with_no_jump_stays_in_one_scene() {
    let (export, rebuilt) = exported(
        &scene(
            2.0,
            "[scenes.a.cameras.d]\nat = [50, 0, 10]\n\
         [scenes.a.actors.p]\npath = [[0, 0, 0, 5], [2, 0, 40, 5]]\n",
        )
        .replace("cuts = [[0, \"c\"]]", "cuts = [[0, \"c\"], [1, \"d\"]]"),
    );
    let scene = only(&export.script);
    assert_eq!(scene.cuts.len(), 2, "{:?}", scene.cuts);
    let film = timeline(&rebuilt);
    assert!(at(&film, 50).camera.cut_from_previous);
}

#[test]
fn a_cut_with_a_jump_starts_a_scene() {
    let second = "[scenes.b]\nlength = 1\ncuts = [[0, \"c\"]]\n\
                  [scenes.b.cameras.c]\nat = [3000, 0, 10]\n\
                  [scenes.b.actors.p]\nat = [3000, 100, 0]\n";
    let text = scene(1.0, "[scenes.a.actors.p]\nat = [0, 0, 0]\n")
        .replace("order = [\"a\"]", "order = [\"a\", \"b\"]")
        + second;
    let (export, _) = exported(&text);
    assert_eq!(export.script.order, ["scene1", "scene2"]);
    assert!(
        export.script.places.len() == 2,
        "{:?}",
        export.script.places
    );
}

#[test]
fn guns_and_explosions_come_back() {
    let (export, _) = exported(
        &scene(4.0, "[scenes.a.actors.q]\nat = [0, 0, 100]\n").replace(
            "cuts = [[0, \"c\"]]",
            "cuts = [[0, \"c\"]]\n\
         guns = [{ from = \"q\", start = 0.5, stop = 2, per_second = 8 }]\n\
         explosions = [{ t = 3, size = 3, at = [1, 2, 3] }]",
        ),
    );
    let scene = only(&export.script);
    let [gun] = scene.guns.as_slice() else {
        panic!("{:?}", scene.guns);
    };
    assert_eq!(gun.start, Time::Seconds(0.5));
    assert!((gun.per_second - 8.0).abs() < 0.2, "{gun:?}");
    let [boom] = scene.explosions.as_slice() else {
        panic!("{:?}", scene.explosions);
    };
    assert_eq!((boom.size, boom.t.clone()), (3, Time::Seconds(3.0)));
    assert!(export.dropped.is_empty(), "{:?}", export.dropped);
}

#[test]
fn a_shared_time_becomes_a_mark() {
    let (export, _) = exported(
        &scene(4.0, "[scenes.a.actors.p]\nat = [0, 0, 0]\nleave = 2\n").replace(
            "cuts = [[0, \"c\"]]",
            "cuts = [[0, \"c\"]]\nexplosions = [{ t = 2, size = 3, at = [1, 2, 3] }]",
        ),
    );
    let scene = only(&export.script);
    assert_eq!(scene.marks.len(), 1, "{:?}", scene.marks);
    let mark = Time::Mark("boom".to_owned());
    assert_eq!(scene.explosions[0].t, mark);
    assert_eq!(scene.actors.values().next().expect("one").leave, Some(mark));
}

#[test]
fn sounds_captions_and_values_come_back() {
    let text = scene(4.0, "")
        .replace(
            "cuts = [[0, \"c\"]]",
            "cuts = [[0, \"c\"]]\nsounds = [[1, \"bang\"]]\ncaptions = [[0.5, \"Hi\"], [2]]\n\
         brightness = [[0, 0], [1, 1]]\nsun = 100\ngear = 90",
        )
        .replace(
            "[scenes.a]",
            "[sounds]\nbang = { sample = \"0xC319\", gain = 0.36 }\n[scenes.a]",
        );
    let film = document(&text);
    let (export, rebuilt) = exported_from(&film);
    let (a, b) = (timeline(&film), timeline(&rebuilt));
    for t in 0..a.total_ticks() {
        let (from, to) = (at(&a, t).palette, at(&b, t).palette);
        assert!(from.brightness.abs_diff(to.brightness) < 1_500, "tick {t}");
        assert!(from.sky.abs_diff(to.sky) < 1_500, "tick {t}");
    }
    let scene = only(&export.script);
    assert_eq!(scene.sounds.len(), 1);
    assert_eq!(scene.captions.len(), 2);
    assert!(scene.spin.is_none(), "{:?}", scene.spin);
    assert_eq!(export.script.sounds.len(), 1);
}

#[test]
fn a_sun_that_crosses_noon_comes_back() {
    for rows in ["[[0, -10], [8, 10]]", "[[0, 10], [8, -10]]"] {
        let film = document(&scene(8.0, "").replace(
            "cuts = [[0, \"c\"]]",
            &format!("cuts = [[0, \"c\"]]\nsun = {rows}"),
        ));
        let (_, rebuilt) = exported_from(&film);
        let (a, b) = (timeline(&film), timeline(&rebuilt));
        for t in 0..a.total_ticks() {
            let (from, to) = (at(&a, t).palette.sky, at(&b, t).palette.sky);
            let off = from.wrapping_sub(to).cast_signed().unsigned_abs();
            assert!(off <= 1_400, "{rows} tick {t}: {from} {to}");
        }
    }
}

#[test]
fn smoke_is_counted_as_dropped() {
    let mut film = document(&scene(1.0, ""));
    let mut smoke = Create::new(40, SIF_EXISTS | SIF_DRAW);
    smoke.shape_id = Some(0x010D);
    let slices = film.slices_mut();
    let ops = slices[0].ops_mut();
    let mut animated = smoke;
    animated.type_flags |= stunt_core::flm::SIF_ANIMATES;
    ops.push(Op::Create(animated));
    let (export, _) = exported_from(&film);
    assert!(
        export.dropped.contains(&"1 smoke column".to_owned()),
        "{:?}",
        export.dropped
    );
}

#[test]
fn a_padded_film_exports() {
    let bytes = include_bytes!("../../../../tests/fixtures/synthetic_epilogue_filler.flm");
    exported_from(&FlmDocument::from_bytes(bytes).expect("a film"));
}

#[test]
fn an_empty_film_is_refused() {
    let bytes = include_bytes!("../../../../tests/fixtures/synthetic_empty.flm");
    let film = FlmDocument::from_bytes(bytes).expect("a film");
    let refused = export(&film, &names(), "t").expect_err("refused");
    assert_eq!(refused, ExportError::NoSlices);
    assert_eq!(refused.to_string(), "the film has no slices");
}

#[test]
fn an_actor_that_jumps_inside_a_shot_becomes_two() {
    // Two of one model that change places within a shot.
    let mut film = document(&scene(
        1.0,
        "[scenes.a.actors.p]\npath = [[0, 0, 0, 5], [1, 1, 0, 5]]\n",
    ));
    let slot = film
        .slices()
        .iter()
        .flat_map(Slice::ops)
        .find_map(|op| match op {
            Op::Create(c) if c.shape_id == Some(0x4150) => Some(c.slot),
            _ => None,
        })
        .expect("the actor");
    let half = film.slices().len() / 2;
    let mut jumped = Slice::new(0).expect("a slice");
    jumped.ops_mut().push(Op::Interp(Interp {
        slot,
        position: Some([-50 * 65_536, -5 * 65_536, 0]),
        rotation: Some([0, 0, 0x8000]),
        animate: None,
    }));
    film.slices_mut().insert(half, jumped);
    let (export, _) = exported_from(&film);
    assert_eq!(only(&export.script).actors.len(), 2);
}

#[test]
fn two_of_one_model_swapping_places_mid_shot_become_four() {
    let two = scene(
        1.0,
        "[scenes.a.actors.p]\npath = [[0, -50, 0, 5], [1, -49, 0, 5]]\n\
         [scenes.a.actors.q]\npath = [[0, 50, 0, 5], [1, 51, 0, 5]]\n",
    );
    let mut film = document(&two.replace("q = \"0x7F19\"", "q = \"0x4150\""));
    let actors: Vec<Create> = film
        .slices()
        .iter()
        .flat_map(Slice::ops)
        .filter_map(|op| match op {
            Op::Create(c) if c.shape_id == Some(0x4150) => Some(*c),
            _ => None,
        })
        .take(2)
        .collect();
    let mut swapped = Slice::new(0).expect("a slice");
    // p starts at 50 m west and q at 50 m east; each takes the other's place.
    for (one, other) in [(0, 0), (1, 1)] {
        swapped.ops_mut().push(Op::Interp(Interp {
            slot: actors[one].slot,
            position: Some([other * 100 * 65_536 - 50 * 65_536, -5 * 65_536, 0]),
            rotation: Some([0, 0, 0]),
            animate: None,
        }));
    }
    let half = film.slices().len() / 2;
    film.slices_mut().insert(half, swapped);
    let (export, rebuilt) = exported_from(&film);
    assert_eq!(only(&export.script).actors.len(), 4);
    assert!(worst(&film, &rebuilt) < 1.0);
}

#[test]
fn a_lens_nothing_set_exports_as_the_base_view() {
    let mut film = document(&scene(1.0, "[scenes.a.actors.p]\nat = [0, 0, 0]\n"));
    for slice in film.slices_mut() {
        slice
            .ops_mut()
            .retain(|op| !matches!(op, Op::VarSet { var: 0..=7, .. }));
    }
    let (export, _) = exported_from(&film);
    for camera in only(&export.script).cameras.values() {
        assert_eq!(camera.zoom, None, "{:?}", camera.zoom);
    }
}

#[test]
fn a_view_slot_with_nothing_in_it_holds_the_last_camera() {
    let mut film = document(&scene(1.0, "[scenes.a.actors.p]\nat = [0, 0, 0]\n"));
    let last = film.slices().len() - 1;
    film.slices_mut()[last - 3].ops_mut().push(Op::ViewObj(5));
    let (export, rebuilt) = exported_from(&film);
    let scene = only(&export.script);
    assert_eq!(scene.cameras.len(), 1, "{:?}", scene.cameras);
    let film = timeline(&rebuilt);
    let (first, end) = (at(&film, 0).camera, at(&film, 49).camera);
    assert_eq!(first.eye, end.eye);
}

#[test]
fn an_object_made_again_in_every_slice_stays_one() {
    // As the game's films do with a running explosion, an actor and a camera.
    let mut film = document(
        &scene(2.0, "[scenes.a.actors.p]\nat = [0, 0, 0]\n").replace(
            "cuts = [[0, \"c\"]]",
            "cuts = [[0, \"c\"]]\nexplosions = [{ t = 0.5, size = 3, at = [1, 2, 3] }]",
        ),
    );
    let mut made: Vec<Create> = Vec::new();
    for slice in film.slices_mut() {
        let again = made.clone();
        for op in slice.ops() {
            if let Op::Create(c) = op {
                made.retain(|m| m.slot != c.slot);
                if c.type_flags & SIF_EXISTS != 0 {
                    made.push(*c);
                }
            }
        }
        let kept: Vec<Op> = again
            .into_iter()
            .filter(|a| made.iter().any(|m| m == a))
            .map(Op::Create)
            .collect();
        slice.ops_mut().splice(0..0, kept);
    }
    let (export, _) = exported_from(&film);
    let scene = only(&export.script);
    assert_eq!(scene.actors.len(), 1, "{:?}", scene.actors);
    assert_eq!(scene.explosions.len(), 1, "{:?}", scene.explosions);
}

#[test]
fn explosions_past_what_a_film_holds_are_counted() {
    let mut film = document(&scene(2.0, ""));
    let last = film.slices().len() - 1;
    // Each made and gone within a slice or two, so more follow than a build has room for.
    for (i, slice) in film.slices_mut().iter_mut().enumerate().take(last) {
        let ops = slice.ops_mut();
        ops.push(Op::MaxObj(64));
        for slot in 10..26u8 {
            let mut boom = Create::new(slot, SIF_EXISTS | SIF_DRAW);
            boom.shape_id = Some(0x0105 + u16::from(i % 2 == 1));
            ops.push(Op::Create(boom));
        }
    }
    let (export, _) = exported_from(&film);
    assert!(
        export
            .dropped
            .iter()
            .any(|line| line.ends_with("explosions past what a film holds at once")),
        "{:?}",
        export.dropped
    );
}
