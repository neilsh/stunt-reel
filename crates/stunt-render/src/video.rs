//! Streaming video container exporter piping raw RGBA frames to `ffmpeg`.
//!
//! Complies with Architectural Invariants:
//! - `[I4]` Discrete simulation ticks (50 Hz) temporal authoring.
//! - `[I6]` 4:3 physical display aspect ratio presentation.

use std::io::{ErrorKind, Read as _, Write as _};
use std::path::Path;
use std::process::{Child, ChildStderr, ChildStdin, Command, Stdio};
use std::thread::JoinHandle;

/// Bytes of `ffmpeg`'s stderr kept for [`VideoExportError::EncoderFailed`]; older output is dropped.
const STDERR_TAIL_BYTES: usize = 16 * 1024;

/// Reads `stderr` until EOF on a thread, so the encoder never blocks on a full pipe.
///
/// The thread returns the last [`STDERR_TAIL_BYTES`] bytes.
fn drain_stderr(mut stderr: ChildStderr) -> JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut tail = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            match stderr.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if let Some(chunk) = buf.get(..n) {
                        tail.extend_from_slice(chunk);
                    }
                    if tail.len() > STDERR_TAIL_BYTES {
                        // The branch above establishes the subtraction's bound.
                        let excess = tail.len() - STDERR_TAIL_BYTES;
                        tail.drain(..excess);
                    }
                }
                Err(err) if err.kind() == ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        tail
    })
}

/// Errors occurring during video container export via ffmpeg.
#[derive(Debug, thiserror::Error)]
pub enum VideoExportError {
    /// The `ffmpeg` executable was not found on `PATH`.
    #[error(
        "ffmpeg executable was not found on PATH. Video export requires ffmpeg (https://ffmpeg.org). Please install ffmpeg or add it to PATH."
    )]
    FfmpegNotFound,
    /// Failed to spawn the `ffmpeg` subprocess.
    #[error("Failed to spawn ffmpeg: {0}")]
    SpawnFailed(#[source] std::io::Error),
    /// An I/O error occurred communicating with `ffmpeg`.
    #[error("I/O error communicating with ffmpeg: {0}")]
    IoError(#[source] std::io::Error),
    /// The `ffmpeg` process exited with a non-zero exit code.
    #[error("ffmpeg exited with status {exit_code:?}: {}", .stderr.trim())]
    EncoderFailed {
        /// Process exit code, if available.
        exit_code: Option<i32>,
        /// The last 16 KiB of `ffmpeg`'s standard error.
        stderr: String,
    },
}

/// Streaming video container exporter piping raw RGBA frames over a subprocess pipe to `ffmpeg`.
#[derive(Debug)]
pub struct FfmpegVideoWriter {
    child: Child,
    stdin: Option<ChildStdin>,
    stderr_tail: Option<JoinHandle<Vec<u8>>>,
    width: u32,
    height: u32,
    fps: f32,
}

impl FfmpegVideoWriter {
    /// Checks whether the `ffmpeg` executable is installed and accessible on `PATH`.
    #[must_use]
    pub fn is_available() -> bool {
        Command::new("ffmpeg")
            .arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    /// Spawns an `ffmpeg` process ready to receive raw RGBA frames over standard input.
    ///
    /// Overwrites `path` (`-y`); `.webm` encodes VP9, any other extension H.264. `width` and
    /// `height` are pixels; `fps` is the rate of the frames supplied, independent of the 50 Hz
    /// film clock (`[I4]`).
    ///
    /// # Errors
    /// - [`VideoExportError::FfmpegNotFound`] if `ffmpeg` is not on `PATH`.
    /// - [`VideoExportError::SpawnFailed`] if the process cannot be started for any other reason.
    pub fn open(path: &Path, width: u32, height: u32, fps: f32) -> Result<Self, VideoExportError> {
        Self::open_with_duration(path, width, height, fps, None, None)
    }

    /// Spawns an `ffmpeg` process and trims the container to an authored duration.
    ///
    /// A constant frame rate cannot represent an arbitrary authored span exactly
    /// (`frame_count / fps` rounds to whole frames). Passing the authored duration
    /// adds ffmpeg's `-t` cut so the container length matches the film clock rather
    /// than the last encoded frame boundary.
    ///
    /// `sound` is an audio file any `ffmpeg` reads, complete before the call: Opus in `.webm`,
    /// PCM in `.avi`, AAC in any other. Without one the video has no sound track.
    ///
    /// # Errors
    /// The same as [`Self::open`].
    pub fn open_with_duration(
        path: &Path,
        width: u32,
        height: u32,
        fps: f32,
        duration_seconds: Option<f32>,
        sound: Option<&Path>,
    ) -> Result<Self, VideoExportError> {
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-hide_banner", "-loglevel", "error"])
            .arg("-y")
            .arg("-f")
            .arg("rawvideo")
            .arg("-vcodec")
            .arg("rawvideo")
            .arg("-pix_fmt")
            .arg("rgba")
            .arg("-s")
            .arg(format!("{width}x{height}"))
            .arg("-r")
            .arg(format!("{fps}"))
            .arg("-i")
            .arg("-");
        if let Some(sound) = sound {
            cmd.arg("-i")
                .arg(sound)
                .args(["-map", "0:v:0", "-map", "1:a:0"]);
        }

        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        if ext == "webm" {
            cmd.arg("-c:v").arg("libvpx-vp9");
        } else {
            cmd.arg("-c:v").arg("libx264").arg("-preset").arg("fast");
        }

        cmd.arg("-pix_fmt").arg("yuv420p").arg("-aspect").arg("4:3");

        if sound.is_some() {
            let codec = match ext.as_str() {
                "webm" => "libopus",
                // AVI cannot say how much encoder delay to skip, so a coded track starts late.
                "avi" => "pcm_s16le",
                _ => "aac",
            };
            cmd.args(["-c:a", codec, "-b:a", "128k"]);
        } else {
            cmd.arg("-an");
        }

        if let Some(duration) = duration_seconds
            && duration.is_finite()
            && duration > 0.0
        {
            cmd.arg("-t").arg(format!("{duration:.6}"));
        }

        cmd.arg(path);

        cmd.stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());

        let child = cmd.spawn().map_err(|err| {
            if err.kind() == ErrorKind::NotFound {
                VideoExportError::FfmpegNotFound
            } else {
                VideoExportError::SpawnFailed(err)
            }
        })?;

        Ok(Self::from_child(child, width, height, fps))
    }

    /// Wraps a spawned child whose stdin and stderr are piped.
    fn from_child(mut child: Child, width: u32, height: u32, fps: f32) -> Self {
        let stdin = child.stdin.take();
        let stderr_tail = child.stderr.take().map(drain_stderr);
        Self {
            child,
            stdin,
            stderr_tail,
            width,
            height,
            fps,
        }
    }

    /// Configured frame width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Configured frame height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Configured container framerate in Hertz.
    #[must_use]
    pub fn fps(&self) -> f32 {
        self.fps
    }

    /// Writes a single raw RGBA frame to the encoder pipe.
    ///
    /// # Errors
    /// [`VideoExportError::EncoderFailed`] if `ffmpeg` exited with an error, which closes the
    /// writer; else [`VideoExportError::IoError`] if its stdin is closed or the write fails.
    pub fn write_frame(&mut self, rgba_bytes: &[u8]) -> Result<(), VideoExportError> {
        let Some(stdin) = &mut self.stdin else {
            return Err(VideoExportError::IoError(std::io::Error::new(
                ErrorKind::BrokenPipe,
                "ffmpeg stdin stream is not open",
            )));
        };

        if let Err(error) = stdin.write_all(rgba_bytes) {
            // A broken pipe only says that ffmpeg is gone; its exit and stderr say why.
            if error.kind() == ErrorKind::BrokenPipe {
                self.close()?;
            }
            return Err(VideoExportError::IoError(error));
        }
        Ok(())
    }

    /// Closes standard input and waits for `ffmpeg` to finish encoding.
    ///
    /// # Errors
    /// - [`VideoExportError::IoError`] if waiting on the process fails.
    /// - [`VideoExportError::EncoderFailed`] if `ffmpeg` exits with a non-zero status.
    pub fn finish(mut self) -> Result<(), VideoExportError> {
        self.close()
    }

    /// Closes stdin and reaps `ffmpeg`, failing on a non-zero exit.
    fn close(&mut self) -> Result<(), VideoExportError> {
        drop(self.stdin.take());
        let status = self.child.wait().map_err(VideoExportError::IoError)?;
        let tail = self
            .stderr_tail
            .take()
            .and_then(|handle| handle.join().ok())
            .unwrap_or_default();
        if !status.success() {
            return Err(VideoExportError::EncoderFailed {
                exit_code: status.code(),
                stderr: String::from_utf8_lossy(&tail).to_string(),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    /// Stderr bytes the stand-in encoder writes before reading stdin; well past a pipe buffer.
    const STUB_STDERR_BYTES: usize = 256 * 1024;

    /// Frames written to the stand-in encoder: 1 MiB of 64x64 RGBA, more than a stdin pipe buffer
    /// holds, so `write_frame` blocks unless the child keeps reading stdin.
    const STUB_FRAMES: usize = 64;

    /// Stand-in encoder body, run as a child process by [`finish_with_stub`].
    ///
    /// It returns at once unless `STUNT_VIDEO_STUB` is set. `quit` exits at once with a marker on
    /// stderr; any other value floods stderr before it reads stdin, so a writer that never drains
    /// stderr deadlocks here.
    #[test]
    fn stderr_stub_child() {
        let Ok(mode) = std::env::var("STUNT_VIDEO_STUB") else {
            return;
        };
        let mut stderr = std::io::stderr();
        if mode == "quit" {
            stderr
                .write_all(b"ENCODER_QUIT_MARKER\n")
                .expect("stub stderr write");
            #[expect(clippy::exit, reason = "the stand-in encoder exits as ffmpeg would")]
            std::process::exit(3);
        }
        let chunk = [b'.'; 1024];
        for _ in 0..STUB_STDERR_BYTES / chunk.len() {
            stderr.write_all(&chunk).expect("stub stderr write");
        }
        let mut sink = Vec::new();
        std::io::stdin()
            .read_to_end(&mut sink)
            .expect("stub stdin read");
        if mode == "fail" {
            stderr
                .write_all(b"ENCODER_TAIL_MARKER\n")
                .expect("stub stderr write");
            panic!("stand-in encoder failure");
        }
    }

    /// Writes [`STUB_FRAMES`] frames and finishes against the stand-in child in `mode`.
    ///
    /// Runs on a thread so a regression that deadlocks fails the test instead of hanging it.
    fn finish_with_stub(
        mode: &'static str,
    ) -> Result<Result<(), VideoExportError>, mpsc::RecvTimeoutError> {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut cmd = Command::new(std::env::current_exe().expect("test binary path"));
            cmd.arg("stderr_stub_child")
                .env("STUNT_VIDEO_STUB", mode)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped());
            let child = cmd.spawn().expect("spawn stand-in encoder");
            let mut writer = FfmpegVideoWriter::from_child(child, 64, 64, 50.0);
            let frame = vec![0u8; 64 * 64 * 4];
            let result = (0..STUB_FRAMES)
                .try_for_each(|_| writer.write_frame(&frame))
                .and_then(|()| writer.finish());
            drop(tx.send(result));
        });
        rx.recv_timeout(Duration::from_secs(60))
    }

    #[test]
    fn write_and_finish_complete_when_stderr_exceeds_pipe_buffer() {
        finish_with_stub("ok")
            .expect("writer blocked: stand-in stderr not drained")
            .expect("clean encoder exit finishes Ok");
    }

    #[test]
    fn encoder_failed_carries_stderr_tail() {
        match finish_with_stub("fail").expect("writer blocked: stand-in stderr not drained") {
            Err(VideoExportError::EncoderFailed { exit_code, stderr }) => {
                // libtest exits 101 when the stand-in test panics.
                assert_eq!(exit_code, Some(101));
                assert!(stderr.contains("ENCODER_TAIL_MARKER"), "tail: {stderr:?}");
                assert!(stderr.len() <= STDERR_TAIL_BYTES, "tail is bounded");
            }
            other => panic!("expected EncoderFailed, got {other:?}"),
        }
    }

    #[test]
    fn a_write_to_an_exited_encoder_reports_what_it_said() {
        let result = finish_with_stub("quit").expect("the stand-in exits");
        let Err(VideoExportError::EncoderFailed { exit_code, stderr }) = result else {
            panic!("expected the encoder's own failure, got {result:?}");
        };
        assert_eq!(exit_code, Some(3));
        assert!(stderr.contains("ENCODER_QUIT_MARKER"), "{stderr}");
    }
}
