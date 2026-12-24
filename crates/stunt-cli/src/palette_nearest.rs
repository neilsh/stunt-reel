//! `stuntreel palette-nearest`: the classic palette entry nearest each `--rgb` in the snap range.

use clap::{CommandFactory as _, Parser};
use stunt_core::contracts::get_palette_rgb;
use stunt_scene::prop_assets::{SNAP_ENTRIES, nearest_index};

/// `palette-nearest` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel palette-nearest",
    about = about(),
    long_about = None
)]
struct Args {
    /// A colour as three decimal integers 0-255; repeat for more
    #[arg(long = "rgb", value_name = "R,G,B", required = true, value_parser = parse_rgb)]
    colours: Vec<[u8; 3]>,
}

/// The `--help` text: the range searched, the metric and the tie rule.
fn about() -> String {
    format!(
        "Print the nearest permitted classic palette index and colour for each --rgb.\n\
         Searches the Mode 13h palette, not the island palette (data/open/palette.toml) that open\n\
         models snap to when it is present.\n\
         Searches the model snap range, indices below {SNAP_ENTRIES} (0-{last}): entries \
         {SNAP_ENTRIES} and up are excluded,\n\
         among them the effect colours, the night-rewritten sky gradient (224-238) and the 16 \
         interface entries (240-255).\n\
         Metric: squared OKLab distance plus weighted squared chroma loss.\n\
         A tie takes the lowest index.",
        last = SNAP_ENTRIES - 1
    )
}

/// An `R,G,B` colour: exactly three decimal integers in `0..=255`.
fn parse_rgb(text: &str) -> Result<[u8; 3], String> {
    let channel = |field: &str| {
        field
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| field.parse::<u8>().ok())
            .flatten()
    };
    text.split(',')
        .map(channel)
        .collect::<Option<Vec<u8>>>()
        .and_then(|channels| <[u8; 3]>::try_from(channels).ok())
        .ok_or_else(|| "expected R,G,B, three integers 0-255".to_string())
}

/// The output line for one colour: `<r>,<g>,<b> -> <index> (<r>,<g>,<b>)`.
fn line([r, g, b]: [u8; 3]) -> String {
    let index = nearest_index([r, g, b].map(f32::from));
    let (pr, pg, pb) = get_palette_rgb(index);
    format!("{r},{g},{b} -> {index} ({pr},{pg},{pb})")
}

/// One [`line()`] per `--rgb` of `args`, in command-line order; exits after printing `--help`.
fn lines(args: impl IntoIterator<Item = String>) -> Result<Vec<String>, String> {
    let argv = std::iter::once("stuntreel palette-nearest".to_string()).chain(args);
    let args = match Args::try_parse_from(argv) {
        Ok(args) => args,
        Err(e) if e.use_stderr() => return Err(e.to_string()),
        Err(help) => help.exit(),
    };
    Ok(args.colours.into_iter().map(line).collect())
}

/// Help text for `stuntreel palette-nearest`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Args::command().render_help().to_string()
}

/// Runs `stuntreel palette-nearest` with `args` (without the subcommand name).
///
/// # Errors
/// When no `--rgb` is given or a value is not three integers in `0..=255`.
pub(crate) fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    for line in lines(args)? {
        println!("{line}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_on(args: &[&str]) -> Result<Vec<String>, String> {
        lines(args.iter().map(ToString::to_string))
    }

    #[test]
    fn prints_one_line_per_colour_in_command_line_order() {
        assert_eq!(
            run_on(&[
                "--rgb",
                "128,64,32",
                "--rgb",
                "252,0,252",
                "--rgb=007,000,0"
            ]),
            Ok(vec![
                "128,64,32 -> 133 (120,56,24)".to_string(),
                "252,0,252 -> 30 (248,108,176)".to_string(),
                line([7, 0, 0]),
            ])
        );
        assert!(line([7, 0, 0]).starts_with("7,0,0 -> "));
    }

    #[test]
    fn a_value_that_is_not_three_bytes_is_an_error() {
        for bad in [
            "", "a,0,0", "1.5,0,0", "+1,0,0", " 1,0,0", "256,0,0", "1,2", "1,2,3,4", "1,,3",
            "1,2,3,",
        ] {
            let Err(e) = run_on(&["--rgb", bad]) else {
                panic!("--rgb {bad:?} parses");
            };
            assert!(e.contains("three integers 0-255"), "{bad:?}: {e}");
        }
        let Err(e) = run_on(&["--rgb=-1,0,0"]) else {
            panic!("--rgb=-1,0,0 parses");
        };
        assert!(e.contains("three integers 0-255"), "{e}");
    }

    #[test]
    fn no_colour_is_an_error() {
        let Err(e) = run_on(&[]) else {
            panic!("no --rgb parses");
        };
        assert!(e.contains("--rgb"), "{e}");
    }

    #[test]
    fn the_help_names_the_range_the_metric_and_the_tie_rule() {
        let help = usage();
        for part in [
            "below 200 (0-199)",
            "not the island palette",
            "OKLab",
            "chroma loss",
            "lowest index",
        ] {
            assert!(help.contains(part), "{part:?} missing from {help}");
        }
    }
}
