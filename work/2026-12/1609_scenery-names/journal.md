# Journal

## 2026-12-02: the SODParse scenery headers name every scenery item

`[Supported Inference]` for the id-to-name mapping (community labels checked against the archives, not the game's own names), 2026-12-02, read on the local-windows data root through a read-only folder link from a cloud thread; item counts read in the cloud session from the retail `corpus/stuntisl/RES`.

**Sources searched.**
- `corpus/siarchive/Developer/SODParse/Fragment/scenery1.h` to `scenery6.h`: one `#define <name> (0x00NNN)` per item, keyed by the full shape id (`res_index << 8 | item`), so `0x0398` is `SCENERY2.RES` item `0x98`, region #151.
  The folder's unsigned `README.TXT` says the headers "contain the correct names for all of the objects in the scenery resources"; SODParse is credited to Chris Phillips in [`NOTICE.md`](../../../NOTICE.md).
- `Developer/FreeFlight/SIDATA/MAP.3DS`: its 113 strings are material names (`color__14`) or binary, no object names.
- `Developer/FreeFlight/src/`: no scenery names found by reading its 19 files' identifiers and strings.
- Retail `STUNT.EXE`, unpacked with `python/scripts/unlzexe.py`: `strings -n 5` gives 945 strings, none a scenery name (a name under 5 characters or stored in another form would be missed); scenery is not offered in the Set Designer ([`res.md` § 3.1](../../../research/formats/res.md#31-name-table-layout-prop-archives-vs-scenery-archives)).

**Numbering check.**
Each header's ids run without gaps from `0x__01` to its archive's `item_count`, one name per id (`grep -o '0x00[0-9A-Fa-f]*' | sort -u`), and the counts equal the retail archives' `item_count` byte (offset 3):

| File | Header ids | `item_count` |
|---|---|---:|
| `SCENERY1` | `0x0201`–`0x02FE`, 254 | 254 |
| `SCENERY2` | `0x0301`–`0x03FE`, 254 | 254 |
| `SCENERY3` | `0x0401`–`0x04FA`, 250 | 250 |
| `SCENERY4` | `0x0501`–`0x05FC`, 252 | 252 |
| `SCENERY5` | `0x0601`–`0x06FF`, 255 | 255 |
| `SCENERY6` | `0x0701`–`0x07EF`, 239 | 239 |

The OP_TAP hills of [`scenery.md` § 3.3](../../../research/formats/auxiliary/scenery.md) land on hill names: `0x0202`–`0x0208` are `_8hill1`–`_8hill7` and `0x0402`–`0x0408` are `hill27b`–`hill35d`; § 3.3's non-OP_TAP exception `0x0401` is `hill27a`.
These 14 ids and the gap-free counts support the numbering; nothing here proves the labels are the developers' own.

**The 31 top-40 rows** (`grep -i "(0x0<id>)" scenery*.h`):
`0x0398` `fields13`, `0x039E` `fields7`, `0x03A0` `fields9`, `0x06DC` `troadvm2`, `0x0395` `fields10`, `0x074B` `virun4`, `0x06C9` `tpark1`, `0x020D` `ajsrunw2`, `0x0370` `farm1g`, `0x0672` `tcourt1`, `0x0479` `knyn1`, `0x0393` `field3`, `0x074C` `virun5`, `0x064A` `sppkg`, `0x03C1` `firg4`, `0x048A` `knyn18`, `0x047E` `knyn12`, `0x07C1` `z_200b`, `0x048C` `knyn19`, `0x072B` `untwr`, `0x03C0` `firg3`, `0x03E4` `harb1a`, `0x0670` `tchch1`, `0x07C0` `z_200a`, `0x0676` `thall1`, `0x074A` `virun3`, `0x0265` `bbfield`, `0x0209` `airplant`, `0x02A1` `boulder2`, `0x067D` `thse12`, `0x049B` `knyn8`.
Every one of the 31 has a name.

**NOTICE.** The 31 identifiers are quoted from cited community research, credited to SODParse's author under [`NOTICE.md` § Third-party material and credits](../../../NOTICE.md#third-party-material-and-credits), and hold no game bytes; the full id-to-name list stays out of the repository, like the generated catalog.
