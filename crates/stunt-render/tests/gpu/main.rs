//! The GPU integration tests, kept as their own binary so `mise run test-gpu` can run them alone in the hang-rate loop.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr,
    clippy::default_trait_access,
    clippy::items_after_statements,
    reason = "integration tests assert by panicking, and their helpers sit outside #[test] fns"
)]

mod block;
mod bloom;
mod common;
mod diagnostic;
mod disc;
mod draw_order;
mod eye_clip;
mod fragment_index;
mod giant_shadow;
mod gouraud_walk;
mod inset;
mod lines;
mod modern;
mod modern_ambient_occlusion;
mod modern_cel;
mod modern_colour;
mod modern_disc;
mod modern_dust;
mod modern_exhaust;
mod modern_facets;
mod modern_grade;
mod modern_ground;
mod modern_ground_cache;
mod modern_lamp_lights;
mod modern_lamp_pools;
mod modern_lamps;
mod modern_night;
mod modern_outlines;
mod modern_page;
mod modern_particles;
mod modern_ramp;
mod modern_rotor;
mod modern_seams;
mod modern_shadow;
mod modern_sheen;
mod modern_sky;
mod modern_smoke;
mod modern_specular;
mod modern_sprite;
mod modern_sprite_light;
mod modern_sun_shadow;
mod modern_walls;
mod modern_water;
mod open_model_decals;
mod open_model_lights;
mod pick;
mod plane;
mod renderer;
mod scene_renderer;
mod shape_override;
mod sky;
mod sphere;
mod sprite;
mod swap_world;
mod unplaced;
