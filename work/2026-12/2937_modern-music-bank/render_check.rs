//! Renders each note of a `notes.py` list for half a second at 48 kHz from the source SoundFont and
//! from the cut bank, prints the notes silent from the cut bank as CSV, and counts the differences.
//!
//! Usage: render_check FluidR3_GM.sf2 BANK.sf2 NOTES.txt
//!
//! Built outside the workspace, as `src/main.rs` of a crate that depends on `rustysynth = "=1.3.8"`.

use std::sync::Arc;

use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};

fn load(path: &str) -> Arc<SoundFont> {
    Arc::new(SoundFont::new(&mut std::fs::File::open(path).unwrap()).unwrap())
}

fn render(font: &Arc<SoundFont>, channel: i32, patch: i32, key: i32, velocity: i32) -> Vec<f32> {
    let mut synth = Synthesizer::new(font, &SynthesizerSettings::new(48_000)).unwrap();
    synth.process_midi_message(channel, 0xC0, patch, 0);
    synth.note_on(channel, key, velocity);
    let (mut left, mut right) = (vec![0.0; 24_000], vec![0.0; 24_000]);
    synth.render(&mut left, &mut right);
    left.extend(right);
    left
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (full, cut) = (load(&args[1]), load(&args[2]));
    let (mut notes, mut differ, mut silent) = (0, 0, 0);
    println!("channel,program,general_midi,key,velocity");
    for line in std::fs::read_to_string(&args[3]).unwrap().lines() {
        let v: Vec<i32> = line.split(' ').map(|n| n.parse().unwrap()).collect();
        let (channel, program, gm, key, velocity) = (v[0], v[1], v[2], v[3], v[4]);
        let source = render(&full, channel, gm, key, velocity);
        let ours = render(&cut, channel, program, key, velocity);
        notes += 1;
        differ += usize::from(source != ours);
        if ours.iter().all(|sample| sample.abs() < 1e-6) {
            silent += 1;
            println!("{channel},{program},{gm},{key},{velocity}");
        }
    }
    eprintln!("notes {notes}, differing from the source bank {differ}, silent {silent}");
}
