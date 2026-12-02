# Journal: MAKEONE archive stability and the archive stem

## 2026-12-02: MAKEONE writes the same archive on every run for nine retail films

- **Question**: is a `.ALL` that `MAKEONE` makes from one `.FLM` byte-stable across runs for films other than `BALLOON` ([`driving.md`](../../../research/makeone-exe/driving.md) open question 2)?
- **Method**: `mise run make-all -- --film corpus/stuntisl/VAULT/<FILM>.FLM --out <dir>` at `cb08b02` in a cloud session (dosbox-automation 0.85.1, the `archive` CPU profile), on the default game root; every run's `meta.json` names the Patch #3 build's `MAKEONE.EXE` (sha256 `426111d9…`, the `makeone_sha256` column).
  Each of the nine retail films in `stuntisl/VAULT` other than `BALLOON` ran twice, each run on a fresh stage; `CTRY` ran three times.
  [`archives.csv`](archives.csv) holds each run's `meta.json` fields: sizes, sha256s, wall seconds and whether `MAKEONE` returned to DOS.
- **Result**: every film's runs wrote one sha256 each, and all 19 runs returned to DOS (no MAKEONE hang).

  | Film | `.FLM` bytes | `.ALL` bytes | sha256 (first 12) | Runs |
  |---|---|---|---|---|
  | `BOMB` | 34,668 | 193,799 | `b1a48485d817` | 2 |
  | `CTRY` | 5,639 | 126,328 | `cb58d95b72f0` | 3 |
  | `HIGHWAY` | 31,969 | 182,962 | `8ab1acb31d2d` | 2 |
  | `INTRO` | 77,985 | 375,425 | `2dc8f6281989` | 2 |
  | `LAND` | 16,034 | 127,690 | `342003624122` | 2 |
  | `LOCATION` | 43,592 | 990,628 | `4a427bdda8f0` | 2 |
  | `PLANES` | 6,538 | 635,646 | `65dc4963549a` | 2 |
  | `TOD` | 12,120 | 49,732 | `2d6e06aaac57` | 2 |
  | `TRAINTNL` | 28,517 | 109,062 | `a649413eafce` | 2 |

  Wall time was 22.4 to 52.6 s per run (`LOCATION` the longest).
  The six films with a `manifests/all/vault-<film>.toml` record (`BOMB`, `CTRY`, `INTRO`, `LAND`, `LOCATION`, `TRAINTNL`) have that record's `all_bytes` and `all_sha256`, from an earlier `make-all` on the same `makeone_sha256`.
  `CTRY` and `INTRO` match the sizes [`patch3.md`](../../../research/playone-exe/patch3.md) § 3 records for the patched `MAKEONE`.
  `TRAINTNL` is 109,062 bytes here against 107,816 in [`driving.md`](../../../research/makeone-exe/driving.md) § 7, a DOSBox-X run whose build that section does not record; the cause of the gap was not looked into.
- **Verdict**: control.
  On one build and emulator, each of these nine films gave one archive; the unpatched `MAKEONE` was not repeated here.
- **Lives in**: [`driving.md`](../../../research/makeone-exe/driving.md) § 10.

## 2026-12-02: PLAYONE refuses a film whose archive has another stem

- **Question**: does `PLAYONE` need the archive's stem to equal the film's ([`driving.md`](../../../research/makeone-exe/driving.md) open question 6)?
  [`film-load.md`](../../../research/playone-exe/film-load.md) § 1 reads statically that the load puts `.ALL` in place of the chosen film's extension and shows `"That film does not have a matching .ALL file."` when that file does not open.
- **Method**: [`stem_test.py`](stem_test.py) at `cb08b02`, run as `mise exec -- uv run python stem_test.py <out>` in a cloud session (dosbox-automation 0.85.1, the `capture` CPU profile).
  It stages the demo's `CTRY.FLM` and `CTRY.ALL` with the unpatched build's engine files (`PLAYONE.EXE` sha256 `3c93493c…`, sound samples kept), renames them per arm, presses the usual film keys (first letter, Down, Enter) and, 700 frames after the keys, reads the film clock `DS:0x4896` twice 140 frames apart, then dumps the page at `A000:0000`, recording its sha256 and writing it as a PNG (not committed: it is a picture of the game's screen).
  One run per arm; [`stem-results.json`](stem-results.json) holds the output.
- **Result**:

  | Arm | `VAULT` | Film clock | Distinct page indices | Page sha256 (first 12) | Screen, read from the PNG |
  |---|---|---|---|---|---|
  | control | `CTRY.ALL`, `CTRY.FLM` | 502, then 602 | 48 | `2cb299faac9e` | the film playing |
  | archive renamed | `CTRX.ALL`, `CTRY.FLM` | 0, then 0 | 6 | `e5b51bba6ea2` | a box reading "That film does not have a matching .ALL file." with OK |
  | pair renamed | `XTRY.ALL`, `XTRY.FLM` | 502, then 602 | 48 | `2cb299faac9e` | the film playing; the same page as the control |

- **Verdict**: control.
  On the unpatched `PLAYONE`, with `CTRY` and one wrong stem, the archive's stem had to equal the `.FLM`'s; the pair's original name was not needed, since `XTRY` renamed together played the same page as the control.
  The Patch #3 `PLAYONE` was not run; [`film-load.md`](../../../research/playone-exe/film-load.md) § 1 reads the unpatched code.
  This confirms [`film-load.md`](../../../research/playone-exe/film-load.md) § 1 in a run.
- **Lives in**: [`driving.md`](../../../research/makeone-exe/driving.md) § 10.
