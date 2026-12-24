---
title: "Which of flat ground and the hill beside it PLAYONE's tree paints later along intro's shore and on land 266"
started: 2026-12-02
issue: 1602
outcome: "answered: PLAYONE paints every flat sea-level patch first (root SP_2NODE ptr), then hills and props in walk order; intro's shore tiles are painted after the hill, so the foot-line hold is wrong over them; renderer change filed as #1603"
---

# Which of flat ground and the hill beside it PLAYONE's tree paints later along intro's shore and on land 266

`PLAYONE`'s tree puts every flat sea-level `MAP.BIN` patch under the root `SP_2NODE`'s `ptr` and paints it before any hill or prop; hills and props follow in the walk's eye-dependent order.
On `land` 266 the hill is painted after the flat patch under its foot, and on `intro` 1090 and 2366 the flat `SCENERY2` tiles under the hills' feet are painted after the hills ([journal](journal.md)).
No render change here.

## Handoff

The renderer change, a foot-line hold over flat patches but not over flat props painted after the hill, is [#1603](https://github.com/neilsh/stunt-reel/issues/1603).
The replay is [`scripts/`](scripts/); each script's docstring gives its command.
