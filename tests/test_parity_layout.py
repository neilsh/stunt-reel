"""Where the parity artifacts live, and the one home for the layout's path literals."""

from __future__ import annotations

import ast
from pathlib import Path

import pytest

from stunt_reel import dataroot, parity_layout

REPO_ROOT = Path(__file__).resolve().parent.parent
SCRIPTS = REPO_ROOT / "python" / "scripts"
STUNTS = REPO_ROOT / "python" / "stunt_reel"
#: The fourteen modules that used to spell the layout; ``clean`` is the one that deletes trees.
CALLERS = (
    SCRIPTS / "parity_run.py",
    SCRIPTS / "parity_sweep.py",
    SCRIPTS / "parity_probe.py",
    STUNTS / "parity_probe.py",
    STUNTS / "parity_pipeline.py",
    STUNTS / "dataroot.py",
    STUNTS / "all_archive.py",
    STUNTS / "worktree_clean.py",
    STUNTS / "tac" / "staging.py",
    STUNTS / "tac" / "makeone.py",
    SCRIPTS / "capture_playone_reference.py",
    SCRIPTS / "make_all.py",
    STUNTS / "batch_ledger.py",
    STUNTS / "batch_stages.py",
)


def _layout_literals(path: Path) -> list[str]:
    """String constants in *path* that spell either layout root."""
    values: list[str] = []
    for node in ast.walk(ast.parse(path.read_text(encoding="utf-8"))):
        if not isinstance(node, ast.Constant) or not isinstance(node.value, str):
            continue
        if "build/parity" in node.value or "build/scratch" in node.value:
            values.append(node.value)
    return values


def test_the_layout_answers_every_artifact_location() -> None:
    """One accessor per location; a film name is normalised to lower case."""
    assert parity_layout.capture_root() == Path("captures")
    assert Path("research/parity/references.toml") == parity_layout.REFERENCES_FILE
    assert parity_layout.render_dir("ctry") == Path("build/parity/ours/ctry_current")
    assert parity_layout.previous_dir("ctry") == Path("build/parity/previous/ctry")
    assert parity_layout.report_dir("ctry") == Path("build/parity/report/ctry_current")
    assert parity_layout.report_dir("ctry", "_retime+1") == Path(
        "build/parity/report/ctry_current_retime+1"
    )
    assert parity_layout.manual_report_dir("ctry") == Path("build/parity/report/ctry")
    assert parity_layout.render_scratch_dir("ctry") == Path("build/scratch/parity/ctry")
    assert parity_layout.retime_dir("ctry", "_retime-1") == Path(
        "build/scratch/retime/ctry_current_retime-1"
    )
    assert parity_layout.stage_root() == Path("stage")
    assert parity_layout.stage_dir("INTRO", "42") == Path("stage/intro-42")
    assert parity_layout.stage_conf("INTRO", "42") == Path("stage/intro-42/dosbox.conf")
    assert parity_layout.stage_mount("INTRO", "42") == Path("stage/intro-42/mount")
    assert parity_layout.scratch_root() == Path("build/scratch")
    assert parity_layout.sweep_root() == Path("build/scratch/sweep")
    assert parity_layout.batch_root() == Path("build/parity/batch")
    assert parity_layout.batch_film_dir("vault-ctry") == Path("build/parity/batch/vault-ctry")


def test_only_a_baseline_is_protected_from_the_rotation() -> None:
    """``_current`` and ``_base`` survive; a scratch tree and the previous root do not match."""
    assert parity_layout.PROTECTED_SUFFIXES == ("_current", "_base")
    assert tuple(parity_layout.RENDER_ROOTS) == (
        Path("build/parity/ours"),
        Path("build/scratch/sweep"),
    )
    assert parity_layout.is_protected_render("ctry_current")
    assert parity_layout.is_protected_render("ctry_base")
    assert not parity_layout.is_protected_render("v001")
    assert not parity_layout.is_protected_render("ctry")
    # The previous render is a root the rotation never scans, not a protected suffix.
    previous = parity_layout.previous_dir("ctry")
    assert previous == Path("build/parity/previous/ctry")
    assert not any(previous.is_relative_to(root) for root in parity_layout.RENDER_ROOTS)


def test_the_layout_literals_live_only_in_the_layout_module() -> None:
    """Deleting the module would return the paths to fourteen callers; keep it the one home."""
    offenders = {
        path.relative_to(REPO_ROOT).as_posix(): values
        for path in CALLERS
        if (values := _layout_literals(path))
    }
    assert offenders == {}, "ask stunt_reel.parity_layout for the path instead"


def test_slug_is_parent_and_stem() -> None:
    """The slug names the film by where it comes from, never by which corpus copy was read."""
    assert parity_layout.film_slug(Path("/d/corpus/stisldem/VAULT/CTRY.FLM")) == "vault-ctry"
    assert (
        parity_layout.film_slug(Path("/d/corpus/stuntisl/SIFILMS/VAULT/CTRY.FLM")) == "vault-ctry"
    )
    assert (
        parity_layout.film_slug(Path("/d/x/MultiFLM/LaborDay/FLAGDAY1.FLM")) == "laborday-flagday1"
    )
    assert parity_layout.film_slug(Path("/d/x/Labor Day/My Film!.flm")) == "labor-day-my-film"


def test_slug_without_a_parent_is_refused() -> None:
    """A film with no parent folder cannot be named from its path; the message says what to do."""
    with pytest.raises(ValueError, match="--name"):
        parity_layout.film_slug(Path("/FILM.FLM"))


def test_slug_for_prefers_the_override() -> None:
    film = Path("/d/corpus/stisldem/VAULT/CTRY.FLM")
    assert parity_layout.slug_for(film) == "vault-ctry"
    assert parity_layout.slug_for(film, "mine") == "mine"
    with pytest.raises(ValueError, match="slug"):
        parity_layout.slug_for(film, "Not Ok")


def test_require_slug() -> None:
    """A slug is lower-case words joined by ``-`` or ``_``."""
    assert parity_layout.require_slug("vault-ctry") == "vault-ctry"
    for bad in ("All Films", "", "-x", "Vault-ctry"):
        with pytest.raises(ValueError, match="slug"):
            parity_layout.require_slug(bad)


def test_a_film_has_one_capture_of_each_kind() -> None:
    """Frame captures and archives share a film directory; video captures have their own root."""
    film = Path("captures/vault-ctry")
    assert parity_layout.frames_path("vault-ctry") == film / "frames"
    assert parity_layout.video_path("vault-ctry") == Path("captures-video/vault-ctry")
    assert parity_layout.archive_path("vault-ctry") == film / "archives"


def test_a_run_tree_names_the_paths_reuse_and_crops_read() -> None:
    """``--reuse`` and ``write_crops`` find a film's render, report and retime by these names."""
    work = Path("w")
    assert parity_layout.run_tree_dir(work, "vault-ctry") == work / "vault-ctry"
    assert parity_layout.run_report_dir(work, "vault-ctry") == work / "vault-ctry_report"
    assert parity_layout.run_retime_dir(work, "vault-ctry") == work / "vault-ctry_retime"
    assert parity_layout.run_report_json(work, "vault-ctry") == (
        work / "vault-ctry_report" / "report.json"
    )


def test_the_suite_never_reads_the_machines_data_root() -> None:
    """conftest points STUNT_DATA_ROOT at an empty scratch directory for every test."""
    dataroot.data_root.cache_clear()
    primary = dataroot.primary_checkout()
    assert primary is not None
    assert dataroot.data_root() != primary.with_name(primary.name + ".data")
