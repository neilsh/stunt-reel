//! THROWAWAY census for #1553, never committed.
use super::*;

fn sdiff(a: u16, b: u16) -> i32 {
    i32::from((b.wrapping_sub(a)) as i16)
}

fn fwd(slot: &SlotState, mask: u16) -> [f32; 3] {
    rotate_quat(dos_to_i1_quat(slot.rotation_quat_dos_mask(mask)), CAMERA_FORWARD)
}

fn ang(a: [f32; 3], b: [f32; 3]) -> f32 {
    let na = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    let nb = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt();
    ((a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / (na * nb)).clamp(-1.0, 1.0).acos().to_degrees()
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])]
}

#[test]
#[ignore]
fn census() {
    let root = std::env::var("STUNT_DATA_ROOT").expect("set STUNT_DATA_ROOT");
    let films = [
        ("ctry", "corpus/stisldem/VAULT/CTRY.FLM"),
        ("intro", "corpus/stisldem/VAULT/INTRO.FLM"),
        ("land", "corpus/stuntisl/VAULT/LAND.FLM"),
        ("balloon", "corpus/stuntisl/VAULT/BALLOON.FLM"),
        ("traintnl", "corpus/stuntisl/VAULT/TRAINTNL.FLM"),
        ("bomb", "corpus/stuntisl/VAULT/BOMB.FLM"),
        ("location", "corpus/stuntisl/VAULT/LOCATION.FLM"),
    ];
    for (name, rel) in films {
        let data = std::fs::read(format!("{root}/{rel}")).unwrap();
        let mut p = FlmPlayer::new(&data).unwrap();
        let mut prev: Option<(u32, SlotState, u8)> = None;
        while let Some(k) = p.step_slice() {
            let v = p.view_obj;
            let b = p.slots[v as usize].clone();
            if let Some((pt, a, pv)) = prev.take() {
                let dur = k.tick - pt;
                if dur > 0 && pv == v && a.active && b.active {
                    for t in pt..k.tick {
                        let x = (t - pt) as f32 / dur as f32;
                        let frac16 = (x * 65536.0) as i32;
                        let w: [u16; 3] = std::array::from_fn(|j| {
                            let d = sdiff(a.rot_bam[j], b.rot_bam[j]);
                            (i32::from(a.rot_bam[j]) + ((d * (frac16 >> 1)) >> 15)) as u16
                        });
                        let pw = SlotState { rot_bam: w, ..a.clone() };
                        let truth = fwd(&pw, 0xFFF0);
                        let base = lerp3(fwd(&a, 0xFFFF), fwd(&b, 0xFFFF), x);
                        let kmask = lerp3(fwd(&a, 0xFFF0), fwd(&b, 0xFFF0), x);
                        let pwfull = fwd(&pw, 0xFFFF);
                        // vertical component difference (degrees of elevation) vs truth
                        let el = |f: [f32; 3]| {
                            let n = (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt();
                            (f[1] / n).asin().to_degrees()
                        };
                        println!(
                            "ROW {name} {t} {x:.3} base {:.4} kmask {:.4} pwfull {:.4} el_base {:+.4} el_kmask {:+.4} words {:?} {:?}",
                            ang(base, truth),
                            ang(kmask, truth),
                            ang(pwfull, truth),
                            el(base) - el(truth),
                            el(kmask) - el(truth),
                            a.rot_bam,
                            b.rot_bam
                        );
                    }
                }
            }
            prev = Some((k.tick, b, v));
        }
    }
}

#[test]
#[ignore]
fn mapping() {
    for w in [[0u16, 1000, 2000], [500, 60000, 30000], [7, 33000, 12345], [0, 16000, 50000]] {
        let s = SlotState { rot_bam: w, ..SlotState::default() };
        let f = fwd(&s, 0xFFFF);
        let n = (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt();
        let el = (f[1] / n).asin();
        let az = f[0].atan2(f[2]);
        let b = |r: f32| r / std::f32::consts::TAU * 65536.0;
        println!("w {w:?} el_bam {:.2} az_bam {:.2}", b(el), b(az));
    }
}
