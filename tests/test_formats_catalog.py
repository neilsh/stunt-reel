"""Pytest test suite for Stunt Island Technical Reference Catalog verification."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path
from types import SimpleNamespace
lazy from collections.abc import Callable, Iterator

import pytest

from stunt_reel import kaitai
from stunt_reel.markdown_links import ignore_rules

# The CLI under test, by path; the verifications themselves are imported from the package.
SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"

from git_helpers import run_git  # noqa: E402
from stunt_reel.formats_docs import catalog, fixtures, runner  # noqa: E402
from stunt_reel.formats_docs.catalog import TIER_LIKE_REGEX, VerificationResult  # noqa: E402
from stunt_reel.formats_docs.fixtures import verify_synthetic_fixtures_consistency  # noqa: E402
from stunt_reel.formats_docs.isolation import verify_asset_isolation  # noqa: E402
from stunt_reel.formats_docs.links import verify_link_integrity  # noqa: E402
from stunt_reel.formats_docs.presence import verify_file_presence  # noqa: E402
from stunt_reel.formats_docs.provenance import verify_provenance_and_attribution  # noqa: E402
from stunt_reel.formats_docs.schema import verify_schema_conformance  # noqa: E402
from stunt_reel.formats_docs.tiers import verify_tier_vocabulary  # noqa: E402

pytestmark = pytest.mark.docs

REPO_ROOT = Path(__file__).resolve().parent.parent

# Every test that consumes the shared verification carries this group, which the gate's
# `--dist loadgroup` keeps on one worker.
CATALOG_GROUP = "kaitai-catalog"

# The fixtures build their work paths from this part, so this file names no work path of its own
# for test_code_cited_docs_exist to look up.
WORK = "work"


def _counting_ksc_command(starts: list[list[str] | None]) -> Callable[[], list[str] | None]:
    """Return the compiler launcher resolver wrapped to record each start it resolves."""
    resolved = kaitai.ksc_command

    def counting_command() -> list[str] | None:
        command = resolved()
        starts.append(command)
        return command

    return counting_command


def _xdist_groups(task: Callable[..., object]) -> set[str]:
    """The xdist group names the decorator marked one test with."""
    groups: set[str] = set()
    for mark in getattr(task, "pytestmark", []):
        if mark.name == "xdist_group" and mark.args and isinstance(mark.args[0], str):
            groups.add(mark.args[0])
    return groups


def _compiler_is_unavailable(starts: list[list[str] | None]) -> bool:
    """True when the verification recorded no start, or its first found no compiler."""
    return not starts or starts[0] is None


# A child interpreter's sitecustomize: record each compiler start it makes, for the CLI test.
_CHILD_START_COUNTER = r'''"""Count this child interpreter's compiler starts for the parent test."""
import os
import sys

_log = os.environ.get("STUNT_KSC_START_LOG")
_root = os.environ.get("STUNT_KSC_PYTHON_ROOT")
if _log and _root:
    sys.path.insert(0, _root)
    from stunt_reel import kaitai

    _resolved = kaitai.ksc_command

    def _counting_ksc_command():
        command = _resolved()
        with open(_log, "a", encoding="utf-8") as stream:
            print("start" if command is not None else "none", file=stream)
        return command

    kaitai.ksc_command = _counting_ksc_command
'''


@pytest.fixture(scope="session")
def compiler_starts() -> list[list[str] | None]:
    """The compiler launcher each in-process JVM start resolves, in order."""
    return []


@pytest.fixture(autouse=True)
def _count_compiler_starts(
    monkeypatch: pytest.MonkeyPatch, compiler_starts: list[list[str] | None]
) -> None:
    """Count any compiler start a test makes beyond the shared verification's own."""
    monkeypatch.setattr(kaitai, "ksc_command", _counting_ksc_command(compiler_starts))


@pytest.fixture(scope="session")
def synthetic_fixture_result(
    compiler_starts: list[list[str] | None],
) -> VerificationResult:
    """The synthetic-fixture verification's one result for the session.

    A verification starts the compiler's JVM for the banner and once per schema, so the
    tests that assert on it share this result instead of each running it again, and the
    starts it makes are recorded for the budget test.
    """
    patch = pytest.MonkeyPatch()
    patch.setattr(kaitai, "ksc_command", _counting_ksc_command(compiler_starts))
    try:
        return verify_synthetic_fixtures_consistency(REPO_ROOT)
    finally:
        patch.undo()


@pytest.fixture
def _forgotten_compiler_version() -> Iterator[None]:
    """Forget the cached compiler banner around a test that fakes the compiler."""
    kaitai.compiler_version.cache_clear()
    yield
    kaitai.compiler_version.cache_clear()


def test_formats_catalog_file_presence() -> None:
    """Verify that all 20 documentation catalog files exist and are non-empty."""
    result = verify_file_presence(REPO_ROOT)
    assert result.passed, f"File presence check failed: {result.errors}"
    assert len(result.details) == 20


def test_formats_catalog_schema_conformance() -> None:
    """Verify that format specs and concept guides conform to 5-section schemas, the index to 4."""
    result = verify_schema_conformance(REPO_ROOT)
    assert result.passed, f"Schema conformance check failed: {result.errors}"


def test_evidentiary_tier_vocabulary() -> None:
    """Verify every tier tag in the docs belongs to the verifier-owned enum."""
    result = verify_tier_vocabulary(REPO_ROOT)
    assert result.passed, f"Tier vocabulary check failed: {result.errors}"


def test_tier_like_regex_ignores_nested_bracket_expressions() -> None:
    """A type expression such as Callable[[Session], T] is not a tier tag."""
    assert TIER_LIKE_REGEX.search("Callable[[Session], T]") is None
    assert TIER_LIKE_REGEX.search("[Established]") is not None
    assert TIER_LIKE_REGEX.search("[Bounded Observation]") is not None
    assert TIER_LIKE_REGEX.search("see [Bogus]") is not None


def test_formats_catalog_provenance_attribution() -> None:
    """Verify that all documents cite documentation provenance and credit researchers."""
    result = verify_provenance_and_attribution(REPO_ROOT)
    assert result.passed, f"Provenance and attribution check failed: {result.errors}"


def test_formats_catalog_asset_isolation() -> None:
    """Verify that research/formats/ has no binary files, only UTF-8 Markdown or Kaitai YAML [I7]."""
    result = verify_asset_isolation(REPO_ROOT)
    assert result.passed, f"Asset-isolation check failed: {result.errors}"


def test_formats_catalog_link_integrity() -> None:
    """Verify that all relative markdown links and anchor targets resolve without broken paths."""
    result = verify_link_integrity(REPO_ROOT)
    assert result.passed, f"Link integrity check failed: {result.errors}"


def _git(repo: Path, *args: str) -> None:
    """Run git args in *repo*, pinned to it, and fail the test on a non-zero exit."""
    done = run_git(repo, *args)
    assert done.returncode == 0, f"git {' '.join(args)}: exit {done.returncode}, {done.stderr!r}"


def _write(repo: Path, name: str, text: str) -> None:
    path = repo / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def _repo(tmp_path: Path) -> Path:
    """An empty repository whose trunk is ``main``."""
    repo = tmp_path / "repo"
    repo.mkdir()
    _git(repo, "init", "-q", "-b", "main")
    return repo


def test_a_link_to_a_gitignored_file_fails_and_a_tracked_file_passes(tmp_path: Path) -> None:
    """A target that exists only because a rule ignores it is broken on a fresh clone."""
    repo = _repo(tmp_path)
    _write(repo, ".gitignore", "*.log\n")
    _write(repo, "notes.md", "# Notes\n")
    _write(repo, "probe/probe.log", "trace\n")
    _write(repo, "README.md", "# Readme\n\n[log](probe/probe.log) [notes](notes.md)\n")
    _git(repo, "add", ".gitignore", "notes.md", "README.md")
    _git(repo, "commit", "-qm", "base")

    result = verify_link_integrity(repo)

    assert not result.passed
    assert len(result.errors) == 1, result.errors
    assert "README.md:3" in result.errors[0]
    assert "probe/probe.log" in result.errors[0]
    assert ".gitignore:1:*.log" in result.errors[0]


def test_a_link_reincluded_by_a_negation_pattern_passes(tmp_path: Path) -> None:
    """A ``!`` rule reports a negation, not an ignore, so only the still-ignored target fails."""
    repo = _repo(tmp_path)
    _write(repo, ".gitignore", "*.log\n!probe/keep.log\n")
    _write(repo, "README.md", "# Readme\n\n[keep](probe/keep.log) [drop](probe/drop.log)\n")
    _write(repo, "probe/keep.log", "kept\n")
    _write(repo, "probe/drop.log", "dropped\n")
    _git(repo, "add", ".gitignore", "README.md")
    _git(repo, "commit", "-qm", "base")

    result = verify_link_integrity(repo)

    assert not result.passed
    assert len(result.errors) == 1, result.errors
    assert "README.md:3" in result.errors[0]
    assert "probe/drop.log" in result.errors[0]
    assert ".gitignore:1:*.log" in result.errors[0]


def test_a_tracked_file_is_not_ignored_even_when_a_rule_matches(tmp_path: Path) -> None:
    """A committed ``*.log`` matches the rule, but git does not report it, so its link passes."""
    repo = _repo(tmp_path)
    _write(repo, ".gitignore", "*.log\n")
    _write(repo, "probe/kept.log", "kept\n")
    _write(repo, "README.md", "# Readme\n\n[kept](probe/kept.log)\n")
    _git(repo, "add", "-f", ".gitignore", "probe/kept.log", "README.md")
    _git(repo, "commit", "-qm", "base")

    result = verify_link_integrity(repo)

    assert result.passed, result.errors


def _link(link: Path, target: Path) -> None:
    """Point *link* at *target*, with a junction where cmd can make one and a symlink otherwise."""
    cmd = shutil.which("cmd")
    if cmd is not None:
        made = subprocess.run(  # noqa: S603 - fixed cmd arguments
            [cmd, "/c", "mklink", "/J", str(link), str(target)],
            capture_output=True,
            text=True,
            check=False,
        )
        if made.returncode == 0:
            return
    try:
        link.symlink_to(target, target_is_directory=True)
    except OSError as err:  # pragma: no cover - platform privilege
        pytest.skip(f"cannot make a link here: {err}")


def test_a_link_through_a_data_root_junction_is_checked_lexically(tmp_path: Path) -> None:
    """A target that resolves outside the repository still names an ignored path inside it."""
    repo = _repo(tmp_path)
    data = tmp_path / "data"
    data.mkdir()
    _write(data, "game.dat", "data\n")
    (repo / "corpus").mkdir()
    _link(repo / "corpus" / "stuntisl", data)
    _write(repo, ".gitignore", "corpus/**\n")
    _write(repo, "README.md", "# Readme\n\n[game](corpus/stuntisl/game.dat)\n")
    _git(repo, "add", ".gitignore", "README.md")
    _git(repo, "commit", "-qm", "base")

    result = verify_link_integrity(repo)

    assert not result.passed
    assert len(result.errors) == 1, result.errors
    assert "corpus/stuntisl/game.dat" in result.errors[0]
    assert ".gitignore:1:corpus/**" in result.errors[0]


def test_a_target_beyond_a_link_is_asked_about_by_its_link(tmp_path: Path) -> None:
    """git refuses a path that leads through a link and drops the batch, so the link answers."""
    repo = _repo(tmp_path)
    data = tmp_path / "data"
    data.mkdir()
    (repo / "corpus").mkdir()
    _link(repo / "corpus" / "stuntisl", data)
    _write(repo, ".gitignore", "corpus/**\n")

    rules = ignore_rules(repo, {"corpus/stuntisl/game.dat"})

    assert rules == {"corpus/stuntisl/game.dat": ".gitignore:1:corpus/**"}


def test_only_a_work_note_the_branch_changes_is_link_checked(tmp_path: Path) -> None:
    """A frozen note stays out of the scan set; the note this branch adds is in it."""
    repo = _repo(tmp_path)
    old = f"{WORK}/2026-11/old/journal.md"
    changed = f"{WORK}/2026-11/new/journal.md"
    _write(repo, old, "# Journal\n\n[gone](missing.md)\n")
    _git(repo, "add", "work")
    _git(repo, "commit", "-qm", "frozen note")
    _git(repo, "switch", "-q", "-c", "feat")
    _write(repo, changed, "# Journal\n\n[gone](missing.md)\n")
    _git(repo, "add", changed)
    _git(repo, "commit", "-qm", "new note")

    scan = catalog.link_scan_files(repo)
    assert changed in scan
    assert old not in scan

    result = verify_link_integrity(repo)
    assert not result.passed
    assert len(result.errors) == 1, result.errors
    assert changed in result.errors[0]


def test_the_scan_set_reaches_every_evergreen_directory(tmp_path: Path) -> None:
    """The catalog scan covers docs/, research/parity/*/, research/render-perf/ and every skill file."""
    repo = _repo(tmp_path)
    documents = [
        f"{folder}/{name}"
        for folder, name in (
            ("docs", "harness.md"),
            ("docs/agents", "tracker.md"),
            ("docs/howto", "page.md"),
            ("research/parity/measurement", "note.md"),
            ("research/render-perf", "note.md"),
            (".agents/skills/example", "notes.md"),
        )
    ]
    for document in documents:
        _write(repo, document, "# T\n")
    assert set(catalog.link_scan_files(repo)) >= set(documents)


def test_an_ignored_target_in_a_docs_subdirectory_fails(tmp_path: Path) -> None:
    """A link the catalog's expanded scan reaches is held to the repository's ignore rules."""
    repo = _repo(tmp_path)
    folder, name = "docs/howto", "page.md"
    source = f"{folder}/{name}"
    _write(repo, ".gitignore", "*.log\n")
    _write(repo, source, "# Page\n\n[log](../../probe/trace.log)\n")
    _write(repo, "probe/trace.log", "trace\n")
    _git(repo, "add", ".gitignore", source)
    _git(repo, "commit", "-qm", "base")

    result = verify_link_integrity(repo)

    assert not result.passed
    assert len(result.errors) == 1, result.errors
    assert f"{source}:3" in result.errors[0]
    assert ".gitignore:1:*.log" in result.errors[0]


def test_a_reference_style_link_is_checked(tmp_path: Path) -> None:
    """The catalog reads a definition, ``[plan]: missing.md``, as the test invariants do."""
    repo = _repo(tmp_path)
    _write(repo, "README.md", "# Readme\n\nSee [p][plan].\n\n[plan]: missing.md\n")
    _git(repo, "add", "README.md")
    _git(repo, "commit", "-qm", "base")

    result = verify_link_integrity(repo)

    assert not result.passed
    assert len(result.errors) == 1, result.errors
    assert "README.md:5" in result.errors[0]


def test_duplicate_headings_number_like_github(tmp_path: Path) -> None:
    """Two headings of one text get ``same`` then ``same-1``, which a link may name."""
    repo = _repo(tmp_path)
    _write(repo, "target.md", "# Same\n\n## Same\n")
    _write(repo, "README.md", "# Readme\n\n[second](target.md#same-1)\n")
    _git(repo, "add", "README.md", "target.md")
    _git(repo, "commit", "-qm", "base")

    result = verify_link_integrity(repo)

    assert result.passed, result.errors


def test_html_anchors_and_tokens_resolve(tmp_path: Path) -> None:
    """An element's id and a bracketed token are fragment targets, as a heading is."""
    repo = _repo(tmp_path)
    _write(repo, "target.md", '# T\n\n<a id="first"></a>\n\n[MEM-SOD-VM]\n')
    _write(repo, "README.md", "# Readme\n\n[a](target.md#first) [b](target.md#mem-sod-vm)\n")
    _git(repo, "add", "README.md", "target.md")
    _git(repo, "commit", "-qm", "base")

    result = verify_link_integrity(repo)

    assert result.passed, result.errors


def test_a_link_in_inline_code_is_not_a_link(tmp_path: Path) -> None:
    """A sample in backticks is prose, so the catalog stops reading it as a link."""
    repo = _repo(tmp_path)
    _write(repo, "README.md", "# Readme\n\nUse `[gone](missing.md)` in a sample.\n")
    _git(repo, "add", "README.md")
    _git(repo, "commit", "-qm", "base")

    result = verify_link_integrity(repo)

    assert result.passed, result.errors


def _fixture_repo(tmp_path: Path) -> Path:
    """A checkout holding the fixtures and the three format docs the consistency pass reads."""
    repo = tmp_path / "repo"
    fixtures_dir = repo / "tests" / "fixtures"
    fixtures_dir.mkdir(parents=True)
    for name in (
        "synthetic_minimal.res",
        "synthetic_minimal.flm",
        "synthetic_minimal.sod",
        "oracle_intro_trajectory.json",
    ):
        shutil.copy2(REPO_ROOT / "tests" / "fixtures" / name, fixtures_dir / name)
    (fixtures_dir / "README.md").write_text(
        "synthetic_minimal.res\nsynthetic_minimal.flm\nsynthetic_minimal.sod\n",
        encoding="utf-8",
    )
    docs = repo / "research" / "formats"
    docs.mkdir(parents=True)
    for name in ("res.md", "flm.md", "sod.md"):
        shutil.copy2(REPO_ROOT / "research" / "formats" / name, docs / name)
    return repo


def test_a_missing_format_doc_is_one_error_not_an_abort(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A doc that cannot be read fails its fixture section and lets the others report."""
    repo = _fixture_repo(tmp_path)
    (repo / "research" / "formats" / "res.md").unlink()
    monkeypatch.setattr(fixtures, "_validate_res_with_kaitai", lambda *_args: ([], []))
    monkeypatch.setattr(fixtures, "_validate_flm_with_kaitai", lambda *_args: ([], []))

    result = fixtures.verify_synthetic_fixtures_consistency(repo)

    assert not result.passed
    assert any("res.md" in error for error in result.errors), result.errors


def test_a_short_fixture_is_not_parsed_after_its_size_error(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A wrong-sized fixture skips its parser, while its doc is still checked."""
    repo = _fixture_repo(tmp_path)
    (repo / "tests" / "fixtures" / "synthetic_minimal.flm").write_bytes(b"FIL")
    flm_doc = repo / "research" / "formats" / "flm.md"
    flm_doc.write_text(
        flm_doc.read_text(encoding="utf-8").replace("synthetic_minimal.flm", "synthetic_other.flm"),
        encoding="utf-8",
    )
    parsed: list[str] = []

    def record_flm(*_args: object) -> tuple[list[str], list[str]]:
        parsed.append("flm")
        return [], []

    monkeypatch.setattr(fixtures, "_validate_res_with_kaitai", lambda *_args: ([], []))
    monkeypatch.setattr(fixtures, "_validate_flm_with_kaitai", record_flm)

    result = fixtures.verify_synthetic_fixtures_consistency(repo)

    assert not result.passed
    assert any("synthetic_minimal.flm size mismatch" in error for error in result.errors)
    assert any("flm.md does not cite" in error for error in result.errors), result.errors
    assert parsed == []


def test_a_raising_verification_is_a_failed_result_not_an_abort(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Each suite runs even when an earlier one raises, so all seven results still print."""

    def boom(_root: Path) -> VerificationResult:
        raise RuntimeError("boom")

    monkeypatch.setattr(runner, "verify_file_presence", boom)

    all_passed, results = runner.run_all_verifications(tmp_path)

    assert not all_passed
    assert len(results) == 7
    assert not results[0].passed
    assert any("boom" in error for error in results[0].errors), results[0].errors


@pytest.mark.xdist_group(CATALOG_GROUP)
def test_formats_catalog_synthetic_fixture_consistency(
    synthetic_fixture_result: VerificationResult,
) -> None:
    """Verify that documented headers, offsets, and opcodes match synthetic fixtures."""
    assert synthetic_fixture_result.passed, (
        f"Synthetic fixture consistency check failed: {synthetic_fixture_result.errors}"
    )


@pytest.mark.xdist_group(CATALOG_GROUP)
def test_formats_catalog_full_run(
    monkeypatch: pytest.MonkeyPatch,
    synthetic_fixture_result: VerificationResult,
) -> None:
    """Verify that run_all_verifications returns all_passed=True, reusing the session result."""
    monkeypatch.setattr(
        runner, "verify_synthetic_fixtures_consistency", lambda _root: synthetic_fixture_result
    )
    all_passed, results = runner.run_all_verifications(REPO_ROOT)
    assert all_passed, "Not all verification suites passed"
    assert len(results) == 7
    for r in results:
        assert r.passed, f"Suite {r.category} failed: {r.errors}"
    assert results[-1] is synthetic_fixture_result


def test_formats_catalog_cli_execution(tmp_path: Path) -> None:
    """Run the CLI and count the three compiler starts its child makes."""
    script_path = SCRIPTS_DIR / "verify_formats_docs.py"
    (tmp_path / "sitecustomize.py").write_text(_CHILD_START_COUNTER, encoding="utf-8")
    start_log = tmp_path / "compiler-starts.log"
    pythonpath = [str(tmp_path)]
    if inherited := os.environ.get("PYTHONPATH"):
        pythonpath.append(inherited)
    env = {
        **os.environ,
        "PYTHONPATH": os.pathsep.join(pythonpath),
        "STUNT_KSC_START_LOG": str(start_log),
        "STUNT_KSC_PYTHON_ROOT": str(REPO_ROOT / "python"),
    }
    cmd = [sys.executable, str(script_path), "--root", str(REPO_ROOT)]
    proc = subprocess.run(  # noqa: S603
        cmd, capture_output=True, text=True, check=False, env=env
    )
    assert proc.returncode == 0, (
        f"CLI execution failed with code {proc.returncode}:\n{proc.stdout}\n{proc.stderr}"
    )
    assert "ALL 7 VERIFICATION SUITES PASSED" in proc.stdout
    starts = start_log.read_text(encoding="utf-8").splitlines() if start_log.exists() else []
    if starts == ["none"]:
        pytest.skip("Kaitai compiler not on PATH")
    assert starts == ["start"] * 3, starts


def test_kaitai_cross_checks_reject_a_compiler_of_the_wrong_version(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Both fixture cross-checks enforce the complete pinned version, not a substring of it."""
    for banner in (
        "kaitai-struct-compiler 0.9",
        "kaitai-struct-compiler 0.11-SNAPSHOT",
        "kaitai-struct-compiler 0.110",
    ):
        monkeypatch.setattr(fixtures, "compiler_version", lambda banner=banner: banner)
        for check in (
            fixtures._validate_res_with_kaitai,
            fixtures._validate_flm_with_kaitai,
        ):
            errors, _details = check(REPO_ROOT, b"")
            assert any("version mismatch" in error for error in errors), (check.__name__, banner)


@pytest.mark.usefixtures("_forgotten_compiler_version")
def test_repeated_compiler_version_calls_start_the_compiler_once(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """The banner is read once per process, however many verifications ask for it."""
    starts: list[list[str]] = []

    def fake_run(command: list[str], **_options: object) -> SimpleNamespace:
        starts.append(command)
        return SimpleNamespace(
            stdout=f"kaitai-struct-compiler {kaitai.REQUIRED_KSC_VERSION}\n", stderr=""
        )

    monkeypatch.setattr(kaitai, "ksc_command", lambda: ["kaitai-struct-compiler"])
    monkeypatch.setattr(kaitai, "subprocess", SimpleNamespace(run=fake_run))

    banner = f"kaitai-struct-compiler {kaitai.REQUIRED_KSC_VERSION}"
    assert kaitai.compiler_version() == banner
    assert kaitai.compiler_version() == banner
    assert len(starts) == 1


@pytest.mark.usefixtures("_forgotten_compiler_version")
def test_compiler_version_caches_an_unavailable_compiler(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A missing compiler is looked for once per process, not by every check."""
    lookups: list[bool] = []

    def missing() -> list[str] | None:
        lookups.append(True)
        return None

    monkeypatch.setattr(kaitai, "ksc_command", missing)
    assert kaitai.compiler_version() is None
    assert kaitai.compiler_version() is None
    assert len(lookups) == 1


def test_version_matches_compares_the_whole_version() -> None:
    """The pin is the banner's version token, so a longer or prefixed version is a mismatch."""
    pin = kaitai.REQUIRED_KSC_VERSION
    assert kaitai.version_matches(f"kaitai-struct-compiler {pin}")
    assert not kaitai.version_matches(f"kaitai-struct-compiler {pin}0")
    assert not kaitai.version_matches(f"kaitai-struct-compiler 1{pin}")
    assert not kaitai.version_matches(f"kaitai-struct-compiler {pin}-SNAPSHOT")
    assert not kaitai.version_matches("")


def test_version_matches_ignores_jvm_notices_around_the_banner() -> None:
    """The banner shares stderr with JVM option notices, which are not the version."""
    pin = kaitai.REQUIRED_KSC_VERSION
    notice = "Picked up JAVA_TOOL_OPTIONS: -Dfile.encoding=UTF-8"
    banner = f"kaitai-struct-compiler {pin}"
    assert kaitai.version_matches(f"{notice}\n{banner}")
    assert kaitai.version_matches(f"{banner}\n{notice}")
    assert not kaitai.version_matches(f"{notice}\nkaitai-struct-compiler 0.9\n{notice}")
    assert not kaitai.version_matches(notice)


@pytest.mark.xdist_group(CATALOG_GROUP)
def test_the_catalog_tests_start_three_kaitai_compilers_in_the_test_process(
    synthetic_fixture_result: VerificationResult,
    compiler_starts: list[list[str] | None],
) -> None:
    """The run's test process starts the compiler three times, all on this worker.

    One verification reads the banner once (cached) and compiles each of the two schemas in
    one JVM, so three starts; on main two verifications read the banner twice each and started
    eight in all. Every consumer of the shared result carries ``CATALOG_GROUP``, and the gate
    passes ``--dist loadgroup``, so they share one worker and this count is the whole run's.
    The CLI test counts its child's three, so a gate run starts six (measured on ``-n auto``).
    """
    assert synthetic_fixture_result.passed, synthetic_fixture_result.errors
    if _compiler_is_unavailable(compiler_starts):
        pytest.skip("Kaitai compiler not on PATH")
    assert len(compiler_starts) == 3, compiler_starts
    for consumer in (
        test_formats_catalog_synthetic_fixture_consistency,
        test_formats_catalog_full_run,
        test_the_catalog_tests_start_three_kaitai_compilers_in_the_test_process,
    ):
        assert CATALOG_GROUP in _xdist_groups(consumer), consumer.__name__


def test_the_budget_skips_when_no_compiler_was_started() -> None:
    """A compiler cached as unavailable leaves no start, and the skip must still follow."""
    assert _compiler_is_unavailable([])
    assert _compiler_is_unavailable([None])
    assert not _compiler_is_unavailable([["kaitai-struct-compiler"]])


def _fake_compiler(monkeypatch: pytest.MonkeyPatch) -> None:
    """Report the pinned compiler banner and a scratch compile that writes nothing."""
    monkeypatch.setattr(
        fixtures,
        "compiler_version",
        lambda: f"kaitai-struct-compiler {kaitai.REQUIRED_KSC_VERSION}",
    )
    monkeypatch.setattr(fixtures, "compile_schemas", lambda _schemas, _out: None)


def test_a_res_error_outside_the_kaitai_rejections_is_reported(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A RuntimeError from the parser is not a rejection; the report still names it."""
    res_bytes = (REPO_ROOT / "tests" / "fixtures" / "synthetic_minimal.res").read_bytes()
    calls = 0

    def fake_res(_stream: object) -> SimpleNamespace:
        nonlocal calls
        calls += 1
        if calls > 1:
            raise RuntimeError("parser bug on a mutated copy")
        return SimpleNamespace(
            magic=b"RS",
            res_index=1,
            item_count=3,
            ofs_data=20,
            offsets=[20, 45, 61, 77],
            segments=[
                SimpleNamespace(body=b"TEST\x00PLANE.SOD\x00PROP.SOD\x00\x00"),
                SimpleNamespace(body=res_bytes[45:61]),
                SimpleNamespace(body=res_bytes[61:77]),
            ],
        )

    _fake_compiler(monkeypatch)
    monkeypatch.setattr(
        fixtures, "load_generated_module", lambda _path, _name: SimpleNamespace(Res=fake_res)
    )

    errors, _details = fixtures._validate_res_with_kaitai(REPO_ROOT, res_bytes)

    assert any("RuntimeError" in error for error in errors), errors
    assert not any("accepted malformed" in error for error in errors), errors


def test_a_res_exception_with_no_message_names_its_type(monkeypatch: pytest.MonkeyPatch) -> None:
    """RuntimeError() has an empty str(), so its type is the evidence in the error."""
    _fake_compiler(monkeypatch)

    def raise_empty(_schemas: list[Path], _out: Path) -> None:
        raise RuntimeError

    monkeypatch.setattr(fixtures, "compile_schemas", raise_empty)

    errors, _details = fixtures._validate_res_with_kaitai(REPO_ROOT, b"RS")

    assert len(errors) == 1, errors
    assert "RuntimeError" in errors[0]


def test_a_flm_exception_with_no_message_names_its_type(monkeypatch: pytest.MonkeyPatch) -> None:
    """The FLM path reports a bare RuntimeError by type as the RES path does."""
    flm_bytes = (REPO_ROOT / "tests" / "fixtures" / "synthetic_minimal.flm").read_bytes()
    _fake_compiler(monkeypatch)

    def raise_empty(_schemas: list[Path], _out: Path) -> None:
        raise RuntimeError

    monkeypatch.setattr(fixtures, "compile_schemas", raise_empty)

    errors, _details = fixtures._validate_flm_with_kaitai(REPO_ROOT, flm_bytes)

    assert len(errors) == 1, errors
    assert "RuntimeError" in errors[0]
