"""The research site's page URLs, link rewriting and front matter."""

from __future__ import annotations

import json
lazy from pathlib import Path

import pytest

from stunt_reel.formats_docs.catalog import EVIDENTIARY_TIERS
from stunt_reel.site_pages import (
    REPO_URL,
    Site,
    evidence_tiers,
    link_target,
    normalize_display_math,
    page_text,
    page_url,
    rewrite_links,
)

_FILES = [
    "research/formats/INDEX.md",
    "research/formats/sod.md",
    "research/README.md",
    "research/parity/error-examples/a.png",
    "research/x.ksy",
    "docs/SPEC.md",
    "work/2026-11/1_a/images/b.png",
]
_DIRS = ["crates/core", "research/noindex"]


@pytest.fixture
def site(tmp_path: Path) -> Site:
    for name in _FILES:
        (tmp_path / name).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / name).write_bytes(b"")
    for name in _DIRS:
        (tmp_path / name).mkdir(parents=True)
    pages = {n: n for n in _FILES if n.startswith("research/") and n.endswith(".md")}
    pages["GLOSSARY.md"] = "glossary.md"
    return Site(root=tmp_path, pages=pages, published_dirs=("research",))


def test_page_url_lowercases_and_folds_index() -> None:
    assert page_url("research/formats/sod.md") == "/stunt-reel/research/formats/sod/"
    assert page_url("research/formats/INDEX.md") == "/stunt-reel/research/formats/"
    assert page_url("research/README.md") == "/stunt-reel/research/readme/"
    assert page_url("index.md") == "/stunt-reel/"


def test_page_url_rejects_unslugged_names() -> None:
    with pytest.raises(ValueError, match=r"a b.md"):
        page_url("research/a b.md")


_SRC = "research/formats/sod.md"
_CASES = [
    ("INDEX.md#magic", "/stunt-reel/research/formats/#magic"),
    ("../../GLOSSARY.md", "/stunt-reel/glossary/"),
    ("../formats/", "/stunt-reel/research/formats/"),
    ("../", "/stunt-reel/research/readme/"),
    ("../noindex/", f"{REPO_URL}/tree/main/research/noindex"),
    ("../x.ksy", f"{REPO_URL}/blob/main/research/x.ksy"),
    ("../../docs/SPEC.md#24-evidentiary", f"{REPO_URL}/blob/main/docs/SPEC.md#24-evidentiary"),
    ("../../crates/core/", f"{REPO_URL}/tree/main/crates/core"),
    (
        "../../work/2026-11/1_a/images/b.png",
        f"{REPO_URL}/blob/main/work/2026-11/1_a/images/b.png",
    ),
    (
        "../parity/error-examples/a.png",
        "/stunt-reel/media/research/parity/error-examples/a.png",
    ),
    ("../../.", REPO_URL),
    ("https://example.com/a.md", "https://example.com/a.md"),
    ("#local", "#local"),
]


@pytest.mark.parametrize(("target", "expected"), _CASES)
def test_link_target(site: Site, target: str, expected: str) -> None:
    images: set[str] = set()
    assert link_target(target, _SRC, site, images) == expected
    wanted = {"research/parity/error-examples/a.png"} if "/media/" in expected else set()
    assert images == wanted


def test_link_target_to_a_published_docs_page(site: Site) -> None:
    dest = "docs/spec.md"
    published = Site(
        root=site.root,
        pages={**site.pages, "docs/SPEC.md": dest},
        published_dirs=("research",),
    )
    target = link_target("../../docs/SPEC.md#24-x", _SRC, published, set())
    assert target == "/stunt-reel/docs/spec/#24-x"


def test_link_target_refuses_escape(site: Site) -> None:
    with pytest.raises(ValueError, match=r"research/formats/sod.md"):
        link_target("../../../../x.md", _SRC, site, set())


def test_rewrite_links_inline_reference_and_code(site: Site) -> None:
    text = (
        "See [`sod` v2](sod.md) and [spec].\n\n[spec]: ../../docs/SPEC.md#tiers\n\n"
        "`[no](sod.md)`\n```\n[no](sod.md)\n```\n"
    )
    out = rewrite_links(text, _SRC, site, set())
    assert "[`sod` v2](/stunt-reel/research/formats/sod/)" in out
    assert f"[spec]: {REPO_URL}/blob/main/docs/SPEC.md#tiers" in out
    assert out.count("[no](sod.md)") == 2


def _fields(page: str) -> tuple[dict[str, object], str]:
    head, _, body = page.removeprefix("---\n").partition("\n---\n")
    fields: dict[str, object] = {}
    section = ""
    for line in head.splitlines():
        if line.startswith("  "):
            key, _, value = line.strip().partition(": ")
            fields[f"{section}.{key}"] = json.loads(value)
            continue
        key, _, value = line.partition(":")
        section = key
        if value.strip():
            fields[key] = json.loads(value.strip())
    return fields, body


NOTE = (
    '---\nsummary: "`.SOD` model: a **VM**."\n---\n'
    "# Spec: `.SOD` [format](x.md) **bytecode**\n\nBody [l](sod.md).\n"
)


def test_page_text_title_from_h1_and_description_from_summary(site: Site) -> None:
    fields, body = _fields(page_text(NOTE, _SRC, site, set()))
    assert fields["title"] == "Spec: .SOD format bytecode"
    assert fields["description"] == ".SOD model: a VM."
    assert fields["editUrl"] == f"{REPO_URL}/blob/main/research/formats/sod.md"
    assert not body.lstrip().startswith("# ")
    assert "[l](/stunt-reel/research/formats/sod/)" in body


def test_page_text_sidebar_labels(site: Site) -> None:
    adr = "docs/adr/" + "0041-dated-records.md"
    for source, text, label in [
        ("research/formats/sod.md", "# Spec: `.SOD` [VM](x.md)\n", "Spec: .SOD VM"),
        ("research/formats/INDEX.md", '---\ntitle: "Formats"\n---\n', "Index"),
        ("research/README.md", "# T\n", "About this folder"),
        (adr, "# Dated records live in work folders\n", "0041 Dated records live in work folders"),
    ]:
        fields, _ = _fields(page_text(text, source, site, set()))
        assert fields["sidebar.label"] == label


def test_page_text_sidebar_label_replaces_the_title_as_label_only(site: Site) -> None:
    text = '---\ntitle: "A Very Long Specification Title"\nsidebar_label: "Short"\n---\n\nBody\n'
    fields, _ = _fields(page_text(text, "research/formats/sod.md", site, set()))
    assert fields["sidebar.label"] == "Short"
    assert fields["title"] == "A Very Long Specification Title"
    assert "sidebar_label" not in fields


def test_page_text_sidebar_label_beats_the_fixed_labels(site: Site) -> None:
    text = '---\nsidebar_label: "Folder"\n---\n\n# T\n'
    fields, _ = _fields(page_text(text, "research/README.md", site, set()))
    assert fields["sidebar.label"] == "Folder"


def test_page_text_sidebar_label_beats_the_adr_numbering(site: Site) -> None:
    text = '---\nsidebar_label: "Short ADR"\n---\n\n# A Much Longer ADR Title\n'
    adr = "docs/adr/" + "0041-dated-records.md"  # split so the cited-docs check skips a stem
    fields, _ = _fields(page_text(text, adr, site, set()))
    assert fields["sidebar.label"] == "Short ADR"


def test_page_text_sidebar_label_is_plain_text(site: Site) -> None:
    text = '---\nsidebar_label: "The `.SOD` **VM**"\n---\n\n# T\n'
    fields, _ = _fields(page_text(text, "research/formats/sod.md", site, set()))
    assert fields["sidebar.label"] == "The .SOD VM"


def test_page_text_without_sidebar_label_uses_the_title(site: Site) -> None:
    fields, _ = _fields(page_text("# Own title\n", "research/formats/sod.md", site, set()))
    assert fields["sidebar.label"] == "Own title"


@pytest.mark.parametrize("value", ["", "7"])
def test_page_text_rejects_a_bad_sidebar_label(site: Site, value: str) -> None:
    text = f'---\ntitle: "T"\nsidebar_label: {value}\n---\n'
    with pytest.raises(ValueError, match=r"sod\.md: sidebar_label"):
        page_text(text, "research/formats/sod.md", site, set())


def test_page_text_label_ignores_a_given_title(site: Site) -> None:
    fields, _ = _fields(page_text("# Stunt Reel\n", "GLOSSARY.md", site, set(), title="Glossary"))
    # A file section's sidebar label comes from published.toml, not from page_text.
    assert fields["sidebar.label"] == "Stunt Reel"


def test_page_text_passes_order_through(site: Site) -> None:
    text = '---\ntitle: "G"\norder: 2\n---\n'
    fields, _ = _fields(page_text(text, "site/guides/g.md", site, set()))
    assert fields["sidebar.order"] == 2


def test_page_text_without_order_writes_none(site: Site) -> None:
    fields, _ = _fields(page_text("# T\n", "site/guides/g.md", site, set()))
    assert "sidebar.order" not in fields


def test_page_text_rejects_a_non_int_order(site: Site) -> None:
    with pytest.raises(ValueError, match=r"site/guides/g\.md"):
        page_text('---\ntitle: "G"\norder: "first"\n---\n', "site/guides/g.md", site, set())


def test_page_text_without_frontmatter_drops_leading_comment(site: Site) -> None:
    text = "<!-- Generated by mise run fix; do not edit. -->\n\n# Research map\n\n- x\n"
    fields, body = _fields(page_text(text, "research/MAP.md", site, set()))
    assert fields["title"] == "Research map"
    assert "description" not in fields
    assert "<!--" not in body


def test_page_text_keeps_a_handwritten_title(site: Site) -> None:
    text = '---\ntitle: "How to read these notes"\n---\n\n# Evidence tags\n'
    fields, body = _fields(page_text(text, "site/reading.md", site, set()))
    assert fields["title"] == "How to read these notes"
    assert "# Evidence tags" in body
    assert fields["sidebar.label"] == "How to read these notes"
    assert fields["editUrl"] == f"{REPO_URL}/blob/main/site/reading.md"


def test_page_text_title_keeps_a_leading_code_span(site: Site) -> None:
    text = "# `PLAYONE.EXE`: SOD VM & `OP_TAP`\n\nBody\n"
    fields, _ = _fields(page_text(text, _SRC, site, set()))
    assert fields["title"] == "PLAYONE.EXE: SOD VM & OP_TAP"


def test_page_text_h1_inside_code_is_not_the_title(site: Site) -> None:
    text = "```\n# not a title\n```\n\n# Real\n"
    fields, body = _fields(page_text(text, _SRC, site, set()))
    assert fields["title"] == "Real"
    assert "# not a title" in body


def test_page_text_without_a_title_names_the_source(site: Site) -> None:
    with pytest.raises(ValueError, match=r"research/formats/sod.md"):
        page_text("no heading\n", _SRC, site, set())


def test_page_text_given_title_replaces_the_heading_title(site: Site) -> None:
    text = "# Stunt Reel\n\nBody\n"
    fields, body = _fields(page_text(text, "GLOSSARY.md", site, set(), title="Glossary"))
    assert fields["title"] == "Glossary"
    assert "# Stunt Reel" not in body


def test_page_text_description_loses_markdown(site: Site) -> None:
    text = "---\nsummary: Router to the `.ksy` **schemas** and [sod](sod.md)\n---\n# T\n"
    fields, _ = _fields(page_text(text, _SRC, site, set()))
    assert fields["description"] == "Router to the .ksy schemas and sod"


_SPEC = """\
## 2. Invariants

### 2.4 Evidentiary Tiers

* **Tiers:** the vocabulary lives in [`catalog.py`](../catalog.py). In order:
  * **`[Unknown]`**: Unmapped bytes; parsers must fail.
  * **`[Bounded Observation]`**: Seen in **one** film, see [the guide](g.md).
* **Anchors:**
  * Tokens (`[I1]`) are cited from code.

### 2.5 Next

  * **`[Established]`**: not a tier of 2.4.
"""


def test_evidence_tiers_reads_section_2_4_in_order() -> None:
    assert evidence_tiers(_SPEC) == [
        {"name": "Unknown", "meaning": "Unmapped bytes; parsers must fail."},
        {"name": "Bounded Observation", "meaning": "Seen in one film, see the guide."},
    ]


def test_evidence_tiers_is_empty_for_a_spec_without_them() -> None:
    assert evidence_tiers("### 2.4 Evidentiary Tiers\n\nNothing.\n") == []
    assert evidence_tiers("## 1. Goals\n") == []


@pytest.mark.docs
def test_evidence_tiers_of_the_real_spec_match_the_shared_vocabulary() -> None:
    spec = (Path(__file__).resolve().parent.parent / "docs" / "SPEC.md").read_text(encoding="utf-8")
    names = [t["name"] for t in evidence_tiers(spec)]
    assert sorted(f"[{n}]" for n in names) == sorted(EVIDENTIARY_TIERS)
    assert all(t["meaning"] for t in evidence_tiers(spec))


def test_evidence_tiers_joins_a_meaning_split_across_lines() -> None:
    spec = (
        "### 2.4 Evidentiary Tiers\n\n"
        "* **Tiers:**\n"
        "  * **`[Hypothesis]`**: Proposed from reasoning.\n"
        "    Never cite as fact.\n"
        "  * **`[Established]`**: Seen in the binary.\n"
    )
    assert [t["meaning"] for t in evidence_tiers(spec)] == [
        "Proposed from reasoning. Never cite as fact.",
        "Seen in the binary.",
    ]


@pytest.mark.docs
def test_evidence_tiers_of_the_real_spec_keep_every_sentence() -> None:
    spec = (Path(__file__).resolve().parent.parent / "docs" / "SPEC.md").read_text(encoding="utf-8")
    meanings = {t["name"]: t["meaning"] for t in evidence_tiers(spec)}
    assert meanings["Hypothesis"].endswith("never cite as fact.")


_MATH_CASES = [
    ("$$x = 1$$\n", "$$\nx = 1\n$$\n"),
    ("$$M = \\begin{b}\na\n\\end{b}$$\n", "$$\nM = \\begin{b}\na\n\\end{b}\n$$\n"),
    ("$$\nx\n$$\n", "$$\nx\n$$\n"),
    ("  $$x$$\r\n", "  $$\r\n  x\r\n  $$\r\n"),
    ("a | $$x$$ | b\n| $$ |\ntext $$x$$\n", "a | $$x$$ | b\n| $$ |\ntext $$x$$\n"),
    ("`$$x$$` and `SPOOL.$$$`\n", "`$$x$$` and `SPOOL.$$$`\n"),
    ("```\n$$x$$\n$$y\nz$$\n```\n", "```\n$$x$$\n$$y\nz$$\n```\n"),
]


@pytest.mark.parametrize(("text", "expected"), _MATH_CASES)
def test_normalize_display_math(text: str, expected: str) -> None:
    assert normalize_display_math(text) == expected
