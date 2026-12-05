#![no_main]

use libfuzzer_sys::fuzz_target;
use stunt_core::vfs::{detect_and_parse, parse_all, parse_res};

fuzz_target!(|data: &[u8]| {
    drop(parse_res(data));
    drop(parse_all(data));
    drop(detect_and_parse(data));
});
