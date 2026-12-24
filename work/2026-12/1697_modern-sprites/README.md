---
title: "Modern look: blend, bloom and soften OP_ANIMATE sprites (explosions, smoke)"
started: 2026-12-03
issue: 1697
outcome: "adopted: in the modern look an OP_ANIMATE sprite is one quad sampling its cel, smoothed, feathered and laid over the scene, its white cores caught by --bloom; Mode 13h and diagnostic unchanged"
---

# Modern look: blend, bloom and soften OP_ANIMATE sprites (explosions, smoke)

In the modern look each `OP_ANIMATE` sprite is one quad that samples its cel from a per-scene atlas, upscaled smoothly, its silhouette feathered and laid over the scene, with a little white on fiery texels so `--bloom` catches the white cores; Neil chose this look (mockup panel 4) on 2026-12-03.
The filter widths, feather and white mix are the `SPRITE_*` constants in `mode13h.wgsl`, for Neil to tune against the pictures in the [journal](journal.md).
Follow-ups: [#1717](https://github.com/neilsh/stunt-reel/issues/1717) (soft depth fade against geometry), [#1718](https://github.com/neilsh/stunt-reel/issues/1718) (cel cross-fade); dynamic lighting from explosions is [#1715](https://github.com/neilsh/stunt-reel/issues/1715).
