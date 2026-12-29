//! Films built from scripts, read back the way the player reads them.

#![allow(
    clippy::string_add,
    clippy::string_add_assign,
    clippy::panic,
    clippy::missing_assert_message,
    clippy::cast_precision_loss,
    reason = "scripts are put together from parts, helpers assert by panicking, ticks are small"
)]

use std::fmt::Write as _;

use glam::{DQuat, DVec3};
use stunt_core::contracts::trajectory::{ActorTransform, TrajectoryRecord};
use stunt_core::flm::{FilmTimeline, FlmDocument, Op};
use stunt_script::{BuildError, build, load};

use super::{BARN_RUN, edited};

fn document(text: &str) -> FlmDocument {
    build(&load(text).expect("the script loads")).expect("the script builds")
}

/// The film `text` builds into, which the player reads without complaint.
fn film(text: &str) -> FilmTimeline {
    let bytes = document(text).to_bytes().expect("the film encodes");
    let film = FilmTimeline::from_bytes(&bytes).expect("a film");
    assert_eq!(film.warnings(), Vec::<String>::new());
    assert_eq!(film.stop_reason(), None);
    film
}

/// What building `text` refuses it with.
fn refusal(text: &str) -> Vec<String> {
    match build(&load(text).expect("the script loads")) {
        Err(BuildError::Problems(problems)) => problems.iter().map(ToString::to_string).collect(),
        other => panic!("{other:?}"),
    }
}

/// A scene called `a` of `length` seconds with a still camera, `rows` in the scene's own
/// table and `items` after it.
fn scene(length: f64, rows: &str, items: &str) -> String {
    let cast: String = (0..80).fold(String::new(), |mut cast, i| {
        let _ = writeln!(cast, "p{i:02} = \"thing 0x4150\"");
        cast
    });
    let cuts = if rows.contains("cuts =") {
        ""
    } else {
        "cuts = [[0, \"c\"]]\n"
    };
    format!(
        "format_version = 1\ntitle = \"t\"\norder = [\"a\"]\n[cast]\n{cast}\
         [sounds]\nbang = {{ sample = \"0xC319\", gain = 0.6, channel = 1 }}\n\
         hum = {{ sample = \"0xC318\", gain = 0.22, loop = true }}\n\
         [scenes.a]\nlength = {length}\n{cuts}{rows}\n\
         [scenes.a.cameras.c]\nat = [0, -100, 10]\n{items}"
    )
}

fn actor(name: &str, rows: &str) -> String {
    format!("[scenes.a.actors.{name}]\n{rows}\n")
}

/// Sample `film` at `tick`.
fn at(film: &FilmTimeline, tick: u32) -> TrajectoryRecord {
    film.sample(tick as f32).expect("a record")
}

/// An actor's position as east, north and up.
fn enu(actor: &ActorTransform) -> DVec3 {
    let [x, y, z] = actor.position_meters.map(f64::from);
    DVec3::new(x, -z, y)
}

/// The way a shape's nose, local +Z, points: east, north and up.
fn nose(actor: &ActorTransform) -> DVec3 {
    let [x, y, z, w] = actor.rotation_quat.map(f64::from);
    let [x, y, z] = (DQuat::from_xyzw(x, y, z, w) * DVec3::Z).to_array();
    DVec3::new(x, -z, y)
}

fn of_shape(record: &TrajectoryRecord, shape: u16) -> Vec<&ActorTransform> {
    record
        .actors
        .iter()
        .filter(|a| a.shape_id == shape)
        .collect()
}

/// How far the camera's aim is from `target`, in degrees.
fn off_aim(record: &TrajectoryRecord, target: DVec3) -> f64 {
    let p = |v: [f32; 3]| {
        let [x, y, z] = v.map(f64::from);
        DVec3::new(x, -z, y)
    };
    let eye = p(record.camera.eye);
    (p(record.camera.target) - eye)
        .angle_between(target - eye)
        .to_degrees()
}

fn cuts(film: &FilmTimeline) -> Vec<u32> {
    (0..=film.total_ticks())
        .filter(|&t| at(film, t).camera.cut_from_previous)
        .collect()
}

#[test]
fn the_example_builds() {
    let film = film(BARN_RUN);
    assert_eq!(film.total_ticks(), 400);
    // Tick 100 is 2 s: the camel is on its path's curve, from (0, -160, 30) towards
    // (0, -25, 6) at 5 s, over the field.
    let record = at(&film, 100);
    let camel = of_shape(&record, 0x7F19)[0];
    let found = enu(camel);
    let on_curve = DVec3::new(3180.0, -2672.904, 14.016);
    assert!(found.distance(on_curve) < 0.01, "{found}");
    // A heading along the path: north.
    assert!(nose(camel).y > 0.99, "{}", nose(camel));
    // The truck faces east.
    assert!(nose(of_shape(&record, 0x4150)[0]).x > 0.999);
}

#[test]
fn axes_and_angles_read_back_as_written() {
    let film = film(&scene(
        1.0,
        "",
        &actor(
            "p00",
            "at = [10, 20, 30]\nheading = 90\npitch = 30\nbank = 20",
        ),
    ));
    let record = at(&film, 25);
    assert!(enu(&record.actors[0]).abs_diff_eq(DVec3::new(10.0, 20.0, 30.0), 1e-3));
    let level = 30f64.to_radians().cos();
    assert!(nose(&record.actors[0]).abs_diff_eq(DVec3::new(level, 0.0, 0.5), 2e-3));
    // Right wing down: local -X is the right wing.
    let [x, y, z, w] = record.actors[0].rotation_quat.map(f64::from);
    let right = DQuat::from_xyzw(x, y, z, w) * DVec3::NEG_X;
    assert!(right.y < -0.25, "{right}");
}

#[test]
fn on_turns_with_the_bank_and_follow_does_not() {
    let items = actor("p00", "at = [0, 0, 100]\nbank = 90")
        + &actor("p01", "on = \"p00\"\nright = 2")
        + &actor("p02", "follow = \"p00\"\nright = 2");
    let film = film(&scene(1.0, "", &items));
    let record = at(&film, 10);
    let places: Vec<DVec3> = record.actors.iter().map(enu).collect();
    for expected in [DVec3::new(0.0, 0.0, 98.0), DVec3::new(2.0, 0.0, 100.0)] {
        assert!(
            places.iter().any(|p| p.abs_diff_eq(expected, 1e-3)),
            "{places:?}"
        );
    }
}

#[test]
fn a_cut_cuts_once() {
    assert_eq!(cuts(&film(BARN_RUN)), [150]);
}

#[test]
fn the_camera_aims_at_what_it_watches() {
    let film = film(
        &scene(
            4.0,
            "",
            &(actor("p00", "path = [[0, -80, -40, 2], [4, 80, -40, 30]]")
                + "[scenes.a.cameras.c2]\nat = [0, 0, 0]\n"),
        )
        .replace("at = [0, -100, 10]", "at = [0, -60, 5]\nwatch = \"p00\""),
    );
    // At each slice, five ticks apart: the player drops each word's low 4 bits.
    for t in (0..=200).step_by(5) {
        let record = at(&film, t);
        let off = off_aim(&record, enu(&record.actors[0]));
        assert!(off < 0.15, "tick {t}: {off} degrees");
    }
}

#[test]
fn props_swapped_at_a_cut_do_not_slide() {
    let mut items = "[scenes.a.cameras.d]\nat = [0, -50, 10]\n".to_owned();
    for i in 0..40 {
        items += &actor(&format!("p{i:02}"), &format!("at = [{i}, 0, 0]\nleave = 1"));
        items += &actor(
            &format!("p{:02}", i + 40),
            &format!("at = [{i}, 100, 0]\nenter = 1"),
        );
    }
    let film = film(&scene(2.0, "cuts = [[0, \"c\"], [1, \"d\"]]", &items));
    for t in 0..100 {
        for record in [at(&film, t), film.sample(t as f32 + 0.5).expect("between")] {
            assert_eq!(record.actors.len(), 40, "tick {t}");
            for a in &record.actors {
                let north = enu(a).y;
                assert!(
                    north.abs() < 0.01 || (north - 100.0).abs() < 0.01,
                    "tick {t}: {north}"
                );
            }
        }
    }
}

fn still(n: usize, extra: &str) -> String {
    (0..n)
        .map(|i| actor(&format!("p{i:02}"), &format!("at = [{i}, 0, 0]\n{extra}")))
        .collect()
}

#[test]
fn slot_63_is_drawn() {
    let film = film(&scene(1.0, "", &still(62, "")));
    assert_eq!(at(&film, 10).actors.len(), 62);
}

#[test]
fn too_many_things_name_the_scene_and_time() {
    assert_eq!(
        refusal(&scene(1.0, "", &still(63, ""))),
        [
            "error: scene a, 0 s: too many things at once (a film holds 62 beside its cameras, \
          or fewer when an actor with a camera inside enters late)"
        ]
    );
}

/// Cameras `i0` to `i2`, inside the actors `p70` to `p72`.
const RIDERS: &str = "[scenes.a.cameras.i0]\non = \"p70\"\ninside = true\n\
    [scenes.a.cameras.i1]\non = \"p71\"\ninside = true\n\
    [scenes.a.cameras.i2]\non = \"p72\"\ninside = true\n";

#[test]
fn late_riders_still_find_a_low_slot() {
    let mut items = RIDERS.to_owned() + &still(50, "");
    for i in 50..60 {
        items += &actor(&format!("p{i:02}"), "at = [0, 1, 0]\nleave = 1");
    }
    for i in 70..73 {
        items += &actor(&format!("p{i:02}"), "at = [0, 2, 0]\nenter = 1");
    }
    let film = film(&scene(
        2.0,
        "cuts = [[0, \"c\"], [1, \"i0\"], [1.4, \"i1\"], [1.7, \"i2\"]]",
        &items,
    ));
    assert_eq!(at(&film, 60).actors.len(), 53);
    assert_eq!(cuts(&film), [50, 70, 85]);
}

#[test]
fn a_shot_from_one_actor_to_another_cuts() {
    let items = RIDERS.to_owned()
        + &actor("p70", "at = [0, 0, 1]\nleave = 1")
        + &actor("p71", "at = [0, 9, 1]\nenter = 1")
        + &actor("p72", "at = [0, 9, 1]");
    let film = film(&scene(2.0, "cuts = [[0, \"i0\"], [1, \"i1\"]]", &items));
    assert_eq!(cuts(&film), [50]);
    let eye = at(&film, 60).camera.eye;
    assert!((eye[2] + 9.0).abs() < 0.01, "{eye:?}");
}

#[test]
fn a_new_scene_from_inside_an_actor_still_cuts() {
    let text = scene(
        1.0,
        "cuts = [[0, \"i0\"]]",
        &(RIDERS.to_owned()
            + &actor("p70", "at = [0, 0, 1]")
            + &actor("p71", "at = [0, 9, 1]")
            + &actor("p72", "at = [0, 9, 1]")),
    )
    .replace("order = [\"a\"]", "order = [\"a\", \"a\"]");
    let film = film(&text);
    assert_eq!(film.total_ticks(), 100);
    assert_eq!(cuts(&film), [50]);
}

#[test]
fn an_explosions_slot_is_handed_on_clean() {
    let film = film(&scene(
        2.0,
        "explosions = [{ t = 0, size = 1, at = [0, 0, 1] }]",
        &actor("p00", "at = [0, 0, 0]\nenter = 1"),
    ));
    assert_eq!(
        of_shape(&at(&film, 20), 0x105)[0].joint_angles_bam,
        [(0, 40960)]
    );
    let after = at(&film, 60);
    assert_eq!(after.actors.len(), 1);
    assert!(after.actors[0].joint_angles_bam.is_empty());
}

#[test]
fn explosions_last_32_ticks() {
    let film = film(&scene(
        2.0,
        "explosions = [{ t = 0.2, size = 8, at = [0, 0, 1] }]",
        "",
    ));
    assert!(at(&film, 9).actors.is_empty());
    assert_eq!(of_shape(&at(&film, 10), 0x10C)[0].joint_angles_bam, []);
    assert_eq!(
        of_shape(&at(&film, 40), 0x10C)[0].joint_angles_bam,
        [(0, 61440)]
    );
    assert_eq!(of_shape(&at(&film, 41), 0x10C).len(), 1);
    assert!(at(&film, 42).actors.is_empty());
}

#[test]
fn the_sun_passes_midnight() {
    let film = film(&scene(2.0, "sun = [[0, 170], [2, 190]]", ""));
    for t in 0..=100 {
        let sky = f64::from(at(&film, t).palette.sky) * 360.0 / 65536.0;
        assert!((sky - 180.0).abs() < 10.1, "tick {t}: {sky}");
    }
}

#[test]
fn the_propeller_never_turns_back() {
    let document = document(&scene(120.0, "", ""));
    let mut last = 0;
    let mut wraps = 0;
    for slice in document.slices() {
        for op in slice.ops() {
            if let Op::VarSet { var: 10, value } = *op {
                if value < last {
                    assert_eq!(slice.tick_duration(), 0);
                    assert_eq!((last - value) % 256, 0);
                    wraps += 1;
                }
                last = value;
            }
        }
    }
    assert_eq!(wraps, 2);
}

#[test]
fn a_still_actor_takes_no_interp() {
    let document = document(&scene(
        1.0,
        "",
        &actor("p00", "at = [0, 0, 0]\nheading = 9"),
    ));
    let interps: Vec<u8> = document
        .slices()
        .iter()
        .flat_map(stunt_core::flm::Slice::ops)
        .filter_map(|op| match op {
            Op::Interp(i) => Some(i.slot),
            _ => None,
        })
        .collect();
    assert!(!interps.contains(&63), "{interps:?}");
}

#[test]
fn sounds_keep_their_flags() {
    let film = film(&scene(2.0, "sounds = [[0.5, \"bang\"], [1, \"hum\"]]", ""));
    let cues = film.cues_between(0, 101);
    let found: Vec<(u32, u16, u8, bool, f32)> = cues
        .iter()
        .map(|c| (c.tick, c.sample_id, c.channel, c.looped, c.volume))
        .collect();
    assert_eq!(
        found,
        [(25, 0xC319, 1, false, 0.6), (50, 0xC318, 0, true, 0.22)]
    );
}

#[test]
fn a_caption_ends_with_its_scene() {
    let text = "format_version = 1\ntitle = \"t\"\norder = [\"a\", \"b\", \"a\", \"c\"]\n\
        [scenes.a]\nlength = 1\ncuts = [[0, \"c\"]]\ncaptions = [[0.5, \"one\", \"two\"]]\n\
        [scenes.a.cameras.c]\nat = [0, 0, 1]\n\
        [scenes.b]\nlength = 1\ncuts = [[0, \"c\"]]\ncaptions = [[0, \"three\"], [0.5]]\n\
        [scenes.b.cameras.c]\nat = [0, 0, 1]\n\
        [scenes.c]\nlength = 1\ncuts = [[0, \"c\"]]\n\
        [scenes.c.cameras.c]\nat = [0, 0, 1]\n";
    let film = film(text);
    let shown = |t: f32| film.credits_at(t).map(|c| c.first.clone());
    assert_eq!(shown(24.0), None);
    assert_eq!(shown(25.0), Some(b"one".to_vec()));
    assert_eq!(shown(50.0), Some(b"three".to_vec()));
    assert_eq!(shown(75.0), None);
    assert_eq!(shown(140.0), Some(b"one".to_vec()));
    assert_eq!(shown(150.0), None);
}

#[test]
fn bullets_stop_at_sea_level() {
    let film = film(&scene(
        4.0,
        "guns = [{ from = \"p00\", start = 0, stop = 0, per_second = 8 }]",
        &actor("p00", "at = [0, 0, 46.4]\npitch = -30"),
    ));
    // 92.8 m/s down at 30 degrees falls 46.4 m in a second.
    let bullet = at(&film, 25);
    let found = enu(of_shape(&bullet, 0x101)[0]);
    assert!((found.z - 23.2).abs() < 0.05, "{found}");
    assert_eq!(of_shape(&at(&film, 49), 0x101).len(), 1);
    assert!(of_shape(&at(&film, 51), 0x101).is_empty());
}

#[test]
fn no_bullet_leaves_at_the_scenes_end() {
    // Played twice, so there is a tick after the first scene's end to look at.
    let text = scene(
        1.0,
        "guns = [{ from = \"p00\", start = 0.5, stop = 1, per_second = 2 }]",
        &actor("p00", "at = [0, 0, 100]"),
    )
    .replace("order = [\"a\"]", "order = [\"a\", \"a\"]");
    let film = film(&text);
    assert_eq!(of_shape(&at(&film, 49), 0x101).len(), 1);
    assert!(of_shape(&at(&film, 60), 0x101).is_empty());
}

#[test]
fn moving_a_mark_moves_everything_on_it() {
    /// The first tick the explosion is drawn, the sound's, the last bullet's and the
    /// truck's last.
    fn moments(film: &FilmTimeline) -> [u32; 4] {
        let ticks = 0..film.total_ticks();
        let explosion = ticks
            .clone()
            .find(|&t| !of_shape(&at(film, t), 0x107).is_empty());
        let bullet = ticks.clone().rev().find(|&t| {
            let record = at(film, t);
            let camel = of_shape(&record, 0x7F19).first().map(|a| enu(a));
            of_shape(&record, 0x101)
                .iter()
                .any(|b| camel.is_some_and(|c| enu(b).abs_diff_eq(c, 0.01)))
        });
        let truck = ticks
            .rev()
            .find(|&t| !of_shape(&at(film, t), 0x4150).is_empty());
        [
            explosion.expect("explosion"),
            film.cues_between(0, 400)[0].tick,
            bullet.expect("bullet"),
            truck.expect("truck"),
        ]
    }
    let before = moments(&film(BARN_RUN));
    let after = moments(&film(&edited(&[("hit = 5.5", "hit = 6.5")])));
    assert_eq!(after.map(|t| t - 50), before);
}

#[test]
fn the_same_script_gives_the_same_bytes() {
    let bytes = |_| document(BARN_RUN).to_bytes().expect("encodes");
    assert_eq!(bytes(0), bytes(1));
}

#[test]
fn a_film_over_an_hour_is_refused() {
    assert_eq!(
        refusal(&scene(3600.5, "", "")),
        ["error: order: the film is 3600.5 s long; stuntreel builds at most 3600 s"]
    );
}

#[test]
fn a_computed_position_past_the_range_is_refused() {
    let items = actor("p00", "at = [32000, 0, 0]") + &actor("p01", "on = \"p00\"\nright = 900");
    assert_eq!(
        refusal(&scene(1.0, "", &items)),
        ["error: scene a, actor p01: 32900 m is past the 32767 m a film can hold"]
    );
}

#[test]
fn an_error_stops_the_build() {
    let found = refusal(&edited(&[("watch = \"truck\"", "watch = \"cammel\"")]));
    assert_eq!(
        found,
        ["error: scene attack, camera wide, watch: no actor called \"cammel\""]
    );
}

#[test]
fn guns_count_from_the_tick_their_start_rounds_to() {
    // 0.509 s is tick 25, so at 8 a second the next bullet is at 0.625 s: tick 31.
    let film = film(&scene(
        1.0,
        "guns = [{ from = \"p00\", start = 0.509, stop = 0.7, per_second = 8 }]",
        &actor("p00", "at = [0, 0, 100]"),
    ));
    assert_eq!(of_shape(&at(&film, 31), 0x101).len(), 2);
}

#[test]
fn a_missing_or_relative_angle_takes_its_default() {
    let items = actor("p00", "at = [0, 0, 100]\nheading = 90\npitch = 30")
        // A rider's angles are its actor's when it gives none, and add to them when it does.
        + &actor("p01", "on = \"p00\"\nahead = 5")
        + &actor("p02", "on = \"p00\"\nright = 5\nheading = 180")
        // A follower takes the heading and stays level.
        + &actor("p03", "follow = \"p00\"\nright = 9")
        // Standing still, a path faces the way of its nearest movement: east, then south.
        + &actor(
            "p04",
            "path = [[0, 0, 0, 1], [1, 0, 0, 1], [2, 10, 0, 1], [3, 10, 0, 1], [4, 10, -10, 1]]",
        )
        // With no movement at all, north.
        + &actor("p05", "path = [[0, 50, 0, 1]]")
        // A follower's own heading is a compass heading, not added to its actor's.
        + &actor("p06", "follow = \"p00\"\nright = -9\nheading = 180");
    let film = film(&scene(5.0, "", &items));
    let record = at(&film, 25);
    let facing = |east: f64, north: f64, up: f64| {
        let place = DVec3::new(east, north, up);
        let found = record
            .actors
            .iter()
            .find(|a| enu(a).distance(place) < 0.01)
            .unwrap_or_else(|| panic!("nothing at {place}"));
        nose(found)
    };
    let (level, rise) = (30f64.to_radians().cos(), 0.5);
    let near = |a: DVec3, b: DVec3| assert!(a.abs_diff_eq(b, 2e-3), "{a} is not {b}");
    near(facing(0.0, 0.0, 100.0), DVec3::new(level, 0.0, rise));
    near(
        facing(5.0 * level, 0.0, 102.5),
        DVec3::new(level, 0.0, rise),
    );
    near(facing(0.0, -5.0, 100.0), DVec3::new(-level, 0.0, -rise));
    near(facing(0.0, -9.0, 100.0), DVec3::X);
    near(facing(0.0, 0.0, 1.0), DVec3::X);
    near(facing(50.0, 0.0, 1.0), DVec3::Y);
    near(facing(0.0, 9.0, 100.0), DVec3::NEG_Y);
    // Past the middle of the stop, the movement still to come is the nearer one.
    let later = at(&film, 140);
    let found = later
        .actors
        .iter()
        .find(|a| enu(a).distance(DVec3::new(10.0, 0.0, 1.0)) < 0.01)
        .expect("the path's actor");
    near(nose(found), DVec3::NEG_Y);
}

#[test]
fn zoom_and_the_scenes_values_reach_the_film() {
    let text = scene(
        2.0,
        "brightness = [[0, 0], [2, 1]]\ncolour = 0.5\ngear = [[0, 0], [2, 90]]\nspin = [[0, 0], [2, 90]]",
        "",
    )
    .replace("at = [0, -100, 10]", "at = [0, -100, 10]\nzoom = [[0, 1], [2, 3]]");
    let film = film(&text);
    let record = at(&film, 50);
    assert_eq!(record.camera.lens, 16_384);
    assert_eq!(record.palette.brightness, 16_384);
    assert_eq!(record.palette.saturation, 16_384);
    assert_eq!(record.bank.var12, 8192);
    // 45 degrees in 256ths of a turn.
    assert_eq!(record.bank.var10, 32);
}

#[test]
fn what_hangs_on_a_gone_actor_stays_where_it_was() {
    let items = actor("p00", "path = [[0, 0, 0, 50], [2, 100, 0, 50]]\nleave = 1")
        + &actor("p01", "on = \"p00\"\nup = 3");
    let film = film(&scene(
        2.0,
        "explosions = [{ t = 1.5, size = 1, on = \"p00\" }]",
        &items,
    ));
    let record = at(&film, 80);
    let rider = record.actors.iter().find(|a| a.shape_id == 0x4150);
    let gone = DVec3::new(50.0, 0.0, 50.0);
    assert!(enu(rider.expect("the rider")).distance(gone + 3.0 * DVec3::Z) < 0.01);
    assert!(enu(of_shape(&record, 0x105)[0]).distance(gone) < 0.01);
}
