#![no_main]

use libfuzzer_sys::fuzz_target;
use stunt_core::font::PFont;

fuzz_target!(|data: &[u8]| {
    if let Ok(font) = PFont::parse(data) {
        let _ = font.text_width(data);
    }
});
