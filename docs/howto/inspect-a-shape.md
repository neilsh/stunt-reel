# Inspect a shape's geometry

## Trace its `.SOD` walk

Print the instructions one shape's `.SOD` walk executes, one line each (offset, mnemonic, operand words, `->` and the target of a taken branch), instead of adding traces to `vm.rs`:

```powershell
cargo run -p stunt-cli -- sod-trace --archive "<data root>/corpus/stisldem/VAULT/CTRY.ALL" --shape 0x7F37
```

## Draw its views

Draw orthographic top, side and front views of an archive's shapes, one `<ID>.png` each, with `manifest.json` recording each shape's geometry hash.
`--views` also takes `back`, which looks from −z (a sign's far face, lettering included), and `iso`, a three-quarter view from (+x, +y, +z) that shows a prop's depth; `mise run prop-sheet -- --ids 0x0390 --views front,back` passes them through.
`SUPERSET.ALL` is built by `mise run film:archive -- superset`, which needs the full game in the corpus:

```powershell
cargo run --release -p stunt-cli -- shape-views --archive target/linked/superset/SUPERSET.ALL --shapes 7F02..=7F38 --out build/scratch/views
```

`--hash-only` writes `manifest.json` alone, with no images and no renderer; with `--open-models` the manifest also holds a hash of the island palette the views draw in.

`--open-models` draws each shape that has an open-model prop in `data/open` as that open model instead, so a second run into another directory gives the game-vs-open-model pair for a contact sheet.

Render the game shape before choosing an open model for it: a picture of its top and side views is what shows, for example, that a sand terrain piece is not a barn (#2197).
A PR that adds or changes an open model attaches that picture.

## Find the shapes a switch changes

`mise run shape-diff -- --var DBG_X=0,1 [--shapes IDS|FILE] [--archive X.ALL] [--views top,side,front] [--tile PX] [--no-build]` runs `stuntreel shape-views` once per value of a `DBG_*` switch and lists the shapes whose geometry hash or decode failure changes; `build/scratch/shape-diff/sheet.png` draws only those shapes, one column per value.
The archive defaults to `target/linked/superset/SUPERSET.ALL` (`mise run film:archive -- superset`).
