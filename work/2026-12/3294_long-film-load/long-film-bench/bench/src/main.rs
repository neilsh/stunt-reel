#[cfg(not(target_arch = "wasm32"))] mod common;
#[cfg(target_arch = "wasm32")] fn main() {}
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let r = |i: usize| std::fs::read(&a[i]).unwrap();
    let m = stunt_player_wasm::open_models::fit_open_models([r(1 + 1), r(3)], &stunt_scene::PackOrder::default()).unwrap();
    let mut b = common::Bench::new(&r(1), m, r(4));
    let n: usize = a.get(5).map_or(5, |s| s.parse().unwrap());
    for _ in 0..n {
        let t = std::time::Instant::now(); let w = b.scene(); let s = t.elapsed();
        let t = std::time::Instant::now(); b.clone_only(); let c = t.elapsed();
        let t = std::time::Instant::now(); b.plan(); let p = t.elapsed();
        println!("scene {:.0} world_build {w:.0} clone {:.0} clone+plan {:.0}", s.as_secs_f64()*1e3, c.as_secs_f64()*1e3, p.as_secs_f64()*1e3);
    }
    println!("{}", b.digest());
}
