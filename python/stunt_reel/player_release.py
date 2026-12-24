"""The downloadable release zip of the film player (#2428).

:func:`build` packs the deployed player pages and the files they need into
``stunt-reel-player-<sha256[:16]>.zip`` beside them, rewritten so the copy runs
from any static host at any path and fetches the demo kit, the film catalogue
and the films from the remote base instead of carrying them.
"""

from __future__ import annotations

import csv
import gzip
import hashlib
import html
import io
import json
import re
import tomllib
import zipfile
import zlib
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterable, Mapping
    from pathlib import Path

__all__ = [
    "DEFAULT_BASE",
    "DEFAULT_REMOTE",
    "DEFAULT_SITE_URL",
    "build",
    "check_alias",
    "check_content",
    "check_pack_zips",
    "check_zip_members",
    "collect",
    "forbidden_hashes",
    "readme_text",
    "rewrite_credits",
    "rewrite_player",
]

#: Where a release copy fetches the kit, the catalogue and the films from.
DEFAULT_REMOTE = "https://neilsh.github.io/stunt-reel/"

#: The site's base path, as the builder's plain default.
DEFAULT_BASE = "/stunt-reel/"

#: Our own site's URL, where a copy's links to pages it does not hold point.
DEFAULT_SITE_URL = "https://neilsh.github.io/stunt-reel/"

#: The licences and notice every copy carries, from the repository root.
_ROOT_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE.md")

#: Older release zips in the player folder are replaced by each build.
_ZIP_GLOB = "stunt-reel-player-*.zip"

#: An attribute assignment in the built HTML, with its quote and value.
_ATTR_RE = re.compile(
    r"(?P<prefix>[A-Za-z_:][-A-Za-z0-9_:.]*\s*=\s*)(?P<quote>[\"'])(?P<value>.*?)(?P=quote)",
    re.DOTALL,
)

#: A static import or re-export specifier, in minified or plain form.
_STATIC_IMPORT_RE = re.compile(
    r"""\b(?:import(?!\s*\()\s*(?:[^"'`]*?\bfrom\s*)?|export\s*[^"'`]*?\bfrom\s*)["'](?P<spec>\./[^"']+)["']"""
)

#: A ``new URL(<literal>, import.meta.url|self.location.href)`` file literal.
_NEW_URL_RE = re.compile(
    r"""new\s+URL\(\s*(?P<quote>[`"'])(?P<lit>[^`"']+)(?P=quote)\s*,\s*(?:import\.meta\.url|self\.location\.href)"""
)

#: The hidden release-link span, before or after the builder fills it in.
_RELEASE_SPAN_RE = re.compile(
    r"<span\b(?P<attrs>[^>]*\bdata-player-release\b[^>]*)>\s*·\s*<a(?P<aattrs>[^>]*)>(?P<text>.*?)</a>\s*</span>",
    re.DOTALL,
)

#: A ``hidden`` attribute (bare or valued) inside a tag's attribute text.
_HIDDEN_RE = re.compile(r"""\s+hidden(?:\s*=\s*(?:"[^"]*"|'[^']*'))?""")

#: An ``href`` attribute inside an anchor's attribute text.
_HREF_RE = re.compile(r"""\s+href\s*=\s*(?:"[^"]*"|'[^']*')""")


def _with_slash(url: str) -> str:
    """*url* with exactly one trailing slash ensured."""
    return url if url.endswith("/") else f"{url}/"


def _attr_values(text: str, name: str) -> list[str]:
    """The HTML-unescaped values of attribute *name* in *text*, in order."""
    return [
        html.unescape(match.group("value"))
        for match in _ATTR_RE.finditer(text)
        if match.group("prefix").strip().rstrip("=").strip() == name
    ]


def _attr_name(match: re.Match[str]) -> str:
    """The attribute name of an :data:`_ATTR_RE` match."""
    return match.group("prefix").split("=", 1)[0].strip()


def _check_no_base(text: str, base: str, where: str) -> None:
    """Raise if any attribute value in *text* still starts with *base*, or *base* still
    opens a quoted string anywhere (which the attribute tokenizer might have missed)."""
    for opener in ('"', "'", "&quot;"):
        if f"{opener}{base}" in text:
            raise ValueError(f"{where}: still holds {opener}{base}")
    for match in _ATTR_RE.finditer(text):
        if html.unescape(match.group("value")).startswith(base):
            raise ValueError(
                f"{where}: attribute {_attr_name(match)} still starts with {base}: {match.group('value')!r}"
            )


def _open_rel(url: str, base: str) -> str | None:
    """The ``open/<name>`` path of a base-rooted open-zip *url*, else ``None``."""
    if url.startswith(base):
        rel = url[len(base) :]
        return rel if rel.startswith("open/") else None
    return url if url.startswith("open/") else None


def _rewrite_open_json(value: str, base: str) -> str:
    """*value*'s JSON entries with their ``url`` rewritten to ``open/<name>`` and re-escaped."""
    entries = json.loads(html.unescape(value))
    for entry in entries:
        url = entry.get("url", "") if isinstance(entry, dict) else ""
        rel = _open_rel(url, base) if url else None
        if rel is not None:
            entry["url"] = rel
    return html.escape(json.dumps(entries, separators=(",", ":")), quote=True)


def _check_open_json(value: str, base: str, where: str) -> None:
    """Raise if any ``url`` in the JSON attribute *value* still starts with *base*."""
    try:
        entries = json.loads(html.unescape(value))
    except json.JSONDecodeError, TypeError:
        return
    if isinstance(entries, list):
        for entry in entries:
            if isinstance(entry, dict) and str(entry.get("url", "")).startswith(base):
                raise ValueError(f"{where}: open zip url still starts with {base}: {entry['url']}")


def collect(dist: Path, base: str) -> dict[str, Path]:
    """The zip members *dist* needs, as zip name to source file.

    The two player pages, every ``_astro/`` file they name and its static-import
    closure and ``new URL`` literals, and the three open zips the player page
    names; a named ``_astro/``, open or statically imported file that is missing
    raises ``ValueError``, as does a collected CSS file holding a ``url(``.
    """
    dist = dist.resolve()
    player_page = dist / "player" / "index.html"
    credits_page = dist / "player" / "credits" / "index.html"
    for page in (player_page, credits_page):
        if not page.is_file():
            raise ValueError(f"player page is missing: {page}")
    members: dict[str, Path] = {"index.html": player_page, "credits/index.html": credits_page}
    zip_names: dict[Path, str] = {player_page: "index.html", credits_page: "credits/index.html"}
    queue: list[Path] = []
    queued: set[Path] = set()

    def add(source: Path) -> None:
        """Add *source* under its dist-relative name, queueing JS for its closure."""
        resolved = source.resolve()
        if resolved not in zip_names:
            zip_names[resolved] = resolved.relative_to(dist).as_posix()
            members[zip_names[resolved]] = resolved
        if resolved.suffix == ".js" and resolved not in queued:
            queued.add(resolved)
            queue.append(resolved)

    texts: dict[str, str] = {}
    for name, page in list(members.items()):
        texts[name] = page.read_text(encoding="utf-8")
        for match in _ATTR_RE.finditer(texts[name]):
            if _attr_name(match) not in ("src", "href"):
                continue
            value = html.unescape(match.group("value"))
            if value.startswith(f"{base}_astro/"):
                source = dist / value[len(base) :]
                if not source.is_file():
                    raise ValueError(f"page names a missing file: {value}")
                add(source)
    while queue:
        source = queue.pop(0)
        text = source.read_text(encoding="utf-8")
        for match in _STATIC_IMPORT_RE.finditer(text):
            target = source.parent / match.group("spec")
            if not target.is_file():
                raise ValueError(f"{source} imports a missing file: {match.group('spec')}")
            add(target)
        for match in _NEW_URL_RE.finditer(text):
            lit = match.group("lit")
            if lit.startswith(("http://", "https://", "data:")):
                continue
            if lit.startswith(f"{base}_astro/"):
                raise ValueError(
                    f"{source.name} bakes in the rooted URL {lit}: the relative-URL build is off"
                )
            target = source.parent / lit
            if not target.is_file():
                raise ValueError(f"{source.name} names a missing file: {lit}")
            add(target)
    for name, source in members.items():
        if name.endswith(".js") and f"{base}_astro/" in source.read_text(encoding="utf-8"):
            raise ValueError(
                f"{name} holds a rooted {base}_astro/ URL: the relative-URL build is off"
            )
        if name.endswith(".css") and "url(" in source.read_text(encoding="utf-8"):
            raise ValueError(f"collected CSS holds a url( nothing rewrites: {name}")
    open_urls = _attr_values(texts["index.html"], "data-open-url")
    for attr in ("data-open-lazy", "data-open-order"):
        for value in _attr_values(texts["index.html"], attr):
            for entry in json.loads(value) if value.strip() else []:
                if isinstance(entry, dict) and entry.get("url"):
                    open_urls.append(str(entry["url"]))
    for url in open_urls:
        if not url:
            continue
        rel = _open_rel(url, base)
        if rel is None:
            raise ValueError(f"player page names an open zip outside open/: {url}")
        source = dist / rel
        if not source.is_file():
            raise ValueError(f"player page names a missing open zip: {url}")
        members[rel] = source.resolve()
    return members


def rewrite_player(html_text: str, *, base: str, site_url: str, remote: str) -> str:
    """*html_text* rewritten for a hosted copy: ``_astro/`` and ``credits/`` relative,
    everything else the copy does not hold absolute on *site_url*, and the kit,
    catalogue and remote base on *remote*; the release-link span is removed.
    """
    remote = _with_slash(remote)
    site_url = _with_slash(site_url)
    text = _RELEASE_SPAN_RE.sub("", html_text)

    def replace(match: re.Match[str]) -> str:
        name = _attr_name(match)
        value = html.unescape(match.group("value"))
        new = value
        if name == "data-kit-url" and value.startswith(f"{base}kit/"):
            new = f"{remote}kit/{value[len(base) + 4 :]}"
        elif name == "data-catalogue-url" and value.startswith(base):
            new = f"{remote}films/catalogue.json"
        elif name == "data-remote-base":
            new = remote
        elif name == "data-open-url" and value:
            rel = _open_rel(value, base)
            if rel is not None:
                new = rel
        elif name in ("data-open-lazy", "data-open-order") and value.strip():
            new = _rewrite_open_json(match.group("value"), base)
            _check_open_json(new, base, "player page")
            return f"{match.group('prefix')}{match.group('quote')}{new}{match.group('quote')}"
        elif value.startswith(f"{base}_astro/"):
            new = f"_astro/{value[len(base) + 7 :]}"
        elif value == f"{base}player/credits/":
            new = "./credits/"
        elif value.startswith(base):
            new = f"{site_url}{value[len(base) :]}"
        if new == value:
            return match.group(0)
        return f"{match.group('prefix')}{match.group('quote')}{html.escape(new, quote=True) if name not in ('data-open-lazy', 'data-open-order') else new}{match.group('quote')}"

    text = _ATTR_RE.sub(replace, text)
    _check_no_base(text, base, "player page")
    for attr in ("data-open-lazy", "data-open-order"):
        for value in _attr_values(text, attr):
            _check_open_json(value, base, "player page")
    return text


def rewrite_credits(html_text: str, *, base: str, site_url: str) -> str:
    """*html_text* rewritten for a hosted copy: ``_astro/`` one folder up, the
    player itself at ``../``, and anything else on *site_url*."""
    site_url = _with_slash(site_url)

    def replace(match: re.Match[str]) -> str:
        value = html.unescape(match.group("value"))
        new = value
        if value.startswith(f"{base}_astro/"):
            new = f"../_astro/{value[len(base) + 7 :]}"
        elif value == f"{base}player/":
            new = "../"
        elif value.startswith(f"{base}player/"):
            new = f"../{value[len(base) + 7 :]}"
        elif value.startswith(base):
            new = f"{site_url}{value[len(base) :]}"
        if new == value:
            return match.group(0)
        return f"{match.group('prefix')}{match.group('quote')}{html.escape(new, quote=True)}{match.group('quote')}"

    text = _ATTR_RE.sub(replace, html_text)
    _check_no_base(text, base, "credits page")
    return text


def check_zip_members(names: Iterable[str]) -> None:
    """Raise if any zip member *names* is absolute, escapes the zip, or is a
    ``kit/`` or ``films/`` file or the service worker a copy must not carry."""
    for name in names:
        parts = name.replace("\\", "/").split("/")
        if name.startswith(("/", "\\")) or ".." in parts:
            raise ValueError(f"zip member escapes the zip: {name}")
        if name.startswith(("kit/", "films/")) or name == "sw.js":
            raise ValueError(
                f"zip must not carry {name}: the kit, the films and the service worker stay on our site"
            )


def forbidden_hashes(repo: Path) -> set[str]:
    """The hashes a release copy must never hold: the kit zip's pin and every
    raw ``.FLM`` hash in ``data/films/catalogue.csv``."""
    manifest = repo / "manifests" / "public-assets.toml"
    hashes: set[str] = set()
    with manifest.open("rb") as stream:
        for section in tomllib.load(stream).values():
            if isinstance(section, dict) and isinstance(section.get("sha256"), str):
                hashes.add(section["sha256"].lower())
    with (repo / "data" / "films" / "catalogue.csv").open(newline="", encoding="utf-8") as stream:
        for row in csv.DictReader(stream):
            if row.get("sha256"):
                hashes.add(row["sha256"].strip().lower())
    return hashes


def _member_bytes(content: bytes | Path) -> bytes:
    """The bytes of a zip member given as bytes or a path."""
    return content if isinstance(content, bytes) else content.read_bytes()


def check_content(members: Mapping[str, bytes | Path], forbidden: set[str]) -> None:
    """Raise, naming the file, if any member's hash (or its gunzipped hash, for
    a ``.gz`` member) is in *forbidden*."""
    forbidden = {digest.lower() for digest in forbidden}
    for name, content in members.items():
        data = _member_bytes(content)
        if hashlib.sha256(data).hexdigest() in forbidden:
            raise ValueError(f"{name} hashes to a forbidden file (the kit or a catalogued film)")
        if name.endswith(".gz"):
            try:
                inflated = gzip.decompress(data)
            except OSError, EOFError, zlib.error:
                continue
            if hashlib.sha256(inflated).hexdigest() in forbidden:
                raise ValueError(
                    f"{name} gunzips to a forbidden file (the kit or a catalogued film)"
                )


def check_alias(dist: Path, catalogue_url: str) -> None:
    """Raise unless ``dist/films/catalogue.json`` exists and is byte-identical
    to the hashed catalogue file *catalogue_url* names."""
    marker = "films/"
    at = catalogue_url.find(marker)
    if at < 0:
        raise ValueError(f"catalogue url names no films/ file: {catalogue_url}")
    hashed = dist / catalogue_url[at:]
    alias = dist / "films" / "catalogue.json"
    if not alias.is_file():
        raise ValueError(f"films/catalogue.json is missing beside {hashed.name}")
    if not hashed.is_file():
        raise ValueError(f"the hashed catalogue is missing: {hashed}")
    if alias.read_bytes() != hashed.read_bytes():
        raise ValueError("films/catalogue.json differs from the hashed catalogue the page names")


def check_pack_zips(members: Mapping[str, bytes | Path]) -> None:
    """Raise unless every ``open/*.zip`` member is a valid zip holding a ``CREDITS.md``."""
    for name, content in members.items():
        if not (name.startswith("open/") and name.endswith(".zip")):
            continue
        data = _member_bytes(content)
        try:
            with zipfile.ZipFile(io.BytesIO(data)) as archive:
                names = archive.namelist()
        except zipfile.BadZipFile as err:
            raise ValueError(f"{name} is not a valid zip: {err}") from err
        if "CREDITS.md" not in names:
            raise ValueError(f"{name} holds no CREDITS.md")


def readme_text(remote: str, site_url: str = DEFAULT_SITE_URL) -> str:
    """The ``README.txt`` every copy carries, as plain text."""
    remote = _with_slash(remote)
    lines = [
        "Stunt Reel film player",
        "",
        "This is a hosted copy of the Stunt Reel film player: it plays Stunt Island films in a",
        "WebGPU browser, drawing them with its own shapes or with the open stand-in models in",
        "the bundled open/ zips. It is an independent fan project, not affiliated with,",
        "authorised by, or endorsed by The Walt Disney Company or The Assembly Line.",
        "",
        "How to host this copy",
        "Unzip stunt-reel-player-<hash>.zip anywhere and serve the folder with any static file",
        "server, at the root or under any subpath: for example, unzip it, run",
        "`python -m http.server --bind 127.0.0.1` in the folder, and open http://localhost:8000/",
        "(not the 0.0.0.0 address the server prints, which is not a secure context).",
        "Serve it over https or from localhost, which a WebGPU browser requires, and make",
        "sure the server sends `application/wasm` for .wasm files.",
        f'A newer copy comes from {_with_slash(site_url)}player/ ("Host your own copy").',
        "",
        "What this copy fetches, and does not carry",
        "This copy carries no demo kit and no films. It fetches the demo kit, the film catalogue",
        f"and the films from {remote} so it needs network access, and taking something down",
        "on that site takes it down for every copy.",
        "A different remote base must send CORS headers (Access-Control-Allow-Origin) for the",
        "kit, the catalogue and the films, or the browser will refuse those fetches.",
        "There is no offline mode in a copy; offline play is a feature of our own site.",
        "",
        "Licences",
        "Our code is MIT OR Apache-2.0: see LICENSE-MIT and LICENSE-APACHE.",
        "Each open/ zip holds a CREDITS.md naming its third-party open model packs and their",
        "licences, and the credits page (credits/) lists them too. See NOTICE.md.",
        "",
    ]
    return "\n".join(lines)


def _link_release(text: str, zip_name: str, where: Path) -> str:
    """The deployed page *text* with its release span unhidden and linked to *zip_name*."""

    def replace(match: re.Match[str]) -> str:
        attrs = _HIDDEN_RE.sub("", match.group("attrs"))
        aattrs = _HREF_RE.sub("", match.group("aattrs"))
        return f'<span{attrs}> · <a{aattrs} href="{zip_name}">{match.group("text")}</a></span>'

    linked, count = _RELEASE_SPAN_RE.subn(replace, text, count=1)
    if count != 1:
        raise ValueError(f"no data-player-release link to fill in {where}")
    return linked


def build(
    dist: Path,
    repo: Path,
    *,
    base: str = DEFAULT_BASE,
    site_url: str = DEFAULT_SITE_URL,
    remote: str = DEFAULT_REMOTE,
) -> Path:
    """Write the release zip from the built *dist* and return its path.

    Every check runs before anything is written; the zip is deterministic
    (sorted names, a fixed 1980 timestamp), is named by its own sha256, and
    replaces any older release zip in ``dist/player/``.
    The deployed player page's release link is then pointed at it, so a second
    run on an already-linked page writes the same zip and the same link.
    """
    collected = collect(dist, base)
    player_html = (dist / "player" / "index.html").read_text(encoding="utf-8")
    credits_html = (dist / "player" / "credits" / "index.html").read_text(encoding="utf-8")
    catalogue = _attr_values(player_html, "data-catalogue-url")
    if catalogue:
        check_alias(dist, catalogue[0])
    contents: dict[str, bytes | Path] = dict(collected)
    contents["index.html"] = rewrite_player(
        player_html, base=base, site_url=site_url, remote=remote
    ).encode("utf-8")
    contents["credits/index.html"] = rewrite_credits(
        credits_html, base=base, site_url=site_url
    ).encode("utf-8")
    contents["README.txt"] = readme_text(remote, site_url).encode("utf-8")
    for name in _ROOT_FILES:
        source = repo / name
        if not source.is_file():
            raise ValueError(f"a licence file is missing: {source}")
        contents[name] = source
    check_zip_members(contents)
    check_content(contents, forbidden_hashes(repo))
    check_pack_zips(contents)

    player_dir = dist / "player"
    temp = player_dir / ".stunt-reel-player.tmp.zip"
    try:
        with zipfile.ZipFile(temp, "w", compression=zipfile.ZIP_DEFLATED) as archive:
            for name in sorted(contents):
                info = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
                info.compress_type = zipfile.ZIP_DEFLATED
                info.compress_level = 9
                info.external_attr = 0o644 << 16
                archive.writestr(info, _member_bytes(contents[name]))
        digest = hashlib.sha256(temp.read_bytes()).hexdigest()
        zip_name = f"stunt-reel-player-{digest[:16]}.zip"
        for older in player_dir.glob(_ZIP_GLOB):
            older.unlink()
        target = player_dir / zip_name
        temp.replace(target)
    except BaseException:
        temp.unlink(missing_ok=True)
        raise
    deployed = player_dir / "index.html"
    deployed.write_text(_link_release(player_html, zip_name, deployed), encoding="utf-8")
    return target
