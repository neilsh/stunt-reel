"""The research site's pages: their URLs, rewritten links and Starlight front matter."""

from __future__ import annotations

import json
import posixpath
import re
import shutil
import tomllib
from dataclasses import dataclass, replace
from pathlib import Path
from urllib.parse import unquote
lazy from collections.abc import Collection, Mapping, Sequence

from stunt_reel import site_status
from stunt_reel.frontmatter import read_frontmatter
from stunt_reel.markdown_links import (
    HEADING_REGEX,
    LINK_DEFINITION_REGEX,
    MARKDOWN_LINK_REGEX,
    URL_SCHEME_REGEX,
    prose,
)
from stunt_reel.parity_history import EXPECTED, PAGE, history_page, is_shallow, read_history

__all__ = [
    "BASE",
    "IMAGE_SUFFIXES",
    "REPO_URL",
    "Section",
    "Site",
    "content_path",
    "evidence_tiers",
    "link_target",
    "load_redirects",
    "load_sections",
    "normalize_display_math",
    "page_text",
    "page_url",
    "post_text",
    "prepare",
    "redirect_urls",
    "rewrite_links",
]

#: The path the site is served under.
BASE = "/stunt-reel"
REPO_URL = "https://github.com/neilsh/stunt-reel"
#: The image kinds the site publishes when a note links one inside a published directory.
IMAGE_SUFFIXES = frozenset({".png", ".jpg", ".gif", ".svg"})

_SEGMENT = re.compile(r"[A-Za-z0-9-]+")
_MARKUP_LINK = re.compile(r"\[([^\]\n]*)\]\([^)\n]*\)")
_SIDEBAR_LABELS = {"INDEX": "Index", "README": "About this folder"}
_ADR_STEM = re.compile(r"(\d{4})-")
_MATH_FENCE = "$$"
_TIERS_SECTION = re.compile(r"^### 2\.4 .*?(?=^#{1,3} |\Z)", re.DOTALL | re.MULTILINE)
#: A tier's bullet: group 1 its indent, 2 its name, 3 its meaning with the continuation lines, those
#: indented deeper than the bullet that start no bullet of their own.
_TIER_BULLET = re.compile(
    r"^( *)[*-] +\*\*`\[([^\]\n]+)\]`\*\*: *(.+(?:\n\1 +(?![*-] ).+)*)", re.MULTILINE
)


@dataclass(frozen=True)
class Site:
    """What the site publishes: *pages* maps each published ``.md``, by repo-relative POSIX
    path, to its path under the content root; *published_dirs* are the directory sources."""

    root: Path
    pages: Mapping[str, str]
    published_dirs: tuple[str, ...]


def page_url(content_path: str) -> str:
    """The URL of the page at *content_path* under the content root, lower-cased with ``.md``
    gone and a final ``index`` folded into its folder. Raises ValueError for a segment outside
    ``[A-Za-z0-9-]``."""
    segments = []
    for segment in content_path.removesuffix(".md").split("/"):
        if not _SEGMENT.fullmatch(segment):
            raise ValueError(f"{content_path}: {segment!r} is not a URL-safe name")
        segments.append(segment.lower())
    if segments[-1] == "index":
        segments.pop()
    return f"{BASE}/{'/'.join(segments)}/" if segments else f"{BASE}/"


def evidence_tiers(spec: str) -> list[dict[str, str]]:
    """The evidentiary tiers *spec* (the text of ``docs/SPEC.md``) defines in section 2.4, in its
    order, as ``{"name": "Established", "meaning": "..."}`` with the meaning's Markdown removed;
    empty when the section is missing or defines none (``tests/test_site_pages.py`` pins the real
    SPEC to ``EVIDENTIARY_TIERS``).
    """
    section = _TIERS_SECTION.search(spec)
    if not section:
        return []
    return [
        {"name": m[2], "meaning": _plain(" ".join(m[3].split()))}
        for m in _TIER_BULLET.finditer(section[0])
    ]


def link_target(target: str, source: str, site: Site, images: set[str]) -> str:
    """*target*, a link in the repo file *source*, as the site links it: a page URL, a
    ``/media/`` URL (the image's repo path is added to *images*) or a GitHub URL.

    Raises ValueError for a target resolving outside the repository, or for a page whose
    content path `page_url` rejects.
    """
    if not target or target.startswith(("#", "/")) or URL_SCHEME_REGEX.match(target):
        return target
    raw, hash_, fragment = target.partition("#")
    suffix = hash_ + fragment
    path = posixpath.normpath(posixpath.join(posixpath.dirname(source), unquote(raw)))
    if path == ".." or path.startswith("../"):
        raise ValueError(f"{source}: link {target!r} leaves the repository")
    if path == ".":
        return f"{REPO_URL}{suffix}"
    if path in site.pages:
        return page_url(site.pages[path]) + suffix
    if (site.root / path).is_dir():
        for name in ("INDEX.md", "README.md"):
            if f"{path}/{name}" in site.pages:
                return page_url(site.pages[f"{path}/{name}"]) + suffix
        return f"{REPO_URL}/tree/main/{path}{suffix}"
    if posixpath.splitext(path)[1].lower() in IMAGE_SUFFIXES and any(
        path.startswith(f"{d}/") for d in site.published_dirs
    ):
        images.add(path)
        return f"{BASE}/media/{path}{suffix}"
    return f"{REPO_URL}/blob/main/{path}{suffix}"


def rewrite_links(text: str, source: str, site: Site, images: set[str]) -> str:
    """*text*, the Markdown of repo file *source*, with each link outside code passed through
    `link_target`."""
    visible = prose(text)
    spans = [
        m.span(1)
        for regex in (MARKDOWN_LINK_REGEX, LINK_DEFINITION_REGEX)
        for m in regex.finditer(visible)
    ]
    for start, end in sorted(spans, reverse=True):
        new = link_target(text[start:end], source, site, images)
        text = text[:start] + new + text[end:]
    return text


def normalize_display_math(text: str) -> str:
    """*text* with each display-math block's ``$$`` fences on lines of their own.

    micromark reads a fence line's remainder as meta, so ``$$x$$``, ``$$x`` and ``x$$`` lose
    their maths where GitHub renders it. Only a fence outside code, with no other ``$$`` on its
    line, moves; a lone ``$$`` line and a line holding ``$$`` mid-line stay as they are.
    """
    out: list[str] = []
    open_block = False
    for line, visible in zip(
        text.splitlines(keepends=True), prose(text).splitlines(keepends=True), strict=True
    ):
        body = line.rstrip("\r\n")
        ending = line[len(body) :] or "\n"
        stripped = visible.strip()
        indent = line[: len(line) - len(line.lstrip(" \t"))]
        count = stripped.count(_MATH_FENCE)
        pieces: list[str] | None = None
        if stripped == _MATH_FENCE:
            open_block = not open_block
        elif stripped.startswith(_MATH_FENCE) and not open_block:
            content = body.strip()[2:]
            if count == 2 and content.endswith(_MATH_FENCE) and len(content) > 2:
                pieces = [_MATH_FENCE, content[:-2], _MATH_FENCE]
            elif count == 1:
                pieces = [_MATH_FENCE, content]
                open_block = True
        elif stripped.endswith(_MATH_FENCE) and open_block and count == 1:
            pieces = [body.strip()[:-2], _MATH_FENCE]
            open_block = False
        if pieces is None:
            out.append(line)
        else:
            out.append("".join(indent + piece + ending for piece in pieces if piece.strip()))
    return "".join(out)


def page_text(
    text: str, source: str, site: Site, images: set[str], *, title: str | None = None
) -> str:
    """The content page for repo file *source* whose Markdown is *text*, with Starlight front
    matter and links rewritten; a given *title* replaces the page's own as its title only.

    The sidebar label is the page's ``sidebar_label:`` when it has one, else a fixed one for
    ``INDEX``/``README``, else the page's own title, numbered for an ADR; an int ``order:`` becomes
    ``sidebar.order``. Raises ValueError, naming *source*, for a page with neither a ``title:`` nor
    a ``# `` heading, a non-int ``order:``, an empty or non-string ``sidebar_label:``, or a bad
    link or front matter.
    """
    try:
        fields, body = read_frontmatter(text)
    except ValueError as err:
        raise ValueError(f"{source}: {err}") from err
    lines = _without_leading_comments(body.splitlines(keepends=True))
    found = fields.get("title")
    if found is None:
        visible = prose("".join(lines)).splitlines()
        for index, line in enumerate(visible):
            heading = HEADING_REGEX.match(line)
            # The blanked line only says this is a heading; its code span is blank there.
            original = HEADING_REGEX.match(lines[index])
            if heading and original and heading[1] == "#":
                found = _plain(original[2])
                del lines[index]
                break
        else:
            raise ValueError(f"{source}: no title: in the front matter and no '# ' heading")
    out = {"title": title if title is not None else str(found)}
    plain_title = _plain(str(found))
    order = fields.get("order")
    if order is not None and (not isinstance(order, int) or isinstance(order, bool)):
        raise ValueError(f"{source}: order: must be an integer, not {order!r}")
    sidebar_label = fields.get("sidebar_label")
    if sidebar_label is not None and (not isinstance(sidebar_label, str) or not sidebar_label):
        raise ValueError(f"{source}: sidebar_label: must be a non-empty string")
    description = fields.get("description", fields.get("summary"))
    if description is not None:
        out["description"] = _plain(str(description))
    out["editUrl"] = f"{REPO_URL}/blob/main/{source}"
    stem = posixpath.splitext(posixpath.basename(source))[0]
    head = [f"{key}: {json.dumps(value, ensure_ascii=False)}" for key, value in out.items()]
    adr = _ADR_STEM.match(stem)
    label = (
        (_plain(sidebar_label) if sidebar_label else None)
        or _SIDEBAR_LABELS.get(stem)
        or (f"{adr[1]} {plain_title}" if adr else plain_title)
    )
    sidebar = f"sidebar:\n  label: {json.dumps(label, ensure_ascii=False)}"
    if order is not None:
        sidebar += f"\n  order: {order}"
    head.append(sidebar)
    content = rewrite_links(normalize_display_math("".join(lines)), source, site, images)
    return "---\n" + "\n".join(head) + "\n---\n\n" + content.lstrip("\r\n")


def _without_leading_comments(lines: list[str]) -> list[str]:
    """*lines* without the single-line ``<!-- -->`` comments that open them."""
    kept = list(lines)
    index = 0
    while index < len(kept):
        stripped = kept[index].strip()
        if not stripped:
            index += 1
        elif stripped.startswith("<!--") and stripped.endswith("-->"):
            del kept[index]
        else:
            break
    return kept


def _plain(heading: str) -> str:
    """A heading's or description's text without code backticks, bold marks or link targets."""
    return _MARKUP_LINK.sub(r"\1", heading).replace("`", "").replace("**", "")


@dataclass(frozen=True)
class Section:
    """One entry of ``site/published.toml``: repo path *source* published at *dest* under the
    content root, headed *label* in the sidebar, nested under sidebar group *group* when set.
    *title* overrides a file page's own heading as its page title."""

    source: str
    dest: str
    label: str
    group: str | None = None
    title: str | None = None


def load_sections(text: str) -> list[Section]:
    """The ``[[section]]`` entries of ``published.toml`` *text*. Raises ValueError, naming the
    file or section, for invalid TOML, a ``section`` that is not an array of tables, a missing
    or non-string key, a present ``group`` or ``title`` that is not a non-empty string, an
    absolute path, a backslash or a ``..`` in a path."""
    try:
        entries = tomllib.loads(text).get("section", [])
    except tomllib.TOMLDecodeError as err:
        raise ValueError(f"site/published.toml: {err}") from err
    if not isinstance(entries, list):
        raise ValueError(  # noqa: TRY004 - published.toml errors are ValueError by contract
            "site/published.toml: section must be an array of tables ([[section]])"
        )
    sections = []
    for number, entry in enumerate(entries, start=1):
        if not isinstance(entry, dict):
            raise ValueError(  # noqa: TRY004 - published.toml errors are ValueError by contract
                f"section {number}: expected a table, not {entry!r}"
            )
        for key in ("source", "dest", "label"):
            if not isinstance(entry.get(key), str) or not entry[key]:
                raise ValueError(f"section {number}: {key!r} is missing or not a string")
        for key in ("group", "title"):
            if key in entry and (not isinstance(entry[key], str) or not entry[key]):
                raise ValueError(f"section {number}: {key!r} is not a non-empty string")
        for key in ("source", "dest"):
            path = entry[key]
            parts = path.split("/")
            if "\\" in path or path.startswith("/") or ":" in parts[0] or ".." in parts:
                raise ValueError(
                    f"section {number}: {key} {path!r} must be a relative path with '/' only"
                )
        sections.append(
            Section(
                entry["source"],
                entry["dest"],
                entry["label"],
                entry.get("group"),
                entry.get("title"),
            )
        )
    return sections


def load_redirects(text: str) -> list[tuple[str, str]]:
    """The ``[[redirect]]`` entries of ``redirects.toml`` *text* as (from, to) repo paths, in
    order. Raises ValueError, naming the file or entry, for invalid TOML, a ``redirect`` that is
    not an array of tables, a missing or non-string key, a path that is not a relative ``.md``
    path with ``/`` only, or a ``from`` given twice."""
    try:
        entries = tomllib.loads(text).get("redirect", [])
    except tomllib.TOMLDecodeError as err:
        raise ValueError(f"site/redirects.toml: {err}") from err
    if not isinstance(entries, list):
        raise ValueError(  # noqa: TRY004 - redirects.toml errors are ValueError by contract
            "site/redirects.toml: redirect must be an array of tables ([[redirect]])"
        )
    pairs: list[tuple[str, str]] = []
    seen: set[str] = set()
    for number, entry in enumerate(entries, start=1):
        if not isinstance(entry, dict):
            raise ValueError(  # noqa: TRY004 - redirects.toml errors are ValueError by contract
                f"redirect {number}: expected a table, not {entry!r}"
            )
        for key in ("from", "to"):
            path = entry.get(key)
            if not isinstance(path, str) or not path:
                raise ValueError(f"redirect {number}: {key!r} is missing or not a string")
            parts = path.split("/")
            if (
                "\\" in path
                or path.startswith("/")
                or ":" in parts[0]
                or ".." in parts
                or not path.endswith(".md")
            ):
                raise ValueError(
                    f"redirect {number}: {key} {path!r} must be a relative .md path with '/' only"
                )
        if entry["from"] in seen:
            raise ValueError(f"redirect {number}: from {entry['from']!r} is given twice")
        seen.add(entry["from"])
        pairs.append((entry["from"], entry["to"]))
    return pairs


def content_path(path: str, sections: Sequence[Section], dirs: Collection[str]) -> str | None:
    """Where the ``.md`` at repo path *path* is published under the content root by *sections*,
    whose directory sources are *dirs*; None when no section covers it. A later section wins,
    as in `prepare`. The file need not exist."""
    found = None
    for section in sections:
        if section.source in dirs:
            if path.startswith(f"{section.source}/") and path.endswith(".md"):
                found = f"{section.dest}/{path.removeprefix(section.source + '/')}"
        elif path == section.source:
            found = section.dest
    return found


def redirect_urls(
    redirects: Sequence[tuple[str, str]],
    sections: Sequence[Section],
    dirs: Collection[str],
    pages: Mapping[str, str],
) -> dict[str, str]:
    """Astro's ``redirects`` for (from, to) repo-path *redirects*: each old page URL without
    `BASE` to its live page's URL with it, a chain (a to b, b to c) collapsed to its end.

    *pages* maps each published ``.md`` to its content path, *sections* and *dirs* as for
    `content_path`. Raises ValueError, naming the entry, for a chain that loops, a ``to`` that
    is not a published page, a ``from`` outside every published section, or a ``from`` whose
    URL a published page still has.
    """
    targets = dict(redirects)
    live = {page_url(dest) for dest in pages.values()}
    urls: dict[str, str] = {}
    for number, (old, new) in enumerate(redirects, start=1):
        name = f"site/redirects.toml: redirect {number} ({old} -> {new})"
        end, seen = new, {old}
        while end in targets:
            if end in seen:
                raise ValueError(f"{name}: the chain from it loops back to {end}")
            seen.add(end)
            end = targets[end]
        if end not in pages:
            raise ValueError(f"{name}: {end} is not a published page")
        dest = content_path(old, sections, dirs)
        if dest is None:
            raise ValueError(f"{name}: {old} is outside every published section")
        try:
            url = page_url(dest)
        except ValueError as err:
            raise ValueError(f"{name}: {err}") from err
        if url in live:
            raise ValueError(f"{name}: a published page still has {old}'s URL {url}")
        urls[url.removeprefix(BASE)] = page_url(pages[end])
    return urls


_HAND_WRITTEN = ("index.md", "reading.md")
#: The site folder whose Markdown files are the blog's posts, written under the content root's
#: ``blog/``, where starlight-blog lists them.
_BLOG = "blog"
#: The folder of dated work records, whose images a blog post may show.
_WORK = "work"
_POST_DATE = re.compile(r"\d{4}-\d{2}-\d{2}")


def post_text(text: str, source: str, site: Site, images: set[str]) -> str:
    """The content page for the blog post *source* whose Markdown is *text*: its front matter
    kept line for line, for starlight-blog's YAML fields (``date``, ``tags``, ``authors``), with
    an ``editUrl`` added, and its links rewritten as `rewrite_links` does, except that an image
    in a work folder is published too, since NOTICE.md files comparison images there.

    Raises ValueError, naming *source*, for a post without front matter, a ``title:`` or a
    ``date:`` written YYYY-MM-DD, with a ``lastUpdated:`` written otherwise, or with bad front
    matter or a bad link.
    """
    try:
        fields, body = read_frontmatter(text)
    except ValueError as err:
        raise ValueError(f"{source}: {err}") from err
    if not fields.get("title"):
        raise ValueError(f"{source}: a blog post needs a title: in its front matter")
    if not _POST_DATE.fullmatch(str(fields.get("date", ""))):
        raise ValueError(f"{source}: a blog post needs a date: written YYYY-MM-DD")
    if "lastUpdated" in fields and not _POST_DATE.fullmatch(str(fields["lastUpdated"])):
        raise ValueError(f"{source}: lastUpdated: is written YYYY-MM-DD")
    head = text[: len(text) - len(body)].splitlines()[1:-1]
    if "editUrl" not in fields:
        head.append(f"editUrl: {json.dumps(f'{REPO_URL}/blob/main/{source}')}")
    with_work = replace(site, published_dirs=(*site.published_dirs, _WORK))
    content = rewrite_links(body, source, with_work, images)
    return "---\n" + "\n".join(head) + "\n---\n\n" + content.lstrip("\r\n")


def _target_name(dest: str) -> Path:
    """*dest* with a lower-cased file name: starlight-links-validator drops only a lower-case
    ``index``, so a page written as INDEX.md would be unreachable at its folder's URL."""
    path = Path(dest)
    return path.parent / path.name.lower()


def prepare(root: Path, site_dir: Path, pace: list[str] | None = None) -> tuple[int, int]:
    """Write the site's content under *site_dir* from the repo at *root*: ``src/content/docs``
    (the published pages, the hand-written ones and the blog posts in ``blog/``, its README aside),
    ``public/media`` and ``src/generated/`` (``sidebar.json``; ``redirects.json``, from
    ``redirects.toml`` by `redirect_urls`, empty without one; and ``tiers.json`` when the repo
    has ``docs/SPEC.md``: the tiers the pages' evidence tags badge), replacing what was there.
    The repo's ``research/parity/expected/lavapipe.toml`` also writes ``parity-history.md``.
    ``status.md`` is always written, with *pace* (a section's lines) when given.

    Returns the pages written and the images copied. Raises ValueError, naming the file, for a
    page, section or redirect that cannot be published, an unreadable file, or two sources
    written to one path (compared lower-cased).
    """
    try:
        sections = load_sections((site_dir / "published.toml").read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError) as err:
        raise ValueError(f"site/published.toml: {err}") from err
    site_rel = site_dir.resolve().relative_to(root.resolve()).as_posix()
    pages: dict[str, str] = {}
    dirs: list[str] = []
    for section in sections:
        path = root / section.source
        if path.is_dir():
            if section.title is not None:
                raise ValueError(f"{section.source}: title is for a file section, not a folder")
            dirs.append(section.source)
            for note in sorted(path.rglob("*.md"), key=lambda n: n.as_posix()):
                rel = note.relative_to(root).as_posix()
                pages[rel] = f"{section.dest}/{note.relative_to(path).as_posix()}"
        elif path.is_file():
            pages[section.source] = section.dest
        else:
            raise ValueError(f"{section.source}: published.toml names no such file or directory")
    for name in _HAND_WRITTEN:
        pages[f"{site_rel}/{name}"] = name
    posts = {
        f"{site_rel}/{_BLOG}/{post.name}"
        for post in (site_dir / _BLOG).glob("*.md")
        if post.name != "README.md"
    }
    for post in sorted(posts):
        pages[post] = f"{_BLOG}/{posixpath.basename(post)}"
    site = Site(root=root, pages=pages, published_dirs=tuple(dirs))
    redirects_file = site_dir / "redirects.toml"
    try:
        redirect_text = redirects_file.read_text(encoding="utf-8")
    except FileNotFoundError:
        redirect_text = ""
    except (OSError, UnicodeDecodeError) as err:
        raise ValueError(f"site/redirects.toml: {err}") from err
    redirects = redirect_urls(load_redirects(redirect_text), sections, set(dirs), pages)
    written: dict[str, str] = {}
    for source, dest in pages.items():
        key = _target_name(dest).as_posix().lower()
        if key in written:
            raise ValueError(f"{written[key]} and {source} both write {dest}")
        written[key] = source

    docs = site_dir / "src/content/docs"
    media = site_dir / "public/media"
    generated = site_dir / "src/generated"
    for stale in (docs, media, generated):
        shutil.rmtree(stale, ignore_errors=True)
    images: set[str] = set()
    titles = {section.source: section.title for section in sections if section.title}
    for source, dest in pages.items():
        try:
            text = (root / source).read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError) as err:
            raise ValueError(f"{source}: {err}") from err
        target = docs / _target_name(dest)
        target.parent.mkdir(parents=True, exist_ok=True)
        if source in posts:
            page = post_text(text, source, site, images)
        else:
            page = page_text(text, source, site, images, title=titles.get(source))
        target.write_bytes(page.encode("utf-8"))
    parity_page: str | None = None
    if (root / EXPECTED).is_file():
        if PAGE in written:
            raise ValueError(f"{written[PAGE]} and {EXPECTED} both write {PAGE}")
        parity_page = history_page(read_history(root), is_shallow(root))
        target = docs / PAGE
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(parity_page.encode("utf-8"))
    if site_status.PAGE in written:
        raise ValueError(f"{written[site_status.PAGE]} and the status page both write status.md")
    examples, sheets = site_status.known_differences(root, f"{BASE}/media/")
    images |= sheets
    stills, still_sheets = site_status.read_stills(root, f"{BASE}/media/")
    images |= still_sheets
    open_dir = root / "data/open"
    status = site_status.status_page(
        site_status.coverage_history(root),
        site_status.group_counts(open_dir) if (open_dir / "shapes.csv").is_file() else {},
        site_status.read_parity(root, EXPECTED),
        examples,
        shallow=is_shallow(root),
        stills=stills,
        history_url=page_url(PAGE) if parity_page is not None else None,
        pace=pace,
    )
    (docs / site_status.PAGE).write_bytes(status.encode("utf-8"))
    for image in sorted(images):
        target = media / image
        target.parent.mkdir(parents=True, exist_ok=True)
        try:
            shutil.copyfile(root / image, target)
        except OSError as err:
            raise ValueError(f"{image}: {err}") from err
    sidebar: list[dict[str, object]] = [{"slug": "reading"}]
    groups: dict[str, list[object]] = {}
    for section in sections:
        entry: dict[str, object]
        if (root / section.source).is_dir():
            # Starlight 0.39+ takes autogenerate inside a group's items, not beside its label.
            entry = {
                "label": section.label,
                "items": [{"autogenerate": {"directory": section.dest}}],
            }
        else:
            entry = {"label": section.label, "slug": section.dest.removesuffix(".md")}
        if section.group is None:
            sidebar.append(entry)
        elif section.group in groups:
            groups[section.group].append(entry)
        else:
            groups[section.group] = [entry]
            sidebar.append({"label": section.group, "items": groups[section.group]})
    if parity_page is not None:
        sidebar.insert(1, {"label": "Parity over time", "slug": PAGE.removesuffix(".md")})
    sidebar.insert(1, {"label": "Project status", "slug": site_status.PAGE.removesuffix(".md")})
    generated.mkdir(parents=True)
    spec = root / "docs/SPEC.md"
    tiers: list[dict[str, str]] = []
    if spec.is_file():
        try:
            tiers = evidence_tiers(spec.read_text(encoding="utf-8"))
        except (OSError, UnicodeDecodeError) as err:
            raise ValueError(f"docs/SPEC.md: {err}") from err
    (generated / "tiers.json").write_bytes((json.dumps(tiers, indent=2) + "\n").encode())
    (generated / "sidebar.json").write_bytes((json.dumps(sidebar, indent=2) + "\n").encode())
    (generated / "redirects.json").write_bytes((json.dumps(redirects, indent=2) + "\n").encode())
    return len(pages), len(images)
