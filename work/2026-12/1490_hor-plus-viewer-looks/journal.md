# Journal

## 2026-12-01: the wide view keeps the 4:3 view in its middle, and Mode 13h is unchanged

- **Question**: does the Hor+ change leave the Mode 13h look and every 4:3 page byte-identical, and does a 16:9 page show the 4:3 view in its middle?
- **Method**: release builds of `main` (`cda9034`, `mise run build-at`) and this branch, lavapipe, the seven reference films' pinned archives at the ticks #1488 used.
  #1488's [`stills.py`](../1488_modern-unsnapped/scripts/stills.py) at 320x200 for the Mode 13h look, then [`scripts/stills2.py`](scripts/stills2.py) for the Mode 13h look at 1280x720 and the modern and diagnostic looks at 960x720 and 1280x720, comparing sha256; [`scripts/compose.py`](scripts/compose.py) counts the RGB pixels where the branch's 1280x720 modern page's middle 960 columns differ from its 960x720 page, and draws the stills.
- **Result** ([`stills.txt`](stills.txt), [`middle.txt`](middle.txt)): the Mode 13h look at 320x200 and 1280x720 and both viewer looks at 960x720 are byte-identical to `main` on all seven films.
  At 1280x720 the modern look fills the page; its middle 960 columns differ from the 960x720 page in 12 to 121 of 691,200 pixels, where #1477's spike counted 28,727 along outlines, which `edge_brush` now strokes at a 960-wide view's 3 page pixels to a raster column; what the remaining pixels are was not examined.
  `location` 2050 shows more houses, ground and ocean at each side ([still](images/location-2050-hor-plus-before-after.png), `main` above, this branch below; [`ctry` 300](images/ctry-300-hor-plus-before-after.png)).
- **Verdict**: adopted; the plan's evidence for byte identity and for the middle.
- **Lives in**: [`render-a-film.md`](../../../docs/howto/render-a-film.md#render-at-2-or-4), [`truncated-vertices.md` § 5](../../../research/parity/drawing/truncated-vertices.md#5-the-viewer-looks-on-unsnapped-vertices).
