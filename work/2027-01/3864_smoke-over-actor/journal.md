# Journal

## 2027-01-02 smoke over an earlier actor

Rendered on lavapipe with `--sidata` set to the FreeFlight island, `--look modern`.

![twars2-f 10639](images/twars2-f-10639-smoke-over-fin.png)

- `twars2-f` 10638 to 10640: the column's discs now cover the aircraft's fin, as the original's cels do.
- `collage5-col5-7` 408 (a later actor over smoke) and Mode 13h at `twars2-f` 10639 render byte for byte as before.
- `intruder-intrud3` 6699 to 6701 change a little in the smoke, and their fire does not change.
- `intruder-intrud3` 6700's missing lower fire is not an actor hiding it: `front` and `solids` are empty, and the ground is what cuts it ([#3950](https://github.com/neilsh/stunt-reel/issues/3950)).
- `mise run frame` on a community film's path passes no `--sidata`, so it draws no island; these renders ran `stuntreel` itself.
