//! Native timing of `load(order)`: `pbench <open.zip>`.
fn main() {
    let path = std::env::args().nth(1).expect("usage: native <open.zip>");
    let bytes = std::fs::read(path).expect("read the zip").into_boxed_slice();
    let len = bytes.len();
    let ptr = Box::into_raw(bytes).cast::<u8>();
    // SAFETY: a boxed slice's pointer and length, taken back as a Vec of that length.
    assert_eq!(unsafe { pbench::ingest(ptr, len) }, 0);
    for code in [0, 1, 2, 3, 4] {
        let mut best = f64::MAX;
        let mut tris = 0;
        for _ in 0..7 {
            let t = std::time::Instant::now();
            tris = pbench::load(code);
            best = best.min(t.elapsed().as_secs_f64() * 1000.0);
        }
        println!("order {code} tris {tris} best ms {best:.1}");
    }
}
