use super::*;
use std::path::Path;

fn parse(args: &[&str]) -> Result<CliConfig, clap::Error> {
    CliConfig::parse_from(args.iter().map(|a| (*a).to_string()))
}

#[test]
fn test_viewport_rows_needs_an_offscreen_render() {
    let Err(err) = parse(&["--viewport-rows", "185"]) else {
        panic!("a window run must reject --viewport-rows");
    };
    assert!(err.to_string().contains("--viewport-rows"), "{err}");
    let config = parse(&["--viewport-rows", "185", "--headless"]).expect("headless takes it");
    assert_eq!(config.viewport_rows, Some(185));
    parse(&["--viewport-rows", "185", "-o", "f.png"]).unwrap();
}

#[test]
fn test_sample_count_needs_out_dir_and_no_video() {
    parse(&["--sample-count", "5"]).unwrap_err();
    parse(&["--sample-count", "5", "--out-dir", "o", "--video", "v.mp4"]).unwrap_err();
    parse(&["--sample-count", "0", "--out-dir", "o"]).unwrap_err();
    parse(&["--fps", "0"]).unwrap_err();
    parse(&["--tick-range", "5..5"]).unwrap_err();
}

#[test]
fn test_ticks_parse_sorted_and_need_out_dir() {
    let config = parse(&["--at-ticks", "92, 48,92,1009", "--out-dir", "o"]).expect("parses");
    assert_eq!(config.tick_list, Some(vec![48, 92, 1009]));
    parse(&["--at-ticks", "48"]).unwrap_err();
    parse(&["--at-ticks", "4x", "--out-dir", "o"]).unwrap_err();
    parse(&["--at-ticks", "4", "--out-dir", "o", "--tick-range", "0..=2"]).unwrap_err();
}

#[test]
fn test_viewer_look_takes_out_dir_only_with_at_ticks() {
    let config = parse(&[
        "--look",
        "modern",
        "--at-ticks",
        "3,7",
        "--out-dir",
        "o",
        "--clouds",
    ])
    .expect("modern stills parse");
    assert_eq!(config.tick_list, Some(vec![3, 7]));
    parse(&["--look", "diagnostic", "--at-ticks", "3", "--out-dir", "o"]).unwrap();
    parse(&["--look", "modern", "--out-dir", "o"]).unwrap_err();
    parse(&["--look", "modern", "--out-dir", "o", "--sample-count", "4"]).unwrap_err();
    for store_only in [
        &["--bank-span-ticks", "3"][..],
        &["--rotor-arm-ticks", "3:solid"],
        &["--workers", "2"],
    ] {
        let mut args = vec!["--look", "modern", "--at-ticks", "3", "--out-dir", "o"];
        args.extend_from_slice(store_only);
        parse(&args).unwrap_err();
    }
}

#[test]
fn test_bank_span_ticks_parse_sorted_and_need_out_dir() {
    let config = parse(&["--bank-span-ticks", "40, 21,40", "--out-dir", "o"]).expect("parses");
    assert_eq!(config.bank_span_ticks, vec![21, 40]);
    let config = parse(&["--out-dir", "o"]).expect("parses");
    assert!(config.bank_span_ticks.is_empty());
    parse(&["--bank-span-ticks", "21"]).unwrap_err();
    parse(&["--bank-span-ticks", "2x", "--out-dir", "o"]).unwrap_err();
}

#[test]
fn test_rotor_arm_ticks_parse_sorted_refuse_two_arms_and_need_out_dir() {
    use stunt_core::scene::RotorArm;
    let config = parse(&[
        "--rotor-arm-ticks",
        "40:line, 21:solid,40:line",
        "--out-dir",
        "o",
    ])
    .expect("parses");
    assert_eq!(
        config.rotor_arm_ticks,
        vec![(21, RotorArm::Solid), (40, RotorArm::Line)]
    );
    assert!(
        parse(&["--out-dir", "o"])
            .expect("parses")
            .rotor_arm_ticks
            .is_empty()
    );
    parse(&["--rotor-arm-ticks", "21:line"]).unwrap_err();
    parse(&["--rotor-arm-ticks", "21:line,21:solid", "--out-dir", "o"]).unwrap_err();
    parse(&["--rotor-arm-ticks", "21:flecks", "--out-dir", "o"]).unwrap_err();
    parse(&["--rotor-arm-ticks", "21", "--out-dir", "o"]).unwrap_err();
}

#[test]
fn test_tick_range_is_zero_based_and_inclusive() {
    let span = |arg: &str| parse(&["--tick-range", arg]).map(|config| config.tick_span);
    assert_eq!(span("0..=0").expect("one tick"), Some(TickSpan::new(0, 0)));
    assert_eq!(span("3..=7").expect("parses"), Some(TickSpan::new(3, 7)));
    assert_eq!(span(" 3 ..= 7 ").expect("trims"), Some(TickSpan::new(3, 7)));
    assert_eq!(parse(&[]).expect("default").tick_span, None);
    for bad in ["3..7", "3..=", "..=7", "7..=3", "a..=b", "5", "-1..=3"] {
        assert!(span(bad).is_err(), "{bad} must be rejected");
    }
}

#[test]
fn test_frames_is_an_error_naming_tick_range() {
    for args in [
        &["--frames", "1..4"][..],
        &["--frames=1..4"],
        &["--frames"],
        &[
            "--out-dir",
            "o",
            "--frames",
            "1..1344",
            "--frame-step",
            "25",
        ],
    ] {
        let Err(err) = parse(args) else {
            panic!("{args:?}: --frames must be an error");
        };
        let text = err.to_string();
        assert!(text.contains("--tick-range A..=B"), "{args:?}: {text}");
    }
}

#[test]
fn test_help_lists_subcommands_and_keys() {
    let err = parse(&["--help"]).expect_err("help exits early");
    assert_eq!(err.kind(), ErrorKind::DisplayHelp);
    let text = err.to_string();
    assert!(
        text.contains("--viewport-rows") && text.contains("export-gltf"),
        "{text}"
    );
    assert!(text.contains("--tick-range"), "{text}");
    assert!(!text.contains("--frames "), "{text}");
    assert!(text.contains("Free-Cam"), "{text}");
}

#[test]
fn test_any_nonzero_width_parses() {
    let config = parse(&["--width", "100", "--headless"]).expect("unaligned width is fine");
    assert_eq!(config.width, 100);
    parse(&["--width", "0", "--headless"]).unwrap_err();
}

#[test]
fn test_software_only_reaches_the_render_options() {
    let default = parse(&["--headless"]).expect("default").render_options();
    assert!(!default.software_only, "the flag defaults off");
    let config = parse(&["--headless", "--software-only"]).expect("parses");
    assert_eq!(config.software_only, config.render_options().software_only);
    assert!(config.render_options().software_only);
    assert_eq!(
        config.render_options().clear_palette_index,
        config.clear_index
    );
}

#[test]
fn test_tick_range_and_sample_options_parse() {
    let config = CliConfig::parse_from(vec![
        "film.flm".to_string(),
        "--tick-range".to_string(),
        "1..=9".to_string(),
        "--frame-step".to_string(),
        "3".to_string(),
        "--sample-count".to_string(),
        "5".to_string(),
        "--out-dir".to_string(),
        "out".to_string(),
        "--fps".to_string(),
        "50".to_string(),
        "--sidata".to_string(),
        "data/SIDATA".to_string(),
    ])
    .expect("parse succeeds");

    assert_eq!(config.tick_span, Some(TickSpan::new(1, 9)));
    assert_eq!(config.frame_step, 3);
    assert_eq!(config.sample_count, Some(5));
    assert_eq!(config.fps, 50.0);
    assert_eq!(config.sidata_dir, Some(PathBuf::from("data/SIDATA")));

    CliConfig::parse_from(vec![
        "film.flm".to_string(),
        "--sample-count".to_string(),
        "5".to_string(),
    ])
    .unwrap_err();
}

#[test]
fn test_all_companion_autodiscovery() {
    let workspace_root = crate::test_support::workspace_root();
    let fixture_flm = workspace_root.join("tests/fixtures/synthetic_minimal.flm");
    let expected_all = workspace_root.join("tests/fixtures/synthetic_minimal.all");
    let config = CliConfig::parse_from(vec![
        fixture_flm.to_string_lossy().to_string(),
        "--headless".to_string(),
    ]);
    let cfg = config.expect("parse succeeds");
    assert!(cfg.all_path.is_some());
    assert_eq!(
        cfg.all_path.unwrap().to_string_lossy().to_ascii_lowercase(),
        expected_all.to_string_lossy().to_ascii_lowercase()
    );
    assert_eq!(cfg.clear_index, 233);
}

#[test]
fn test_flm_companion_autodiscovery_from_all() {
    let workspace_root = crate::test_support::workspace_root();
    let fixture_flm = workspace_root.join("tests/fixtures/synthetic_minimal.flm");
    let fixture_all = workspace_root.join("tests/fixtures/synthetic_minimal.all");
    let config = CliConfig::parse_from(vec![
        fixture_all.to_string_lossy().to_string(),
        "-o".to_string(),
        "out.png".to_string(),
    ]);
    let cfg = config.expect("parse succeeds");
    assert!(cfg.headless, "output_png implies headless");
    assert!(cfg.all_path.is_some());
    assert!(cfg.flm_path.is_some());
    assert_eq!(
        cfg.flm_path.unwrap().to_string_lossy().to_ascii_lowercase(),
        fixture_flm.to_string_lossy().to_ascii_lowercase()
    );
    assert_eq!(cfg.clear_index, 233);
}

#[test]
fn test_game_conflicts_with_an_archive() {
    let Err(err) = parse(&["film.flm", "--game", "game", "--all", "film.all"]) else {
        panic!("--game with --all must be rejected");
    };
    assert_eq!(err.kind(), ErrorKind::ArgumentConflict);
    let Err(err) = parse(&["film.flm", "film.all", "--game", "game"]) else {
        panic!("--game with a positional archive must be rejected");
    };
    assert!(err.to_string().contains("--game"), "{err}");
}

#[test]
fn test_game_plays_like_an_archive_without_looking_for_one() {
    let fixture_flm =
        crate::test_support::workspace_root().join("tests/fixtures/synthetic_minimal.flm");
    let cfg = parse(&[
        fixture_flm.to_str().expect("utf-8 path"),
        "--game",
        "game",
        "--headless",
    ])
    .expect("parse succeeds");
    assert_eq!(cfg.game_dir, Some(PathBuf::from("game")));
    assert_eq!(cfg.all_path, None, "the companion .ALL is not looked up");
    assert_eq!(cfg.clear_index, 233);
    let cfg = parse(&["--game", "game", "--clear-index", "7"]).expect("parse succeeds");
    assert_eq!(cfg.clear_index, 7);
    assert_eq!(parse(&[]).expect("default").clear_index, 180);
}

#[test]
fn test_report_memory_needs_an_offscreen_render() {
    let Err(err) = parse(&["--report-memory"]) else {
        panic!("a window run must reject --report-memory");
    };
    assert!(err.to_string().contains("--report-memory"), "{err}");
    assert!(!parse(&["--headless"]).unwrap().report_memory);
    assert!(
        parse(&["--headless", "--report-memory"])
            .unwrap()
            .report_memory
    );
    assert!(
        parse(&["--out-dir", "o", "--report-memory"])
            .unwrap()
            .report_memory
    );
}

#[test]
fn test_workers_split_only_a_whole_tick_out_dir_render() {
    assert_eq!(parse(&[]).expect("default").workers, 1);
    let config = parse(&["--workers", "4", "--out-dir", "o"]).expect("parses");
    assert_eq!((config.workers, config.shard), (4, None));
    parse(&["--workers", "0", "--out-dir", "o"]).unwrap_err();
    parse(&["--workers", "2"]).unwrap_err();
    parse(&["--workers", "2", "--out-dir", "o", "--video", "v.mp4"]).unwrap_err();
    parse(&["--workers", "2", "--out-dir", "o", "--sample-count", "5"]).unwrap_err();
    parse(&["--workers", "2", "--out-dir", "o", "--at-ticks", "3,90"]).expect("a tick list");
    // A worker writes its own store under the run's.
    let worker = parse(&["--workers", "2", "--out-dir", "o", "--shard", "1"]).expect("a worker");
    assert_eq!(
        worker.out_dir,
        Some(crate::workers::shard_dir(Path::new("o"), 1))
    );
    parse(&["--workers", "2", "--out-dir", "o", "--shard", "2"]).unwrap_err();
    parse(&["--shard", "0"]).unwrap_err();
}

#[test]
fn test_report_timing_needs_an_offscreen_render() {
    let Err(err) = parse(&["--report-timing"]) else {
        panic!("a window run must reject --report-timing");
    };
    assert!(err.to_string().contains("--report-timing"), "{err}");
    assert!(!parse(&["--headless"]).unwrap().report_timing);
    assert!(
        parse(&["--headless", "--report-timing"])
            .unwrap()
            .report_timing
    );
    assert!(
        parse(&["--out-dir", "o", "--report-timing"])
            .unwrap()
            .report_timing
    );
}

#[test]
fn test_look_defaults_to_mode13h_and_modern_reaches_the_render_options() {
    use stunt_render::Look;
    assert_eq!(
        parse(&["--headless", "x.FLM"])
            .unwrap()
            .render_options()
            .look,
        Look::Mode13h
    );
    let modern = parse(&["--look", "modern", "-o", "still.png", "x.FLM"]).expect("still");
    assert_eq!(modern.render_options().look, Look::Modern);
    parse(&["--look", "modern", "--video", "x.mp4", "x.FLM"]).expect("video");
    parse(&["--look", "modern", "x.FLM"]).expect("the window");
}

#[test]
fn test_the_render_store_refuses_the_modern_look() {
    for extra in [
        &["--out-dir", "d"][..],
        &["--out-dir", "d", "--sample-count", "3"],
        &["--out-dir", "d", "--workers", "2"],
    ] {
        let mut args = vec!["--look", "modern", "x.FLM"];
        args.extend_from_slice(extra);
        let error = parse(&args).expect_err("modern look with a render store");
        assert!(error.to_string().contains("--look modern"), "{error}");
    }
    parse(&["--look", "mode13h", "--out-dir", "d", "x.FLM"]).expect("store");
}

#[test]
fn test_the_diagnostic_look_reaches_the_render_options_and_refuses_the_render_store() {
    use stunt_render::Look;
    let still = parse(&["--look", "diagnostic", "-o", "still.png", "x.FLM"]).expect("still");
    assert_eq!(still.render_options().look, Look::Diagnostic);
    parse(&["--look", "diagnostic", "--video", "x.mp4", "x.FLM"]).expect("video");
    parse(&["--look", "diagnostic", "x.FLM"]).expect("the window");
    let error = parse(&["--look", "diagnostic", "--out-dir", "d", "x.FLM"])
        .expect_err("diagnostic look with a render store");
    assert!(error.to_string().contains("--look diagnostic"), "{error}");
    let error = parse(&["--look", "diagnostic", "--no-grade", "x.FLM"])
        .expect_err("--no-grade unfinishes the modern look");
    assert!(error.to_string().contains("--look modern"), "{error}");
}

#[test]
fn test_labels_are_on_in_the_diagnostic_look_and_no_labels_drops_them() {
    let labels = |args: &[&str]| parse(args).expect("parses").render_options().labels;
    assert!(labels(&["--look", "diagnostic", "-o", "s.png", "x.FLM"]));
    assert!(!labels(&[
        "--look",
        "diagnostic",
        "--no-labels",
        "-o",
        "s.png",
        "x.FLM"
    ]));
    assert!(!labels(&["--look", "modern", "x.FLM"]));
    assert!(!labels(&["x.FLM"]));
}

#[test]
fn test_no_labels_is_refused_without_the_diagnostic_look() {
    for look in [&[][..], &["--look", "mode13h"], &["--look", "modern"]] {
        let mut args = look.to_vec();
        args.extend_from_slice(&["--no-labels", "x.FLM"]);
        let error = parse(&args).expect_err("--no-labels without the diagnostic look");
        let message = error.to_string();
        assert!(
            message.contains("--no-labels") && message.contains("--look diagnostic"),
            "{message}"
        );
    }
}

#[test]
fn test_the_modern_finishes_are_on_by_default_and_each_no_flag_turns_one_off() {
    use stunt_render::{Atmosphere, Explosions, ModernEffects, Sparks};
    let effects = |args: &[&str]| parse(args).expect("parses").render_options().effects;
    let finished = ModernEffects {
        grade: true,
        vignette: false,
        cel: true,
        detail: true,
        antialias: true,
        bloom: true,
        sun_shadows: false,
        ambient_occlusion: false,
        lamp_lights: true,
        atmosphere: Atmosphere::Fade,
        clouds: false,
        smoke: Smoke::Billboards,
        explosions: Explosions::TexturedFacets,
        sparks: Sparks::DEFAULT,
        dust: true,
        sun: SunPreset::Film,
    };
    assert_eq!(
        effects(&["--look", "modern", "-o", "s.png", "x.FLM"]),
        finished
    );
    assert_eq!(
        effects(&["--look", "modern", "--no-grade", "-o", "s.png", "x.FLM"]),
        ModernEffects {
            grade: false,
            ..finished
        }
    );
    assert_eq!(
        effects(&["--look", "modern", "--no-cel", "--no-vignette", "x.FLM"]),
        ModernEffects {
            cel: false,
            ..finished
        }
    );
    assert_eq!(
        effects(&["--look", "modern", "--no-detail", "x.FLM"]),
        ModernEffects {
            detail: false,
            ..finished
        }
    );
    assert_eq!(
        effects(&["--look", "modern", "--no-bloom", "--no-antialias", "x.FLM"]),
        ModernEffects {
            bloom: false,
            antialias: false,
            ..finished
        }
    );
    assert_eq!(
        effects(&[
            "--look",
            "modern",
            "--no-grade",
            "--no-vignette",
            "--no-detail",
            "--no-bloom",
            "--video",
            "v.mp4",
            "x.FLM"
        ]),
        ModernEffects {
            antialias: true,
            cel: true,
            smoke: Smoke::Billboards,
            explosions: Explosions::TexturedFacets,
            dust: true,
            lamp_lights: true,
            sun: SunPreset::Film,
            ..ModernEffects::default()
        }
    );
}

#[test]
fn test_the_modern_finishes_are_off_in_the_other_looks() {
    use stunt_render::ModernEffects;
    let effects = |args: &[&str]| parse(args).expect("parses").render_options().effects;
    for look in [&[][..], &["--look", "mode13h"], &["--look", "diagnostic"]] {
        let mut args = look.to_vec();
        args.push("x.FLM");
        assert_eq!(effects(&args), ModernEffects::default(), "{look:?}");
    }
}

#[test]
fn test_explosions_default_to_textured_facets_in_the_modern_look_and_cels_elsewhere() {
    use stunt_render::Explosions;
    let explosions = |args: &[&str]| {
        parse(args)
            .expect("parses")
            .render_options()
            .effects
            .explosions
    };
    assert_eq!(
        explosions(&["--look", "modern", "x.FLM"]),
        Explosions::TexturedFacets
    );
    for (name, mode) in [
        ("textured-facets", Explosions::TexturedFacets),
        ("spheres", Explosions::Spheres),
        ("faceted", Explosions::Faceted),
        ("cels", Explosions::Cels),
    ] {
        assert_eq!(
            explosions(&["--look", "modern", "--explosions", name, "x.FLM"]),
            mode
        );
    }
    assert_eq!(explosions(&["x.FLM"]), Explosions::Cels);
    assert_eq!(
        explosions(&["--look", "diagnostic", "x.FLM"]),
        Explosions::Cels
    );
}

#[test]
fn test_smoke_draws_billboards_in_the_modern_look_unless_it_asks_otherwise() {
    use stunt_render::Smoke;
    let smoke = |args: &[&str]| parse(args).expect("parses").render_options().effects.smoke;
    assert_eq!(smoke(&["--look", "modern", "x.FLM"]), Smoke::Billboards);
    for (name, mode) in [
        ("cels", Smoke::Cels),
        ("particles", Smoke::Particles),
        ("billboards", Smoke::Billboards),
    ] {
        assert_eq!(smoke(&["--look", "modern", "--smoke", name, "x.FLM"]), mode);
    }
    assert_eq!(smoke(&["x.FLM"]), Smoke::Cels);
}

#[test]
fn test_lamp_lights_is_on_in_the_modern_look_unless_turned_off() {
    let on = |args: &[&str]| {
        parse(args)
            .expect("parses")
            .render_options()
            .effects
            .lamp_lights
    };
    assert!(on(&["--look", "modern", "x.FLM"]));
    assert!(!on(&["--look", "modern", "--no-lamp-lights", "x.FLM"]));
    assert!(!on(&["x.FLM"]));
    let error = parse(&["--no-lamp-lights", "x.FLM"]).expect_err("without --look modern");
    let message = error.to_string();
    assert!(
        message.contains("--no-lamp-lights") && message.contains("--look modern"),
        "{message}"
    );
}

#[test]
fn test_cel_shading_is_on_by_default_and_the_vignette_comes_back_without_it() {
    let effects = |extra: &[&str]| {
        let mut args = vec!["--look", "modern"];
        args.extend_from_slice(extra);
        args.push("x.FLM");
        parse(&args).expect("a modern render").effects
    };
    let cel = effects(&[]);
    assert!(cel.cel && !cel.vignette);
    assert_eq!(
        effects(&["--no-cel"]),
        ModernEffects {
            cel: false,
            vignette: true,
            ..cel
        }
    );
}

#[test]
fn test_the_finish_flags_are_refused_without_the_modern_look() {
    for flag in [
        "--no-grade",
        "--no-vignette",
        "--no-detail",
        "--no-antialias",
        "--no-bloom",
        "--no-cel",
        "--sun-shadows",
        "--ambient-occlusion",
        "--smoke=particles",
        "--explosions=spheres",
        "--scenery-detail=4",
    ] {
        for look in [&[][..], &["--look", "mode13h"], &["--look", "diagnostic"]] {
            let mut args = look.to_vec();
            args.extend_from_slice(&[flag, "x.FLM"]);
            let error = parse(&args).expect_err("an effect without the modern look");
            let message = error.to_string();
            let name = flag.split('=').next().unwrap_or(flag);
            assert!(
                message.contains(name) && message.contains("--look modern"),
                "{message}"
            );
        }
    }
}

#[test]
fn test_scenery_detail_is_thirty_two_by_default_in_the_modern_look_and_one_elsewhere() {
    let detail = |args: &[&str]| parse(args).expect("parses").scenery_detail;
    assert_eq!(
        detail(&["--look", "modern", "x.FLM"]),
        MODERN_SCENERY_DETAIL
    );
    assert_eq!(MODERN_SCENERY_DETAIL, 32);
    assert_eq!(
        detail(&["--look", "modern", "--scenery-detail", "1", "x.FLM"]),
        1
    );
    assert_eq!(detail(&["x.FLM"]), 1);
    assert_eq!(detail(&["--look", "diagnostic", "x.FLM"]), 1);
    parse(&["--look", "modern", "--scenery-detail", "0", "x.FLM"]).expect_err("0 is below 1");
}

#[test]
fn test_detail_window_needs_the_modern_look_and_an_offscreen_render() {
    let windows = |args: &[&str]| parse(args).map(|config| config.detail_window);
    let modern = ["--look", "modern", "--headless", "x.FLM"];
    assert_eq!(windows(&modern).expect("parses"), None);
    let asked = [&["--detail-window", "500"], &modern[..]].concat();
    assert_eq!(windows(&asked).expect("parses"), Some(500));
    windows(&["--detail-window", "500", "--headless", "x.FLM"]).expect_err("Mode 13h");
    windows(&["--detail-window", "500", "--look", "modern", "x.FLM"]).expect_err("a window");
    let zero = [&["--detail-window", "0"], &modern[..]].concat();
    windows(&zero).expect_err("0 ticks");
}

#[test]
fn test_antialias_is_on_by_default_in_the_modern_look_only() {
    let antialias = |args: &[&str]| {
        parse(args)
            .expect("parses")
            .render_options()
            .effects
            .antialias
    };
    assert!(antialias(&["--look", "modern", "-o", "s.png", "x.FLM"]));
    assert!(antialias(&[
        "--look", "modern", "--video", "v.mp4", "x.FLM"
    ]));
    assert!(!antialias(&[
        "--look",
        "modern",
        "--no-antialias",
        "-o",
        "s.png",
        "x.FLM"
    ]));
    assert!(!antialias(&["-o", "s.png", "x.FLM"]));
    assert!(!antialias(&["--look", "mode13h", "x.FLM"]));
    assert!(!antialias(&["--look", "diagnostic", "x.FLM"]));
}

#[test]
fn test_the_render_store_still_refuses_the_modern_look_with_effects() {
    let error = parse(&[
        "--look",
        "modern",
        "--no-grade",
        "--no-vignette",
        "--out-dir",
        "d",
        "x.FLM",
    ])
    .expect_err("modern look with a render store");
    assert!(error.to_string().contains("--look modern"), "{error}");
}

#[test]
fn test_output_png_is_refused_with_out_dir_or_video() {
    let Err(err) = parse(&["-o", "f.png", "--out-dir", "o"]) else {
        panic!("-o with --out-dir must be rejected");
    };
    assert!(err.to_string().contains("-o writes one PNG"), "{err}");
    assert!(err.to_string().contains("--out-dir"), "{err}");
    let Err(err) = parse(&["-o", "f.png", "--video", "v.mp4"]) else {
        panic!("-o with --video must be rejected");
    };
    assert!(err.to_string().contains("--video"), "{err}");
    parse(&["-o", "f.png", "--headless"]).expect("-o alone is a still");
}

#[test]
fn test_sod_is_refused_with_all_or_game() {
    let Err(err) = parse(&["--sod", "m.sod", "--all", "film.all"]) else {
        panic!("--sod with --all must be rejected");
    };
    assert!(err.to_string().contains("--sod"), "{err}");
    assert!(err.to_string().contains("--all"), "{err}");
    let Err(err) = parse(&["--sod", "m.sod", "--game", "game"]) else {
        panic!("--sod with --game must be rejected");
    };
    assert!(err.to_string().contains("--game"), "{err}");
    parse(&["--sod", "m.sod", "--headless"]).expect("--sod alone is a loose model");
}

#[test]
fn test_fps_has_a_ceiling_of_1000() {
    let Err(err) = parse(&["--fps", "1e9", "--out-dir", "o", "--video", "v.mp4"]) else {
        panic!("--fps above the bound must be rejected");
    };
    assert!(err.to_string().contains("1000 fps"), "{err}");
    parse(&["--fps", "1000", "--video", "v.mp4"]).expect("the bound itself is allowed");
}

#[test]
fn test_viewport_rows_must_fit_the_height() {
    let Err(err) = parse(&["--viewport-rows", "241", "--headless"]) else {
        panic!("rows above the height must be rejected");
    };
    assert!(err.to_string().contains("--viewport-rows 241"), "{err}");
    assert!(err.to_string().contains("1..=240"), "{err}");
    parse(&["--viewport-rows", "0", "--headless"]).unwrap_err();
    parse(&["--viewport-rows", "240", "--headless"]).expect("the full height is allowed");
    parse(&["--viewport-rows", "120", "--height", "120", "--headless"])
        .expect("rows fit the requested height");
    parse(&["--viewport-rows", "121", "--height", "120", "--headless"]).unwrap_err();
    // A tall page's 4:3 frame is 240 rows of its 400.
    parse(&["--viewport-rows", "240", "--height", "400", "--headless"]).expect("fits the frame");
    parse(&["--viewport-rows", "241", "--height", "400", "--headless"]).unwrap_err();
}

#[test]
fn test_sun_shadows_are_off_by_default_and_reach_the_render_options() {
    let sun = |args: &[&str]| {
        parse(args)
            .expect("parses")
            .render_options()
            .effects
            .sun_shadows
    };
    assert!(!sun(&["--look", "modern", "-o", "s.png", "x.FLM"]));
    assert!(sun(&[
        "--look",
        "modern",
        "--sun-shadows",
        "-o",
        "s.png",
        "x.FLM"
    ]));
}

#[test]
fn test_ambient_occlusion_is_off_by_default_and_reaches_the_render_options() {
    let occlusion = |args: &[&str]| {
        parse(args)
            .expect("parses")
            .render_options()
            .effects
            .ambient_occlusion
    };
    assert!(!occlusion(&["--look", "modern", "-o", "s.png", "x.FLM"]));
    assert!(occlusion(&[
        "--look",
        "modern",
        "--ambient-occlusion",
        "-o",
        "s.png",
        "x.FLM"
    ]));
}

#[test]
fn test_clouds_are_off_by_default_and_reach_the_render_options() {
    let clouds = |args: &[&str]| parse(args).expect("parses").render_options().effects.clouds;
    assert!(!clouds(&["--look", "modern", "-o", "s.png", "x.FLM"]));
    assert!(clouds(&[
        "--look", "modern", "--clouds", "-o", "s.png", "x.FLM"
    ]));
    let err = parse(&["--clouds", "-o", "s.png", "x.FLM"]).unwrap_err();
    assert!(
        err.to_string().contains("--clouds needs the modern look"),
        "{err}"
    );
}

#[test]
fn test_the_sun_is_the_films_by_default_and_a_preset_reaches_the_render_options() {
    let sun = |args: &[&str]| parse(args).expect("parses").render_options().effects.sun;
    assert_eq!(
        sun(&["--look", "modern", "-o", "s.png", "x.FLM"]),
        SunPreset::Film
    );
    assert_eq!(
        sun(&["--look", "modern", "--sun", "dusk", "-o", "s.png", "x.FLM"]),
        SunPreset::Dusk
    );
    assert_eq!(
        sun(&["--look", "modern", "--sun", "dawn", "-o", "s.png", "x.FLM"]),
        SunPreset::Dawn
    );
    assert_eq!(
        sun(&[
            "--look",
            "modern",
            "--sun",
            "afternoon",
            "-o",
            "s.png",
            "x.FLM"
        ]),
        SunPreset::Afternoon
    );
    let err = parse(&["--sun", "afternoon", "-o", "s.png", "x.FLM"]).unwrap_err();
    assert!(
        err.to_string().contains("--sun needs the modern look"),
        "{err}"
    );
    let err = parse(&["--sun", "dusk", "-o", "s.png", "x.FLM"]).unwrap_err();
    assert!(
        err.to_string().contains("--sun needs the modern look"),
        "{err}"
    );
}

#[test]
fn test_sun_takes_every_preset_by_name_and_a_bad_value_lists_them() {
    for sun in SunPreset::ALL {
        let args = [
            "--look",
            "modern",
            "--sun",
            sun.name(),
            "-o",
            "s.png",
            "x.FLM",
        ];
        let cfg = parse(&args).expect("parses");
        assert_eq!(cfg.render_options().effects.sun, sun);
    }
    let err = parse(&["--look", "modern", "--sun", "noon", "-o", "s.png", "x.FLM"]).unwrap_err();
    for sun in SunPreset::ALL {
        assert!(err.to_string().contains(sun.name()), "{err}");
    }
}

#[test]
fn test_force_open_models_never_looks_up_the_films_archive() {
    let fixture_flm =
        crate::test_support::workspace_root().join("tests/fixtures/synthetic_minimal.flm");
    let flm = fixture_flm.to_str().expect("utf-8 path");
    let cfg = parse(&[flm, "--force-open-models", "--headless"]).expect("parse succeeds");
    assert!(cfg.force_open_models);
    assert_eq!(cfg.all_path, None, "the companion .ALL is not looked up");
    assert!(!cfg.clear_index_named);
    for named in [
        vec![flm, "--force-open-models", "--all", "film.all"],
        vec![flm, "film.all", "--force-open-models"],
    ] {
        let cfg = parse(&named).expect("parse succeeds");
        assert_eq!(cfg.all_path.as_deref(), Some(Path::new("film.all")));
    }
    for refused in [
        vec![flm, "--force-open-models", "--game", "game"],
        vec!["--force-open-models"],
    ] {
        parse(&refused).unwrap_err();
    }
}

#[test]
fn packs_defaults_to_the_shared_order() {
    let fixture_flm =
        crate::test_support::workspace_root().join("tests/fixtures/synthetic_minimal.flm");
    let flm = fixture_flm.to_str().expect("utf-8 path");
    let cfg = parse(&[flm, "--force-open-models", "--headless"]).expect("parse succeeds");
    assert_eq!(cfg.packs, None, "the fit takes stunt_scene's default");
    let cfg = parse(&[
        flm,
        "--force-open-models",
        "--headless",
        "--packs",
        "kenney,generated",
    ])
    .expect("parse succeeds");
    assert_eq!(cfg.packs.expect("given").names(), ["kenney", "generated"]);
}

#[test]
fn a_malformed_pack_order_fails_at_parse() {
    for bad in ["", "a,,b", "a,a", "Kenney"] {
        let Err(err) = parse(&["--headless", "--packs", bad]) else {
            panic!("--packs {bad:?} parses");
        };
        assert!(err.to_string().contains("--packs"), "{err}");
    }
}

#[test]
fn after_help_lists_the_window_s_sound_key() {
    assert!(after_help().contains("M       Sound on / off (off at start)"));
}

#[test]
fn after_help_lists_xmidi_catalogue() {
    assert!(after_help().contains("stuntreel xmidi-catalogue"));
}

#[test]
fn after_help_lists_sound_catalogue() {
    assert!(after_help().contains("stuntreel sound-catalogue"));
}

#[test]
fn after_help_lists_palette_nearest() {
    assert!(after_help().contains("stuntreel palette-nearest"));
}

#[test]
fn test_no_sound_needs_a_video() {
    parse(&["--no-sound", "x.FLM"]).unwrap_err();
    let silent = parse(&["--video", "v.mp4", "--no-sound", "x.FLM"]).expect("a silent video");
    assert!(silent.no_sound);
    assert!(
        !parse(&["--video", "v.mp4", "x.FLM"])
            .expect("a video")
            .no_sound
    );
}

#[test]
fn test_workers_are_bounded_by_the_machine() {
    let config = parse(&["--workers", "100000", "--out-dir", "o"]).expect("parses");
    assert_eq!(config.workers, max_workers());
}

#[test]
fn test_video_refuses_an_odd_size_for_h264_only() {
    let odd = ["--width", "321", "--height", "240"];
    let with = |video: &'static str| [&odd[..], &["--video", video]].concat();
    let error = parse(&with("v.mp4")).unwrap_err().to_string();
    assert!(error.contains("even --width and --height"), "{error}");
    parse(&with("v.webm")).expect("VP9 takes an odd width");
    parse(&odd).expect("a PNG takes any size");
}
