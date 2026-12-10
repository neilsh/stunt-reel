//! The open-model load as a bare wasm module (no wasm-bindgen glue) and a native library, so
//! `run.mjs` and `main.rs` time the same code (#2135). Throwaway: not part of the workspace.

use std::cell::RefCell;
use stunt_scene::{MemSource, OpenAssets};
use stunt_scene::island_features::load_open_models;

thread_local! { static SRC: RefCell<Option<MemSource>> = const { RefCell::new(None) }; }

#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut v = vec![0u8; len];
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// ptr/len from alloc.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ingest(ptr: *mut u8, len: usize) -> i32 {
    let bytes = unsafe { Vec::from_raw_parts(ptr, len, len) };
    match MemSource::from_zip(&bytes) {
        Ok(s) => { SRC.with(|c| *c.borrow_mut() = Some(s)); 0 }
        Err(_) => -1,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn load() -> i32 {
    SRC.with(|c| {
        let b = c.borrow();
        let s = b.as_ref().unwrap();
        let a = OpenAssets { source: s, open: "data/open/".into(), packs: "assets/packs/".into() };
        match load_open_models(&a) {
            Ok(m) => (m.props.len() + m.cels.len() * 100000) as i32,
            Err(_) => -2,
        }
    })
}

/// Debug-format digest of the loaded models, cels sorted.
pub fn digest() -> String {
    SRC.with(|c| {
        let b = c.borrow();
        let s = b.as_ref().unwrap();
        let a = OpenAssets { source: s, open: "data/open/".into(), packs: "assets/packs/".into() };
        let m = load_open_models(&a).unwrap();
        let mut cels: Vec<_> = m.cels.iter().collect();
        cels.sort_by_key(|(k, _)| **k);
        let text = format!("{:?}{:?}{:?}{:?}{:?}{:?}", m.features, m.props, m.shapes, m.hills, m.palette, cels);
        let mut h: u64 = 0xcbf29ce484222325;
        for byte in text.bytes() { h ^= u64::from(byte); h = h.wrapping_mul(0x100000001b3); }
        format!("{h:016x} len {}", text.len())
    })
}
