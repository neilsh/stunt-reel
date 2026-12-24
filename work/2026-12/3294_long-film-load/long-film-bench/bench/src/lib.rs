#![cfg(target_arch = "wasm32")]
mod common;
use wasm_bindgen::prelude::*;
#[wasm_bindgen] pub struct B(common::Bench);
#[wasm_bindgen] impl B {
    #[wasm_bindgen(constructor)] pub fn new(kit: Vec<u8>, base: Vec<u8>, people: Vec<u8>, flm: Vec<u8>) -> B {
        let m = stunt_player_wasm::open_models::fit_open_models([base, people], &stunt_scene::PackOrder::default()).unwrap();
        B(common::Bench::new(&kit, m, flm)) }
    pub fn scene(&mut self) -> f64 { self.0.scene() }
    pub fn clone_only(&self) -> usize { self.0.clone_only() }
    pub fn plan(&self) -> usize { self.0.plan().0 }
}
