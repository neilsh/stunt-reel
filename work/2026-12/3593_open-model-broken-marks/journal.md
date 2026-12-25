# Journal

## 2026-12-25: outlines on inside edges, and the lift

- **Question**: why flat marks on our own models break up in mode13h film frames, and whether sharing corners in the outline plus a 2 mm lift cures it.
- **Method**: on branch `claude/project-thread-4sgo3s` against `main` at `6d97628`, release builds, lavapipe, `stuntreel <film> --force-open-models --width 640 --height 480 --headless`, 60 samples of `BANK.FLM`, `SZilla/SZ2.FLM` and `OldPLAY/Vault/HIGHWAY.FLM`, and `--look modern --at-ticks` on `CHASE.FLM` 1100, 2600, 2900 and `BUSMAN2.FLM` 1100, 2900.
  A third build had the outline change with `LIFT` still 0.5 mm.
  Load times are medians of 5 alternating runs of `BANK.FLM` with `--report-timing`, `main` against the branch, on a 4-core cloud container.
- **Result**:
  `BANK.FLM` samples 38 and 39 lose the diagonal slit through a billboard window; `SZ2.FLM` sample 13 draws its roof stripes whole where `main` broke them into dashes; `HIGHWAY.FLM` sample 22 loses the white speck in the sedan's side stripe; a white line still runs along about half of the bonnet stripes, not traced; the `SZ2.FLM` sample 26 clock ring is nearly whole.
  Far yellow road lines draw whole in `CHASE.FLM` sample 3, and some thin far strips there are more dotted than on `main`.
  Normals were first matched bit for bit; the reviewer's probe then found slanted faces keeping their diagonals, so they are matched to a thousandth.
  `BANK.FLM` sample 37 lost a diagonal through the police car with that change.
  With `LIFT` unchanged the five modern stills are byte-identical to `main`'s; with 2 mm one, `CHASE.FLM` 2900, differs in 117 pixels.
  With the outline change alone, a grey line across a plane's upper wing, seen from below in `BANK.FLM` sample 38, draws whole where `main` shows it dotted: the wing's diagonal outline covered most of it.
  What the line is was not traced.
  `world_upload` 14.4 to 28.7 ms, the film loop 2215 to 1898 ms, `shape_uploads` 19.4 to 19.8 ms.
  A first form of the key, a nested tuple under the Fx hasher, cost `world_upload` 64.5 ms against 13.5.
  No game-shape frames were compared in these runs: every film here draws our models.
  Later, at `aef2c91`, `mise run parity` scored all seven reference films, which draw the game's shapes, at `lavapipe.toml`'s recorded figures, delta 0.0000000 in SSIM.
- **Verdict**: adopted, on the frames above.
  `outline_diagonals_stay_out_of_marks` fails on `main` (5 pixels of the mark for the actor, 7 each for the baked and shared props) and passes on the branch.
- **Lives in**: [`truncated-vertices.md` § 3](../../../research/parity/drawing/truncated-vertices.md#3-decal-ties-on-world-props).
