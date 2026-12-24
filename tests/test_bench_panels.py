"""Offline tests for the readout's difference panels and mismatch helpers (synthetic arrays)."""

from __future__ import annotations

import numpy as np

from stunt_reel.bench.mismatch import (
    NEAR_MISS,
    REAL,
    SHADE_ONLY,
    TIMECODE_BOX,
    classify_mismatch,
    colour_mismatch,
    index_mismatch,
    mismatch_fraction,
    readout_mask,
)
from stunt_reel.bench.panels import FAINT, LAYER_KEY, MASKED, class_counts, composite, index_map
from stunt_reel.parity_artifacts import LAYER_FIRST_ACTOR, LAYER_PROP, LAYER_TERRAIN

MAGENTA = (255, 0, 255)
GREEN = (0, 255, 0)


def _square(left: int) -> np.ndarray:
    """A white 4x4 square at column *left* on black, 8x12."""
    rgb = np.zeros((8, 12, 3), dtype=np.uint8)
    rgb[2:6, left : left + 4] = 255
    return rgb


def test_a_shifted_square_fringes_magenta_on_one_side_and_green_on_the_other() -> None:
    capture, render = _square(2), _square(4)  # the render draws it 2 px to the right
    out = composite(capture, render, np.zeros((8, 12), dtype=bool))
    assert tuple(out[3, 2]) == MAGENTA  # only the capture is white here
    assert tuple(out[3, 7]) == GREEN  # only the render is white here
    assert tuple(out[3, 4]) == (255, 255, 255)  # both
    assert tuple(out[0, 0]) == (0, 0, 0)  # neither


def test_composite_greys_masked_pixels() -> None:
    mask = np.zeros((8, 12), dtype=bool)
    mask[3, 2] = True
    out = composite(_square(2), _square(4), mask)
    assert tuple(out[3, 2]) == (MASKED,) * 3


def test_index_map_paints_mismatches_by_render_layer_and_counts_them() -> None:
    capture = np.full((2, 4, 3), 200, dtype=np.uint8)
    mismatch = np.array([[True, True, True, False], [True, False, False, False]])
    layer = np.array(
        [[LAYER_TERRAIN, LAYER_PROP, LAYER_FIRST_ACTOR + 3, LAYER_PROP], [7, 0, 0, 0]],
        dtype=np.uint16,
    )
    mask = np.zeros((2, 4), dtype=bool)
    mask[1, 0] = True  # masked, so the unknown layer 7 is neither painted nor counted
    out, counts = index_map(capture, mismatch, layer, mask)
    colours = {entry.name: entry.colour for entry in LAYER_KEY}
    assert tuple(out[0, 0]) == colours["terrain"]
    assert tuple(out[0, 1]) == colours["prop"]
    assert tuple(out[0, 2]) == colours["actor or its shadow"]
    assert tuple(out[0, 3]) == (110, 110, 110)  # matched: the capture dimmed to 55%
    assert tuple(out[1, 0]) == (MASKED,) * 3
    assert counts == {
        "uncovered": 0,
        "ocean": 0,
        "terrain": 1,
        "prop": 1,
        "credits": 0,
        "actor or its shadow": 1,
        "unknown layer": 0,
    }


def test_the_key_covers_every_layer_once_and_avoids_the_composite_colours() -> None:
    covered = [layer for entry in LAYER_KEY for layer in range(entry.lo, entry.hi + 1)]
    assert sorted(covered) == list(range(0x10000))
    assert not {MAGENTA, GREEN} & {entry.colour for entry in LAYER_KEY}


def test_readout_mask_adds_the_timer_to_the_overlay_mask() -> None:
    idx = np.zeros((200, 320), dtype=np.uint8)
    idx[10, 10] = 255  # the cursor's index
    mask = readout_mask(idx)
    row0, row1, col0, col1 = TIMECODE_BOX
    assert mask[row0:row1, col0:col1].all()
    assert mask[185:].all()
    assert mask[10, 10]
    assert not mask[row0 - 1, col0]
    assert not mask[row0, col1]
    assert not readout_mask(idx, credits_drawn=True)[10, 10]


def test_readout_mask_fits_a_small_raster() -> None:
    assert not readout_mask(np.zeros((2, 4), dtype=np.uint8)).any()


def test_mismatch_by_index_or_colour_and_its_unmasked_share() -> None:
    a = np.array([[1, 2], [3, 4]], dtype=np.uint8)
    b = np.array([[1, 9], [3, 9]], dtype=np.uint8)
    found = index_mismatch(a, b)
    assert found.tolist() == [[False, True], [False, True]]
    rgb = np.zeros((2, 2, 3), dtype=np.uint8)
    other = rgb.copy()
    other[0, 1, 2] = 1
    assert colour_mismatch(rgb, other).tolist() == [[False, True], [False, False]]
    mask = np.array([[False, False], [False, True]])
    assert mismatch_fraction(found, mask) == 1 / 3
    assert mismatch_fraction(found, np.ones((2, 2), dtype=bool)) == 0.0


def test_a_two_pixel_shift_is_a_near_miss_and_a_three_pixel_one_is_real() -> None:
    capture = _square(2)
    near, far = (
        classify_mismatch(capture, render, colour_mismatch(capture, render))
        for render in (_square(4), _square(5))
    )
    assert set(np.unique(near[near > 0]).tolist()) == {NEAR_MISS}
    assert set(np.unique(far[far > 0]).tolist()) == {NEAR_MISS, REAL}
    assert (far[2:6, 2] == REAL).all()  # 3 px from any white the render drew


def test_a_lighter_shade_of_one_hue_is_shade_only_and_another_hue_is_real() -> None:
    capture = np.zeros((8, 12, 3), dtype=np.uint8)
    capture[:] = (40, 120, 40)  # green
    for colour, expected in (((60, 180, 60), SHADE_ONLY), ((200, 160, 80), REAL)):
        render = capture.copy()
        render[2:6, 4:8] = colour  # a 4x4 patch, too wide for a near miss
        classes = classify_mismatch(capture, render, colour_mismatch(capture, render))
        assert classes[3, 5] == expected, colour
        assert (classes[0] == 0).all()


def test_a_near_grey_is_shade_only_and_a_far_one_real() -> None:
    capture = np.full((8, 12, 3), 90, dtype=np.uint8)
    for level, expected in ((130, SHADE_ONLY), (200, REAL)):
        render = capture.copy()
        render[2:6, 4:8] = level
        classes = classify_mismatch(capture, render, colour_mismatch(capture, render))
        assert classes[3, 5] == expected, level


def test_index_map_paints_near_misses_and_shades_faint_and_counts_each_class() -> None:
    capture = np.full((1, 3, 3), 200, dtype=np.uint8)
    mismatch = np.array([[True, True, True]])
    layer = np.full((1, 3), LAYER_TERRAIN, dtype=np.uint16)
    classes = np.array([[REAL, NEAR_MISS, SHADE_ONLY]], dtype=np.uint8)
    mask = np.zeros((1, 3), dtype=bool)
    out, counts = index_map(capture, mismatch, layer, mask, classes)
    terrain = next(e.colour for e in LAYER_KEY if e.name == "terrain")
    assert tuple(out[0, 0]) == terrain
    faint = tuple(round(FAINT * c + (1 - FAINT) * 110) for c in terrain)
    assert tuple(out[0, 1]) == tuple(out[0, 2]) == faint
    assert counts["terrain"] == 3
    by_class = class_counts(classes, layer, mask)
    assert {name: layers["terrain"] for name, layers in by_class.items()} == {
        "real": 1,
        "near_miss": 1,
        "shade_only": 1,
    }
