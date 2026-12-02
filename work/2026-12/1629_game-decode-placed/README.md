---
title: "Find and cut the extra startup cost of rendering from --game"
started: 2026-12-02
issue: 1629
outcome: "Decoding all 2,516 RES shapes was nearly all of CTRY's extra --game start-up and most of INTRO's. --game now decodes only the shapes its actors draw and its scenery walk places; store hashes stay identical, and one-tick CTRY falls from 0.68 to 0.42 s (archive 0.40 s), INTRO from 1.07 to 0.82 s (archive 0.71 s). See journal.md."
---

# Find and cut the extra startup cost of rendering from --game

**Question.** A one-tick render from `--game` started about 0.3 s (CTRY) and 1.0 s (INTRO) later than from an archive ([`superset.md`](../../../research/makeone-exe/superset.md) open question 2). Where does that time go, and is there a cheap cut?

**Outcome.** Decoding every `RES` shape was nearly all of it on CTRY and most of it on INTRO. The scene now decodes only the shapes its actors draw and its scenery walk places, with identical store hashes; what is left on INTRO is mostly the larger world the superset places.

- Experiment, split and raw timings: [`journal.md`](journal.md), [`one-tick.csv`](one-tick.csv).
- Finding: [`research/makeone-exe/superset.md` § 2](../../../research/makeone-exe/superset.md#2-rendering-straight-from-res).
- Code: `wanted_shapes` and `FilmScene::load_with_timeline` in [`crates/stunt-core/src/scene/film.rs`](../../../crates/stunt-core/src/scene/film.rs), `decode_res_shapes_among` in [`scene/shapes.rs`](../../../crates/stunt-core/src/scene/shapes.rs), `place_props_among` and `build_world_placed` under [`crates/stunt-core/src/world/`](../../../crates/stunt-core/src/world/); tests in [`crates/stunt-core/tests/it/scene_test.rs`](../../../crates/stunt-core/tests/it/scene_test.rs).
