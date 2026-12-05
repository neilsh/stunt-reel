#![no_main]

use libfuzzer_sys::fuzz_target;
use stunt_core::sod::decode_collision;

fuzz_target!(|data: &[u8]| {
    // The `.SOD` header's collision word, then a head the fuzzer picks.
    if data.len() >= 10 {
        drop(decode_collision(data, u16::from_le_bytes([data[8], data[9]])));
    }
    if let [lo, hi, rest @ ..] = data {
        drop(decode_collision(rest, u16::from_le_bytes([*lo, *hi])));
    }
});
