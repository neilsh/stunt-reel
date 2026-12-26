use std::fmt::Write; use std::hash::Hasher;
use stunt_player_wasm::film::*; use stunt_render::PlannedWorld;
struct H(std::collections::hash_map::DefaultHasher);
impl Write for H { fn write_str(&mut self, s: &str) -> std::fmt::Result { self.0.write(s.as_bytes()); Ok(()) } }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let r = |p: &str| std::fs::read(p).unwrap();
    let m = stunt_player_wasm::open_models::fit_open_models([r(&a[2]), r(&a[3])], &stunt_scene::PackOrder::default()).unwrap();
    let kit = Kit::from_zip(&r(&a[1])).unwrap();
    for f in &a[4..] {
        let flm = r(f); let all = std::fs::read(f.replace(".FLM", ".ALL")).ok();
        for (n, own) in [("open", false), ("own", true)] {
            if own && all.is_none() { continue }
            for look in [PlayerLook::Classic, PlayerLook::Modern] {
                let sh = if own { FilmShapes::Archive(all.as_ref().unwrap()) } else { FilmShapes::Open(&m) };
                let s = match kit.scene(&flm, sh, look) { Ok(s) => s, Err(e) => { println!("{f} {n} {e}"); continue } };
                let mut h = H(Default::default());
                let mut sh: Vec<_> = s.shapes().collect(); sh.sort_by_key(|(i, _)| *i);
                write!(h, "{:?}", sh).unwrap(); let hs = h.0.finish();
                let Some(w) = s.world() else { println!("{f} {n} no world"); continue };
                let mut w = w.clone();
                write!(h, "{:?}", w).unwrap(); let hw = h.0.finish();
                write!(h, "{:?}", PlannedWorld::take_from(&mut w)).unwrap();
                println!("{} {n} {look} props {} shapes {hs:016x} world {hw:016x} plan {:016x}", f.rsplit('/').next().unwrap(), w.props_placed, h.0.finish());
            }
        }
    }
}
