# Journal

## 2026-12-02: where `--game`'s extra start-up goes, and decoding only placed shapes

- **Question**: what makes a `stuntreel --game` render start slower than one from the film's archive, and does decoding only the shapes the film's actors draw and its scenery walk places cut it with byte-identical output?
- **Method**: release builds of `c1e0ff4` (before) and the branch (after), in a cloud container (4 cores, Mesa lavapipe). Inputs from the data root: `corpus/stisldem/VAULT/{CTRY,INTRO}.FLM` with `--all` their demo `.ALL` or `--game corpus/stuntisl`, and `corpus/stuntisl/VAULT/BALLOON.FLM` with `--game corpus/stuntisl` or `--all captures/vault-balloon/archives/BALLOON.ALL`; every run had `--sidata corpus/siarchive/Developer/FreeFlight/SIDATA --headless`.
  - Byte identity: each binary rendered the six film and source pairs whole; a store's hash is the SHA-256 of the `sha256sum` listing of `frames.zst`, `layers.zst`, `palettes.zst` and `shapes.zst` (`render.json` and `preview/` not hashed).
  - Split: one `valgrind --tool=callgrind` run per binary, film and source of `--at-ticks 0`; figures are inclusive instructions (Ir) of the main thread's `stuntreel::main` and its callees. Lavapipe's worker threads are left out: they vary from run to run and do the same work on both sources.
  - Wall time: `--at-ticks 0` renders, ten interleaved rounds of CTRY then INTRO, archive then `--game`, before then after, timed with `date +%s.%N` around each run; raw times in [`one-tick.csv`](one-tick.csv). The container had a load average near 2 from its own runs.
- **Result**: the split, before. Main-thread Ir for a one-tick CTRY render is 5.32 G from `--game` against 2.04 G from the archive; `decode_res_shapes` takes 3.30 G on the `--game` side, 3.27 G of it in `decode_sod_posed`, decoding all 2,516 shapes, against 0.06 G of decoding (`decode_archive_shapes`, 127 shapes) from the archive. INTRO: 7.87 G against 3.91 G, with 3.30 G in `decode_res_shapes` against 0.16 G of archive decoding; the larger world `--game` builds is most of the rest (below). The device pipelines (`RenderPipelines::build`) cost 1.68 G on every run: CTRY 1.680 G before from `--game` and 1.679 G from the archive, INTRO 1.684 and 1.685 G. The archive's figures come from the after binary, whose archive path decodes and walks as before.

  After, `--game` decodes the shapes its actors draw and those the scenery walk places when every `RES` shape counts as placeable: 155 of 2,516 on CTRY (the archive holds 127) and 683 on INTRO (archive 250). The world takes that walk's placements instead of walking again.

  | Film | Main-thread Ir, `--game` before | `--game` after | archive |
  |---|---|---|---|
  | CTRY | 5.32 G | 2.07 G | 2.04 G |
  | INTRO | 7.87 G | 5.06 G | 3.91 G |

  Of INTRO's remaining 1.15 G, the world build (`build_world_placed` plus the walk) is 2.20 G against 1.52 G, since `--game` places 29,454 static props against the archive's 26,386, and decoding is 0.52 G against 0.16 G: 1.04 G of the 1.15 G; the other 0.1 G was not traced.

  One-tick wall time, median and range over ten runs:

  | Film | `--game` before | `--game` after | archive before | archive after |
  |---|---|---|---|---|
  | CTRY | 0.68 s (0.63–0.76) | 0.42 s (0.39–0.46) | 0.40 s (0.39–0.47) | 0.40 s (0.37–0.47) |
  | INTRO | 1.07 s (0.94–1.20) | 0.82 s (0.71–0.95) | 0.72 s (0.65–0.84) | 0.71 s (0.61–0.84) |

  Every store is byte-identical before and after: CTRY `--game` `7d62c1c93044f095`, archive `68105f7bb763531c`; INTRO `0036939e13ed9520` from both sources; BALLOON `fad572172a2cf156` from both sources.
- **Verdict**: adopted for identical store hashes and the saving: CTRY's `--game` start-up now lies within the archive's run-to-run range (0.39–0.46 s against 0.37–0.47 s), and INTRO's falls by about a quarter. What remains on INTRO is mostly the world the superset's extra shapes place, not overhead of reading `RES\`. Two cases fall back to decoding every shape, as before: a scenery walk that records a stop, which may have been charged for a shape it did not place, and a chosen shape that fails to decode, whose absence could change the walk. Neither was seen: the after binary's one-tick `--game` reports on CTRY, INTRO and BALLOON print 0 skipped and no scenery stop. The load report's model count now counts only the decoded shapes (155, 683 and 616), where it printed 2,516, and its skipped and partial lists leave out shapes nothing places. Parallel decoding was not tried: it would spread the same work over cores rather than remove it.
- **Lives in**: [`research/makeone-exe/superset.md` § 2](../../../research/makeone-exe/superset.md#2-rendering-straight-from-res).
