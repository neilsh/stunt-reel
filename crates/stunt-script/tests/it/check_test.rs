//! Each rule, as an edit of the example and the line it draws.

use stunt_script::{Names, check, load};

use super::{BARN_RUN, edited, lines};

/// The example's own warning.
const TRUCK: &str =
    "warning: scene attack, camera wide: truck is not there from hit (5.5 s) to 8 s of its shot";

const CUTS: &str = r#"[[0, "chase"], [3, "wide"]]"#;
const SOUNDS: &str = r#"sounds = [["hit", "bang"]]"#;
const PATH: &str = "[[0, 0, -160, 30], [5, 0, -25, 6], [6, 0, 10, 8], [8, 0, 70, 35]]";

/// Adds `rows` to the `attack` scene's own table.
fn in_scene(rows: &str) -> (&'static str, String) {
    ("length = 8\n", format!("length = 8\n{rows}\n"))
}

#[test]
fn the_example_has_one_warning() {
    assert_eq!(lines(BARN_RUN), [TRUCK]);
}

/// Each edit draws its line.
fn draws(table: &[(&str, &str, &str)]) {
    for &(from, to, line) in table {
        let found = lines(&edited(&[(from, to)]));
        assert!(
            found.iter().any(|l| l == line),
            "{to:?} gives {found:#?}, not {line:?}"
        );
    }
}

/// Each edit draws nothing but the example's warning.
fn accepts(table: &[(&str, &str)]) {
    for &(from, to) in table {
        let found: Vec<String> = lines(&edited(&[(from, to)]))
            .into_iter()
            .filter(|l| l != TRUCK)
            .collect();
        assert!(found.is_empty(), "{to:?} gives {found:#?}");
    }
}

#[test]
fn names_must_exist() {
    draws(&[
        (
            "watch = \"truck\"",
            "watch = \"cammel\"",
            "error: scene attack, camera wide, watch: no actor called \"cammel\"",
        ),
        (
            "[3, \"wide\"]",
            "[3, \"wide2\"]",
            "error: scene attack, cuts: no camera called \"wide2\"",
        ),
        (
            "\"hit\", \"bang\"",
            "\"hit\", \"bong\"",
            "error: scene attack, sounds: no sound called \"bong\"",
        ),
        (
            "t = \"hit\"",
            "t = \"hitt\"",
            "error: scene attack, explosions: no mark called \"hitt\"",
        ),
        (
            "origin = \"field\"",
            "origin = \"feild\"",
            "error: scene attack, origin: no place called \"feild\"",
        ),
        (
            "order = [\"attack\"]",
            "order = [\"atack\"]",
            "error: order: no scene called \"atack\"",
        ),
        (
            "order = [\"attack\"]",
            "order = []",
            "error: order: names no scene",
        ),
        (
            "[scenes.attack.actors.truck]",
            "[scenes.attack.actors.biplane]\nat = [0, 0, 1]\n[scenes.attack.actors.truck]",
            "error: scene attack, actor biplane: not in the cast",
        ),
        (
            "follow = \"camel\"",
            "follow = \"kite\"",
            "error: scene attack, camera chase, follow: no actor called \"kite\"",
        ),
        (
            "from = \"camel\"",
            "from = \"kite\"",
            "error: scene attack, guns: no actor called \"kite\"",
        ),
    ]);
}

#[test]
fn times_are_in_order_and_inside_the_scene() {
    draws(&[
        (
            CUTS,
            r#"[[3, "chase"]]"#,
            "error: scene attack, cuts: the first cut is at 3 s, not 0",
        ),
        (
            CUTS,
            r#"[[0, "chase"], [3, "wide"], [3.003, "chase"]]"#,
            "error: scene attack, cuts: two cuts at 3.003 s",
        ),
        (CUTS, "[]", "error: scene attack, cuts: has no rows"),
        (
            PATH,
            "[[6, 0, 10, 8], [5, 0, -25, 6]]",
            "error: scene attack, actor camel, path: the row at 5 s comes after the row at 6 s but is not later",
        ),
        (
            PATH,
            "[[9, 0, 10, 8]]",
            "error: scene attack, actor camel, path: 9 s is after the scene's end at 8 s",
        ),
        (
            SOUNDS,
            r#"sounds = [[-1, "bang"]]"#,
            "error: scene attack, sounds: -1 s is before the scene's start",
        ),
        (
            SOUNDS,
            r#"sounds = [[7.995, "bang"]]"#,
            "error: scene attack, sounds: 7.995 s is not before the scene's end at 8 s",
        ),
        (
            SOUNDS,
            r#"sounds = [[6, "bang"], [5, "bang"]]"#,
            "error: scene attack, sounds: the row at 5 s comes after the row at 6 s but is earlier",
        ),
        (
            SOUNDS,
            r#"sounds = [["hit", "bang"], [5.5, "bang"]]"#,
            "error: scene attack, sounds: two sounds on channel 1 at 5.5 s",
        ),
        (
            "leave = \"hit\"",
            "enter = 6\nleave = \"hit\"",
            "error: scene attack, actor truck: enters at 6 s, after it leaves at hit (5.5 s)",
        ),
        (
            "leave = \"hit\"",
            "enter = 8",
            "error: scene attack, actor truck, enter: 8 s is not before the scene's end at 8 s",
        ),
        (
            "hit = 5.5",
            "hit = 9",
            "error: scene attack, marks, hit: 9 s is after the scene's end at 8 s",
        ),
        (
            "length = 8\n",
            "length = 0.001\n",
            "error: scene attack, length: 0.001 s is shorter than one tick (0.02 s)",
        ),
    ]);
    accepts(&[
        ("leave = \"hit\"", "enter = 1\nleave = 8"),
        (CUTS, r#"[[0, "chase"], [7.98, "chase"]]"#),
    ]);
}

#[test]
fn a_position_has_one_source() {
    draws(&[
        (
            "[scenes.attack.actors.camel]\npath",
            "[scenes.attack.actors.camel]\nbank = 0\n# path",
            "error: scene attack, actor camel: needs one of at, path, on or follow",
        ),
        (
            "[scenes.attack.actors.camel]\npath",
            "[scenes.attack.actors.camel]\nat = [0, 0, 1]\npath",
            "error: scene attack, actor camel: has both at and path",
        ),
        (
            "at = [0, 0, 0.5]",
            "at = [0, 0, 0.5]\nright = 1",
            "error: scene attack, actor truck: right is only for on and follow",
        ),
        (
            "follow = \"camel\"",
            "follow = \"camel\"\norigin = \"field\"",
            "error: scene attack, camera chase: origin is only for at and path",
        ),
        (
            "heading = 90",
            "heading = \"path\"",
            "error: scene attack, actor truck, heading: \"path\" needs a path",
        ),
        (
            "path = [[0, 0, -160, 30]",
            "path = []\nheading = [[0, 0]] #",
            "error: scene attack, actor camel, path: has no rows",
        ),
    ]);
    accepts(&[
        (
            "heading = 90",
            "heading = [[0, 350], [2, 370]]\npitch = 5\nbank = -5",
        ),
        (
            "[scenes.attack.actors.camel]\npath",
            "[scenes.attack.actors.camel]\nheading = \"path\"\norigin = \"field\"\npath",
        ),
    ]);
}

#[test]
fn an_actor_does_not_hang_on_itself() {
    let cast = (
        "[cast]\n",
        "[cast]\na = \"0x4150\"\nb = \"0x4150\"\nc = \"0x4150\"\n",
    );
    let actors = (
        "[scenes.attack.actors.truck]",
        "[scenes.attack.actors.a]\non = \"b\"\n[scenes.attack.actors.b]\nfollow = \"a\"\n\
         [scenes.attack.actors.c]\non = \"a\"\n[scenes.attack.actors.truck]",
    );
    assert_eq!(
        lines(&edited(&[cast, actors])),
        [
            TRUCK,
            "error: scene attack, actor a: hangs on itself through b"
        ]
    );
    draws(&[(
        "at = [0, 0, 0.5]",
        "on = \"truck\"",
        "error: scene attack, actor truck: hangs on itself",
    )]);
}

#[test]
fn numbers_a_film_cannot_hold_are_named() {
    draws(&[
        (
            "zoom = 1.2",
            "zoom = 9",
            "error: scene attack, camera wide, zoom: 9 is outside 0.05 to 7.99",
        ),
        (
            "[5, 0, -25, 6]",
            "[5, 0, nan, 6]",
            "error: scene attack, actor camel, path: nan is not a number a film can hold",
        ),
        (
            "[5, 0, -25, 6]",
            "[5, 0, 40000, 6]",
            "error: scene attack, actor camel, path: 37440 m is past the 32767 m a film can hold",
        ),
        (
            "[5, 0, -25, 6]",
            "[5, 0, -25, 40000]",
            "error: scene attack, actor camel, path: 40000 m is past the 32767 m a film can hold",
        ),
        (
            "field = [3180, -2560]",
            "field = [inf, 0]",
            "error: places, field: inf is not a number a film can hold",
        ),
        (
            "heading = 90",
            "heading = nan",
            "error: scene attack, actor truck, heading: nan is not a number a film can hold",
        ),
        (
            "length = 8\n",
            "length = inf\n",
            "error: scene attack, length: inf is not a number a film can hold",
        ),
    ]);
}

#[test]
fn casts_and_sounds() {
    draws(&[
        (
            "\"Sopwith Camel 0x7F19\"",
            "\"Sopwith Camel\"",
            "error: cast, camel: no id such as 0x7F19 at the end of \"Sopwith Camel\"",
        ),
        (
            "0x7F19\"",
            "0x7FFF\"",
            "warning: cast, camel: no model 0x7FFF in the open models; it draws as a box",
        ),
        (
            "gain = 0.6",
            "gain = 0.5",
            "error: sounds, bang, gain: 0.5 is not 0.22, 0.36, 0.6 or 1.0",
        ),
        (
            "channel = 1",
            "channel = 2",
            "error: sounds, bang, channel: 2 is not 0 or 1",
        ),
        (
            "0xC319\"",
            "0xC3FF\"",
            "warning: sounds, bang, sample: no sample 0xC3FF in the sound table",
        ),
        (
            " 0xC319\"",
            "\"",
            "error: sounds, bang, sample: no id such as 0xC319 at the end of \"Explosion#7\"",
        ),
    ]);
    accepts(&[
        ("gain = 0.6, channel = 1", "gain = 1, loop = true"),
        ("gain = 0.6", "gain = 0.22"),
        ("gain = 0.6", "gain = 0.36"),
    ]);
}

#[test]
fn guns_and_explosions() {
    const GUN: &str = "from = \"camel\", start = 3.5, stop = \"hit\"";
    draws(&[
        (
            "per_second = 8",
            "per_second = 21",
            "error: scene attack, guns: per_second 21 is not above 0 and at most 20",
        ),
        (
            "per_second = 8",
            "per_second = 0",
            "error: scene attack, guns: per_second 0 is not above 0 and at most 20",
        ),
        (
            "start = 3.5",
            "start = 6",
            "error: scene attack, guns: starts at 6 s, after it stops at hit (5.5 s)",
        ),
        (
            GUN,
            "from = \"truck\", start = 3.5, stop = 5.6",
            "error: scene attack, guns: truck is not there from 3.5 s to 5.6 s",
        ),
        (
            "size = 3",
            "size = 9",
            "error: scene attack, explosions: size 9 is not 1 to 8",
        ),
        (
            ", at = [0, 0, 1]",
            "",
            "error: scene attack, explosions: needs one of at or on",
        ),
        (
            "at = [0, 0, 1] }",
            "at = [0, 0, 1], on = \"truck\" }",
            "error: scene attack, explosions: has both at and on",
        ),
        (
            "at = [0, 0, 1] }",
            "on = \"truck\", origin = \"field\" }",
            "error: scene attack, explosions: origin is only for at",
        ),
    ]);
    accepts(&[
        ("per_second = 8", "per_second = 20"),
        ("size = 3", "size = 8"),
        ("at = [0, 0, 1] }", "on = \"truck\" }"),
        ("at = [0, 0, 1] }", "at = [0, 0, 1], origin = \"field\" }"),
    ]);
}

#[test]
fn captions_are_ascii_rows_in_order() {
    for (rows, line) in [
        (
            r#"captions = [[1, "café"]]"#,
            "error: scene attack, captions: 'é' in \"café\" is not printable ASCII",
        ),
        (
            r#"captions = [[1, "a"], [1]]"#,
            "error: scene attack, captions: the row at 1 s comes after the row at 1 s but is not later",
        ),
        (
            "captions = [[8]]",
            "error: scene attack, captions: 8 s is not before the scene's end at 8 s",
        ),
    ] {
        let (from, to) = in_scene(rows);
        draws(&[(from, &to, line)]);
    }
    let (from, to) = in_scene(r#"captions = [[1, "Look out!"], [2, "Two", "lines"], [3]]"#);
    accepts(&[(from, &to)]);
}

#[test]
fn scene_values_have_ranges() {
    for (rows, line) in [
        (
            "brightness = 2",
            "error: scene attack, brightness: 2 is not 0 to 1",
        ),
        (
            "colour = [[0, -0.5]]",
            "error: scene attack, colour: -0.5 is not 0 to 1",
        ),
        (
            "sun = 361",
            "error: scene attack, sun: 361 is not -360 to 360",
        ),
        (
            "gear = 360",
            "error: scene attack, gear: 360 is not from 0 to below 360",
        ),
        (
            "spin = -1",
            "error: scene attack, spin: -1 is not 0 or more",
        ),
        (
            "spin = [[0, 90], [1, 0]]",
            "error: scene attack, spin: falls from 90 to 0",
        ),
        (
            "spin = [[0, 0], [1, 36001]]",
            "error: scene attack, spin: rises faster than 36000 degrees a second",
        ),
        ("sun = []", "error: scene attack, sun: has no rows"),
    ] {
        let (from, to) = in_scene(rows);
        draws(&[(from, &to, line)]);
    }
    let (from, to) = in_scene(
        "brightness = 0\ncolour = [[0, 1], [8, 0]]\nsun = [[0, 170], [8, 190]]\n\
         gear = 359\nspin = [[0, 0], [1, 36000]]",
    );
    accepts(&[(from, &to)]);
}

#[test]
fn cameras_need_their_actors() {
    let inside = "[scenes.attack.cameras.wide]\non = \"truck\"\ninside = true\n#";
    let wide = "[scenes.attack.cameras.wide]\nat = [7, 9, 1.5]\nwatch = \"truck\"\n";
    draws(&[
        (
            wide,
            inside,
            "error: scene attack, camera wide: truck is not there from hit (5.5 s) to 8 s of its shot",
        ),
        (
            "leave = \"hit\"",
            "enter = 4",
            "warning: scene attack, camera wide: truck is not there from 3 s to 4 s of its shot",
        ),
        (
            "leave = \"hit\"",
            "leave = 2",
            "warning: scene attack, camera wide: truck is not there from 3 s to 8 s of its shot",
        ),
        (
            "watch = \"truck\"",
            "watch = \"truck\"\npitch = 0",
            "error: scene attack, camera wide: watch aims the camera, so it takes no pitch",
        ),
        (
            "watch = \"truck\"",
            "watch = \"truck\"\nheading = 0",
            "error: scene attack, camera wide: watch aims the camera, so it takes no heading",
        ),
        (
            "zoom = 1.2",
            "inside = true",
            "error: scene attack, camera wide: inside needs on",
        ),
        (
            "follow = \"camel\"",
            "on = \"camel\"\ninside = true",
            "error: scene attack, camera chase: inside takes no offsets, angles or watch",
        ),
    ]);
    let chase = "follow = \"camel\"\nahead = -7\nup = 1.5\nwatch = \"camel\"";
    accepts(&[(chase, "on = \"camel\"\ninside = true")]);
}

#[test]
fn a_scene_not_in_order_is_a_warning() {
    let text = format!(
        "{BARN_RUN}\n[scenes.spare]\nlength = 1\ncuts = [[0, \"c\"]]\n[scenes.spare.cameras.c]\nat = [0, 0, 1]\n"
    );
    assert_eq!(
        lines(&text),
        [
            "warning: scenes, spare: not in order, so it never plays",
            TRUCK
        ]
    );
}

#[test]
fn every_mistake_is_reported() {
    let text = edited(&[
        ("watch = \"truck\"", "watch = \"cammel\""),
        ("gain = 0.6", "gain = 0.5"),
        ("size = 3", "size = 9"),
    ]);
    assert_eq!(lines(&text).len(), 3, "{:#?}", lines(&text));
}

#[test]
fn without_names_every_id_is_unknown() {
    let script = load(BARN_RUN).expect("loads");
    let found = check(&script, &Names::default());
    assert_eq!(found.len(), 4, "{found:#?}");
}
