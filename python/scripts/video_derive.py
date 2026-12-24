"""Derive a video capture's per-frame columns and check it against the pinned frames.

Subcommands, each on one video capture directory (``<data root>/captures-video/<slug>`` or any
``--dir``, such as a ``capture-video --out`` recording):

* ``derive``: write ``derived.json`` beside ``meta.json``: ``source`` hashes of ``meta.json`` and
  the AVI, the ``rules``, and the columns ``render_tick`` (ADR 0057) and ``palette_step``. The file is local only, never archived, and rewritten freely.
* ``reference-check <film>``: compare the video with the film's pinned frame capture
  (``references.toml``): offset histogram, pixel-equal fractions, and each page as exact, split or band. Derives the
  columns first and writes the check into ``derived.json``. With ``--stream``, compare the stream
  (``stream.mkv``) instead, by palette index; this writes nothing.
* ``replay <dir> <dir>``: say whether two recordings of one film are identical, AVI and log, and the stream's
  recorded hashes when both have a ``stream.json``.
* ``pairing``: test ADR 0057's pairing rule on the last frame of each slot_clock run, without a render (does a
  key name one picture) and, with ``--render <store>``, against a render store of the film. With ``--stream``,
  the pictures come from the stream and the AVI is not decoded; with ``--drop-held``, the AVI's pictures on
  the stream's unheld run ends.
* ``whole [film]``: test whether the stream's per-frame ``A000`` flag predicts that an AVI frame is a
  whole picture, over a row range. Reads ``stream.mkv`` and the AVI; writes nothing.
* ``prev-words <film>``: derive each pinned page's previous-frame slot words (``prev_slot_clock``, ``prev_slot_ticks``) from the video log, checking each page's own words against the log's row at its ``emu_frame``. Prints the counts; with ``--out DIR``, writes a copy of the pinned capture with the words set, and with ``--replace`` swaps that copy into the capture store in its place (ADR 0028), as ``capture-ref --replace`` does; either is refused unless every page got them.
* ``bank-words <film>``: read angle-bank word 0x12 at each pinned page's ``emu_frame`` and the frame before from a log that carries it (#1657), matching pages as ``prev-words`` does, and count the log rows where ``p10`` moved but the word is not its change since the row before. Prints the counts and how many pages have each word zero; with ``--table FILE``, writes the words per page as JSON, and with ``--out DIR`` or ``--replace``, writes the pinned capture with ``bank_word_12``, ``prev_bank_word_12`` and the previous-frame slot words set, as ``prev-words`` does; each is refused unless every page got them.
"""

from __future__ import annotations

import argparse
import json
import shutil
import sys
from dataclasses import replace
from pathlib import Path
lazy from collections.abc import Callable, Sequence

from stunt_reel import capture_store, dataroot, parity_layout, references, video_check
from stunt_reel.parity_artifacts import (
    RenderStore,
    VideoDerived,
    derive_video,
    load_video_capture,
    read_video_derived,
    set_bank_words,
    set_previous_slot_words,
    write_video_derived,
)


def parse_args(argv: Sequence[str] | None = None) -> argparse.Namespace:
    """Parse command-line arguments."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument(
        "--data-root", type=Path, default=None, help="data root (default: configured)"
    )
    commands = parser.add_subparsers(dest="command", required=True)

    def add_target(command: argparse.ArgumentParser, *, film: bool) -> None:
        if film:
            command.add_argument("film", help="the research/parity/references.toml row, e.g. ctry")
        command.add_argument(
            "--dir",
            type=dataroot.data_path_arg,
            default=None,
            help="the video capture directory (default: the film's captures-video folder)",
        )

    derive = commands.add_parser("derive", help="write derived.json beside meta.json")
    derive.add_argument("film", nargs="?", help="a references.toml row (or name --dir)")
    derive.add_argument("--dir", type=dataroot.data_path_arg, default=None)
    check = commands.add_parser("reference-check", help="compare with the pinned frame capture")
    add_target(check, film=True)
    check.add_argument(
        "--search",
        type=int,
        default=video_check.REFERENCE_SEARCH,
        help="largest offset searched, at least 4",
    )
    check.add_argument(
        "--stream",
        action="store_true",
        help="compare the stream (stream.mkv) by palette index; writes nothing",
    )
    replay = commands.add_parser("replay", help="compare two recordings of one film")
    replay.add_argument("first", type=dataroot.data_path_arg)
    replay.add_argument("second", type=dataroot.data_path_arg)
    pairing = commands.add_parser("pairing", help="test the pairing rule on run-end frames")
    add_target(pairing, film=False)
    pairing.add_argument("film", nargs="?", help="a references.toml row (or name --dir)")
    pairing.add_argument(
        "--key-row",
        choices=("last", "first"),
        default="last",
        help="the row of each run of one slot_clock whose words key the picture (default last)",
    )
    pairing.add_argument(
        "--render", type=dataroot.data_path_arg, default=None, help="a render store of the film"
    )
    pictures = pairing.add_mutually_exclusive_group()
    pictures.add_argument(
        "--stream",
        action="store_true",
        help="take the pictures from stream.mkv, not the AVI (the AVI is not decoded)",
    )
    pictures.add_argument(
        "--drop-held",
        action="store_true",
        help="keep the AVI's pictures but leave out the run ends the stream.json holds "
        "(the frames --stream scores); refused without a stream.json",
    )
    whole = commands.add_parser(
        "whole", help="test the stream's composed flag against whole AVI frames"
    )
    add_target(whole, film=False)
    whole.add_argument("film", nargs="?", help="a references.toml row (or name --dir)")
    whole.add_argument(
        "--rows",
        default=f"{video_check.REFERENCE_ROWS[0]},{video_check.REFERENCE_ROWS[1]}",
        help="inclusive row range compared (default 0,184)",
    )
    bank = commands.add_parser("bank-words", help="read word 0x12 at the pinned pages")
    add_target(bank, film=True)
    bank.add_argument(
        "--table",
        type=Path,
        default=None,
        help="write the words per page as JSON; FILE must not exist",
    )
    bank_written = bank.add_mutually_exclusive_group()
    bank_written.add_argument(
        "--out",
        type=dataroot.data_path_arg,
        default=None,
        help="write a copy of the pinned capture with the bank and previous slot words set; "
        "DIR must not exist",
    )
    bank_written.add_argument(
        "--replace",
        action="store_true",
        help="swap the copy into the capture store in place of the pinned capture",
    )
    prev = commands.add_parser(
        "prev-words", help="derive the pinned pages' previous-frame slot words"
    )
    add_target(prev, film=True)
    written = prev.add_mutually_exclusive_group()
    written.add_argument(
        "--out",
        type=dataroot.data_path_arg,
        default=None,
        help="write a copy of the pinned capture with the words set; DIR must not exist",
    )
    written.add_argument(
        "--replace",
        action="store_true",
        help="swap the copy into the capture store in place of the pinned capture",
    )
    return parser.parse_args(argv)


def resolve_dir(args: argparse.Namespace, root: Path) -> Path:
    """The video capture directory the arguments name."""
    if args.dir is not None:
        directory: Path = args.dir
        return directory
    if not args.film:
        raise ValueError("name a film or --dir")
    pointer = references.read_reference(root, args.film)
    return root / parity_layout.video_path(pointer.slug)


def report(line: str) -> None:
    """Print one line the way the capture scripts do."""
    print(f"[video-derive] {line}", flush=True)


def kept_check(directory: Path, derived: VideoDerived) -> VideoDerived:
    """*derived* with the ``reference_check`` of the file already in *directory*, when that file
    was derived from the same two files and its check still stands."""
    try:
        old = read_video_derived(directory)
    except OSError, ValueError:
        return derived
    if old.source != derived.source or old.rules != derived.rules:
        return derived
    return replace(derived, reference_check=old.reference_check)


def run_derive(directory: Path) -> int:
    """Write ``derived.json`` for *directory*, keeping a reference check made from the same files."""
    derived = kept_check(directory, derive_video(directory))
    write_video_derived(directory, derived)
    rows = len(derived.frames.render_tick)
    report(
        f"{directory}: {rows} rows, render_tick {derived.rules.render_tick}, "
        f"{sum(derived.frames.palette_step)} palette steps"
    )
    return 0


def run_reference_check(directory: Path, film: str, root: Path, search: int) -> int:
    """Compare the video with *film*'s pinned frame capture and record the check."""
    capture = load_video_capture(directory)
    with references.open_reference(root, film) as held:
        matches, skipped = video_check.page_matches(directory, capture, held, search=search)
        digest = references.capture_digest(held)
    check = video_check.summarise(matches, skipped, digest=digest, search=search)
    write_video_derived(directory, derive_video(directory, check))
    report(f"{film}: {check.pages} pages ({check.skipped} skipped), digest {digest[:12]}")
    report(f"offsets from emu_frame - capture_start_frame - 1: {check.offsets}")
    report(
        f"pixel-equal rows {check.rows[0]}..{check.rows[1]}: min {check.pixel_equal.min:.4%}, "
        f"median {check.pixel_equal.median:.4%}; exact {check.exact_pages}, "
        f"split {check.split_pages}, band {check.band_pages} of {len(matches)}"
    )
    return 0


def run_stream_check(directory: Path, film: str, root: Path, search: int) -> int:
    """Compare *directory*'s stream with *film*'s pinned frame capture; writes nothing."""
    capture = load_video_capture(directory)
    with references.open_reference(root, film) as held:
        matches, skipped = video_check.stream_page_matches(directory, capture, held, search=search)
    check = video_check.summarise_stream(matches, skipped)
    report(f"{film}: {check.pages} pages ({check.skipped} skipped), stream from {directory}")
    report(f"offsets from emu_frame: {check.offsets}")
    report(
        f"exact {check.exact_pages}, on held frames {check.on_held_pages}, "
        f"palette equal {check.palette_equal_pages} of {len(matches)} compared"
    )
    return 0


def run_replay(first: Path, second: Path) -> int:
    """Report whether two recordings are identical; 1 when they differ."""
    replay = video_check.replay_report(first, second)
    report(f"AVI bytes identical: {replay.video_identical}")
    report(f"meta.json bytes identical: {replay.meta_identical}")
    if replay.stream_identical is None:
        report("stream: not compared (a recording lacks stream.json)")
    else:
        report(f"stream hashes identical: {replay.stream_identical}")
    for column, index in replay.differing.items():
        report(f"differs: {column} (first at {index})")
    return 0 if replay.identical else 1


def run_prev_words(
    directory: Path, reference: Path, out: Path | None, *, store: Path | None = None
) -> int:
    """Report the previous-frame words *directory*'s log gives *reference*'s pages; with *out*,
    write a copy of *reference* holding them, and with *store* swap that copy into *store*.
    0 done, 2 refused."""
    previous = video_check.previous_slot_words(load_video_capture(directory), reference)
    report(
        f"{len(previous.words)} of {previous.pages} pages derived, "
        f"{len(previous.missing)} without a log row, "
        f"{len(previous.mismatched)} whose own words differ from the log"
    )
    for label, ordinals in (
        ("without a log row", previous.missing),
        ("whose own words differ", previous.mismatched),
    ):
        if ordinals:
            report(f"{label}: {', '.join(str(ordinal) for ordinal in ordinals[:10])}")
    return _write_copy(
        reference,
        out,
        store,
        refused=(len(previous.missing), len(previous.mismatched)),
        apply=lambda directory: set_previous_slot_words(directory, previous.words),
    )


def _write_copy(
    reference: Path,
    out: Path | None,
    store: Path | None,
    *,
    refused: tuple[int, int],
    apply: Callable[[Path], None],
) -> int:
    """Copy *reference* to *out*, or swap a copy into *store*, with *apply* run on the copy.

    Refused (2) when *out* exists or *refused* (pages without a log row, pages that differ) is
    not ``(0, 0)``; 0 when written or when neither target is given.
    """
    target = out or store
    if target is None:
        return 0
    if out is not None and out.exists():
        print(f"video-derive: {out} already exists", file=sys.stderr)
        return 2
    if refused != (0, 0):
        print(
            f"video-derive: {refused[0]} pages have no log row and "
            f"{refused[1]} differ; refusing to write {target}",
            file=sys.stderr,
        )
        return 2
    if out is not None:
        shutil.copytree(reference, out)
        apply(out)
        report(f"wrote {out}: capture digest {references.capture_digest(out)}")
        return 0
    staged = capture_store.stage(target)
    try:
        shutil.copytree(reference, staged, dirs_exist_ok=True)
        apply(staged)
        capture_store.publish(staged, target)
    except BaseException:
        capture_store.discard(staged)
        raise
    report(f"replaced {target}: capture digest {references.capture_digest(target)}")
    return 0


def run_bank_words(
    directory: Path,
    reference: Path,
    table: Path | None,
    out: Path | None = None,
    *,
    store: Path | None = None,
) -> int:
    """Report word 0x12 at *reference*'s pages from *directory*'s log; with *table*, write them.

    With *out*, write a copy of *reference* holding the bank words and the previous-frame slot
    words, and with *store* swap that copy into *store*, as :func:`run_prev_words` does.
    0 done, 2 refused.
    """
    capture = load_video_capture(directory)
    bank = video_check.bank_words(capture, reference)
    report(
        f"{len(bank.words)} of {bank.pages} pages derived, "
        f"{len(bank.missing)} without a log row, "
        f"{len(bank.mismatched)} whose own words differ from the log, "
        f"{bank.off_step} log rows where p10 moved but word 0x12 is not its change"
    )
    for label, ordinals in (
        ("without a log row", bank.missing),
        ("whose own words differ", bank.mismatched),
    ):
        if ordinals:
            report(f"{label}: {', '.join(str(ordinal) for ordinal in ordinals[:10])}")
    zero = sum(word == 0 for word, _ in bank.words.values())
    prev_zero = sum(prev == 0 for _, prev in bank.words.values())
    report(f"word 0x12 zero on {zero} pages, and one frame before on {prev_zero}")
    if table is not None and table.exists():
        print(f"video-derive: {table} already exists", file=sys.stderr)
        return 2
    if out is not None or store is not None:
        previous = video_check.previous_slot_words(capture, reference)
        if (previous.missing, previous.mismatched) != (bank.missing, bank.mismatched):
            raise video_check.VideoCheckError("the slot and bank words matched different pages")

        def apply(copy: Path) -> None:
            set_previous_slot_words(copy, previous.words)
            set_bank_words(copy, bank.words)

        written = _write_copy(
            reference,
            out,
            store,
            refused=(len(bank.missing), len(bank.mismatched)),
            apply=apply,
        )
        if written != 0 or table is None:
            return written
    if table is None:
        return 0
    if bank.missing or bank.mismatched:
        print(
            f"video-derive: {len(bank.missing)} pages have no log row and "
            f"{len(bank.mismatched)} differ; refusing to write {table}",
            file=sys.stderr,
        )
        return 2
    rows = [
        {"ordinal": ordinal, "bank_word_12": word, "prev_bank_word_12": prev}
        for ordinal, (word, prev) in sorted(bank.words.items())
    ]
    document = {"capture_digest": references.capture_digest(reference), "pages": rows}
    table.write_text(json.dumps(document, indent=1) + "\n", encoding="utf-8")
    report(f"wrote {table}: {len(rows)} pages")
    return 0


def run_pairing(
    directory: Path,
    render: Path | None,
    key_row: str,
    *,
    stream: bool,
    held: frozenset[int] | None = None,
) -> int:
    """Test the pairing rule on *directory*'s run-end frames, pictures from the stream if asked.

    *held* leaves those frames' run ends out of an AVI pairing (``--drop-held``).
    """
    capture = load_video_capture(directory)
    derived = read_video_derived(directory)
    store = RenderStore(render) if render is not None else None
    check = video_check.pairing_check(
        directory,
        capture,
        derived.frames.render_tick,
        store=store,
        key_row=key_row,
        stream=video_check.load_stream(directory) if stream else None,
        held=held,
    )
    report(
        f"{check.runs} runs of one slot_clock, {check.multi_frame_runs} of two or more frames, "
        f"slot_ticks varies in {check.ticks_vary} of those; words from the {key_row} row"
    )
    report(
        f"{check.frames} frames, {check.run_ends} run ends, {check.in_palette_window} in a "
        f"palette write's lag window, {check.compared} compared"
    )
    for name, groups in (("render_tick", check.by_render_tick), ("film_tick", check.by_film_tick)):
        report(
            f"key {name}: {groups.shared} shared keys, {groups.conflicting} name more than one "
            f"picture ({groups.conflicting_frames} frames)"
        )
    report(f"render_tick falls between consecutive compared frames: {check.render_tick_falls}")
    if stream or held is not None:
        report(f"stream: {check.held_dropped} run-end rows on held frames left out")
    if check.render is not None:
        pairing = check.render
        report(
            f"render, {pairing.compared} frames: best offset from render_tick {pairing.best_offset}"
        )
        report(f"mean SSIM by offset {pairing.mean_ssim}")
        report(
            f"tag SSIM {pairing.tag_ssim:.4f}; rule no lower on {pairing.rule_not_worse}, "
            f"higher on {pairing.rule_better_where_differs} of {pairing.tag_differs} frames "
            "where the tag differs"
        )
    return 0


def parse_rows(value: str) -> tuple[int, int]:
    """The inclusive rows named by ``a,b``; ValueError when malformed or reversed."""
    parts = value.split(",")
    if len(parts) != 2:
        raise ValueError(f"--rows is {value!r}, expected a,b")
    try:
        low, high = int(parts[0]), int(parts[1])
    except ValueError:
        raise ValueError(f"--rows is {value!r}, expected two integers") from None
    if low > high:
        raise ValueError(f"--rows is {value!r}, but {low} is above {high}")
    return low, high


def run_whole(directory: Path, rows_text: str) -> int:
    """Report whether the stream's composed flag predicts a whole AVI frame."""
    capture = load_video_capture(directory)
    rows = parse_rows(rows_text)
    check = video_check.whole_check(directory, capture, rows=rows)
    report(
        f"{directory}: {check.frames} rows, {check.in_palette_window} in a palette write's lag "
        f"window, {check.compared} compared"
    )
    report(
        f"rows {rows[0]}..{rows[1]}: {check.flagged} flagged, {check.whole} whole by offset "
        f"{check.whole_by_offset}"
    )
    report(
        f"flag whole: {check.flagged_whole}, flag not whole: {check.flagged_not_whole}; "
        f"unflagged whole: {check.unflagged_whole}, unflagged not whole: "
        f"{check.unflagged_not_whole}"
    )
    report(
        f"precision P(whole | flag) {check.precision:.4f}, "
        f"recall P(flag | whole) {check.recall:.4f}"
    )
    return 0


def main(argv: Sequence[str] | None = None) -> int:
    """Run one subcommand; 0 done, 1 recordings differ, 2 refused."""
    args = parse_args(argv)
    root = dataroot.data_root_flag(args.data_root)
    try:
        if args.command == "replay":
            return run_replay(args.first, args.second)
        directory = resolve_dir(args, root)
        if args.command == "prev-words":
            store = None
            if args.replace:
                slug = references.read_reference(root, args.film).slug
                store = root / parity_layout.frames_path(slug)
            with references.open_reference(root, args.film) as pinned:
                return run_prev_words(directory, pinned, args.out, store=store)
        if args.command == "bank-words":
            bank_store = None
            if args.replace:
                slug = references.read_reference(root, args.film).slug
                bank_store = root / parity_layout.frames_path(slug)
            with references.open_reference(root, args.film) as pinned:
                return run_bank_words(directory, pinned, args.table, args.out, store=bank_store)
        if args.command == "derive":
            return run_derive(directory)
        if args.command == "reference-check":
            if args.stream:
                return run_stream_check(directory, args.film, root, args.search)
            return run_reference_check(directory, args.film, root, args.search)
        if args.command == "whole":
            return run_whole(directory, args.rows)
        held = video_check.held_frames(directory) if args.drop_held else None
        run_derive(directory)
        return run_pairing(directory, args.render, args.key_row, stream=args.stream, held=held)
    except (ValueError, references.ReferenceCaptureError, video_check.VideoCheckError) as err:
        print(f"video-derive: {err}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
