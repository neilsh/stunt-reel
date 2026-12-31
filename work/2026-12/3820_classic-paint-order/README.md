---
title: "fix(render): the classic look draws a grey surface over a truck and smoke"
started: 2026-12-31
issue: 3820
outcome: ""
---

# fix(render): the classic look draws a grey surface over a truck and smoke

[Journal](journal.md).

The cause was not the paint order or a collision bucket, as the tentative plan supposed, but a disc `PLAYONE` does not draw.

Related issues, at the frames they name, render the same as before: `#3839` (`collage5-col5-8` 529, 1057, 1574), `#3878` (`egalloc-egalloc4` 9120) and `#3840`'s `boz-city` 19098.
`#3840`'s `windstrm-twiste2` 3246 is this fault and is fixed here.
