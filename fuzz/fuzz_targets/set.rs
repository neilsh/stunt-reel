#![no_main]

use libfuzzer_sys::fuzz_target;
use stunt_core::set::SetFile;

fuzz_target!(|data: &[u8]| {
    if let Ok(set) = SetFile::from_bytes(data) {
        drop(set.to_bytes());
    }
});
