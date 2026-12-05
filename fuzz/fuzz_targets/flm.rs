#![no_main]

use libfuzzer_sys::fuzz_target;
use stunt_core::flm::FilmTimeline;

fuzz_target!(|data: &[u8]| {
    drop(FilmTimeline::from_bytes(data));
});
