//! `println!` panics when stdout cannot be written; this ends the run as a command-line tool
//! does instead. Rust ignores `SIGPIPE`, and restoring it takes `unsafe`.

use std::any::Any;
use std::panic::{self, UnwindSafe};
use std::process::ExitCode;

/// The exit code a shell gives a process that `SIGPIPE` ended: 128 + 13.
pub(crate) const BROKEN_PIPE_EXIT: u8 = 141;

/// How std's `println!` panic message starts.
const PREFIX: &str = "failed printing to stdout: ";

/// Runs `body`, ending quietly on a closed stdout and with an error on any other failed write
/// to it. The panic unwinds first, so temporary files are still removed.
pub(crate) fn run(body: impl FnOnce() -> ExitCode + UnwindSafe) -> ExitCode {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if cause(info.payload()).is_none() {
            previous(info);
        }
    }));
    match panic::catch_unwind(body) {
        Ok(code) => code,
        Err(payload) => match cause(&*payload) {
            // Windows reports a closed pipe as "The pipe is being closed. (os error 232)".
            Some(cause)
                if cause.starts_with("Broken pipe") || cause.ends_with("(os error 232)") =>
            {
                ExitCode::from(BROKEN_PIPE_EXIT)
            }
            Some(cause) => {
                eprintln!("[stuntreel error] write to stdout: {cause}");
                ExitCode::FAILURE
            }
            None => panic::resume_unwind(payload),
        },
    }
}

/// Unwinds to [`run`] as a closed stdout does, for a parent whose child found it closed.
pub(crate) fn closed() -> ! {
    panic::resume_unwind(Box::new(format!("{PREFIX}Broken pipe")))
}

/// The I/O error in a failed-`println!` panic payload, or `None` for any other panic.
fn cause(payload: &(dyn Any + Send)) -> Option<&str> {
    payload.downcast_ref::<String>()?.strip_prefix(PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn a_closed_stdout_drops_what_the_run_holds() {
        static DROPPED: AtomicBool = AtomicBool::new(false);
        struct Held;
        impl Drop for Held {
            fn drop(&mut self) {
                DROPPED.store(true, Ordering::SeqCst);
            }
        }
        let code = run(|| {
            let _held = Held;
            panic!("{PREFIX}Broken pipe");
        });
        assert!(DROPPED.load(Ordering::SeqCst));
        assert_eq!(
            format!("{code:?}"),
            format!("{:?}", ExitCode::from(BROKEN_PIPE_EXIT))
        );
    }
}
