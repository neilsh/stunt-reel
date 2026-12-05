#![no_main]

use libfuzzer_sys::fuzz_target;
use stunt_core::sod::{DecodeMode, decode_sod};

fuzz_target!(|data: &[u8]| {
    for mode in [DecodeMode::Strict, DecodeMode::Lenient, DecodeMode::Census] {
        drop(decode_sod(data, "FUZZ", None, mode));
    }
});
