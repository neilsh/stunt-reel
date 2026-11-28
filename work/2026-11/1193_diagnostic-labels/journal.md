# Journal

## 2026-11-28: Which string names which prop region

**Question**: which payload region does string `N` of a prop archive's name table name, so a diagnostic label can print `FOKKER DR.1` for shape `0x7F04`?

**Method**: on the unpatched retail build (`mise run cloud-assets -- fetch --replace-unmarked && mise run game-builds`), a short Python script read `<data root>/builds/unpatched/RES/*.RES`: `res_index` at byte 2, `ofs[0]` at byte 4 (the table's length gives the offset count), strings from `data[ofs[0]..ofs[1]]` split on null bytes.
Then `stuntreel --headless --software-only --look diagnostic --game <data root>/builds/unpatched <data root>/builds/unpatched/VAULT/INTRO.FLM --tick-range 400..=3800 --fps 1 --video intro.mp4`, frames tiled with ffmpeg, on the commit that adds the labels.

**Result**: payload counts are the offset count minus 2; `ACTORS.RES` 68 payloads and 68 strings, `STRUCTUR.RES` 153 and 153, `PLANES.RES` 111 and 56.
String 0 is the category title (`Planes`, `Mammals and Plants`, `Structures`); `PLANES.RES` strings 1 to 4 are `F86 Sabre`, `Hang Glider`, `Fokker DR.1`, `Pitts Special`.
In the video the pink triplane `INTRO.FLM` draws is labelled `FOKKER DR.1` over `PLANES #3`, shape `0x7F04` (item 4, region 3); string 2 (`Hang Glider`) and string 4 (`Pitts Special`) are not a triplane.

**Verdict**: adopted: string `N` names region `N` with the name table as region 0, so item `n` is named by string `n - 1`.
`parse_res` still maps payload `i` to string `i`, one early; that is filed apart.

**Lives in**: [`research/formats/res.md`](../../../research/formats/res.md) section 3.1.
