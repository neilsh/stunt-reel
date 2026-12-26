"""`mise run site-prep`: the research site's content is written from site/published.toml."""

from __future__ import annotations

import importlib.util
import json
import re
from pathlib import Path
from typing import Any

import pytest

from stunt_reel.site_pages import load_redirects, load_sections, prepare

SCRIPTS = Path(__file__).resolve().parent.parent / "python" / "scripts"
PUBLISHED = """\
[[section]]
source = "research"
dest = "research"
label = "Research notes"

[[section]]
source = "GLOSSARY.md"
dest = "glossary.md"
label = "Glossary"
title = "Glossary"
"""


def _load() -> Any:
    spec = importlib.util.spec_from_file_location("site_prep", SCRIPTS / "site_prep.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


site_prep = _load()


def _write(path: Path, text: str | bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(text.encode() if isinstance(text, str) else text)


@pytest.fixture
def repo(tmp_path: Path) -> Path:
    _write(tmp_path / "site/published.toml", PUBLISHED)
    _write(tmp_path / "site/index.md", '---\ntitle: "Home"\n---\n')
    _write(tmp_path / "site/reading.md", '---\ntitle: "Reading"\n---\n')
    _write(tmp_path / "GLOSSARY.md", "# Stunt Reel\n\nSee [sod](research/formats/sod.md).\n")
    _write(tmp_path / "research/formats/INDEX.md", "# Formats\n\n[sod](sod.md)\n")
    _write(
        tmp_path / "research/formats/sod.md",
        "# Sod\n\n![a](../parity/error-examples/a.png)\n\n[g](../../GLOSSARY.md)\n",
    )
    _write(tmp_path / "research/parity/error-examples/a.png", b"\x89PNG")
    return tmp_path


def test_load_sections_rejects_bad_paths() -> None:
    bad = [
        '[[section]]\nsource = "a"\ndest = "a"\n',
        '[[section]]\nsource = "/a"\ndest = "a"\nlabel = "A"\n',
        '[[section]]\nsource = "C:/a"\ndest = "a"\nlabel = "A"\n',
        '[[section]]\nsource = "a/../b"\ndest = "a"\nlabel = "A"\n',
        '[[section]]\nsource = "a"\ndest = "../a"\nlabel = "A"\n',
        '[[section]]\nsource = "research\\\\formats"\ndest = "a"\nlabel = "A"\n',
        '[[section]]\nsource = "a"\ndest = "a\\\\b"\nlabel = "A"\n',
    ]
    for text in bad:
        with pytest.raises(ValueError, match="section 1"):
            load_sections(text)


def test_prepare_writes_pages_media_and_sidebar(repo: Path) -> None:
    pages, images = prepare(repo, repo / "site")
    assert (pages, images) == (5, 1)
    docs = repo / "site/src/content/docs"
    assert (docs / "research/formats/sod.md").is_file()
    names = {p.name for p in (docs / "research/formats").iterdir()}
    assert "index.md" in names  # INDEX.md, lower-cased
    assert (docs / "glossary.md").is_file()
    assert (docs / "index.md").is_file()
    assert (repo / "site/public/media/research/parity/error-examples/a.png").is_file()
    sidebar = json.loads((repo / "site/src/generated/sidebar.json").read_text())
    assert sidebar == [
        {"slug": "reading"},
        {"label": "Project status", "slug": "status"},
        {"label": "Research notes", "items": [{"autogenerate": {"directory": "research"}}]},
        {"label": "Glossary", "slug": "glossary"},
    ]


def test_prepare_writes_the_parity_history_page(repo: Path) -> None:
    _write(
        repo / "research/parity/expected/lavapipe.toml",
        "[ctry]\nssim = 0.95\niou = 0.94\n",
    )
    prepare(repo, repo / "site")
    docs = repo / "site/src/content/docs"
    assert (docs / "parity-history.md").is_file()
    assert "History unavailable" in (docs / "parity-history.md").read_text(encoding="utf-8")
    sidebar = json.loads((repo / "site/src/generated/sidebar.json").read_text())
    assert sidebar[1:3] == [
        {"label": "Project status", "slug": "status"},
        {"label": "Parity over time", "slug": "parity-history"},
    ]
    status = (docs / "status.md").read_text(encoding="utf-8")
    assert "| ctry | 0.9500 | 0.9400 |" in status
    assert "(/stunt-reel/parity-history/)" in status


def test_prepare_writes_the_status_page_with_its_example_sheets(repo: Path) -> None:
    _write(
        repo / "research/parity/error-categories.toml",
        '[[category]]\nid = "shadow-missing"\ndefinition = "No shadow"\nexamples = ["b", "gone"]\n',
    )
    _write(repo / "research/parity/error-examples/b.png", b"\x89PNG")
    prepare(repo, repo / "site")
    status = (repo / "site/src/content/docs/status.md").read_text(encoding="utf-8")
    assert "History unavailable" in status
    assert "No expected parity scores" in status
    assert "[b](/stunt-reel/media/research/parity/error-examples/b.png)" in status
    assert "gone" not in status
    assert (repo / "site/public/media/research/parity/error-examples/b.png").is_file()


def test_prepare_shows_and_copies_the_parity_stills(repo: Path) -> None:
    _write(
        repo / "research/parity/status/stills.toml",
        '[ctry]\ntick = 7\ndate = "2026-12-11"\ncommit = "abcdef0123"\nadapter = "llvmpipe"\n',
    )
    _write(repo / "research/parity/status/ctry.png", b"\x89PNG")
    prepare(repo, repo / "site")
    status = (repo / "site/src/content/docs/status.md").read_text(encoding="utf-8")
    assert "(/stunt-reel/media/research/parity/status/ctry.png)" in status
    assert "drawn 2026-12-11" in status
    assert (repo / "site/public/media/research/parity/status/ctry.png").is_file()


def test_prepare_writes_no_tiers_without_a_spec(repo: Path) -> None:
    prepare(repo, repo / "site")
    assert json.loads((repo / "site/src/generated/tiers.json").read_text()) == []


def test_prepare_writes_the_tiers_the_spec_defines(repo: Path) -> None:
    _write(
        repo / "docs/SPEC.md",
        "# S\n\n### 2.4 Tiers\n\n  * **`[Hypothesis]`**: Proposed, not observed.\n",
    )
    prepare(repo, repo / "site")
    tiers = json.loads((repo / "site/src/generated/tiers.json").read_text())
    assert tiers == [{"name": "Hypothesis", "meaning": "Proposed, not observed."}]


def test_prepare_removes_stale_output(repo: Path) -> None:
    prepare(repo, repo / "site")
    (repo / "research/formats/sod.md").unlink()
    prepare(repo, repo / "site")
    assert not (repo / "site/src/content/docs/research/formats/sod.md").exists()


def test_prepare_writes_posix_urls(repo: Path) -> None:
    prepare(repo, repo / "site")
    docs = repo / "site/src/content/docs"
    sod = (docs / "research/formats/sod.md").read_text(encoding="utf-8")
    assert "(/stunt-reel/media/research/parity/error-examples/a.png)" in sod
    assert "(/stunt-reel/glossary/)" in sod
    for page in docs.rglob("*.md"):
        assert "\\" not in page.read_text(encoding="utf-8")
        assert b"\r" not in page.read_bytes()


def test_cli_exits_1_naming_the_bad_note(repo: Path, capsys: pytest.CaptureFixture[str]) -> None:
    _write(repo / "research" / "formats" / "bad.md", "no heading\n")
    assert site_prep.main(["--root", str(repo)]) == 1
    assert "bad.md" in capsys.readouterr().err


def test_cli_reports_the_counts(
    repo: Path, capsys: pytest.CaptureFixture[str], monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.delenv("SITE_PACE_TOKEN", raising=False)
    assert site_prep.main(["--root", str(repo)]) == 0
    assert capsys.readouterr().out == "wrote 5 pages and 1 images to site/\n"
    status = (repo / "site/src/content/docs/status.md").read_text(encoding="utf-8")
    assert "Pace unavailable in this build" in status


@pytest.mark.parametrize(
    "text",
    [
        '[section]\nsource = "a"\ndest = "a"\nlabel = "A"\n',
        "section = [1]\n",
        'section = "a"\n',
    ],
    ids=["table-not-array", "array-of-ints", "string"],
)
def test_load_sections_refuses_a_section_that_is_not_an_array_of_tables(text: str) -> None:
    with pytest.raises(ValueError, match="section"):
        load_sections(text)


def test_load_sections_names_the_file_for_bad_toml() -> None:
    with pytest.raises(ValueError, match=r"site/published\.toml"):
        load_sections("[[section")


def test_prepare_titles_a_file_section_by_its_title_key(repo: Path) -> None:
    prepare(repo, repo / "site")
    glossary = (repo / "site/src/content/docs/glossary.md").read_text(encoding="utf-8")
    assert glossary.startswith('---\ntitle: "Glossary"\n')


def test_prepare_refuses_two_sources_for_one_path_by_case(repo: Path) -> None:
    _write(repo / "NOTES.md", "# N\n")
    extra = '\n[[section]]\nsource = "NOTES.md"\ndest = "Glossary.md"\nlabel = "N"\n'
    _write(repo / "site/published.toml", PUBLISHED + extra)
    with pytest.raises(ValueError, match=r"GLOSSARY\.md and NOTES\.md both write Glossary\.md"):
        prepare(repo, repo / "site")


def test_prepare_refuses_a_section_over_a_hand_written_page(repo: Path) -> None:
    _write(repo / "NOTES.md", "# N\n")
    published = PUBLISHED + '\n[[section]]\nsource = "NOTES.md"\ndest = "reading.md"\nlabel = "N"\n'
    _write(repo / "site/published.toml", published)
    with pytest.raises(ValueError, match=r"NOTES\.md and site/reading\.md both write reading\.md"):
        prepare(repo, repo / "site")


def test_cli_names_a_missing_published_file(repo: Path, capsys: pytest.CaptureFixture[str]) -> None:
    (repo / "site/reading.md").unlink()
    assert site_prep.main(["--root", str(repo)]) == 1
    assert "reading.md" in capsys.readouterr().err


GROUPED = (
    PUBLISHED
    + """
[[section]]
source = "docs/SPEC.md"
dest = "docs/spec.md"
label = "Spec"
group = "Project docs"

[[section]]
source = "NOTES.md"
dest = "notes.md"
label = "Notes"

[[section]]
source = "docs/adr"
dest = "docs/adr"
label = "Decisions"
group = "Project docs"
"""
)


def _grouped(repo: Path) -> None:
    _write(repo / "docs/SPEC.md", "# SPEC: Stunt Reel, a long title\n")
    _write(repo / "docs" / "adr" / "0041-dated.md", "# Dated records\n")
    _write(repo / "NOTES.md", "# N\n")
    _write(repo / "site/published.toml", GROUPED)
    prepare(repo, repo / "site")


def test_prepare_nests_a_group_at_its_first_member(repo: Path) -> None:
    _grouped(repo)
    sidebar = json.loads((repo / "site/src/generated/sidebar.json").read_text())
    assert sidebar[4:] == [
        {
            "label": "Project docs",
            "items": [
                {"label": "Spec", "slug": "docs/spec"},
                {"label": "Decisions", "items": [{"autogenerate": {"directory": "docs/adr"}}]},
            ],
        },
        {"label": "Notes", "slug": "notes"},
    ]


def test_prepare_keeps_a_file_sections_own_title(repo: Path) -> None:
    _grouped(repo)
    spec = (repo / "site/src/content/docs/docs/spec.md").read_text(encoding="utf-8")
    assert spec.startswith('---\ntitle: "SPEC: Stunt Reel, a long title"\n')


def test_prepare_refuses_a_title_on_a_folder_section(repo: Path) -> None:
    published = PUBLISHED.replace(
        'label = "Research notes"', 'label = "Research notes"\ntitle = "R"'
    )
    _write(repo / "site/published.toml", published)
    with pytest.raises(ValueError, match=r"research: title is for a file section"):
        prepare(repo, repo / "site")


def test_load_sections_rejects_a_non_string_group() -> None:
    text = '[[section]]\nsource = "a"\ndest = "a"\nlabel = "A"\ngroup = 1\n'
    with pytest.raises(ValueError, match="section 1"):
        load_sections(text)


def _workflow_paths(workflow: Path) -> list[str]:
    """The quoted `- "..."` entries under the `paths: &paths` line, read line by line."""
    found: list[str] = []
    reading = False
    for line in workflow.read_text(encoding="utf-8").splitlines():
        if line.strip() == "paths: &paths":
            reading = True
        elif reading and line.strip().startswith('- "'):
            found.append(line.strip().removeprefix('- "').removesuffix('"'))
        elif reading:
            break
    return found


def test_pages_workflow_watches_every_published_source() -> None:
    root = SCRIPTS.parent.parent
    sections = load_sections((root / "site/published.toml").read_text(encoding="utf-8"))
    paths = _workflow_paths(root / ".github/workflows/pages.yml")
    assert paths
    watched = [_github_glob(p) for p in paths]
    for section in sections:
        source = root / section.source
        files = sorted(source.rglob("*.md")) if source.is_dir() else [source]
        assert files, section.source
        for file in files:
            rel = file.relative_to(root).as_posix()
            assert any(glob.fullmatch(rel) for glob in watched), rel


def _github_glob(pattern: str) -> re.Pattern[str]:
    """*pattern* as GitHub's path filters read it: ``*`` stops at ``/``, ``**`` does not."""
    parts = re.split(r"(\*\*|\*|\?)", pattern)
    wild = {"**": ".*", "*": "[^/]*", "?": "[^/]"}
    return re.compile("".join(wild.get(part, re.escape(part)) for part in parts))


def test_prepare_publishes_guides_with_their_order(repo: Path) -> None:
    _write(repo / "site/guides/b.md", '---\ntitle: "B"\norder: 1\n---\n\nBody b.\n')
    _write(repo / "site/guides/a.md", '---\ntitle: "A"\norder: 2\n---\n\nBody a.\n')
    published = PUBLISHED.replace(
        '[[section]]\nsource = "research"',
        '[[section]]\nsource = "site/guides"\ndest = "guides"\nlabel = "Guides"\n\n'
        '[[section]]\nsource = "research"',
        1,
    )
    _write(repo / "site/published.toml", published)
    prepare(repo, repo / "site")
    docs = repo / "site/src/content/docs/guides"
    for name, order in (("b", 1), ("a", 2)):
        text = (docs / f"{name}.md").read_text(encoding="utf-8")
        assert f"\n  order: {order}\n---" in text
    sidebar = json.loads((repo / "site/src/generated/sidebar.json").read_text())
    assert sidebar[2:4] == [
        {"label": "Guides", "items": [{"autogenerate": {"directory": "guides"}}]},
        {"label": "Research notes", "items": [{"autogenerate": {"directory": "research"}}]},
    ]


POST = """\
---
title: "Why it exists"
date: 2026-11-23
tags: [process, agents]
authors: neil
---

See [the glossary](../../GLOSSARY.md).
"""


def test_prepare_writes_blog_posts_with_their_front_matter(repo: Path) -> None:
    _write(repo / "site/blog/why.md", POST)
    _write(repo / "site/blog/README.md", "# How to write a post\n")
    prepare(repo, repo / "site")
    blog = repo / "site/src/content/docs/blog"
    assert [p.name for p in blog.iterdir()] == ["why.md"]
    assert (blog / "why.md").read_text(encoding="utf-8") == (
        "---\n"
        'title: "Why it exists"\n'
        "date: 2026-11-23\n"
        "tags: [process, agents]\n"
        "authors: neil\n"
        'editUrl: "https://github.com/neilsh/stunt-reel/blob/main/site/blog/why.md"\n'
        "---\n\n"
        "See [the glossary](/stunt-reel/glossary/).\n"
    )
    sidebar = json.loads((repo / "site/src/generated/sidebar.json").read_text())
    assert "blog" not in json.dumps(sidebar)


@pytest.mark.parametrize(
    ("front", "message"),
    [
        ('title: "T"\n', "date: written YYYY-MM-DD"),
        ('title: "T"\ndate: 23 Nov 2026\n', "date: written YYYY-MM-DD"),
        ("date: 2026-11-23\n", "needs a title:"),
        ('title: "T"\ndate: 2026-11-23\nlastUpdated: yesterday\n', "lastUpdated: is written"),
    ],
)
def test_prepare_refuses_a_post_without_a_title_or_date(
    repo: Path, front: str, message: str
) -> None:
    _write(repo / "site/blog/bad.md", f"---\n{front}---\n\nText.\n")
    with pytest.raises(ValueError, match=rf"site/blog/bad\.md: .*{re.escape(message)}"):
        prepare(repo, repo / "site")


def test_prepare_publishes_a_posts_work_folder_image(repo: Path) -> None:
    _write(repo / "work/2026-11/1_x/images/a.png", b"\x89PNG")
    _write(
        repo / "site/blog/pic.md",
        '---\ntitle: "P"\ndate: 2026-11-23\n---\n\n![a](../../work/2026-11/1_x/images/a.png)\n',
    )
    _write(repo / "research/formats/sod.md", "# Sod\n\n![a](../../work/2026-11/1_x/images/a.png)\n")
    prepare(repo, repo / "site")
    docs = repo / "site/src/content/docs"
    assert "(/stunt-reel/media/work/2026-11/1_x/images/a.png)" in (docs / "blog/pic.md").read_text()
    url = "https://github.com/neilsh/stunt-reel/blob/main/work/2026-11/1_x/images/a.png"
    assert f"({url})" in (docs / "research/formats/sod.md").read_text()
    assert (repo / "site/public/media/work/2026-11/1_x/images/a.png").is_file()


def _redirect(old: str, new: str) -> str:
    """A ``[[redirect]]`` from stem *old* to stem *new*: ``.md`` is added here, since a fake doc
    path written whole would read as a citation of a real one."""
    return f'[[redirect]]\nfrom = "{old}.md"\nto = "{new}.md"\n\n'


def _redirects(repo: Path) -> dict[str, str]:
    return dict(json.loads((repo / "site/src/generated/redirects.json").read_text()))


def test_prepare_writes_no_redirects_without_a_redirects_file(repo: Path) -> None:
    prepare(repo, repo / "site")
    assert _redirects(repo) == {}


def test_prepare_writes_each_redirect_from_its_old_url_to_the_based_new_one(repo: Path) -> None:
    _write(repo / "site/redirects.toml", _redirect("research/old/Sod", "research/formats/sod"))
    prepare(repo, repo / "site")
    assert _redirects(repo) == {"/research/old/sod/": "/stunt-reel/research/formats/sod/"}


def test_prepare_collapses_a_redirect_chain(repo: Path) -> None:
    _write(
        repo / "site/redirects.toml",
        _redirect("research/a", "research/b") + _redirect("research/b", "research/formats/sod"),
    )
    prepare(repo, repo / "site")
    assert _redirects(repo) == {
        "/research/a/": "/stunt-reel/research/formats/sod/",
        "/research/b/": "/stunt-reel/research/formats/sod/",
    }


@pytest.mark.parametrize(
    ("entries", "reason"),
    [
        (_redirect("research/a", "research/gone"), "gone.md is not a published"),
        (_redirect("research/formats/INDEX", "research/formats/sod"), "still has"),
        (_redirect("docs/a", "research/formats/sod"), "outside every published section"),
        (
            _redirect("research/a", "research/b") + _redirect("research/b", "research/a"),
            "loops",
        ),
    ],
    ids=["unpublished-target", "live-source", "unpublished-source", "loop"],
)
def test_cli_names_a_bad_redirect(
    repo: Path, capsys: pytest.CaptureFixture[str], entries: str, reason: str
) -> None:
    _write(repo / "site/redirects.toml", entries)
    assert site_prep.main(["--root", str(repo)]) == 1
    err = capsys.readouterr().err
    assert "redirect 1 (" in err
    assert reason in err


@pytest.mark.parametrize(
    ("text", "reason"),
    [
        ('[[redirect]]\nfrom = "a.md"\n', "'to' is missing"),
        (_redirect("/research/a", "b"), "relative .md"),
        ('[[redirect]]\nfrom = "research/a"\nto = "b.md"\n', "relative .md"),
        (_redirect("research/../a", "b"), "relative .md"),
        (_redirect("research/a", "research/b") * 2, "given twice"),
        ('redirect = "x"\n', "array of tables"),
    ],
)
def test_load_redirects_rejects_a_bad_entry(text: str, reason: str) -> None:
    with pytest.raises(ValueError, match=re.escape(reason)):
        load_redirects(text)


def test_the_tracked_redirects_file_loads() -> None:
    root = SCRIPTS.parent.parent
    load_redirects((root / "site/redirects.toml").read_text(encoding="utf-8"))
