//! `stuntreel music-wav`: renders one XMIDI song of a game folder through our version of
//! the `AdLib` driver to a WAV file (#2894).

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use clap::{CommandFactory as _, Parser, ValueEnum};
use stunt_audio::{register_log, render_song};
use stunt_core::gtl::TimbreBank;
use stunt_core::vfs::res_regions;
use stunt_core::xmidi::read_song;

use crate::xmidi_catalogue::{find_case_insensitive, refuse_under_work};

/// The rendered sample rate.
const RATE_HZ: u32 = 48_000;

/// Which copy of the music files to play.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum Copy {
    /// The `AdLib` copy.
    Xma,
    /// The MT-32 copy.
    Xmm,
    /// The PC-speaker copy; a film that carries it plays it on the `AdLib` card under the
    /// shipped settings.
    Xmp,
}

impl Copy {
    /// The file extension this copy names.
    fn extension(self) -> &'static str {
        match self {
            Self::Xma => "XMA",
            Self::Xmm => "XMM",
            Self::Xmp => "XMP",
        }
    }
}

/// `music-wav` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel music-wav",
    about = "Render one XMIDI song of a game folder through the AdLib driver to a WAV file \
             (game audio: do not commit it)"
)]
struct Args {
    /// The game folder, holding `VDATA.BIN` and the `RES` music files
    #[arg(long, value_name = "DIR")]
    game: PathBuf,
    /// The song's chunk id, such as `0xC010`: `0xC0xx` is `MUSIC1`, `0xC1xx` `MUSIC2`
    #[arg(long, value_name = "ID", value_parser = parse_id)]
    song: u16,
    /// The copy of the music files to read
    #[arg(long, value_enum, default_value = "xma")]
    copy: Copy,
    /// The song's relative volume in percent; a music cue gives 6, 31, 56 or 81
    #[arg(long, value_name = "PERCENT", default_value_t = 81,
          value_parser = clap::value_parser!(u32).range(0..=100))]
    volume: u32,
    /// The WAV file to write (16-bit mono, 48 kHz); a path under `work/` is refused
    #[arg(long, value_name = "WAV")]
    out: PathBuf,
    /// Also write the OPL2 register writes as `tick,register,value` CSV (derived from the
    /// game: do not commit it)
    #[arg(long, value_name = "CSV")]
    opl_log: Option<PathBuf>,
}

/// A `u16` written in decimal or `0x` hex.
fn parse_id(text: &str) -> Result<u16, String> {
    let parsed = match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(hex) => u16::from_str_radix(hex, 16),
        None => text.parse(),
    };
    parsed.map_err(|e| format!("{text:?} is not a chunk id: {e}"))
}

/// Help text for `stuntreel music-wav`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Args::command().render_help().to_string()
}

/// Runs `stuntreel music-wav` with `args` (without the subcommand name).
///
/// # Errors
/// When the bank or the song is missing or unreadable, the song cannot play, or an output
/// is refused.
pub(crate) fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let argv = std::iter::once("stuntreel music-wav".to_string()).chain(args);
    let args = Args::try_parse_from(argv).unwrap_or_else(|e| e.exit());
    let game = args.game.as_path();
    let root = std::env::current_dir().map_err(|e| format!("current dir: {e}"))?;
    for out in std::iter::once(&args.out).chain(&args.opl_log) {
        refuse_under_work(out, &root)?;
    }
    let bank_path = game_file(game, "VDATA.BIN")?;
    let bank = TimbreBank::parse(&read(&bank_path)?)
        .map_err(|e| format!("{}: {e}", bank_path.display()))?;

    let [number, low] = args.song.to_be_bytes();
    let file = match number {
        0xC0 => 1,
        0xC1 => 2,
        _ => {
            return Err(format!(
                "0x{:04X} is not a song id (0xC0xx or 0xC1xx)",
                args.song
            ));
        }
    };
    let name = format!("MUSIC{file}.{}", args.copy.extension());
    let res_dir = game_file(game, "RES")?;
    let path = find_case_insensitive(&res_dir, &name)
        .ok_or_else(|| format!("{}: not found", res_dir.join(&name).display()))?;
    let data = read(&path)?;
    let split = res_regions(&data).map_err(|e| format!("{}: {e}", path.display()))?;
    // Region 0 is the name list, so the ids of songs start at 2.
    let region = usize::from(low)
        .checked_sub(1)
        .filter(|&k| k > 0)
        .and_then(|k| split.regions.get(k))
        .ok_or_else(|| format!("{name} has no song 0x{:04X}", args.song))?;
    let song = read_song(region).map_err(|e| format!("{name} 0x{:04X}: {e}", args.song))?;
    let pcm = render_song(&song, &bank, args.volume, RATE_HZ);
    if pcm.is_empty() {
        return Err(format!(
            "{name} 0x{:04X} cannot play: it lasts {} intervals",
            args.song, song.end_tick
        ));
    }
    write(&args.out, &wav(&pcm))?;
    if let Some(log_path) = &args.opl_log {
        let mut csv = String::from("tick,register,value\n");
        for w in register_log(&song, &bank, args.volume) {
            // Writing into a `String` cannot fail.
            _ = writeln!(csv, "{},0x{:02X},0x{:02X}", w.tick, w.register, w.value);
        }
        write(log_path, csv.as_bytes())?;
    }
    Ok(())
}

/// The entry of `game` named `name` ignoring case.
fn game_file(game: &Path, name: &str) -> Result<PathBuf, String> {
    find_case_insensitive(game, name)
        .ok_or_else(|| format!("{}: not found", game.join(name).display()))
}

/// `fs::read` with the path in the error.
fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))
}

/// `fs::write` with the path in the error.
fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::write(path, bytes).map_err(|e| format!("write {}: {e}", path.display()))
}

/// A 16-bit mono WAV file of `pcm` at [`RATE_HZ`].
fn wav(pcm: &[f32]) -> Vec<u8> {
    let data_len = u32::try_from(pcm.len().saturating_mul(2)).unwrap_or(u32::MAX - 36);
    let mut out = Vec::with_capacity(44 + pcm.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&data_len.saturating_add(36).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE_HZ.to_le_bytes());
    out.extend_from_slice(&(RATE_HZ * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // bytes a frame
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &sample in pcm {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "clamped to the i16 range first"
        )]
        let value = (sample * 32_768.0).round().clamp(-32_768.0, 32_767.0) as i16;
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}
