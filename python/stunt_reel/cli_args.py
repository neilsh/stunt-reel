"""Arguments the mise tasks' scripts share, so that one flag means the same thing in each."""

from __future__ import annotations

import argparse
import os
from dataclasses import dataclass
from typing import Any, override
lazy from pathlib import Path

lazy from stunt_reel import batch_films, dataroot, parity_layout, references

__all__ = [
    "Film",
    "FilmError",
    "add_renamed",
    "film_arg",
    "film_path_arg",
    "reference_name_arg",
]


class FilmError(ValueError):
    """A reference film whose ``.FLM`` cannot be found; the message says why."""


def add_renamed(
    container: argparse._ActionsContainer, *flags: str, old: str, **kwargs: Any
) -> argparse.Action:
    """``container.add_argument(*flags)``, still parsing *old*, which ``--help`` does not show."""
    if "dest" in kwargs and "action" not in kwargs:
        kwargs.setdefault("metavar", flags[-1].lstrip("-").upper().replace("-", "_"))
    action = container.add_argument(*flags, old, **kwargs)
    # The parser's own lookup table keeps *old*; help, usage and errors read this list.
    action.option_strings = [flag for flag in action.option_strings if flag != old]
    return action


def _spells_path(text: str) -> bool:
    """Whether *text* is written as a path, which no reference film's name is."""
    return os.sep in text or "/" in text or text.lower().endswith(".flm")


def _reference_names() -> tuple[str, ...]:
    return references.reference_films(dataroot.data_root())


def _unknown(text: str, names: tuple[str, ...]) -> argparse.ArgumentTypeError:
    return argparse.ArgumentTypeError(
        f"{text!r} is neither a .FLM file nor a reference film: {', '.join(names)}"
    )


@dataclass(frozen=True)
class Film:
    """A ``--film`` value: a reference film's name, or a film's path read against the data root.

    Exactly one of ``reference`` and ``path`` is set.
    """

    reference: str | None = None
    path: Path | None = None

    @override
    def __str__(self) -> str:
        return self.reference or str(self.path)

    @property
    def stem(self) -> str:
        """The name a run files its output under: the reference film's, else the file's."""
        return str(self.reference) if self.path is None else self.path.stem.lower()

    def _slug(self, root: Path) -> str:
        assert self.reference is not None  # noqa: S101 - a path's film has no row
        try:
            return references.read_reference(root, self.reference).slug
        except references.ReferenceCaptureError as err:
            raise FilmError(str(err)) from err

    def flm(self, root: Path) -> Path:
        """The film's ``.FLM``: the path given, or the reference film's in *root*'s corpus."""
        if self.path is not None:
            return self.path
        slug = self._slug(root)
        corpus = dataroot.corpus_of(root)
        found = batch_films.find(corpus, slug)
        if found is None:
            raise FilmError(f"no .FLM of {slug} under {corpus}")
        return found.flm

    def stored_archive(self, root: Path) -> Path:
        """Where *root* stores the ``.ALL`` of this reference film."""
        name = parity_layout.all_name(self.flm(root).name)
        return root / parity_layout.archive_path(self._slug(root)) / name


def film_arg(text: str) -> Film:
    """``argparse`` ``type=`` for ``--film``: a reference film's name, or a path.

    A name wins over a file of the same name. A value that is neither exits 2, listing the names.
    """
    if not _spells_path(text):
        names = _reference_names()
        if text.lower() in names:
            return Film(reference=text.lower())
        if not Path(text).is_file():
            raise _unknown(text, names)
    return Film(path=dataroot.resolve_data_path(Path(text)))


def film_path_arg(text: str) -> Path:
    """:func:`film_arg` as the ``.FLM``'s path, for a script that only plays the film."""
    try:
        return film_arg(text).flm(dataroot.data_root())
    except FilmError as err:
        raise argparse.ArgumentTypeError(str(err)) from err


def reference_name_arg(text: str) -> str:
    """``argparse`` ``type=`` for a ``--film`` that needs the reference capture: a name only."""
    names = _reference_names()
    spells = _spells_path(text)
    if not spells and text.lower() in names:
        return text.lower()
    if spells or Path(text).is_file():
        raise argparse.ArgumentTypeError(
            f"{text!r} is a path, and this needs a reference film's capture: give one of "
            f"{', '.join(names)}"
        )
    raise _unknown(text, names)
