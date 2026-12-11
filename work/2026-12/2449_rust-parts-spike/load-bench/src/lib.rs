//! The open-model load under one pack order at a time, as a bare wasm module and a native
//! library, so `run.mjs` and `main.rs` time the same code (#2449). Throwaway: not in the
//! workspace. Orders: 0 `none` (an empty table: the baseline), 1 `parts`, 2 `sandtree` (the
//! sand3d table cut to the tree ids), 3 the default order, 4 `parts` first then the default.

use std::cell::RefCell;
use stunt_scene::island_features::load_open_models;
use stunt_scene::{MemSource, OpenAssets, PackOrder};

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
        Ok(s) => {
            SRC.with(|c| *c.borrow_mut() = Some(s));
            0
        }
        Err(_) => -1,
    }
}

fn order(code: i32) -> PackOrder {
    match code {
        0 => PackOrder::parse("none").unwrap(),
        1 => PackOrder::parse("parts").unwrap(),
        2 => PackOrder::parse("sandtree").unwrap(),
        3 => PackOrder::default(),
        _ => PackOrder::parse("parts,sand3d,picks,generated,kenney").unwrap(),
    }
}

/// Loads under order `code`; returns the triangles of the props that drew a mesh, or below 0.
#[unsafe(no_mangle)]
pub extern "C" fn load(code: i32) -> i32 {
    SRC.with(|c| {
        let b = c.borrow();
        let s = b.as_ref().unwrap();
        let a = OpenAssets { source: s, open: "data/open/".into(), packs: "assets/packs/".into() };
        match load_open_models(&a, &order(code)) {
            Ok(m) => m.props.iter().filter_map(|p| p.mesh.as_ref()).map(|m| m.triangles.len() as i32).sum(),
            Err(_) => -2,
        }
    })
}
