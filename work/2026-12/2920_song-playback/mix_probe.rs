//! How often a film's mix passes full scale: every film under the corpus whose `.ALL` holds a
//! playable song, played by `stunt_audio`'s own rules and render and mixed at 48 kHz, with no
//! limiter. Writes FARMWAR, AIRSHOW, DRUGLORD and JOYRIDE's effects and music tracks as
//! `<film>.fx` and `<film>.mu` (f32, game audio: do not commit) for `limit.cjs`.
//!
//! Copy into `crates/stunt-audio/tests/`, then
//! `STUNT_DATA_ROOT=<root> PROBE_OUT=<dir> mise exec -- cargo test --release -p stunt-audio
//! --test mix_probe -- --ignored --nocapture`.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stdout,
    missing_docs
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use stunt_audio::music::{Action, MUSIC_GAIN, Playback, Songs, render_order};
use stunt_audio::sound::SoundBank;
use stunt_core::flm::FilmTimeline;

const RATE: usize = 48_000;

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        if path.is_dir() {
            walk(&path, out);
        } else if path.extension().is_some_and(|x| x.eq_ignore_ascii_case("flm")) {
            out.push(path);
        }
    }
}

#[test]
#[ignore = "reads the game files"]
fn mix_probe() {
    let root = PathBuf::from(std::env::var("STUNT_DATA_ROOT").unwrap()).join("corpus");
    let out = PathBuf::from(std::env::var("PROBE_OUT").unwrap());
    let bank = std::fs::read(root.join("stuntisl/VDATA.BIN")).unwrap();
    let bank = stunt_core::gtl::TimbreBank::parse(&bank).unwrap();
    let mut films = Vec::new();
    walk(&root, &mut films);
    films.sort();
    let mut seen = BTreeSet::new();
    let mut renders: BTreeMap<(Vec<u8>, u32), Vec<f32>> = BTreeMap::new();
    let (mut mixed, mut over_full, mut over_more) = (0, 0, 0);
    let mut shares = Vec::new();
    let mut most_songs: Vec<(usize, String)> = Vec::new();
    for path in films {
        let name = path.strip_prefix(&root).unwrap().display().to_string();
        let flm = std::fs::read(&path).unwrap();
        let Some(all) = ["ALL", "all"]
            .iter()
            .find_map(|x| std::fs::read(path.with_extension(x)).ok())
        else {
            continue;
        };
        if !seen.insert((flm.clone(), all.clone())) {
            continue;
        }
        let Ok(film) = FilmTimeline::from_bytes(&flm).and_then(FilmTimeline::within_limit) else {
            continue;
        };
        let songs = Songs::from_all(&all, true);
        let order = render_order(&film, &songs, 0);
        if order.is_empty() {
            continue;
        }
        mixed += 1;
        most_songs.push((order.len(), name.clone()));
        let samples = SoundBank::from_all(&all);
        let ticks = film.total_ticks();
        let len = (ticks as usize + 100) * RATE / 50;
        let (mut fx, mut mu) = (vec![0.0f32; len], vec![0.0f32; len]);
        let mut voices: [Option<(Vec<f32>, f64, bool, f32)>; 2] = [None, None];
        let mut song: Option<((Vec<u8>, u32), usize, bool, usize)> = None;
        let mut playback = Playback::default();
        for now in 0..=ticks {
            playback.frame(&film, &songs, now);
            if playback.take_stop() {
                voices = [None, None];
                song = None;
            }
            for action in playback.take_actions() {
                match action {
                    Action::StopSample { slot } => voices[usize::from(slot)] = None,
                    Action::StartSample {
                        id,
                        slot,
                        gain,
                        looped,
                    } => {
                        if let Some(sample) = samples.get(id) {
                            let pcm = sample.samples.iter();
                            let pcm = pcm.map(|&b| (f32::from(b) - 128.0) / 128.0).collect();
                            voices[usize::from(slot)] = Some((pcm, 0.0, looped, gain));
                        }
                    }
                    Action::StopSong => song = None,
                    Action::StartSong(now) => {
                        let key = (songs.chunk(now.id).unwrap().to_vec(), now.volume_percent);
                        renders.entry(key.clone()).or_insert_with(|| {
                            let parsed = stunt_core::xmidi::read_song(&key.0).unwrap();
                            let rate = RATE as u32;
                            let mut pcm =
                                stunt_audio::render_song(&parsed, &bank, now.volume_percent, rate);
                            pcm.iter_mut().for_each(|x| *x *= MUSIC_GAIN);
                            pcm
                        });
                        let at = (now.offset * RATE as f32) as usize;
                        let end = (now.length * RATE as f32) as usize;
                        song = Some((key, at, now.looped, end));
                    }
                }
            }
            let base = now as usize * RATE / 50;
            for i in base..base + RATE / 50 {
                for (pcm, at, looped, gain) in voices.iter_mut().flatten() {
                    if *at >= pcm.len() as f64 {
                        if !*looped {
                            continue;
                        }
                        *at -= pcm.len() as f64;
                    }
                    fx[i] += pcm[*at as usize] * *gain;
                    *at += f64::from(stunt_core::sound::SAMPLE_RATE_HZ) / RATE as f64;
                }
                if let Some((key, at, looped, end)) = &mut song {
                    if *looped && *at >= *end {
                        *at = 0;
                    }
                    if let Some(&x) = renders[key].get(*at) {
                        mu[i] += x;
                        *at += 1;
                    }
                }
            }
        }
        let alone = fx.iter().filter(|x| x.abs() > 1.0).count();
        let mix: Vec<f32> = fx.iter().zip(&mu).map(|(a, b)| a + b).collect();
        let over = mix.iter().filter(|x| x.abs() > 1.0).count();
        let peak = mix.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        over_full += usize::from(over > 0);
        if over > alone {
            over_more += 1;
            shares.push((over - alone) as f64 / len as f64);
        }
        let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
        if ["FARMWAR", "AIRSHOW", "DRUGLORD", "JOYRIDE"].contains(&stem.as_str()) {
            println!("{name}: {over} of {len} samples over 1.0 ({alone} from effects alone), peak {peak:.3}");
            let bytes = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
            std::fs::write(out.join(format!("{stem}.fx")), bytes(&fx)).unwrap();
            std::fs::write(out.join(format!("{stem}.mu")), bytes(&mu)).unwrap();
        }
    }
    shares.sort_by(f64::total_cmp);
    let loud = renders.values().filter(|r| r.iter().any(|x| x.abs() > 1.0)).count();
    let loudest = renders.values().flatten().fold(0.0f32, |m, x| m.max(x.abs()));
    println!("songs rendered: {}, over 1.0 after the gain: {loud}, loudest {loudest:.3}", renders.len());
    println!("films with a song and an .ALL: {mixed}; mixes over 1.0: {over_full}; more than effects alone: {over_more}");
    println!("median extra share of samples over 1.0 among those: {:.4}%", 100.0 * shares[shares.len() / 2]);
    most_songs.sort_by(|a, b| b.cmp(a));
    println!("most songs (id and volume pairs): {:?}", &most_songs[..3]);
}
