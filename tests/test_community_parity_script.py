"""Offline tests for issue #2624: `community_parity.py`, the evidence mode of
`batch_parity.py`/`batch_stages.py`, and the pins of `community_evidence.py`.

Everything is synthetic: fake corpus films, fake captures, fake runners and fixture pin
files. Nothing reads the real corpus, captures or manifest, and nothing launches a process
beyond the injected fakes.
"""

from __future__ import annotations

import hashlib
import json
import sys
from dataclasses import dataclass
from pathlib import Path
lazy from collections.abc import Iterator

import pytest

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import batch_parity  # noqa: E402
import community_parity  # noqa: E402

from render_helpers import write_store  # noqa: E402
from stunt_reel import (  # noqa: E402
    batch_ledger,
    batch_stages,
    cloud_assets,
    community_evidence,
    dataroot,
    expected_scores,
    parity_layout,
    parity_pipeline,
    references,
)
from stunt_reel.batch_films import BatchFilm  # noqa: E402
from stunt_reel.community_evidence import CommunityEvidenceError, EvidenceKeys  # noqa: E402
from stunt_reel.hashing import file_sha256  # noqa: E402
from stunt_reel.parity_artifacts import FilmId, RenderAdapter  # noqa: E402

ADAPTER = "llvmpipe (LLVM 20.1.2, 256 bits)"
PACKAGE = "25.2.8-test"


def _archive(
    name: str, into: str, *, key: str | None = "key", sha256: str | None = "s" * 64
) -> cloud_assets.Archive:
    return cloud_assets.Archive(name, into, (), (), key, sha256, 1)


def _manifest(archives: dict[str, cloud_assets.Archive]) -> cloud_assets.Manifest:
    return cloud_assets.Manifest("bucket", "v2", archives)


def _film_file(
    corpus: Path,
    folder: str,
    stem: str,
    data: bytes,
    *,
    sibling: bool = False,
    sibling_stem: str | None = None,
) -> Path:
    directory = corpus / folder
    directory.mkdir(parents=True, exist_ok=True)
    flm = directory / f"{stem}.FLM"
    flm.write_bytes(data)
    if sibling:
        (directory / f"{sibling_stem or stem}.ALL").write_bytes(data + b"-all")
    return flm


@pytest.fixture(autouse=True)
def _data_root(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Iterator[Path]:
    monkeypatch.setenv(dataroot.DATA_ENV, str(tmp_path))
    dataroot.data_root.cache_clear()
    yield tmp_path
    dataroot.data_root.cache_clear()


# --- Inventory -----------------------------------------------------------------


def test_inventory_pixellane_openmodel_and_exclusions(tmp_path: Path) -> None:
    corpus = tmp_path / "corpus"
    # Sibling archive differing only in the case of its stem still counts (pixel lane).
    _film_file(corpus, "ALPHA", "ONE", b"one", sibling=True, sibling_stem="one")
    _film_file(corpus, "BETA", "TWO", b"two")
    manifest = _manifest(
        {
            "captures": _archive("captures", "captures"),
            "captures-video-alpha-one": _archive(
                "captures-video-alpha-one", "captures-video/alpha-one"
            ),
            "captures-beta-two": _archive("captures-beta-two", "captures/beta-two", key="k2"),
            "captures-alpha-one": _archive("captures-alpha-one", "captures/alpha-one", key="k1"),
            "captures-unpinned": _archive("captures-unpinned", "captures/unpinned", key=None),
            "captures-nosha": _archive("captures-nosha", "captures/nosha", sha256=None),
            "captures-wrong-into": _archive("captures-wrong-into", "elsewhere/wrong-into"),
        }
    )
    rows, blocked, _films = community_parity.inventory(manifest, corpus)
    assert [(r.slug, r.mode, r.flm_sha256, r.capture_key) for r in rows] == [
        ("alpha-one", "pixel", hashlib.sha256(b"one").hexdigest(), "k1"),
        ("beta-two", "open-model", hashlib.sha256(b"two").hexdigest(), "k2"),
    ]
    assert blocked == []


def test_inventory_blocked_missing_and_duplicate_identity(tmp_path: Path) -> None:
    corpus = tmp_path / "corpus"
    _film_file(corpus, "ALPHA", "ONE", b"one", sibling=True)
    manifest = _manifest(
        {
            "captures-ghost": _archive("captures-ghost", "captures/ghost", key="same-key"),
            "captures-alpha-one": _archive(
                "captures-alpha-one", "captures/alpha-one", key="same-key"
            ),
        }
    )
    rows, blocked, _films = community_parity.inventory(manifest, corpus)
    assert rows == []
    assert {row.slug: row.reason for row in blocked} == {
        "alpha-one": "duplicate capture identity (key same-key)",
        "ghost": "duplicate capture identity (key same-key)",
    }


def test_inventory_missing_film_is_a_blocked_row(tmp_path: Path) -> None:
    corpus = tmp_path / "corpus"
    _film_file(corpus, "ALPHA", "ONE", b"one", sibling=True)
    manifest = _manifest(
        {
            "captures-alpha-one": _archive("captures-alpha-one", "captures/alpha-one", key="k1"),
            "captures-ghost": _archive("captures-ghost", "captures/ghost", key="k-ghost"),
        }
    )
    rows, blocked, _films = community_parity.inventory(manifest, corpus)
    assert [row.slug for row in rows] == ["alpha-one"]
    assert [(row.slug, row.reason, row.capture_key) for row in blocked] == [
        ("ghost", "no corpus film", "k-ghost")
    ]
    assert community_parity._inventory_lines(rows, blocked) == [
        f"alpha-one,{hashlib.sha256(b'one').hexdigest()},pixel,k1",
        "ghost,blocked,blocked,k-ghost",
    ]


def test_inventory_sorted_output_from_shuffled_manifest_and_unknown_only(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    corpus = tmp_path / "corpus"
    _film_file(corpus, "BETA", "TWO", b"two")
    _film_file(corpus, "ALPHA", "ONE", b"one", sibling=True)
    manifest = _manifest(
        {
            "captures-beta-two": _archive("captures-beta-two", "captures/beta-two", key="k2"),
            "captures-alpha-one": _archive("captures-alpha-one", "captures/alpha-one", key="k1"),
        }
    )
    monkeypatch.setattr(cloud_assets, "read_manifest", lambda _path=None: manifest)
    assert community_parity.main(["--data-root", str(tmp_path), "inventory"]) == 0
    lines = capsys.readouterr().out.splitlines()
    assert [line.split(",")[0] for line in lines] == ["alpha-one", "beta-two"]
    assert community_parity.main(["--data-root", str(tmp_path), "inventory", "--only", "nope"]) == 2
    assert "nope" in capsys.readouterr().err


# --- Pins ----------------------------------------------------------------------


def _pin_repo(tmp_path: Path, adapters: list[str]) -> Path:
    repo = tmp_path / "repo"
    refs = repo / "research" / "parity"
    (refs / "expected").mkdir(parents=True)
    (repo / ".claude").mkdir(parents=True)
    rows = []
    expected = []
    for index, adapter in enumerate(adapters):
        name = f"film{index}"
        rows.append(f'[{name}]\nfilm = "vault-{name}"\nsha256 = "{"a" * 64}"\n')
        expected.append(
            f'[{name}]\nssim = 0.9\niou = 0.8\ncrates = "{"b" * 40}"\n'
            f'sha256 = "{"a" * 64}"\nadapter = "{adapter}"\n'
        )
    (refs / "references.toml").write_text("\n".join(rows), encoding="utf-8")
    (refs / "expected" / "lavapipe.toml").write_text("\n".join(expected), encoding="utf-8")
    (repo / ".claude" / "cloud-setup.sh").write_text(
        f"LAVAPIPE_VERSION={PACKAGE}\n", encoding="utf-8"
    )
    return repo


def test_pinned_adapter_read_from_fixture_and_disagreement_refused(tmp_path: Path) -> None:
    repo = _pin_repo(tmp_path, [ADAPTER, ADAPTER])
    assert community_evidence.pinned_lavapipe_adapter(repo) == ADAPTER
    other = _pin_repo(tmp_path / "other", [ADAPTER, "some other adapter"])
    with pytest.raises(CommunityEvidenceError, match="adapters"):
        community_evidence.pinned_lavapipe_adapter(other)
    none = _pin_repo(tmp_path / "none", [])
    with pytest.raises(CommunityEvidenceError):
        community_evidence.pinned_lavapipe_adapter(none)


def test_pinned_package_parsed_and_bad_assignments_refused(tmp_path: Path) -> None:
    setup = tmp_path / "cloud-setup.sh"
    setup.write_text(f"# pin\nLAVAPIPE_VERSION={PACKAGE}\nexport X=1\n", encoding="utf-8")
    assert community_evidence.pinned_mesa_package_version(setup) == PACKAGE
    setup.write_text("nothing pinned\n", encoding="utf-8")
    with pytest.raises(CommunityEvidenceError, match="assigned 0"):
        community_evidence.pinned_mesa_package_version(setup)
    setup.write_text("LAVAPIPE_VERSION=a\nLAVAPIPE_VERSION=b\n", encoding="utf-8")
    with pytest.raises(CommunityEvidenceError, match="assigned 2"):
        community_evidence.pinned_mesa_package_version(setup)


def test_installed_package_uses_the_driver_command_and_failure_is_unpinned() -> None:
    seen: list[list[str]] = []

    def ok(argv: list[str]) -> tuple[int, str]:
        seen.append(argv)
        return 0, f" {PACKAGE}\n"

    assert community_evidence.installed_mesa_package_version(ok) == PACKAGE
    assert seen == [["dpkg-query", "-W", "-f", "${Version}", "mesa-vulkan-drivers"]]
    assert community_evidence.installed_mesa_package_version(lambda _argv: (1, "")) is None


def test_clean_pin_files_reports_the_named_files() -> None:
    seen: list[list[str]] = []

    def clean(argv: list[str]) -> tuple[int, str]:
        seen.append(argv)
        return 0, ""

    assert community_evidence.clean_pin_files(Path("/repo"), clean)
    assert seen[0][-3:] == list(community_evidence.PIN_FILES)
    assert not community_evidence.clean_pin_files(Path("/repo"), lambda _a: (0, " M x\n"))
    assert not community_evidence.clean_pin_files(Path("/repo"), lambda _a: (1, ""))


# --- Evidence mode in the batch stages ------------------------------------------


@dataclass
class _EvidenceSetup:
    film: BatchFilm
    keys: EvidenceKeys
    score_kwargs: list[dict[str, object]]
    root: Path
    capture_dir: Path
    render_dir: Path


@pytest.fixture
def evidence_setup(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> _EvidenceSetup:
    data = tmp_path
    flm = _film_file(data / "corpus", "VAULT", "TEST", b"film-bytes", sibling=True)
    flm_sha = file_sha256(flm)
    all_sha = file_sha256(flm.parent / "TEST.ALL")
    slug = "vault-test"
    film = BatchFilm(slug=slug, name=None, flm=flm, sha256=flm_sha, has_sibling_all=True)
    capture_dir = data / parity_layout.frames_path(slug)
    capture_dir.mkdir(parents=True)
    meta = {
        "film": "TEST.FLM",
        "flm_sha256": flm_sha,
        "all_sha256": all_sha,
        "frames": [{"ordinal": 1, "film_tick": 7}, {"ordinal": 2, "film_tick": 9}],
        "width": 320,
        "height": 200,
    }
    (capture_dir / "meta.json").write_text(json.dumps(meta), encoding="utf-8")
    capture_key = "v2/captures-vault-test-abc.tar.zst"
    (data / "captures" / slug / community_evidence.CAPTURE_PIN_FILE).write_text(
        capture_key + "\n", encoding="utf-8"
    )
    render_dir = data / parity_layout.batch_film_dir(slug) / "render"
    write_store(
        render_dir,
        [7, 9],
        film=FilmId(name="TEST.FLM", flm_sha256=flm_sha, all_sha256=all_sha),
        adapter=RenderAdapter(name=ADAPTER, adapter_class="cpu"),
    )
    (render_dir / batch_stages.RENDER_CAPTURE_FILE).write_text(
        references.capture_digest(capture_dir) + "\n", encoding="utf-8"
    )
    score_kwargs: list[dict[str, object]] = []

    def fake_score(
        job: parity_pipeline.FilmJob, render: Path, report: Path, **kwargs: object
    ) -> parity_pipeline.FilmScore:
        score_kwargs.append(kwargs)
        report = Path(report)
        report.mkdir(parents=True, exist_ok=True)
        (report / "report.json").write_text(
            json.dumps({"per_frame": [], "mean_ssim_scored": 0.7, "mean_iou_scored": 0.9}),
            encoding="utf-8",
        )
        return parity_pipeline.FilmScore(
            film=job.name, render=render, report=report, score=parity_pipeline.Score(0.7, 0.9)
        )

    monkeypatch.setattr(batch_stages, "score_film", fake_score)
    monkeypatch.setattr(community_evidence, "clean_pin_files", lambda _repo=None, _run=None: True)
    monkeypatch.setattr(
        community_evidence, "pinned_mesa_package_version", lambda _setup=None: PACKAGE
    )
    monkeypatch.setattr(community_evidence, "pinned_lavapipe_adapter", lambda _repo=None: ADAPTER)
    monkeypatch.setattr(
        community_evidence, "installed_mesa_package_version", lambda _run=None: PACKAGE
    )
    monkeypatch.setattr(
        community_evidence, "measured_commit", lambda _repo=None, _run=None: "c" * 40
    )
    monkeypatch.setattr(expected_scores, "clean_crates_tree", lambda _repo=None: "d" * 40)
    keys = EvidenceKeys("k-corpus", "k-freeflight", {slug: capture_key})
    return _EvidenceSetup(film, keys, score_kwargs, data, capture_dir, render_dir)


def _run_score(setup: _EvidenceSetup) -> batch_ledger.Record:
    return batch_stages.run_score(
        setup.film, setup.root, lambda *_a: (0, ""), 600.0, evidence=setup.keys
    )


def _sidecar_path(setup: _EvidenceSetup) -> Path:
    return (
        setup.root
        / parity_layout.batch_film_dir(setup.film.slug)
        / "report"
        / "community-evidence.json"
    )


def test_evidence_score_writes_the_sidecar(evidence_setup: _EvidenceSetup) -> None:
    record = _run_score(evidence_setup)
    assert record.status == "ok", record.message
    assert evidence_setup.score_kwargs[0]["crates"] == "d" * 40
    assert set(evidence_setup.score_kwargs[0]) == {"run", "timeout", "crates"}
    document = json.loads(_sidecar_path(evidence_setup).read_text(encoding="utf-8"))
    report_bytes = (_sidecar_path(evidence_setup).parent / "report.json").read_bytes()
    assert document == {
        "schema": 1,
        "commit": "c" * 40,
        "crates": "d" * 40,
        "adapter": ADAPTER,
        "mesa_package_version": PACKAGE,
        "corpus_key": "k-corpus",
        "freeflight_key": "k-freeflight",
        "capture_key": "v2/captures-vault-test-abc.tar.zst",
        "capture_sha256": references.capture_digest(evidence_setup.capture_dir),
        "flm_sha256": evidence_setup.film.sha256,
        "all_sha256": file_sha256(evidence_setup.film.flm.parent / "TEST.ALL"),
        "report_sha256": hashlib.sha256(report_bytes).hexdigest(),
    }


def test_evidence_refusals(evidence_setup: _EvidenceSetup) -> None:
    slug = evidence_setup.film.slug
    # Wrong .cloud-assets-pin key.
    (evidence_setup.root / "captures" / slug / ".cloud-assets-pin").write_text("wrong\n")
    _sidecar_path(evidence_setup).parent.mkdir(parents=True, exist_ok=True)
    _sidecar_path(evidence_setup).write_text("stale", encoding="utf-8")
    record = _run_score(evidence_setup)
    assert record.status == "error"
    assert "community evidence refused" in record.message
    assert "cloud-assets-pin" in record.message
    assert not _sidecar_path(evidence_setup).exists(), "a refused forced score leaves no sidecar"
    assert evidence_setup.score_kwargs == []


@pytest.mark.parametrize(
    "mutate",
    [
        "wrong-digest",
        "no-digest",
        "no-adapter",
        "gpu-adapter",
        "wrong-adapter",
        "wrong-package",
        "dirty-crates",
        "dirty-pins",
        "wrong-all",
        "wrong-flm",
        "no-sibling",
    ],
)
def test_evidence_refusal_variants(
    evidence_setup: _EvidenceSetup, monkeypatch: pytest.MonkeyPatch, mutate: str
) -> None:
    setup = evidence_setup
    render_dir = setup.render_dir
    if mutate == "wrong-digest":
        (render_dir / batch_stages.RENDER_CAPTURE_FILE).write_text("0" * 64 + "\n")
    elif mutate == "no-digest":
        (render_dir / batch_stages.RENDER_CAPTURE_FILE).unlink()
    elif mutate == "no-adapter":
        write_store(
            render_dir,
            [7, 9],
            film=FilmId(
                flm_sha256=setup.film.sha256,
                all_sha256=file_sha256(setup.film.flm.parent / "TEST.ALL"),
            ),
            adapter=None,
        )
        (render_dir / batch_stages.RENDER_CAPTURE_FILE).write_text(
            references.capture_digest(setup.capture_dir) + "\n"
        )
    elif mutate == "gpu-adapter":
        write_store(
            render_dir,
            [7, 9],
            film=FilmId(
                flm_sha256=setup.film.sha256,
                all_sha256=file_sha256(setup.film.flm.parent / "TEST.ALL"),
            ),
            adapter=RenderAdapter(name=ADAPTER, adapter_class="hardware"),
        )
        (render_dir / batch_stages.RENDER_CAPTURE_FILE).write_text(
            references.capture_digest(setup.capture_dir) + "\n"
        )
    elif mutate == "wrong-adapter":
        monkeypatch.setattr(
            community_evidence, "pinned_lavapipe_adapter", lambda _repo=None: "other"
        )
    elif mutate == "wrong-package":
        monkeypatch.setattr(
            community_evidence, "installed_mesa_package_version", lambda _run=None: "0.0"
        )
    elif mutate == "dirty-crates":
        monkeypatch.setattr(expected_scores, "clean_crates_tree", lambda _repo=None: None)
    elif mutate == "dirty-pins":
        monkeypatch.setattr(
            community_evidence, "clean_pin_files", lambda _repo=None, _run=None: False
        )
    elif mutate == "wrong-all":
        (setup.film.flm.parent / "TEST.ALL").write_bytes(b"changed")
        # The capture digest changes with the meta only; the sibling hash now disagrees.
    elif mutate == "wrong-flm":
        write_store(
            render_dir,
            [7, 9],
            film=FilmId(
                flm_sha256="9" * 64,
                all_sha256=file_sha256(setup.film.flm.parent / "TEST.ALL"),
            ),
            adapter=RenderAdapter(name=ADAPTER, adapter_class="cpu"),
        )
        (render_dir / batch_stages.RENDER_CAPTURE_FILE).write_text(
            references.capture_digest(setup.capture_dir) + "\n"
        )
    elif mutate == "no-sibling":
        (setup.film.flm.parent / "TEST.ALL").unlink()
    fragments = {
        "wrong-digest": "capture changed since the render",
        "no-digest": "records no capture digest",
        "no-adapter": "records no adapter",
        "gpu-adapter": "not the pinned lavapipe adapter",
        "wrong-adapter": "not the pinned lavapipe adapter",
        "wrong-package": "is installed, not the pinned",
        "dirty-crates": "crates/ tree is dirty",
        "dirty-pins": "differ from HEAD",
        "wrong-all": ".ALL identity disagrees",
        "wrong-flm": ".FLM identity disagrees",
        "no-sibling": "not its one sibling .ALL",
    }
    record = _run_score(setup)
    assert record.status == "error", mutate
    assert fragments[mutate] in record.message, mutate
    assert setup.score_kwargs == [], mutate
    assert not _sidecar_path(setup).exists(), mutate


def test_a_failed_sidecar_write_records_a_score_error(
    evidence_setup: _EvidenceSetup, monkeypatch: pytest.MonkeyPatch
) -> None:
    def broken(_path: Path, _document: object) -> None:
        raise OSError("disk full")

    monkeypatch.setattr(community_evidence, "write_evidence_sidecar", broken)
    record = _run_score(evidence_setup)
    assert record.status == "error"
    assert "could not write the evidence sidecar" in record.message
    assert not _sidecar_path(evidence_setup).exists()


def test_ordinary_stages_pass_the_same_arguments_as_before(
    evidence_setup: _EvidenceSetup, monkeypatch: pytest.MonkeyPatch
) -> None:
    calls: list[tuple[str, tuple[object, ...], dict[str, object]]] = []

    def fake_render(job: parity_pipeline.FilmJob, out: Path, **kwargs: object) -> None:
        calls.append(("render", (job, out), kwargs))

    def fake_score(
        job: parity_pipeline.FilmJob, render: Path, report: Path, **kwargs: object
    ) -> parity_pipeline.FilmScore:
        calls.append(("score", (job, render, report), kwargs))
        report = Path(report)
        report.mkdir(parents=True, exist_ok=True)
        (report / "report.json").write_text(
            json.dumps({"per_frame": [], "mean_ssim_scored": 0.7, "mean_iou_scored": 0.9}),
            encoding="utf-8",
        )
        return parity_pipeline.FilmScore(
            film=job.name,
            render=render,
            report=report,
            score=parity_pipeline.Score(0.7, 0.9),
        )

    monkeypatch.setattr(batch_stages, "render_film", fake_render)
    monkeypatch.setattr(batch_stages, "score_film", fake_score)

    def runner(*_a: object) -> tuple[int, str]:
        return 0, ""

    assert (
        batch_stages.run_render(evidence_setup.film, evidence_setup.root, runner, 600.0).status
        == "ok"
    )
    assert (
        batch_stages.run_score(evidence_setup.film, evidence_setup.root, runner, 600.0).status
        == "ok"
    )
    assert set(calls[0][2]) == {"run", "timeout"}
    assert set(calls[1][2]) == {"run", "timeout"}


def test_evidence_invocation_refusals(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    base = ["--data-root", str(tmp_path), "--community-evidence"]
    assert batch_parity.main([*base, "--stages", "render,score", "--force", "render"]) == 2
    assert (
        batch_parity.main(
            [*base, "--software-only", "--stages", "archive,render,score", "--force", "render"]
        )
        == 2
    )
    assert (
        batch_parity.main(
            [
                *base,
                "--software-only",
                "--stages",
                "render,score",
                "--force",
                "render",
                "--no-build",
            ]
        )
        == 2
    )
    assert (
        batch_parity.main(
            [
                *base,
                "--software-only",
                "--stages",
                "render,score",
                "--force",
                "render",
                "--skip",
                "x-y",
            ]
        )
        == 2
    )
    assert batch_parity.main([*base, "--software-only", "--stages", "render,score"]) == 2
    err = capsys.readouterr().err
    assert "--software-only" in err
    assert "--no-build" in err
    assert "--skip" in err


# --- Collect --------------------------------------------------------------------


def _report_bytes(
    frames: list[tuple[int, int, bool | None]],
    *,
    unmatched: int = 0,
    scored_frames: int | None = None,
    mean_ssim: float | None = 0.9,
    mean_iou: float | None = 0.8,
    omit_scored: bool = False,
    omit_means: bool = False,
) -> bytes:
    per_frame: list[dict[str, object]] = []
    for ordinal, tick, scored in frames:
        entry: dict[str, object] = {"ordinal": ordinal, "film_tick": tick, "ssim": 0.9, "iou": 0.8}
        if not omit_scored:
            entry["scored"] = scored
        per_frame.append(entry)
    scored_count = sum(1 for frame in per_frame if frame.get("scored") is True)
    document: dict[str, object] = {
        "reference_frames": len(per_frame) + unmatched,
        "frames": len(per_frame),
        "unmatched": unmatched,
        "sky_indices": [227, 238],
        "mean_ssim": 0.9,
        "min_ssim": 0.9,
        "mean_iou": 0.8,
        "min_fade_level": 0.25,
        "mean_ssim_scored": mean_ssim,
        "mean_iou_scored": mean_iou,
        "scored_frames": scored_count if scored_frames is None else scored_frames,
        "excluded_frames": len(per_frame) - scored_count,
        "per_frame": per_frame,
    }
    if omit_means:
        document.pop("mean_ssim_scored", None)
        document.pop("mean_iou_scored", None)
    return json.dumps(document).encode()


@dataclass
class _CollectSetup:
    data_root: Path
    repo: Path
    manifest: cloud_assets.Manifest
    slugs: list[str]


@pytest.fixture
def collect_setup(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> _CollectSetup:
    repo = _pin_repo(tmp_path, [ADAPTER])
    data = tmp_path / "data"
    films = [
        ("ALPHA", "ONE", b"one"),
        (
            "BETA",
            "TWO",
            b"two",
        ),
    ]
    slugs = []
    archives: dict[str, cloud_assets.Archive] = {
        "corpus-community-films-all": _archive(
            "corpus-community-films-all", "corpus/siarchive/Films", key="k-corpus"
        ),
        "corpus-freeflight": _archive(
            "corpus-freeflight", "corpus/siarchive/Developer/FreeFlight", key="k-freeflight"
        ),
    }
    for folder, stem, blob in films:
        slug = f"{folder.lower()}-{stem.lower()}"
        slugs.append(slug)
        flm = _film_file(data / "corpus", folder, stem, blob, sibling=True)
        key = f"v2/captures-{slug}-x.tar.zst"
        archives[f"captures-{slug}"] = _archive(f"captures-{slug}", f"captures/{slug}", key=key)
        report_dir = data / parity_layout.batch_film_dir(slug) / "report"
        report_dir.mkdir(parents=True)
        report_bytes = _report_bytes([(1, 7, True), (2, 9, True), (3, 11, False)])
        (report_dir / "report.json").write_bytes(report_bytes)
        sidecar = {
            "schema": 1,
            "commit": "c" * 40,
            "crates": "d" * 40,
            "adapter": ADAPTER,
            "mesa_package_version": PACKAGE,
            "corpus_key": "k-corpus",
            "freeflight_key": "k-freeflight",
            "capture_key": key,
            "capture_sha256": "e" * 64,
            "flm_sha256": file_sha256(flm),
            "all_sha256": file_sha256(flm.parent / f"{stem}.ALL"),
            "report_sha256": hashlib.sha256(report_bytes).hexdigest(),
        }
        (report_dir / "community-evidence.json").write_text(json.dumps(sidecar), encoding="utf-8")
    ledger = data / parity_layout.batch_root() / "ledger.jsonl"
    for slug in slugs:
        batch_ledger.append(
            ledger,
            batch_ledger.Record(slug, "render", "ok", "", 1.0, "2026-01-01T00:00:00+00:00"),
        )
        batch_ledger.append(
            ledger,
            batch_ledger.Record(slug, "score", "ok", "", 1.0, "2026-01-01T00:00:00+00:00"),
        )
    monkeypatch.setattr(community_evidence, "clean_pin_files", lambda _repo=None, _run=None: True)
    return _CollectSetup(data, repo, _manifest(archives), slugs)


def _collect(
    setup: _CollectSetup,
    out: Path,
    *,
    only: tuple[str, ...] = (),
    manifest: cloud_assets.Manifest | None = None,
) -> int:
    return community_parity.collect(
        setup.data_root, out, only=only, manifest=manifest or setup.manifest, repo=setup.repo
    )


def test_collect_writes_a_sorted_deterministic_candidate(
    collect_setup: _CollectSetup, tmp_path: Path
) -> None:
    out1, out2 = tmp_path / "c1.toml", tmp_path / "c2.toml"
    assert _collect(collect_setup, out1) == 0
    # Shuffled inputs: manifest entries and ledger lines in reverse order, same bytes out.
    shuffled = _manifest(dict(reversed(list(collect_setup.manifest.archives.items()))))
    ledger = collect_setup.data_root / parity_layout.batch_root() / "ledger.jsonl"
    ledger.write_text(
        "".join(line + "\n" for line in reversed(ledger.read_text(encoding="utf-8").splitlines())),
        encoding="utf-8",
    )
    assert _collect(collect_setup, out2, manifest=shuffled) == 0
    text1, text2 = out1.read_text(encoding="utf-8"), out2.read_text(encoding="utf-8")
    assert text1 == text2
    assert "\r" not in text1
    measured, films, _unscored = community_parity.read_scores(out1)
    assert measured["adapter"] == ADAPTER
    assert sorted(films) == collect_setup.slugs
    lines = text1.splitlines()
    assert lines.index("[[film]]") < len(lines)
    assert [line for line in lines if line.startswith("slug")] == [
        f'slug = "{collect_setup.slugs[0]}"',
        f'slug = "{collect_setup.slugs[1]}"',
    ]


def test_collect_refuses_stale_digest_mixed_and_partial_rows(
    collect_setup: _CollectSetup, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    out = tmp_path / "candidate.toml"
    out.write_text("complete\n", encoding="utf-8")
    slug = collect_setup.slugs[0]
    report_dir = collect_setup.data_root / parity_layout.batch_film_dir(slug) / "report"
    # A later ledger error makes the earlier successful report stale.
    batch_ledger.append(
        collect_setup.data_root / parity_layout.batch_root() / "ledger.jsonl",
        batch_ledger.Record(slug, "score", "error", "boom", 1.0, "2026-01-02T00:00:00+00:00"),
    )
    assert _collect(collect_setup, out) == 1
    assert out.read_text(encoding="utf-8") == "complete\n", "an incomplete run replaces nothing"
    assert slug in capsys.readouterr().err
    # Restore, then break the report digest.
    ledger = collect_setup.data_root / parity_layout.batch_root() / "ledger.jsonl"
    records = [r for r in batch_ledger.read(ledger) if not (r.slug == slug and r.message == "boom")]
    ledger.write_text(
        "".join(json.dumps(r.__dict__, sort_keys=True) + "\n" for r in records), encoding="utf-8"
    )
    original = (report_dir / "report.json").read_bytes()
    (report_dir / "report.json").write_bytes(original.replace(b"0.9", b"0.8", 1))
    assert _collect(collect_setup, out) == 1
    assert "digest" in capsys.readouterr().err
    (report_dir / "report.json").write_bytes(original)
    # Mixed measured commits across rows.
    sidecar_path = report_dir / "community-evidence.json"
    sidecar = json.loads(sidecar_path.read_text(encoding="utf-8"))
    sidecar["commit"] = "f" * 40
    sidecar_path.write_text(json.dumps(sidecar), encoding="utf-8")
    assert _collect(collect_setup, out) == 1
    assert "commit" in capsys.readouterr().err


@pytest.mark.parametrize(
    ("kind", "fragment"),
    [
        ("missing-scored", "no scored flag"),
        ("missing-fields", "scored means must be present"),
        ("partial", "unmatched"),
        ("no-advancing", "advancing ticks"),
        ("wrong-adapter", "sidecar adapter"),
        ("wrong-package", "mesa-vulkan-drivers"),
        ("stale-render", "latest render record is error"),
        ("dirty-pins", "differ from HEAD"),
    ],
)
def test_collect_refuses_bad_reports(
    collect_setup: _CollectSetup,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    kind: str,
    fragment: str,
) -> None:
    slug = collect_setup.slugs[0]
    report_dir = collect_setup.data_root / parity_layout.batch_film_dir(slug) / "report"
    sidecar_path = report_dir / "community-evidence.json"
    sidecar = json.loads(sidecar_path.read_text(encoding="utf-8"))
    report_bytes: bytes | None = None
    if kind == "missing-scored":
        # One scored frame and correct counts, so only the missing flag can refuse it.
        report_bytes = _report_bytes([(1, 7, True), (2, 9, None)])
    elif kind == "missing-fields":
        report_bytes = _report_bytes([(1, 7, True), (2, 9, True)], omit_means=True)
    elif kind == "partial":
        report_bytes = _report_bytes([(1, 7, True), (2, 9, True)], unmatched=1)
    elif kind == "no-advancing":
        report_bytes = _report_bytes([(1, 7, True), (2, 7, True)])
    elif kind == "wrong-adapter":
        sidecar["adapter"] = "some other adapter"
    elif kind == "wrong-package":
        sidecar["mesa_package_version"] = "0.0"
    elif kind == "stale-render":
        batch_ledger.append(
            collect_setup.data_root / parity_layout.batch_root() / "ledger.jsonl",
            batch_ledger.Record(slug, "render", "error", "boom", 1.0, "2026-01-02T00:00:00+00:00"),
        )
    elif kind == "dirty-pins":
        monkeypatch.setattr(
            community_evidence, "clean_pin_files", lambda _repo=None, _run=None: False
        )
    if report_bytes is not None:
        (report_dir / "report.json").write_bytes(report_bytes)
        sidecar["report_sha256"] = hashlib.sha256(report_bytes).hexdigest()
    sidecar_path.write_text(json.dumps(sidecar), encoding="utf-8")
    assert _collect(collect_setup, tmp_path / "c.toml") == 1, kind
    err = capsys.readouterr().err
    assert fragment in err, kind
    if kind != "dirty-pins":
        assert f"{slug}: " in err, kind


def _rewrite_report(setup: _CollectSetup, slug: str, report_bytes: bytes) -> None:
    report_dir = setup.data_root / parity_layout.batch_film_dir(slug) / "report"
    (report_dir / "report.json").write_bytes(report_bytes)
    path = report_dir / "community-evidence.json"
    sidecar = json.loads(path.read_text(encoding="utf-8"))
    sidecar["report_sha256"] = hashlib.sha256(report_bytes).hexdigest()
    path.write_text(json.dumps(sidecar), encoding="utf-8")


def _faded(*, unmatched: int = 0) -> bytes:
    return _report_bytes(
        [(1, 7, False), (2, 9, False)], unmatched=unmatched, mean_ssim=None, mean_iou=None
    )


def test_collect_writes_an_unscored_row_for_a_film_with_no_scored_frame(
    collect_setup: _CollectSetup, tmp_path: Path
) -> None:
    faded, scored = collect_setup.slugs
    _rewrite_report(collect_setup, faded, _faded())
    out = tmp_path / "c.toml"
    assert _collect(collect_setup, out) == 0
    _measured_table, films, unscored = community_parity.read_scores(out)
    assert sorted(films) == [scored]
    assert set(unscored) == {faded}
    assert set(unscored[faded]) == {
        "slug",
        "flm_sha256",
        "all_sha256",
        "capture_key",
        "capture_sha256",
        "reference_frames",
        "reason",
    }
    assert unscored[faded]["reason"] == "no scored frame"
    assert unscored[faded]["reference_frames"] == 2


def test_collect_writes_a_candidate_of_unscored_films_only(
    collect_setup: _CollectSetup, tmp_path: Path
) -> None:
    faded = collect_setup.slugs[0]
    _rewrite_report(collect_setup, faded, _faded())
    out = tmp_path / "c.toml"
    assert _collect(collect_setup, out, only=(faded,)) == 0
    _measured_table, films, unscored = community_parity.read_scores(out)
    assert films == {}
    assert set(unscored) == {faded}


@pytest.mark.parametrize(
    ("report", "fragment"),
    [
        (_faded(unmatched=1), "unmatched"),
        (_report_bytes([(1, 7, False), (2, 9, False)]), "must be null when no frame scored"),
    ],
    ids=["unmatched", "means-without-scored-frames"],
)
def test_collect_still_refuses_a_bad_report_with_no_scored_frame(
    collect_setup: _CollectSetup,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
    report: bytes,
    fragment: str,
) -> None:
    _rewrite_report(collect_setup, collect_setup.slugs[0], report)
    assert _collect(collect_setup, tmp_path / "c.toml") == 1
    assert fragment in capsys.readouterr().err


# --- Merge -----------------------------------------------------------------------


def _merge(tmp_path: Path, out: Path, *parts: Path) -> int:
    return community_parity.main(
        ["--data-root", str(tmp_path), "merge", "--out", str(out), *map(str, parts)]
    )


def test_merge_of_partial_candidates_equals_one_collect(
    collect_setup: _CollectSetup, tmp_path: Path
) -> None:
    first, second = collect_setup.slugs
    _rewrite_report(collect_setup, first, _faded())
    whole, part1, part2 = tmp_path / "w.toml", tmp_path / "p1.toml", tmp_path / "p2.toml"
    assert _collect(collect_setup, whole) == 0
    assert _collect(collect_setup, part1, only=(first,)) == 0
    assert _collect(collect_setup, part2, only=(second,)) == 0
    out = tmp_path / "merged.toml"
    assert _merge(tmp_path, out, part2, part1) == 0
    assert out.read_bytes() == whole.read_bytes()


@pytest.mark.parametrize(
    ("kind", "status", "fragment"),
    [
        ("measured", 1, "[measured]"),
        ("twice", 1, "film-a is in two parts"),
        ("scored-and-unscored", 1, "film-a is in two parts"),
        ("baseline", 1, "refusing to write the checked-in baseline"),
        ("bad-part", 2, "schema"),
    ],
)
def test_merge_refusals(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    kind: str,
    status: int,
    fragment: str,
) -> None:
    first, second = tmp_path / "p1.toml", tmp_path / "p2.toml"
    out = tmp_path / "out.toml"
    _write_scores(first, _measured(), [_film_row("film-a")])
    _write_scores(second, _measured(), [_film_row("film-b")])
    if kind == "measured":
        _write_scores(second, _measured(commit="1" * 40), [_film_row("film-b")])
    elif kind == "twice":
        _write_scores(second, _measured(), [_film_row("film-a")])
    elif kind == "scored-and-unscored":
        _write_scores(second, _measured(), [], [_unscored_row("film-a")])
    elif kind == "baseline":
        monkeypatch.setattr(community_parity, "BASELINE_PATH", out)
    elif kind == "bad-part":
        second.write_text("schema = 2\n", encoding="utf-8")
    assert _merge(tmp_path, out, first, second) == status
    assert fragment in capsys.readouterr().err
    assert not out.exists()


def test_collect_refuses_the_baseline_path(
    collect_setup: _CollectSetup,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    baseline = tmp_path / "research" / "parity" / "community" / "scores.toml"
    monkeypatch.setattr(community_parity, "BASELINE_PATH", baseline)
    assert _collect(collect_setup, baseline) == 1
    assert "refusing to write the checked-in baseline" in capsys.readouterr().err
    assert not baseline.exists()


# --- Compare ---------------------------------------------------------------------


def _film_row(slug: str, **overrides: object) -> dict[str, object]:
    row: dict[str, object] = {
        "slug": slug,
        "flm_sha256": "a" * 64,
        "all_sha256": "b" * 64,
        "capture_key": "k-cap",
        "capture_sha256": "c" * 64,
        "reference_frames": 3,
        "scored_frames": 2,
        "min_fade_level": 0.25,
        "sky_indices": [227, 238],
        "scored_frame_sha256": "d" * 64,
        "mean_ssim_scored": 0.9,
        "mean_iou_scored": 0.8,
    }
    row.update(overrides)
    return row


def _measured(**overrides: str) -> dict[str, str]:
    measured = {
        "commit": "e" * 40,
        "crates": "f" * 40,
        "adapter": ADAPTER,
        "mesa_package_version": PACKAGE,
        "corpus_key": "k-corpus",
        "freeflight_key": "k-freeflight",
    }
    measured.update(overrides)
    return measured


def _unscored_row(slug: str, **overrides: object) -> dict[str, object]:
    row = _film_row(slug)
    fields = ("slug", "flm_sha256", "all_sha256", "capture_key", "capture_sha256")
    unscored = {field: row[field] for field in fields}
    unscored |= {"reference_frames": 3, "reason": "no scored frame"}
    unscored.update(overrides)
    return unscored


def _write_scores(
    path: Path,
    measured: dict[str, str],
    films: list[dict[str, object]],
    unscored: list[dict[str, object]] | None = None,
) -> None:
    text = community_parity.format_scores(measured, films, unscored or [])
    path.write_text(text, encoding="utf-8")


def test_compare_lists_unscored_films_apart_and_lane_moves_as_not_comparable(
    tmp_path: Path,
) -> None:
    baseline, candidate = tmp_path / "b.toml", tmp_path / "c.toml"
    _write_scores(
        baseline,
        _measured(),
        [_film_row("fell-film")],
        [
            _unscored_row("gone-film"),
            _unscored_row("moved-film"),
            _unscored_row("rose-film"),
            _unscored_row("same-film"),
        ],
    )
    _write_scores(
        candidate,
        _measured(),
        [_film_row("rose-film")],
        [
            _unscored_row("fell-film"),
            _unscored_row("moved-film", capture_sha256="9" * 64),
            _unscored_row("new-film"),
            _unscored_row("same-film"),
        ],
    )
    lines = community_parity.compare_text(
        community_parity.read_scores(baseline), community_parity.read_scores(candidate)
    )
    assert lines[3:] == [
        "fell-film not comparable (scored -> unscored)",
        "rose-film not comparable (unscored -> scored)",
        "unscored films (no SSIM or IoU):",
        "gone-film unscored removed",
        "moved-film unscored not comparable (capture_sha256)",
        "new-film unscored added",
        "same-film unscored",
    ]


def test_compare_flags_drift_and_reports_add_remove(tmp_path: Path) -> None:
    baseline = tmp_path / "base.toml"
    candidate = tmp_path / "cand.toml"
    _write_scores(
        baseline,
        _measured(),
        [
            _film_row("boundary-film", mean_ssim_scored=0.002),
            _film_row("exact-film"),
            _film_row("gone-film"),
            _film_row("iou-film"),
            _film_row("quiet-film"),
            _film_row("regress-film"),
        ],
    )
    _write_scores(
        candidate,
        _measured(commit="1" * 40),
        [
            _film_row("boundary-film", mean_ssim_scored=0.004),
            _film_row("exact-film", mean_ssim_scored=0.902),
            _film_row("iou-film", mean_iou_scored=0.7),
            _film_row("new-film"),
            _film_row("quiet-film", mean_ssim_scored=0.9019),
            _film_row("regress-film", mean_ssim_scored=0.89),
        ],
    )
    assert (
        community_parity.main(
            [
                "--data-root",
                str(tmp_path),
                "compare",
                "--baseline",
                str(baseline),
                "--candidate",
                str(candidate),
            ]
        )
        == 0
    )
    # Re-read via the API for exact line checks.
    base = community_parity.read_scores(baseline)
    cand = community_parity.read_scores(candidate)
    lines = community_parity.compare_text(base, cand)
    by_slug = {line.split()[0]: line for line in lines[3:]}
    # 0.002 -> 0.004 differs by exactly the trigger float, so >= flags and > would not.
    assert "flagged for manual review" in by_slug["boundary-film"]
    assert "flagged for manual review" in by_slug["exact-film"]
    assert "flagged for manual review" in by_slug["regress-film"]
    assert "flagged" not in by_slug["quiet-film"]
    assert "flagged" not in by_slug["iou-film"]
    assert "delta -0.1000000" in by_slug["iou-film"]
    assert by_slug["gone-film"] == "gone-film removed"
    assert by_slug["new-film"] == "new-film added"


@pytest.mark.parametrize(
    ("override", "field"),
    [
        ({"flm_sha256": "9" * 64}, "flm_sha256"),
        ({"min_fade_level": 0.5}, "min_fade_level"),
        ({"sky_indices": [1, 2]}, "sky_indices"),
        ({"scored_frames": 3}, "scored_frames"),
        ({"scored_frame_sha256": "9" * 64}, "scored_frame_sha256"),
        ({"capture_sha256": "9" * 64}, "capture_sha256"),
    ],
)
def test_compare_not_comparable_names_the_field(
    tmp_path: Path, override: dict[str, object], field: str
) -> None:
    baseline = tmp_path / "b.toml"
    candidate = tmp_path / "c.toml"
    _write_scores(baseline, _measured(), [_film_row("film-a")])
    _write_scores(candidate, _measured(), [_film_row("film-a", **override)])
    lines = community_parity.compare_text(
        community_parity.read_scores(baseline), community_parity.read_scores(candidate)
    )
    assert f"not comparable ({field})" in lines[3]


def test_compare_measured_field_difference_is_not_comparable(tmp_path: Path) -> None:
    baseline = tmp_path / "b.toml"
    candidate = tmp_path / "c.toml"
    _write_scores(baseline, _measured(), [_film_row("film-a")])
    _write_scores(candidate, _measured(adapter="other"), [_film_row("film-a")])
    lines = community_parity.compare_text(
        community_parity.read_scores(baseline), community_parity.read_scores(candidate)
    )
    assert "not comparable (adapter)" in lines[3]


def test_compare_invalid_schema_exits_2(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    bad = tmp_path / "bad.toml"
    bad.write_text("schema = 2\n", encoding="utf-8")
    good = tmp_path / "good.toml"
    _write_scores(good, _measured(), [_film_row("film-a")])
    assert (
        community_parity.main(
            [
                "--data-root",
                str(tmp_path),
                "compare",
                "--baseline",
                str(bad),
                "--candidate",
                str(good),
            ]
        )
        == 2
    )
    assert "schema" in capsys.readouterr().err
