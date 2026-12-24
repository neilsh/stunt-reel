//! The window's sound (#2921): `M` turns a film's effects and music on and off.
//!
//! [`stunt_audio`] says what to play and mixes it; here are the file reads, the audio stream
//! and the thread that renders songs. Nothing is read, rendered or opened before the first
//! `M`. Opening the stream is a thin adapter CI compiles and no test runs, as the window's
//! renderer is (ADR 0006).

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use stunt_audio::mixer::Command;
use stunt_audio::session::{Session, SongRequest};
use stunt_audio::{MAX_RATE_HZ, render_song};
use stunt_core::flm::FilmTimeline;
use stunt_core::gtl::TimbreBank;
use stunt_core::xmidi::read_song;

use crate::config::CliConfig;
use crate::scene::{SoundSources, read_film_sounds};
use device::Output;

/// The film's sounds, read at the first `M`.
struct Loaded {
    session: Session,
    timbres: Option<TimbreBank>,
}

/// The window's sound, off at start.
pub(crate) struct WindowSound {
    all: Option<PathBuf>,
    game: Option<PathBuf>,
    flm: Option<PathBuf>,
    sidata: Option<PathBuf>,
    /// The first tick the film clock loops to.
    first_tick: u32,
    on: bool,
    paused: bool,
    loaded: Option<Loaded>,
    /// The audio stream, open from the first `M` until it fails.
    output: Option<Output>,
    renderer: Option<Renderer>,
}

impl WindowSound {
    /// The sound of the film `config` names, whose clock loops back to `first_tick`.
    pub(crate) fn new(config: &CliConfig, first_tick: u32) -> Self {
        Self {
            all: config.all_path.clone(),
            game: config.game_dir.clone(),
            flm: config.flm_path.clone(),
            sidata: config.sidata_dir.clone(),
            first_tick,
            on: false,
            paused: false,
            loaded: None,
            output: None,
            renderer: None,
        }
    }

    /// `M`: turns sound on or off with the clock at whole tick `now`. With no device or
    /// stream it says so and stays off.
    pub(crate) fn toggle(&mut self, timeline: &FilmTimeline, now: u32) {
        if self.on {
            self.on = false;
            if let Some(loaded) = &mut self.loaded {
                let commands = loaded.session.stop();
                self.send(commands);
            }
            println!("[stuntreel] Sound off");
            return;
        }
        let output = match self.output.take().map_or_else(Output::open, Ok) {
            Ok(output) => output,
            Err(e) => {
                eprintln!("[stuntreel] No sound: {e}");
                return;
            }
        };
        let rate_hz = output.rate_hz().min(MAX_RATE_HZ);
        output.send(Command::Pause(self.paused));
        self.output = Some(output);
        let loaded = self.loaded.get_or_insert_with(|| {
            let sounds = read_film_sounds(
                SoundSources {
                    all: self.all.as_deref(),
                    game: self.game.as_deref(),
                    flm: self.flm.as_deref(),
                    sidata: self.sidata.as_deref(),
                },
                timeline,
            );
            Loaded {
                session: Session::new(sounds.samples, sounds.songs, self.first_tick),
                timbres: sounds.timbres,
            }
        });
        if loaded.session.set_song_rate(rate_hz) {
            // The thread renders at the old rate; the next request starts one at the new.
            self.renderer = None;
        }
        let commands = loaded.session.start(timeline, now);
        let (playable, total) = loaded.session.cue_counts(timeline);
        self.on = true;
        self.send(commands);
        println!("[stuntreel] Sound on: {playable} of {total} sound cues can play");
    }

    /// Pausing the film pauses its sound.
    pub(crate) fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        self.send(vec![Command::Pause(paused)]);
    }

    /// Call each frame with the film clock's whole tick; `fell_behind` when the frame was
    /// longer than the clock's cap.
    pub(crate) fn frame(&mut self, timeline: &FilmTimeline, now: u32, fell_behind: bool) {
        if let Some(error) = self.output.as_ref().and_then(Output::failure) {
            eprintln!("[stuntreel] Sound stopped: {error}; press M to try again");
            self.output = None;
            self.on = false;
        }
        if !self.on {
            return;
        }
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        let mut commands = loaded.session.frame(timeline, now, fell_behind);
        if let Some(renderer) = &self.renderer {
            for song in renderer.songs.try_iter() {
                commands.extend(
                    loaded
                        .session
                        .rendered(song.id, song.volume_percent, song.pcm),
                );
            }
        }
        // A song plays only with its bank, so there is one whenever a song is asked for.
        if let Some(timbres) = &loaded.timbres
            && let Some(request) = loaded.session.next_song(timeline)
            && let Some(rate_hz) = self.output.as_ref().map(Output::rate_hz)
        {
            let renderer = self
                .renderer
                .get_or_insert_with(|| Renderer::spawn(timbres.clone(), rate_hz.min(MAX_RATE_HZ)));
            // A thread that is gone renders nothing: the song stays silent.
            drop(renderer.requests.send(request));
        }
        self.send(commands);
    }

    fn send(&self, commands: Vec<Command>) {
        if let Some(output) = &self.output {
            for command in commands {
                output.send(command);
            }
        }
    }
}

/// A rendered song back from the render thread, empty when it could not render.
struct Rendered {
    id: u16,
    volume_percent: u32,
    pcm: Vec<f32>,
}

/// The thread that renders songs, so a frame never waits for one. It ends when this drops.
struct Renderer {
    requests: Sender<SongRequest>,
    songs: Receiver<Rendered>,
}

impl Renderer {
    fn spawn(timbres: TimbreBank, rate_hz: u32) -> Self {
        let (requests, asked) = mpsc::channel::<SongRequest>();
        let (done, songs) = mpsc::channel();
        drop(thread::spawn(move || {
            for request in asked {
                let pcm = read_song(&request.chunk).map_or_else(
                    |_| Vec::new(),
                    |song| render_song(&song, &timbres, request.volume_percent, rate_hz),
                );
                let rendered = Rendered {
                    id: request.id,
                    volume_percent: request.volume_percent,
                    pcm,
                };
                if done.send(rendered).is_err() {
                    break;
                }
            }
        }));
        Self { requests, songs }
    }
}

/// The audio stream, on the system's default output device.
#[cfg(feature = "audio")]
mod device {
    use std::sync::mpsc::{self, Receiver, Sender};

    use cpal::traits::{DeviceTrait as _, HostTrait as _, StreamTrait as _};
    use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample, StreamConfig};
    use stunt_audio::mixer::{Command, Mixer};

    /// An open stream playing a [`Mixer`] the window commands.
    pub(super) struct Output {
        commands: Sender<Command>,
        failures: Receiver<String>,
        rate_hz: u32,
        /// Plays until dropped.
        _stream: cpal::Stream,
    }

    impl Output {
        /// Opens and starts a stream on the default output device.
        pub(super) fn open() -> Result<Self, String> {
            let device = cpal::default_host()
                .default_output_device()
                .ok_or("no audio output device")?;
            let supported = device.default_output_config().map_err(|e| e.to_string())?;
            let config = supported.config();
            match supported.sample_format() {
                SampleFormat::F32 => Self::build::<f32>(&device, config),
                SampleFormat::F64 => Self::build::<f64>(&device, config),
                SampleFormat::I16 => Self::build::<i16>(&device, config),
                SampleFormat::I32 => Self::build::<i32>(&device, config),
                SampleFormat::U8 => Self::build::<u8>(&device, config),
                SampleFormat::U16 => Self::build::<u16>(&device, config),
                other => Err(format!("unsupported sample format {other}")),
            }
        }

        /// A stream of `T` samples, the mixer's mono output on every channel. The audio
        /// thread takes the commands that are waiting and never waits for one.
        fn build<T: SizedSample + FromSample<f32>>(
            device: &cpal::Device,
            config: StreamConfig,
        ) -> Result<Self, String> {
            let (commands, waiting) = mpsc::channel::<Command>();
            let (report, failures) = mpsc::channel();
            let mut mixer = Mixer::new(config.sample_rate);
            let channels = usize::from(config.channels).max(1);
            let stream = device
                .build_output_stream(
                    config,
                    move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                        for command in waiting.try_iter() {
                            mixer.apply(command);
                        }
                        for frame in data.chunks_mut(channels) {
                            frame.fill(T::from_sample(mixer.next_sample()));
                        }
                    },
                    move |error: cpal::Error| {
                        // The stream plays on through these.
                        if !matches!(
                            error.kind(),
                            ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged
                        ) {
                            // The window may have dropped the stream already.
                            drop(report.send(error.to_string()));
                        }
                    },
                    None,
                )
                .map_err(|e| e.to_string())?;
            stream.play().map_err(|e| e.to_string())?;
            Ok(Self {
                commands,
                failures,
                rate_hz: config.sample_rate,
                _stream: stream,
            })
        }

        /// The stream's output rate.
        pub(super) fn rate_hz(&self) -> u32 {
            self.rate_hz
        }

        /// Hands the mixer `command`; a dead stream drops it, and [`Self::failure`] says why.
        pub(super) fn send(&self, command: Command) {
            drop(self.commands.send(command));
        }

        /// Why the stream stopped playing, once it has.
        pub(super) fn failure(&self) -> Option<String> {
            self.failures.try_recv().ok()
        }
    }
}

/// Without the `audio` feature there is no stream to open.
#[cfg(not(feature = "audio"))]
mod device {
    use std::convert::Infallible;

    use stunt_audio::mixer::Command;

    /// Never built.
    pub(super) struct Output(Infallible);

    impl Output {
        pub(super) fn open() -> Result<Self, String> {
            Err("this stuntreel was built without the `audio` feature".to_string())
        }

        pub(super) fn rate_hz(&self) -> u32 {
            match self.0 {}
        }

        pub(super) fn send(&self, _command: Command) {
            match self.0 {}
        }

        pub(super) fn failure(&self) -> Option<String> {
            match self.0 {}
        }
    }
}
