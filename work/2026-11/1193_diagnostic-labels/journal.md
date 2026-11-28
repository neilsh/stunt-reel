# Journal

## 2026-11-28: Which string names which prop region

**Question**: which payload region does string `N` of a prop archive's name table name, so a diagnostic label can print `FOKKER DR.1` for shape `0x7F04`?

**Method**: on the unpatched retail build (`mise run cloud-assets -- fetch --replace-unmarked && mise run game-builds`), a short Python script read `<data root>/builds/unpatched/RES/*.RES`: `res_index` at byte 2, `ofs[0]` at byte 4 (the offset count is `ofs[0] / 4 - 1`), strings from `data[ofs[0]..ofs[1]]` split on null bytes.
Then `stuntreel --headless --software-only --look diagnostic --game <data root>/builds/unpatched <data root>/builds/unpatched/VAULT/INTRO.FLM --tick-range 400..=3800 --fps 1 --video intro.mp4`, frames tiled with ffmpeg, on the commit that adds the labels.

**Result**: an archive with `n` offsets has `n - 1` regions (the name table is region 0) and `n - 2` payloads, the regions after the table.
Regions, payloads and strings: `ACTORS.RES` 68, 67 and 68; `STRUCTUR.RES` 153, 152 and 153; `LETTERS.RES` 180, 179 and 180; `MARKERS.RES` 98, 97 and 98; `MILITARY.RES` 87, 86 and 87; `MISCELLA.RES` 83, 82 and 83; `PRODTOOL.RES` 164, 163 and 164; `VEHICLES.RES` 116, 115 and 116; `PLANES.RES` 111, 110 and 56.
Every named archive but `PLANES.RES` has one more string than payloads, which fits string `N` naming region `N`.
String 0 is the category title (`Planes`, `Mammals and Plants`, `Structures`); `PLANES.RES` strings 1 to 4 are `F86 Sabre`, `Hang Glider`, `Fokker DR.1`, `Pitts Special`.
In the video the pink triplane `INTRO.FLM` draws is labelled `FOKKER DR.1` over `PLANES #3`, shape `0x7F04` (item 4, region 3); string 2 (`Hang Glider`) and string 4 (`Pitts Special`) are not a triplane.

**Verdict**: adopted: string `N` names region `N` with the name table as region 0, so item `n` is named by string `n - 1`.
`parse_res` still maps payload `i` (region `i + 1`) to string `i`, one early; that is [#1244](https://github.com/neilsh/stunt-reel/issues/1244).

**Lives in**: [`research/formats/res.md`](../../../research/formats/res.md) section 3.1.
