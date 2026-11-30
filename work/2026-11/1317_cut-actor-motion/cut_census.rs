//! Census of camera cuts: for each film, how many cuts sit on a slice longer than zero ticks.
//!
//! Copy to `crates/stunt-core/examples/cut_census.rs` and run
//! `mise exec -- cargo run --release -p stunt-core --example cut_census -- <X.FLM>...`.
//! A film whose every cut is on a zero-duration slice prints `ZERO <path> <cuts> [<cut ticks>]`;
//! any other prints its cuts on a longer slice and how many of those move a drawn actor.
//! A cut is a slice our player flags `cut_from_previous`: a `view_obj` change between decoded slices.
use stunt_core::flm::FilmTimeline;

fn main() {
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).expect("read film");
        let Ok(timeline) = FilmTimeline::from_bytes(&bytes) else {
            println!("{path}: bad header");
            continue;
        };
        let slices = timeline.slices();
        let (mut cuts, mut long, mut moving) = (0, 0, 0);
        let mut examples = Vec::new();
        let mut ticks = Vec::new();
        for pair in slices.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            if !b.record.camera.cut_from_previous {
                continue;
            }
            cuts += 1;
            ticks.push(b.tick);
            if b.tick == a.tick {
                continue;
            }
            long += 1;
            let moved = a
                .record
                .actors
                .iter()
                .filter(|x| x.shape_id != 0 && !x.view)
                .filter(|x| {
                    b.record.actors.iter().find(|y| y.actor_id == x.actor_id).is_some_and(|y| {
                        x.position_meters.iter().zip(y.position_meters).any(|(p, q)| (p - q).abs() > 0.01)
                            || x.rotation_quat.iter().zip(y.rotation_quat).any(|(p, q)| (p - q).abs() > 1e-4)
                    })
                })
                .count();
            if moved > 0 {
                moving += 1;
                if examples.len() < 12 {
                    examples.push((a.tick, b.tick, moved));
                }
            }
        }
        if long == 0 {
            println!("ZERO {path} {cuts} {ticks:?}");
            continue;
        }
        println!(
            "{path}: {} slices, {cuts} cuts, {long} on a longer slice, {moving} moving a drawn actor: {examples:?}",
            slices.len()
        );
    }
}
