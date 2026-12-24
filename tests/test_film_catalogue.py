"""``data/films/catalogue.csv`` parses, keys films by hash, hosts no Disney film and counts props."""

import csv
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FILMS = ROOT / "data" / "films"

#: The sha256 of every retail ``VAULT/`` film (both builds hold the same ten), pinned here so a
#: hand edit of ``sources.toml`` cannot quietly host one.
RETAIL = frozenset(
    {
        "43ea1c5fcb7e03356b096f741018dbae58e43aea3c2c8eee3171979dfe12eae7",  # TRAINTNL
        "577e8ae24b7322b4a57799d04917e568b264444e6dac2bc2d13201aee39fbe20",  # LOCATION
        "5944bc241616ad478f31247b9eee2ab223d32c340019d1588a9c4d4ecad4518f",  # CTRY
        "7e35947c637e89d6d407e585f72d5d13450fe63da3f2e5586148020d63196038",  # HIGHWAY
        "8dc8dd6126a6260e2f9af8e115fe5783c1aaf183d9ef69323491cfdb189212d5",  # INTRO
        "963ba7c1018f1411c3eb426611397d293342740139117c090c0b7297a8a22cfc",  # PLANES
        "c989bd084741532204ad8989f3b7ef8195f8853dc1ecfc389b23bb59aad67ad7",  # BOMB
        "e09ef7b1e8c4c5d522b2ed15d285898730f77de33aae2142c29840ca41bf7b65",  # BALLOON
        "ec02ea6b29bd39456205318818a826958d930f6aabf17c06eb3827bf739c5bf6",  # TOD
        "f05bed9be1d895c1a1c4773e2eaa0f381b4f944375ffd4594b1a619b6c753cc9",  # LAND
    }
)


def rows() -> list[dict[str, str]]:
    with (FILMS / "catalogue.csv").open(newline="", encoding="utf-8") as f:
        return list(csv.DictReader(f))


def sources() -> dict[str, str]:
    data = tomllib.loads((FILMS / "sources.toml").read_text(encoding="utf-8"))
    return {row["sha256"]: row["source"] for row in data["film"]}


def test_ids_are_unique_and_match_their_hashes() -> None:
    ids = [row["id"] for row in rows()]
    assert len(ids) == len(set(ids))
    assert all(row["id"] == row["sha256"][:16] for row in rows())


def test_every_retail_film_is_sorted_as_disney_or_kit() -> None:
    known = sources()
    unsorted = sorted(sha[:16] for sha in RETAIL if known.get(sha) not in {"disney", "kit"})
    assert not unsorted, f"retail films not marked disney or kit: {unsorted}"


def test_no_hosted_film_is_disney_kit_or_unknown() -> None:
    held = {sha for sha, source in sources().items() if source != "community"} | RETAIL
    hosted = [row for row in rows() if row["hosting"] == "hosted"]
    assert hosted, "the catalogue hosts no film"
    bad = [row["names"] for row in hosted if row["sha256"] in held or row["source"] != "community"]
    assert not bad, f"hosted but not a community film: {bad}"


def test_a_hosted_film_binds_only_stock_shapes_and_loaded() -> None:
    with (FILMS / "loads.csv").open(newline="", encoding="utf-8") as f:
        loads = {row["id"]: row["status"] for row in csv.DictReader(f)}
    bad = [
        row["names"]
        for row in rows()
        if row["hosting"] == "hosted" and (row["custom"] != "0" or loads.get(row["id"]) != "ok")
    ]
    assert not bad, f"hosted without a clean load or with custom shapes: {bad}"


def test_every_film_with_slices_has_a_prop_count() -> None:
    missing = [
        row["names"]
        for row in rows()
        if row["ticks"] not in {"", "0"} and not row["props"].isdigit()
    ]
    assert not missing, f"films with no props count: {missing}"
