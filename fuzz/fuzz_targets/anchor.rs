#![no_main]

use libfuzzer_sys::fuzz_target;
use stunt_core::anchor::parse_anchor_table;

fuzz_target!(|data: &[u8]| {
    drop(parse_anchor_table(data));
});
