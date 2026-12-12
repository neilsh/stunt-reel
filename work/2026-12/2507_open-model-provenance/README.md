---
title: "Open models: provenance rule, and replace the sand3d tree rows measured off game faces (R2)"
started: 2026-12-12
issue: 2507
outcome: "Trees draw from the parts pack by default and the sand3d tree rows and GLBs are gone (PR 2526); NOTICE.md states the provenance rule and lists the face-derived parts, house, tower and boat values the check found."
---

# Open models: provenance rule, and replace the sand3d tree rows measured off game faces (R2)

Plan: [tentative plan](https://github.com/neilsh/stunt-reel/issues/2507#issuecomment-7644548498); the owner's decisions D1-D3 on the issue (2026-12-12 05:13 UTC).

## Provenance check

Each family's rows were checked for values read from game shapes' faces or vertices, against [the rule](../../../NOTICE.md#game-derived-data).
"DAC-exact" counts colour occurrences whose channels are all multiples of 4, as the palette's 6-bit DAC levels are; an eyedropper on a sheet render lands there too, so it is a signal, not proof.

| Family | Method of the check | What it found | Verdict | Action |
|---|---|---|---|---|
| sand3d `tree` (134 rows) | PR 2436 body, its journal, the how-to's old step | pieces measured off `export-gltf` face dumps | face-derived | rows and GLBs deleted; `parts` draws the ids |
| `parts.toml` (134 rows) | `draft_rows.py` read | `leaf`, `bark`, `pot` from the measured pieces' colours; `trunk` from the lowest foliage piece; `lobes` a count of measured pieces; `species` the old row's kind (78 of 246 colour occurrences DAC-exact, after the 12% olive darkening) | face-derived (colours, trunk); `species` and `lobes` a kind and a count | NOTICE line, owner's D1 |
| sand3d `car` (21 rows) | PR 2431 body (Haiku row params, sheets as its evidence), the how-to's Haiku step (sheet image and docstring); scan: 1 of 15 colours DAC-exact, no fine fractions | styles and colours chosen by eye | clean | none |
| sand3d `house` (67 rows) | project notes of the #2406 P4b thread (export, face dump as box fractions, Sonnet drafts; the PR body says only "read from the game shape's sheet"); scan: 335 of 352 colours DAC-exact | pieces and colours from face dumps, fixed by eye | face-derived | NOTICE line (D2); redraft at its port (#2514) |
| sand3d `tower` (47 rows) | PR 2435 body ("first-draft rows from face dumps", fixes "from the game's faces"); scan: 196 of 196 DAC-exact, 114 three-decimal fractions | pieces and colours from face dumps | face-derived | NOTICE line (D2); redraft at its port (#2514) |
| sand3d `boat` (10 rows) | PR 2441 body ("read the colours off the exported faces"), the thread's dump scripts (per-mesh box fractions, silhouette slices) in project files `2406-boat/scripts/`; scan: 43 of 60 DAC-exact | colours from faces; kind tables drafted beside per-mesh dumps | face-derived (colours, kind tables) | NOTICE line (D2); redraft at its port (#2514) |
| `0x3F53` picnic table | PR 2419: adapted from a Sandflow dataset program | not from the game | clean | none |

## Evidence

Sheets and film frames are PNGs in the project thread (project files `2507-provenance/`), not committed.
The tree sheets show game | sand3d (the old default) | parts (the new default) for all 134 ids, the before column drawn with `data/open/packs/parts.toml` moved aside.
`parts.toml`'s rows and `stunt-gen` are unchanged since the #2449 spike, so its Opus grades stand (131 ok, 3 unsure, 0 wrong; [spike README](../2449_rust-parts-spike/README.md)), as the owner's D1 keeps them.
