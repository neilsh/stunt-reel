#![no_main]

use libfuzzer_sys::fuzz_target;
use stunt_core::vfs::{all_chunks, res_names, res_regions};

fuzz_target!(|data: &[u8]| {
    if let Ok(regions) = res_regions(data) {
        drop(res_names(&regions));
    }
    drop(all_chunks(data));
});
