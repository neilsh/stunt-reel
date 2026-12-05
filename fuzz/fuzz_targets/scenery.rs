#![no_main]

use libfuzzer_sys::fuzz_target;
use stunt_core::world::scenery_shape_ids;

fuzz_target!(|data: &[u8]| {
    drop(scenery_shape_ids(data));
});
