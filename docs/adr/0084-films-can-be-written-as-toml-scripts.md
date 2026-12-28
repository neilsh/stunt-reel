# Films can be written as TOML scripts

## Status

accepted 2026-12-27 for [#3752](https://github.com/neilsh/stunt-reel/issues/3752), the owner's choice.

## Context

`stuntreel` plays `.FLM` films, and nothing lets anyone write one, or change an existing one, as text.
[`docs/SPEC.md` § 2.1](../SPEC.md#21-explicit-scope-boundaries--non-goals) covers playing films and excludes the game's authoring screens, so writing films is new scope.
The wanted use is that the owner describes a film, Claude writes it as a script, and the tool turns the script into a film.
The same tool turns an existing film into a script, so that Claude can change it.
The [design](../../work/2026-12/3752_film-script/spec.md) has the approaches and the trial behind this record.

## Decision

* `stuntreel` may write films from a TOML script, and export films to one.
  [The film script format](../film-script.md) holds the rules of the script.
* The work lives in a new crate, `crates/stunt-script`, which takes text and returns a film and reads no file, environment or clock.
* A graphical editor, a timeline and `.ALL` archives stay out.
  Without an `.ALL` for the new film, the original DOS player cannot play it.
* No script exported from a game or community film is committed or hosted: it is that film's content.
* The crate may take `serde`, `toml`, `thiserror`, `glam` and `schemars`.

## Considered Options

* **A Rust crate** (chosen): one program for players and authors, reusing the `.FLM` encoder, and able to run in the web player later.
  The throwaway Python trial is rewritten.
* **Port the Python trial into `python/stunt_reel`**: working code soonest, but a second `.FLM` encoder to keep in step, and Python to install for authors.
* **Export in Python, build in Rust**: less to rewrite, but the coordinate and angle rules live twice.
* **JSON** in place of TOML: no comments, and `serde_json` keeps the last of two items with one name.
* **KDL** in place of TOML: the official `kdl` crate's `serde` support is best effort, since its data model tells arguments, properties and child nodes apart and `serde` does not, so some types would need hand-written mapping (its `de.rs`, version 6.7.1).

## Consequences

* The project now maintains a script format with a version number.
* Films from the game, films from community authors and films built from a script are all read by the same player.
