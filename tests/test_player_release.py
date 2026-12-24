"""Tests for the player release zip (#2428), on a synthetic built site."""

from __future__ import annotations

import gzip
import hashlib
import html
import importlib.util
import io
import json
import re
import tomllib
import zipfile
from pathlib import Path

import pytest

from stunt_reel.player_release import (
    build,
    check_alias,
    check_content,
    check_pack_zips,
    check_zip_members,
    collect,
    forbidden_hashes,
    readme_text,
    rewrite_credits,
    rewrite_player,
)

BASE = "/stunt-reel/"
SITE_URL = "https://neilsh.github.io/stunt-reel/"
REMOTE = "https://remote.example/stunt-reel/"
KIT_PIN = hashlib.sha256(b"the kit zip").hexdigest()
FLM_SHA = hashlib.sha256(b"a catalogued film").hexdigest()
REPO_ROOT = Path(__file__).resolve().parents[1]

PLAYER_HTML = (
    '<!DOCTYPE html><html lang="en"><head><meta charset="utf-8">'
    '<link rel="stylesheet" href="/stunt-reel/_astro/player.abc.css">'
    '<script type="module" src="/stunt-reel/_astro/page.abc.js"></script></head>'
    '<body data-kit-url="/stunt-reel/kit/v1/playone-dist-0123456789abcdef.zip" '
    f'data-kit-sha256="{KIT_PIN}" '
    'data-catalogue-url="/stunt-reel/films/catalogue-0123456789abcdef.json" '
    'data-open-url="/stunt-reel/open/open-assets-1111111111111111.zip" data-open-sha256="open" '
    'data-open-lazy="[{&quot;pack&quot;:&quot;people&quot;,&quot;url&quot;:&quot;/stunt-reel/open/open-people-2222222222222222.zip&quot;,&quot;sha256&quot;:&quot;y&quot;,&quot;ids&quot;:[1]}]" '
    'data-open-order="[{&quot;pack&quot;:&quot;kenney&quot;,&quot;url&quot;:&quot;/stunt-reel/open/open-kenney-order-3333333333333333.zip&quot;,&quot;sha256&quot;:&quot;z&quot;}]" '
    'data-open-packs="[&quot;people&quot;]" data-remote-base="">'
    '<p><a href="/stunt-reel/player/credits/">credits and licences</a></p>'
    '<p><a href="/stunt-reel/">Stunt Reel research</a> · <a href="https://github.com/neilsh/stunt-reel">GitHub</a>'
    "<span data-player-release hidden> · <a>Host your own copy</a></span></p>"
    '<script type="module" src="/stunt-reel/_astro/player.abc.js"></script></body></html>'
)

CREDITS_HTML = (
    "<!DOCTYPE html><html><head>"
    '<script type="module" src="/stunt-reel/_astro/page.abc.js"></script></head>'
    '<body><p><a href="/stunt-reel/player/">Back to the player</a></p></body></html>'
)

EXPECTED_MEMBERS = {
    "index.html",
    "credits/index.html",
    "_astro/page.abc.js",
    "_astro/preload.abc.js",
    "_astro/player.abc.js",
    "_astro/player.abc.css",
    "_astro/fit-worker.abc.js",
    "_astro/stunt_player_wasm_bg.abc.wasm",
    "_astro/stunt_player_wasm_bg-abc.wasm",
    "open/open-assets-1111111111111111.zip",
    "open/open-people-2222222222222222.zip",
    "open/open-kenney-order-3333333333333333.zip",
}


def _write(path: Path, data: str | bytes) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data.encode("utf-8") if isinstance(data, str) else data)
    return path


def _zip_bytes(with_credits: bool) -> bytes:
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w") as archive:
        archive.writestr(
            "CREDITS.md" if with_credits else "model.glb", "credits" if with_credits else "model"
        )
    return buffer.getvalue()


def _dist(tmp_path: Path) -> Path:
    dist = tmp_path / "dist"
    _write(dist / "player/index.html", PLAYER_HTML)
    _write(dist / "player/credits/index.html", CREDITS_HTML)
    _write(
        dist / "_astro/page.abc.js", 'import"./preload.abc.js";const lazy=import(`./lazy.abc.js`);'
    )
    _write(dist / "_astro/preload.abc.js", 'import { x } from "./page.abc.js";export const y = x;')
    _write(dist / "_astro/lazy.abc.js", "export const lazy = 1;")
    _write(
        dist / "_astro/player.abc.js",
        "const wasm = new URL(`stunt_player_wasm_bg.abc.wasm`,import.meta.url);"
        "const worker = new URL(`fit-worker.abc.js`,import.meta.url);",
    )
    _write(
        dist / "_astro/fit-worker.abc.js",
        "const wasm = new URL(`stunt_player_wasm_bg-abc.wasm`,self.location.href);",
    )
    _write(dist / "_astro/stunt_player_wasm_bg.abc.wasm", b"\x00asm page")
    _write(dist / "_astro/stunt_player_wasm_bg-abc.wasm", b"\x00asm worker")
    _write(dist / "_astro/player.abc.css", "body { color: #111; }")
    for name in (
        "open-assets-1111111111111111.zip",
        "open-people-2222222222222222.zip",
        "open-kenney-order-3333333333333333.zip",
    ):
        _write(dist / "open" / name, _zip_bytes(with_credits=True))
    _write(dist / "films/catalogue-0123456789abcdef.json", b'{"films":[]}')
    _write(dist / "films/catalogue.json", b'{"films":[]}')
    return dist


def _repo(tmp_path: Path) -> Path:
    repo = tmp_path / "repo"
    _write(
        repo / "manifests/public-assets.toml",
        f'[playone-dist]\nsha256 = "{KIT_PIN}"\nkey = "v1/playone-dist-0123456789abcdef.zip"\n',
    )
    _write(repo / "data/films/catalogue.csv", f"id,sha256\nabc,{FLM_SHA}\n")
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE.md"):
        _write(repo / name, f"{name} text\n")
    return repo


def test_collect_closes_over_imports_and_new_url_literals_but_not_dynamic_imports(
    tmp_path: Path,
) -> None:
    members = collect(_dist(tmp_path), BASE)
    assert set(members) == EXPECTED_MEMBERS
    assert "_astro/lazy.abc.js" not in members


def test_collect_refuses_a_missing_named_file(tmp_path: Path) -> None:
    dist = _dist(tmp_path)
    _write(dist / "player/index.html", PLAYER_HTML.replace("page.abc.js", "missing.abc.js"))
    with pytest.raises(ValueError, match="missing"):
        collect(dist, BASE)


def test_rewrite_player_rewrites_every_attribute() -> None:
    out = rewrite_player(PLAYER_HTML, base=BASE, site_url=SITE_URL, remote=REMOTE)
    assert 'href="_astro/player.abc.css"' in out
    assert 'src="_astro/page.abc.js"' in out
    assert 'src="_astro/player.abc.js"' in out
    assert 'href="./credits/"' in out
    assert f'href="{SITE_URL}"' in out
    assert f'data-kit-url="{REMOTE}kit/v1/playone-dist-0123456789abcdef.zip"' in out
    assert f'data-catalogue-url="{REMOTE}films/catalogue.json"' in out
    assert f'data-remote-base="{REMOTE}"' in out
    assert 'data-open-url="open/open-assets-1111111111111111.zip"' in out
    lazy = html.escape(
        json.dumps(
            [
                {
                    "pack": "people",
                    "url": "open/open-people-2222222222222222.zip",
                    "sha256": "y",
                    "ids": [1],
                }
            ],
            separators=(",", ":"),
        ),
        quote=True,
    )
    assert f'data-open-lazy="{lazy}"' in out
    order = html.escape(
        json.dumps(
            [
                {
                    "pack": "kenney",
                    "url": "open/open-kenney-order-3333333333333333.zip",
                    "sha256": "z",
                }
            ],
            separators=(",", ":"),
        ),
        quote=True,
    )
    assert f'data-open-order="{order}"' in out
    assert "data-player-release" not in out
    assert "Host your own copy" not in out
    for value in re.findall(r'="([^"]*)"', out):
        assert not html.unescape(value).startswith(BASE)


def test_rewrite_player_makes_other_base_links_absolute_and_leaves_unprefixed_pages_intact() -> (
    None
):
    out = rewrite_player(
        '<a href="/stunt-reel/whatever/">x</a>', base=BASE, site_url=SITE_URL, remote=REMOTE
    )
    assert out == f'<a href="{SITE_URL}whatever/">x</a>'
    plain = '<html><body><a href="_astro/page.abc.js">x</a><a href="https://example.test/">y</a></body></html>'
    assert rewrite_player(plain, base=BASE, site_url=SITE_URL, remote=REMOTE) == plain


def test_rewrite_credits_moves_up_a_folder() -> None:
    out = rewrite_credits(CREDITS_HTML, base=BASE, site_url=SITE_URL)
    assert 'src="../_astro/page.abc.js"' in out
    assert 'href="../"' in out
    assert BASE not in out


def test_build_writes_the_expected_zip_and_links_it(tmp_path: Path) -> None:
    dist = _dist(tmp_path)
    repo = _repo(tmp_path)
    _write(dist / "player/stunt-reel-player-deadbeefdeadbeef.zip", b"older")
    target = build(dist, repo, base=BASE, site_url=SITE_URL, remote=REMOTE)
    assert (
        target.name
        == f"stunt-reel-player-{hashlib.sha256(target.read_bytes()).hexdigest()[:16]}.zip"
    )
    assert not (dist / "player/stunt-reel-player-deadbeefdeadbeef.zip").exists()
    with zipfile.ZipFile(target) as archive:
        names = archive.namelist()
        assert set(names) == EXPECTED_MEMBERS | {
            "LICENSE-MIT",
            "LICENSE-APACHE",
            "NOTICE.md",
            "README.txt",
        }
        assert not any(name == "sw.js" or name.startswith(("kit/", "films/")) for name in names)
        page = archive.read("index.html").decode("utf-8")
        readme = archive.read("README.txt").decode("utf-8")
    assert page == rewrite_player(PLAYER_HTML, base=BASE, site_url=SITE_URL, remote=REMOTE)
    assert REMOTE in readme
    assert "python -m http.server" in readme
    assert "application/wasm" in readme
    deployed = (dist / "player/index.html").read_text(encoding="utf-8")
    assert f'href="{target.name}"' in deployed
    assert "data-player-release hidden" not in deployed
    first = target.read_bytes()
    again = build(dist, repo, base=BASE, site_url=SITE_URL, remote=REMOTE)
    assert again == target
    assert again.read_bytes() == first


def test_build_refuses_a_member_holding_the_kit_or_a_film(tmp_path: Path) -> None:
    dist = _dist(tmp_path)
    repo = _repo(tmp_path)
    _write(dist / "_astro/stunt_player_wasm_bg.abc.wasm", b"the kit zip")
    with pytest.raises(ValueError, match=r"stunt_player_wasm_bg\.abc\.wasm"):
        build(dist, repo, base=BASE, site_url=SITE_URL, remote=REMOTE)


def test_check_content_refuses_kit_film_and_gzipped_film_hashes() -> None:
    forbidden = {KIT_PIN, FLM_SHA}
    with pytest.raises(ValueError, match=r"kit\.bin"):
        check_content({"kit.bin": b"the kit zip"}, forbidden)
    with pytest.raises(ValueError, match=r"film\.flm"):
        check_content({"film.flm": b"a catalogued film"}, forbidden)
    with pytest.raises(ValueError, match=r"film\.flm\.gz"):
        check_content({"film.flm.gz": gzip.compress(b"a catalogued film")}, forbidden)
    check_content({"film.flm.gz": b"not gzip"}, forbidden)


def test_check_zip_members_refuses_carried_or_escaping_names() -> None:
    for name in ("kit/v1/x.zip", "films/catalogue.json", "sw.js", "../escape", "/absolute"):
        with pytest.raises(ValueError, match=re.escape(name) if name != "../escape" else "escapes"):
            check_zip_members([name])
    check_zip_members(["index.html", "open/open-assets-1.zip"])


def test_check_alias_refuses_a_differing_alias(tmp_path: Path) -> None:
    dist = _dist(tmp_path)
    check_alias(dist, "/stunt-reel/films/catalogue-0123456789abcdef.json")
    _write(dist / "films/catalogue.json", b'{"films":[1]}')
    with pytest.raises(ValueError, match="differs"):
        check_alias(dist, "/stunt-reel/films/catalogue-0123456789abcdef.json")


def test_check_pack_zips_refuses_a_zip_without_credits() -> None:
    check_pack_zips({"open/pack.zip": _zip_bytes(with_credits=True)})
    with pytest.raises(ValueError, match="CREDITS"):
        check_pack_zips({"open/pack.zip": _zip_bytes(with_credits=False)})


def test_committed_forbidden_hashes_read_the_real_pins() -> None:
    hashes = forbidden_hashes(REPO_ROOT)
    with (REPO_ROOT / "manifests/public-assets.toml").open("rb") as stream:
        kit_pin = tomllib.load(stream)["playone-dist"]["sha256"]
    assert kit_pin in hashes
    assert len(hashes) > 100


def test_script_main_exits_1_without_a_player_page(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    spec = importlib.util.spec_from_file_location(
        "player_release_script", REPO_ROOT / "python/scripts/player_release.py"
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    assert module.main(["--dist", str(tmp_path)]) == 1
    assert "player-release:" in capsys.readouterr().err


def test_collect_refuses_a_rooted_asset_url_in_a_chunk(tmp_path: Path) -> None:
    dist = _dist(tmp_path)
    _write(
        dist / "_astro/player.abc.js",
        "const wasm = new URL(`/stunt-reel/_astro/stunt_player_wasm_bg.abc.wasm`,``+import.meta.url);"
        "const worker = new URL(`fit-worker.abc.js`,import.meta.url);",
    )
    with pytest.raises(ValueError, match="relative-URL build is off"):
        collect(dist, BASE)


def test_collect_refuses_a_relative_new_url_literal_whose_file_is_missing(tmp_path: Path) -> None:
    dist = _dist(tmp_path)
    (dist / "_astro/fit-worker.abc.js").write_text(
        "const wasm = new URL(`gone.wasm`,self.location.href);", encoding="utf-8"
    )
    with pytest.raises(ValueError, match="missing file"):
        collect(dist, BASE)


def test_rewrite_leaves_unchanged_attributes_byte_identical() -> None:
    page = '<body title="the game&#x27;s shapes" data-x=\'a"b\'><a href="/stunt-reel/">x</a></body>'
    out = rewrite_player(page, base=BASE, site_url=SITE_URL, remote=REMOTE)
    assert out == page.replace('href="/stunt-reel/"', f'href="{SITE_URL}"')


def test_rewrite_refuses_a_base_rooted_string_the_attribute_pass_cannot_see() -> None:
    with pytest.raises(ValueError, match="still holds"):
        rewrite_player(
            '<body><p>see "/stunt-reel/_astro/x.js"</p></body>',
            base=BASE,
            site_url=SITE_URL,
            remote=REMOTE,
        )


def test_readme_names_the_site_url_it_is_given() -> None:
    text = readme_text(REMOTE, "https://mirror.example/player-site")
    assert "https://mirror.example/player-site/player/" in text
    assert "--bind 127.0.0.1" in text
