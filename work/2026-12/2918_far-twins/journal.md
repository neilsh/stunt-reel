# Far-twins journal

## 2026-12-22: which shape each far stand-in replaces

- **Question**: which finer shapes does each `SP_1NODE` stand-in replace, and which open models do not match them?
- **Method**: `mise run far-shapes` on the kit's `PLAYONE.EXE` (`mise run public-assets -- fetch`, unpacked by `stunt_reel.unlzexe`, tree at `scene_tree.TREE_IMAGE_OFFSET`), from a branch off [`7d69c3e`](https://github.com/neilsh/stunt-reel/commit/7d69c3e5cb608b278cfb575075c20740cde79961).
  For each node with a non-zero `obj`, the walk of its `next` branch collects the first shapes met, stopping at an `SP_LEAF` or at a nested `SP_1NODE` with its own shape, and the sets are compared over all the nodes naming that `obj`.
  Models are the winners of the default pack order, checked by `tests/test_far_shapes.py`.
- **Result** ([`data/open/far-shapes.csv`](../../../data/open/far-shapes.csv)): 856 stand-ins; 584 `one` (one finer shape at one place), 40 `copies`, 211 `group`, 16 `varies` (nodes disagree), 5 `none`.
  Under the pair and group rules 357 ids do not match: 246 one-to-one pairs that draw another model, 34 that differ by seed alone and 77 group stand-ins of no member's family.
  62 one-to-one pairs hold an id with no prop row, each listed in `data/open/skip.toml` or `hills.toml`.
- **Looked at**: the 30 flat-tile pairs the [plan](https://github.com/neilsh/stunt-reel/issues/2918#issuecomment-7935796465) lists, on one top-view sheet of game and open near and far shapes.
  16 are waived (the same ground with fewer or simpler markings, the game's own far shape on the same ground, or, for `0x0524`, the same road and median without the thin moss shoulders).
  14 stay in `[todo]`: `0x04EA`, `0x04EE`, `0x04F2` and `0x055B` draw a round bend for an angled road, `0x054F` and `0x0554` lose the road surface, `0x0521`, `0x0525` and `0x0532` lose their median, `0x0531` shortens it, `0x06CA` draws a darker grass, `0x055F` and `0x056D` draw edge lines where our near road draws a dashed centre line, and `0x07B5` does not match `0x07B6`, whose near model is mirrored against the game's shape (so the near row is the one to fix).
- **Group waivers**: the 54 rest on the plan's look at all 77 group stand-ins beside the game's shapes, at [`5dae8ac`](https://github.com/neilsh/stunt-reel/commit/5dae8acc5406b848aeeea4915c23ba69139d4b19) ([plan](https://github.com/neilsh/stunt-reel/issues/2918#issuecomment-7935796465)); this entry did not repeat it.
  The families named in their reasons are those of our models for the replaced ids.
- **Owners**: each open issue the plan's text search named was read for whether its scope changes the far row or redraws the near one; otherwise the id is under #2918.
- **Verdict**: adopted.
- **Lives in**: [`scenery.md` § 3.1](../../../research/formats/auxiliary/scenery.md), [`data/open/rules/far-twins/README.md`](../../../data/open/rules/far-twins/README.md).
