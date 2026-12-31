---
title: "fix(render): the classic look draws a grey surface over a truck and smoke"
started: 2026-12-31
issue: 3820
outcome: "Adopted: under the film camera a disc whose rim reaches the eye plane is dropped whole, as PLAYONE does; windstrm-twiste2 ticks 1211, 3246 and 3610 rise from 0.644, 0.476 and 0.275 pixel match to 0.948, 0.917 and 0.768, and no reference film moves."
---

# fix(render): the classic look draws a grey surface over a truck and smoke

[Journal](journal.md).

The cause was not the paint order or a collision bucket, as the tentative plan supposed, but a disc `PLAYONE` does not draw.

Related issues, at the frames they name, render the same as before: `#3839` (`collage5-col5-8` 529, 1057, 1574), `#3878` (`egalloc-egalloc4` 9120) and `#3840`'s `boz-city` 19098.
`#3840`'s `windstrm-twiste2` 3246 is this fault and is fixed here.
