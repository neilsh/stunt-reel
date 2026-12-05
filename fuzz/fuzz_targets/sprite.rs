#![no_main]

use libfuzzer_sys::fuzz_target;
use stunt_core::sprite::SpriteImage;

fuzz_target!(|data: &[u8]| {
    if let Some(img) = SpriteImage::parse(data) {
        let _ = img.runs().count();
    }
});
