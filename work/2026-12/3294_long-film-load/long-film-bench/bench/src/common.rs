use stunt_core::scene::FilmScene;
use stunt_player_wasm::film::*;
use stunt_render::PlannedWorld;
use stunt_scene::island_features::OpenModels;
pub struct Bench { kit: Kit, models: OpenModels, flm: Vec<u8>, scene: Option<FilmScene> }
impl Bench {
    pub fn new(kit: &[u8], models: OpenModels, flm: Vec<u8>) -> Self {
        Self { kit: Kit::from_zip(kit).unwrap(), models, flm, scene: None }
    }
    pub fn scene(&mut self) -> f64 {
        self.scene = None;
        let s = self.kit.scene(&self.flm, FilmShapes::Open(&self.models), PlayerLook::Classic).unwrap();
        let ms = s.world_build().as_secs_f64() * 1000.0;
        self.scene = Some(s);
        ms
    }
    pub fn clone_only(&self) -> usize { self.scene.as_ref().unwrap().world().unwrap().clone().props_placed }
    pub fn plan(&self) -> (usize, String) {
        let mut w = self.scene.as_ref().unwrap().world().unwrap().clone();
        let p = PlannedWorld::take_from(&mut w);
        (p.source_bytes(), String::new())
    }
    pub fn digest(&self) -> String {
        use std::hash::Hasher; use std::fmt::Write;
        struct H(std::collections::hash_map::DefaultHasher);
        impl Write for H { fn write_str(&mut self, s: &str) -> std::fmt::Result { self.0.write(s.as_bytes()); Ok(()) } }
        let mut w = self.scene.as_ref().unwrap().world().unwrap().clone();
        let mut h = H(Default::default());
        write!(h, "{:?}", w.ir).unwrap();
        let a = h.0.finish();
        let p = PlannedWorld::take_from(&mut w);
        write!(h, "{:?}", p).unwrap();
        format!("ir {a:016x} plan {:016x}", h.0.finish())
    }
}
