//! A closed or full stdout ends `stuntreel` without a panic.

use std::process::Command;

#[test]
fn a_closed_stdout_ends_quietly() {
    // Closed before the child is spawned, so its first write fails.
    let (reader, writer) = std::io::pipe().expect("pipe");
    drop(reader);
    let out = Command::new(env!("CARGO_BIN_EXE_stuntreel"))
        .args(["set", "vocab"])
        .stdout(writer)
        .output()
        .expect("run stuntreel");
    assert_eq!(out.status.code(), Some(141), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}

#[cfg(target_os = "linux")]
#[test]
fn a_full_stdout_is_an_error() {
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("open /dev/full");
    let out = Command::new(env!("CARGO_BIN_EXE_stuntreel"))
        .args(["set", "vocab"])
        .stdout(full)
        .output()
        .expect("run stuntreel");
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.starts_with("[stuntreel error] write to stdout: "),
        "{stderr}"
    );
}
