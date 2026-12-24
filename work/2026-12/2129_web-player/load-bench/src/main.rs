//! Times `load_open_models` natively on a zip of `data/open` and `assets/packs` (#2135).
//! `DIGEST=1` also prints a digest of everything it loaded, to check a change keeps the output.

fn main() {
    let path = std::env::args().nth(1).expect("usage: wbench <open.zip>");
    let bytes = std::fs::read(path).expect("read the zip").into_boxed_slice();
    let len = bytes.len();
    let ptr = Box::into_raw(bytes).cast::<u8>();
    let t = std::time::Instant::now();
    // SAFETY: ptr and len are a boxed slice's, which `ingest` takes back as a Vec of that length.
    assert_eq!(unsafe { wbench::ingest(ptr, len) }, 0);
    eprintln!("ingest {:?}", t.elapsed());
    for _ in 0..3 {
        let t = std::time::Instant::now();
        let r = wbench::load();
        eprintln!("load {r} {:?}", t.elapsed());
    }
    if std::env::var_os("DIGEST").is_some() {
        eprintln!("digest {}", wbench::digest());
    }
}
