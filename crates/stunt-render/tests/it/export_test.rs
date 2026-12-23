#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr,
    clippy::default_trait_access,
    clippy::items_after_statements,
    reason = "integration tests assert by panicking, and their helpers sit outside #[test] fns"
)]
//! Automated offline verification for video container export.
//!
//! Validates Gate G08 and system invariants:
//! - `[I4]` Discrete simulation ticks temporal authoring.
//! - `[I6]` 4:3 physical display aspect ratio presentation.
//! - `[I7]` Synthetic fixture execution.
//!
//! The interval frame-capture test moved to `gpu/renderer.rs`, where it drives the Renderer
//! entry point with a counting sink instead of constructing GPU state.

use std::fs;
use std::path::PathBuf;
use stunt_render::{FfmpegVideoWriter, VideoExportError};

fn get_temp_test_dir(name: &str) -> PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("time calculation")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("stuntreel_{name}_{nonce}"));
    fs::create_dir_all(&dir).expect("create test temp dir");
    dir
}

#[test]
fn test_video_export_container_validity_or_graceful_missing_dep() {
    let test_dir = get_temp_test_dir("video_test");
    let video_path = test_dir.join("test_export.mp4");

    if !FfmpegVideoWriter::is_available() {
        // (c) Verify graceful missing-dependency behavior
        let res = FfmpegVideoWriter::open(&video_path, 320, 240, 30.0);
        assert!(matches!(res, Err(VideoExportError::FfmpegNotFound)));
        let err_msg = format!("{}", res.err().unwrap());
        assert!(
            err_msg.contains("ffmpeg"),
            "Error message must clearly mention ffmpeg"
        );
        drop(fs::remove_dir_all(&test_dir));
        return;
    }

    // When ffmpeg is available, verify container creation
    let mut exporter =
        FfmpegVideoWriter::open(&video_path, 320, 240, 30.0).expect("spawn ffmpeg exporter");

    assert_eq!(exporter.width(), 320);
    assert_eq!(exporter.height(), 240);
    assert!((exporter.fps() - 30.0).abs() < 1e-4);

    // Push 10 frames of dummy RGBA data (320 * 240 * 4 bytes)
    let frame_bytes = vec![180u8; 320 * 240 * 4];
    for _ in 0..10 {
        exporter
            .write_frame(&frame_bytes)
            .expect("write frame to video stream");
    }
    exporter.finish().expect("finish video encoding");

    assert!(video_path.exists(), "Exported video file must exist");
    let metadata = fs::metadata(&video_path).expect("read video metadata");
    assert!(
        metadata.len() > 1000,
        "Video container must be non-empty and well-formed"
    );

    // Verify MP4 ftyp box in bytes 4..8
    let video_bytes = fs::read(&video_path).expect("read video bytes");
    assert!(video_bytes.len() > 32);
    assert_eq!(&video_bytes[4..8], b"ftyp", "Valid MP4 ftyp container box");

    // Cleanup
    drop(fs::remove_dir_all(&test_dir));
}

/// A 16-bit mono 48 kHz WAV file of `samples` samples of a square wave.
fn wav(samples: u32) -> Vec<u8> {
    let mut out = b"RIFF".to_vec();
    out.extend((36 + samples * 2).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([1, 0, 1, 0]);
    out.extend(48_000u32.to_le_bytes());
    out.extend(96_000u32.to_le_bytes());
    out.extend([2, 0, 16, 0]);
    out.extend(b"data");
    out.extend((samples * 2).to_le_bytes());
    out.extend((0..samples).flat_map(|n| if n % 96 < 48 { [0, 32] } else { [0, 224] }));
    out
}

#[test]
fn test_each_container_holds_a_sound_track_only_when_given_one() {
    if !FfmpegVideoWriter::is_available() {
        return;
    }
    let test_dir = get_temp_test_dir("video_sound_test");
    let sound = test_dir.join("sound.wav");
    fs::write(&sound, wav(16_000)).expect("write the sound");
    // What each container writes to name an audio track.
    let marks: [(&str, &[u8]); 4] = [
        ("mp4", b"mp4a"),
        ("mkv", b"A_AAC"),
        ("webm", b"A_OPUS"),
        ("avi", b"auds"),
    ];
    for (ext, mark) in marks {
        for sound in [None, Some(sound.as_path())] {
            let path = test_dir.join(format!("out.{ext}"));
            let mut writer =
                FfmpegVideoWriter::open_with_duration(&path, 64, 48, 30.0, Some(1.0 / 3.0), sound)
                    .expect("spawn ffmpeg");
            for _ in 0..10 {
                writer.write_frame(&[180; 64 * 48 * 4]).expect("write");
            }
            writer.finish().expect("finish");
            let bytes = fs::read(&path).expect("read the video");
            let found = bytes.windows(mark.len()).any(|window| window == mark);
            assert_eq!(found, sound.is_some(), "{ext}");
        }
    }
    drop(fs::remove_dir_all(&test_dir));
}

#[test]
fn test_video_export_error_display_and_traits() {
    let not_found = VideoExportError::FfmpegNotFound;
    let not_found_str = format!("{not_found}");
    assert!(not_found_str.contains("ffmpeg executable was not found"));
    assert!(not_found_str.contains("https://ffmpeg.org"));

    let failed = VideoExportError::EncoderFailed {
        exit_code: Some(1),
        stderr: "codec error".to_string(),
    };
    let failed_str = format!("{failed}");
    assert!(failed_str.contains("status Some(1)"));
    assert!(failed_str.contains("codec error"));

    let io_err = VideoExportError::IoError(std::io::Error::new(
        std::io::ErrorKind::BrokenPipe,
        "broken pipe",
    ));
    use std::error::Error as _;
    assert!(io_err.source().is_some());
}
