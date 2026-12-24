//! The sound track of a `--video` export: the film's effects and music mixed to a temporary
//! WAV file, which `ffmpeg` reads beside the frames.

use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Write as _};
use std::path::{Path, PathBuf};

use stunt_audio::bounce::bounce;
use stunt_audio::session::Session;
use stunt_core::flm::FilmTimeline;
use stunt_scene::clock::TickRange;

use crate::config::CliConfig;
use crate::scene::{SoundSources, read_film_sounds};
use crate::wav;

/// The mixed sample rate: AAC and Opus both take it, and a film tick is a whole 960 samples.
const RATE_HZ: u32 = 48_000;

/// A temporary WAV file of game sound, deleted on drop.
pub(crate) struct SoundTrack {
    path: PathBuf,
}

impl SoundTrack {
    /// The file `ffmpeg` reads.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Mixes the sound of `range` of the film `config` names, as long as its video; `None`,
    /// with a line saying why, when the film has no cue that can play or `--no-sound` is given.
    pub(crate) fn mix(
        config: &CliConfig,
        timeline: &FilmTimeline,
        range: TickRange,
    ) -> Result<Option<Self>, String> {
        if config.no_sound {
            return Ok(None);
        }
        let sounds = read_film_sounds(
            SoundSources {
                all: config.all_path.as_deref(),
                game: config.game_dir.as_deref(),
                flm: config.flm_path.as_deref(),
                sidata: config.sidata_dir.as_deref(),
            },
            timeline,
        );
        let session = Session::new(sounds.samples, sounds.songs, 0);
        let (playable, total) = session.cue_counts(timeline);
        if playable == 0 {
            let hint = if total > 0 && config.all_path.is_none() && config.game_dir.is_none() {
                "; --game <folder> plays the game's own sounds"
            } else {
                ""
            };
            println!("[stuntreel] Video is silent: 0 of {total} sound cues can play{hint}");
            return Ok(None);
        }
        let tick = |tick: usize| u32::try_from(tick).map_err(|_| format!("tick {tick} is too big"));
        let ticks = tick(range.start())?..tick(range.video_span())?;
        let samples = u64::from(ticks.end - ticks.start) * u64::from(RATE_HZ / 50);
        let (track, file) = Self::create()?;
        let mut out = BufWriter::new(file);
        let failed = |e: std::io::Error| format!("write {}: {e}", track.path.display());
        out.write_all(&wav::header(samples, RATE_HZ))
            .map_err(failed)?;
        for pcm in bounce(session, sounds.timbres.as_ref(), timeline, ticks, RATE_HZ) {
            out.write_all(&wav::samples(&pcm)).map_err(failed)?;
        }
        out.flush().map_err(failed)?;
        println!(
            "[stuntreel] Video sound: {playable} of {total} sound cues can play, {:.2} s \
             (game audio: do not commit it)",
            samples as f64 / f64::from(RATE_HZ)
        );
        Ok(Some(track))
    }

    /// A new file in the system's temporary folder, never one that is there already.
    fn create() -> Result<(Self, File), String> {
        let dir = std::env::temp_dir();
        let pid = std::process::id();
        for attempt in 0..100 {
            let path = dir.join(format!("stuntreel-sound-{pid}-{attempt}.wav"));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => return Ok((Self { path }, file)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(format!("create {}: {e}", path.display())),
            }
        }
        Err(format!("{}: too many stuntreel-sound files", dir.display()))
    }
}

impl Drop for SoundTrack {
    fn drop(&mut self) {
        drop(fs::remove_file(&self.path));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_with_no_playable_cue_gets_no_track() {
        let args = ["--headless", "--video", "v.mp4", "x.FLM"].map(String::from);
        let config = CliConfig::parse_from(args).expect("parse");
        let film = FilmTimeline::new(Vec::new(), Vec::new());
        let track = SoundTrack::mix(&config, &film, TickRange::new(None, 100)).expect("mix");
        assert!(track.is_none());
    }

    #[test]
    fn the_temporary_file_is_gone_after_drop() {
        let (first, _file) = SoundTrack::create().expect("create");
        let (second, _other) = SoundTrack::create().expect("create");
        let path = first.path().to_path_buf();
        assert_ne!(path, second.path());
        assert!(path.exists());
        drop(first);
        assert!(!path.exists());
    }
}
