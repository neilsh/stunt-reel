//! Palette indices of `OP_DOT` dots, and shapes with 213/214 faces, across a game tree's RES shapes (#2487).
//! Run: copy to `crates/stunt-core/examples/`, then `cargo run --release -p stunt-core --example dot_census -- <RES dir>`.
use std::collections::BTreeMap;
use stunt_core::contracts::shape::{VERTEX_FLAG_DISC, VERTEX_FLAG_LINE};
use stunt_core::sod::{DecodeMode, decode_sod};
fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let mut by_index: BTreeMap<u8, (usize, usize)> = BTreeMap::new();
    let mut shapes_with_dots = 0;
    let mut shapes_213 = 0;
    let mut total = 0;
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).collect();
    files.sort();
    for path in files {
        if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("res")) { continue; }
        let Ok(arch) = stunt_core::vfs::parse_res(&std::fs::read(&path).unwrap()) else { continue };
        for (name, entry) in &arch.entries {
            let _ = name;
            let Ok(ir) = decode_sod(&entry.data, name, None, DecodeMode::Lenient) else { continue };
            total += 1;
            let mut seen: BTreeMap<u8, usize> = BTreeMap::new();
            for v in &ir.vertices {
                if v.flags & VERTEX_FLAG_LINE != 0 && v.flags & VERTEX_FLAG_DISC == 0 && v.normal == [0.0; 3] {
                    *seen.entry(v.palette_index).or_default() += 1;
                }
            }
            if ir.vertices.iter().any(|v| v.flags & VERTEX_FLAG_LINE == 0 && (v.palette_index == 213 || v.palette_index == 214)) { shapes_213 += 1; }
            if !seen.is_empty() { shapes_with_dots += 1; }
            for (i, n) in seen { let e = by_index.entry(i).or_default(); e.0 += 1; e.1 += n / 4; }
        }
    }
    println!("decoded {total} shapes; {shapes_with_dots} with dots; {shapes_213} with 213/214 faces");
    for (i, (s, d)) in by_index { println!("index {i:3}: {s:4} shapes {d:5} dots"); }
}
