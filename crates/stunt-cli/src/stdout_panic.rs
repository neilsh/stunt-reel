//! `println!` panics when stdout cannot be written; this ends the run as a command-line tool
//! does instead. Rust ignores `SIGPIPE`, and restoring it takes `unsafe`.

use std::panic;
use std::process;

/// The exit code a shell gives a process that `SIGPIPE` ended: 128 + 13.
const BROKEN_PIPE_EXIT: i32 = 141;

/// Ends the process quietly on a closed stdout, and with an error on any other failed write
/// to it; every other panic reaches the previous hook.
#[expect(
    clippy::exit,
    reason = "a panic hook cannot return an exit code, and unwinding would print the panic"
)]
pub(crate) fn install() {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let message = info.payload().downcast_ref::<String>();
        match message.and_then(|m| m.strip_prefix("failed printing to stdout: ")) {
            Some(cause) if cause.starts_with("Broken pipe") => process::exit(BROKEN_PIPE_EXIT),
            // Windows reports a closed pipe as "The pipe is being closed. (os error 232)".
            Some(cause) if cause.ends_with("(os error 232)") => process::exit(BROKEN_PIPE_EXIT),
            Some(cause) => {
                eprintln!("[stuntreel error] write to stdout: {cause}");
                process::exit(1);
            }
            None => previous(info),
        }
    }));
}
