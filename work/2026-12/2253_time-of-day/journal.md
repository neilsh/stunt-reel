# Journal: time of day in the modern look

## 2026-12-10: prototype clips of three dusk looks and two dawn looks

- **Question**: which time-of-day look should the modern look's dawn and dusk presets take: B, a modern-only re-light (low warm sun, dimmer bluer fill, re-tinted sky and haze, wider glow, warmer grade); C, the film's variable 13 overridden so `PLAYONE`'s own night term draws it; or D, B at dusk with lit windows and brighter lamps?
- **Method**: the patch [`switches/SUN_PRESETS.diff`](switches/SUN_PRESETS.diff) on `main` `f1823d9` adds a hidden `stuntreel --sun film|graded-dawn|graded-dusk|game-dawn|game-dusk|lit-dusk` (modern look only).
  - `graded-*` puts the sun 10 degrees up, at `+x` for dawn and `-x` for dusk, keeping the film sun's `z`, with strength 0.55 (0.4 today).
    A new `ModernUniform::tod` (four vec4s before `view`) carries the sun's colour (dusk `1.0, 0.62, 0.34`, dawn `1.0, 0.78, 0.62`) on the lambert term, a fill multiplier (dusk `0.55, 0.58, 0.78`), a zenith sky multiplier and a warm horizon colour toward the sun's bearing (`modern_tod_sky`), which tints the sky, the haze and the fog alike, so the sky seam stays closed.
    The glow's outer angle grows from 5 to 12 degrees and the grade's warm shift from 0.010 to 0.030 (dusk) or 0.020 (dawn).
    Pre-shaded polygons keep the film's light: they are decoded under it on the CPU.
  - `game-*` sets every slice's variable 13 to `0x3400` (dusk) or `0xCC00` (dawn) through `FilmTimeline::with_variable_13`, so the shapes decode under that sun and the palette takes the night term (N = 20).
  - `lit-dusk` is `graded-dusk` plus 40% of window panes, hashed per cell, glowing warm and emissive, and the lamps' core and glow at 1.5 times.
  - Clips: `stuntreel <VAULT film> --all captures/vault-<film>/archives/<FILM>.ALL --sidata corpus/siarchive/Developer/FreeFlight/SIDATA --headless --software-only --look modern --width 640 --height 400 --fps 50 --video` on lavapipe in a cloud session, joined 2x2 with ffmpeg `xstack` and labelled, at real speed.
    Spans: CTRY `840..=1040` (with and without `--sun-shadows`), BOMB `1450..=1650`, LAND `100..=300`, and LOCATION `3650..=3850` added because no stock BOMB view shows a window wall (windows take palette 36 to 58 above 4.6 m, which LOCATION's towers have).
    Dawn: CTRY `840..=1040`, today beside B and C.
- **Result**: the clips and a mid-clip still of each are in the project's files at `/mnt/project-files/2253-time-of-day/` (`<film>-dusk-options.mp4`, `ctry-dusk-options-sun-shadows.mp4`, `ctry-dawn-options.mp4`, and a `.png` of each), out of git as #1719's clips were.
  - B reads as dusk where the camera faces the sun (BOMB, LAND: an orange horizon and glow) and as blue hour where it faces away (CTRY, LOCATION).
    The ground is dark and the lit sides of buildings warm, so a barn's sunny face stands out.
    With `--sun-shadows` its shadows are long but faint, since the ground itself takes little sun at 10 degrees.
  - C keeps the scene near today's colours but darker, with a pinkish horizon from the palette's night colours, and the sun's hard glow in view on CTRY; pre-shaded polygons and the LAND jet go dark brown, and its shadows are the longest and clearest.
  - D's lit windows read well on LOCATION's towers at dusk; LAND's runway lamps look about the same as B's at that distance.
  - Dawn: B is a paler pink-gold beside its dusk; C is close to its dusk.
- **Recommendation**: B as the dawn preset and D as the dusk preset, as the plan proposed: it is the most clearly dusk where the sun is in view, and the lit windows carry it where it is not.
  C is the most faithful, as it is what an author could set in the editor, but it reads as a darker noon.
- **Waiting on**: Neil's pick.
