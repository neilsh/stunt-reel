"""The web player's open-assets zips: licence and hash checks, licence files, credits (#2136),
and a lazy pack's own zip (#2491)."""

from __future__ import annotations

import hashlib
import io
import json
import sys
import zipfile
from pathlib import Path

import pytest

from stunt_reel.open_assets import OpenAssetsError, Split, build, credits_markdown, split

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python" / "scripts"))

import open_assets as script  # noqa: E402


def _pack(
    root: Path, files: dict[str, bytes], toml: str, pin: dict[str, bytes] | None = None
) -> Path:
    """A pack ``kit`` under ``root/assets/packs`` holding *files*, pinned as *pin* (default: as is)."""
    pack = root / "assets/packs/kit"
    for name, data in files.items():
        (pack / name).parent.mkdir(parents=True, exist_ok=True)
        (pack / name).write_bytes(data)
    (pack / "PACK.toml").write_text(toml, encoding="utf-8")
    pins = files if pin is None else pin
    (pack / "HASHES.tsv").write_text(
        "".join(f"{n}\t{hashlib.sha256(d).hexdigest()}\n" for n, d in pins.items()),
        encoding="utf-8",
    )
    return pack


TOML = 'name = "kit"\nlicence = "CC0-1.0"\nsource = "made here"\nupstream = "https://example.org"\n\n[kits]\n"Car Kit" = { url = "https://example.org/car", version = "3.1" }\n"Unused" = { url = "https://example.org/unused" }\n'


def _tables(root: Path) -> None:
    (root / "data/open").mkdir(parents=True)
    (root / "data/open/features.toml").write_text("[coast]\n", encoding="utf-8")


def test_the_zip_holds_the_files_their_licences_the_pack_toml_and_credits(tmp_path: Path) -> None:
    _tables(tmp_path)
    _pack(
        tmp_path,
        {"Car Kit/License.txt": b"CC0", "Car Kit/Models/car.glb": b"glb", "Unused/x.glb": b"x"},
        TOML,
    )
    files = ["data/open/features.toml", "assets/packs/kit/Car Kit/Models/car.glb"]
    built = build(tmp_path, files)
    names = zipfile.ZipFile(io.BytesIO(built.data)).namelist()
    assert names == [
        "assets/packs/kit/Car Kit/License.txt",
        "assets/packs/kit/Car Kit/Models/car.glb",
        "assets/packs/kit/PACK.toml",
        "data/open/features.toml",
        "CREDITS.md",
    ]
    (credit,) = built.credits
    assert (credit.pack, credit.licence, credit.files) == ("kit", "CC0-1.0", 1)
    assert [(entry.name, entry.version) for entry in credit.entries] == [("Car Kit", "3.1")]
    assert script._entry(built)["credits"][0]["entries"][0]["name"] == "Car Kit"
    assert "Car Kit: <https://example.org/car> (version 3.1)" in credits_markdown(built.credits)
    assert built.name == f"open-assets-{hashlib.sha256(built.data).hexdigest()[:16]}.zip"
    assert build(tmp_path, files).data == built.data, "the same files give the same bytes"


@pytest.mark.parametrize(
    ("toml", "pin", "message"),
    [
        ('name = "kit"\n', None, "records no licence"),
        (TOML, {"Car Kit/Models/car.glb": b"other"}, "bytes differ"),
        (TOML, {}, "no pin"),
    ],
)
def test_an_unlicensed_or_unpinned_pack_file_is_refused(
    tmp_path: Path, toml: str, pin: dict[str, bytes] | None, message: str
) -> None:
    _pack(tmp_path, {"Car Kit/Models/car.glb": b"glb"}, toml, pin)
    with pytest.raises(OpenAssetsError, match=message):
        build(tmp_path, ["assets/packs/kit/Car Kit/Models/car.glb"])


def test_a_listed_file_that_is_missing_is_refused(tmp_path: Path) -> None:
    with pytest.raises(OpenAssetsError, match="not a file"):
        build(tmp_path, ["data/open/none.toml"])


def test_a_licence_file_must_be_pinned_too(tmp_path: Path) -> None:
    _pack(
        tmp_path,
        {"Car Kit/License.txt": b"CC0", "Car Kit/car.glb": b"glb"},
        TOML,
        {"Car Kit/car.glb": b"glb"},
    )
    with pytest.raises(OpenAssetsError, match=r"License\.txt: no pin"):
        build(tmp_path, ["assets/packs/kit/Car Kit/car.glb"])


def test_sand3d_rows_are_credited_by_their_glb_stem(tmp_path: Path) -> None:
    toml = 'name = "kit"\nlicence = "CC-BY-4.0"\n\n[credits.0x3F53]\ntitle = "Table"\nauthor = "A. Person"\nurl = "https://example.org/t"\nlicence = "CC-BY-4.0"\nchanges = "refitted"\n'
    _pack(tmp_path, {"glb/3f53.glb": b"g", "glb/3f54.glb": b"h"}, toml)
    built = build(tmp_path, ["assets/packs/kit/glb/3f53.glb"])
    assert built.credits[0].notes == [
        '0x3F53: adapted from "Table" by A. Person (<https://example.org/t>), CC-BY-4.0; refitted'
    ]


def _argv(root: Path, *extra: str) -> list[str]:
    return [
        *("--root", str(root), *extra),
        *("--out", str(root / "out"), "--manifest", str(root / "out/open-assets.json")),
    ]


def test_the_script_writes_the_zip_and_its_manifest(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    _tables(tmp_path)
    parts = Split(base=["data/open/features.toml"], film={}, order={})
    monkeypatch.setattr(script, "split_checkout", lambda _root, _film: parts)
    out = tmp_path / "out"
    out.mkdir()
    (out / "open-assets-0000000000000000.zip").write_bytes(b"old")
    manifest = out / "open-assets.json"
    assert script.main(_argv(tmp_path)) == 0
    data = json.loads(manifest.read_text(encoding="utf-8"))
    assert [p.name for p in out.glob("*.zip")] == [data["name"]]
    assert hashlib.sha256((out / data["name"]).read_bytes()).hexdigest() == data["sha256"]
    assert data["credits"] == []
    assert data["order"] == []
    assert data["packs"] == ["generated"]
    parts.base[:] = ["data/open/none.toml"]
    assert script.main(_argv(tmp_path)) == 1


def test_every_committed_pack_records_a_licence_and_pins_its_licence_files() -> None:
    for pack in sorted((ROOT / "assets/packs").iterdir()):
        if not pack.is_dir():
            continue
        assert "licence" in (pack / "PACK.toml").read_text(encoding="utf-8"), pack.name
        pinned = (pack / "HASHES.tsv").read_text(encoding="utf-8")
        for licence in pack.rglob("*"):
            if licence.is_file() and licence.name.lower().startswith(
                ("licence", "license", "ofl.")
            ):
                assert licence.relative_to(pack).as_posix() in pinned, licence


def _lazy_checkout(root: Path, pin: dict[str, bytes] | None = None) -> Split:
    """A checkout whose ``people`` pack maps two ids to two models, divided as the script does."""
    _tables(root)
    (root / "data/open/packs").mkdir()
    (root / "data/open/packs/people.toml").write_text(
        '[[asset]]\nid = 0x3B03\nmodels = ["kit/posed/b.glb"]\n\n'
        '[[asset]]\nids = [0x3B02]\nmodels = ["kit/posed/a.glb"]\n',
        encoding="utf-8",
    )
    files = {"posed/a.glb": b"a", "posed/b.glb": b"b", "car.glb": b"car"}
    _pack(root, files, TOML, pin)
    base = ["data/open/features.toml", "assets/packs/kit/car.glb"]
    posed = [
        "data/open/packs/people.toml",
        "assets/packs/kit/posed/a.glb",
        "assets/packs/kit/posed/b.glb",
    ]
    return split(root, [*base, *posed], {"people": base}, base[:1], {"people": posed})


def test_a_film_pack_gets_its_own_zip_and_the_base_zip_none_of_its_files(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    parts = _lazy_checkout(tmp_path)
    monkeypatch.setattr(script, "split_checkout", lambda _root, _film: parts)
    (tmp_path / "out").mkdir()
    (tmp_path / "out/open-people-0000000000000000.zip").write_bytes(b"old")
    assert script.main(_argv(tmp_path, "--lazy", "people")) == 0
    data = json.loads((tmp_path / "out/open-assets.json").read_text(encoding="utf-8"))

    def names(name: str) -> list[str]:
        return zipfile.ZipFile(tmp_path / "out" / name).namelist()

    assert not [n for n in names(data["name"]) if "posed" in n or "people" in n]
    [lazy] = data["lazy"]
    assert lazy["pack"] == "people"
    assert lazy["name"].startswith("open-people-")
    assert lazy["ids"] == [0x3B02, 0x3B03]
    assert names(lazy["name"]) == [
        "assets/packs/kit/PACK.toml",
        "assets/packs/kit/posed/a.glb",
        "assets/packs/kit/posed/b.glb",
        "data/open/packs/people.toml",
        "CREDITS.md",
    ]
    assert [c["pack"] for c in lazy["credits"]] == ["kit"]
    assert data["order"] == []
    assert sorted(p.name for p in (tmp_path / "out").glob("*.zip")) == sorted(
        [data["name"], lazy["name"]]
    )
    zipped = (tmp_path / "out" / lazy["name"]).read_bytes()
    assert hashlib.sha256(zipped).hexdigest() == lazy["sha256"]
    assert len(zipped) == lazy["bytes"]


def test_a_film_pack_file_whose_bytes_differ_from_its_pin_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    pins = {"posed/a.glb": b"not a", "posed/b.glb": b"b", "car.glb": b"car"}
    parts = _lazy_checkout(tmp_path, pins)
    monkeypatch.setattr(script, "split_checkout", lambda _root, _film: parts)
    assert script.main(_argv(tmp_path, "--lazy", "people")) == 1


def _tabled(root: Path, packs: list[str]) -> None:
    (root / "data/open/packs").mkdir(parents=True)
    for pack in packs:
        (root / f"data/open/packs/{pack}.toml").write_text("", encoding="utf-8")


def _kenney_lists(root: Path) -> Split:
    """Packs ``kenney`` and ``people``: kenney's own fit reads a model the default fit does not."""
    _tabled(root, ["kenney", "people", "picks"])
    p = "data/open/packs/"
    default = ["data/open/features.toml", f"{p}picks.toml", "m/pick.glb"]
    full = [*default, f"{p}people.toml", "m/person.glb"]
    generated = ["data/open/features.toml"]
    only = {
        "kenney": [*generated, f"{p}kenney.toml", "m/wall.glb"],
        "picks": [*generated, f"{p}picks.toml", "m/pick.glb"],
        "people": [*generated, f"{p}people.toml", "m/person.glb"],
    }
    return split(root, full, {"people": default}, generated, only)


def test_the_base_holds_every_file_of_a_folder_pack(tmp_path: Path) -> None:
    _tabled(tmp_path, ["picks"])
    folder = tmp_path / "data/open/packs/stunt-gen"
    folder.mkdir()
    (folder / "pack.toml").write_text("[pack]\nkeep_orientation = true\n", encoding="utf-8")
    (folder / "tree.toml").write_text("", encoding="utf-8")
    p = "data/open/packs/"
    parts = split(
        tmp_path,
        ["data/open/features.toml", f"{p}picks.toml"],
        {},
        ["data/open/features.toml"],
        {},
    )
    assert f"{p}stunt-gen/pack.toml" in parts.base
    assert f"{p}stunt-gen/tree.toml" in parts.base


def test_pack_ids_reads_a_folder_packs_rows(tmp_path: Path) -> None:
    from stunt_reel.open_assets import pack_ids  # noqa: PLC0415

    folder = tmp_path / "data/open/packs/stunt-gen"
    folder.mkdir(parents=True)
    (folder / "pack.toml").write_text("[pack]\nkeep_orientation = true\n", encoding="utf-8")
    (folder / "tree.toml").write_text(
        '[[recipe]]\nid = 3\nrecipe = "tree"\nparams = {}\n', encoding="utf-8"
    )
    (folder / "bin.toml").write_text(
        '[[recipe]]\nid = 1\nrecipe = "bin"\nparams = {}\n', encoding="utf-8"
    )
    assert pack_ids(tmp_path, "stunt-gen") == [1, 3]


def test_the_split_gives_a_film_pack_what_only_it_reads(tmp_path: Path) -> None:
    parts = _kenney_lists(tmp_path)
    assert parts.film == {"people": ["data/open/packs/people.toml", "m/person.glb"]}


def test_the_base_holds_every_non_film_pack_table(tmp_path: Path) -> None:
    parts = _kenney_lists(tmp_path)
    for pack in ("kenney", "picks"):
        assert f"data/open/packs/{pack}.toml" in parts.base
    assert "data/open/packs/people.toml" not in parts.base


def test_an_order_zip_holds_what_a_pack_reads_beyond_the_base(tmp_path: Path) -> None:
    parts = _kenney_lists(tmp_path)
    assert parts.order == {"kenney": ["m/wall.glb"]}


def test_no_file_is_in_two_zips(tmp_path: Path) -> None:
    parts = _kenney_lists(tmp_path)
    zips = [parts.base, *parts.film.values(), *parts.order.values()]
    everything = [f for files in zips for f in files]
    assert len(everything) == len(set(everything))


def test_sample_orders_fit_from_the_zips_they_fetch() -> None:
    """For sample orders of the committed checkout, with and without the film zips fetched, every
    file the fit reads is in the base, the film zips fetched or the order zips the order needs."""
    from stunt_reel.open_assets import fit_files, split_checkout  # noqa: PLC0415

    parts = split_checkout(ROOT, ["people"])
    people = set(parts.film["people"])
    base = set(parts.base)
    default = set(fit_files(ROOT))
    assert default <= base | people
    orders = {  # the order, the packs it holds, and whether it is the default
        "kenney": ["kenney"],
        "picks": ["picks"],
        "generated": ["generated"],
        "sand3d": ["sand3d"],
        "stunt-gen": ["stunt-gen"],
    }
    for order, packs in orders.items():
        reads = set(fit_files(ROOT, "--only", order))
        fetched = base | {f for pack in packs for f in parts.order.get(pack, [])}
        assert reads - people <= fetched, (order, sorted(reads - people - fetched))
        # a fit holding people reads the people zip, which the page fetches for such a film
        assert reads & people <= people
    no_kenney = set(fit_files(ROOT, "--without", "kenney"))
    assert no_kenney - people <= base, sorted(no_kenney - people - base)
