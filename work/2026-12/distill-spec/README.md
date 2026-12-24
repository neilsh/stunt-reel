---
title: "Distill docs/SPEC.md"
started: 2026-12-21
outcome: "No dated narrative to move; wording tightened, the rasterizer exceptions listed by ADR, and two repeated ADR links made reference definitions, bringing the page under its budget"
---
# Distill `SPEC.md`

[`docs/SPEC.md`](../../../docs/SPEC.md) was 22,042 bytes, over its 20,480-byte budget (`mise run doc-health`, 2026-12-21), having grown back after the [November distillation](../../2026-11/distill-spec/README.md).
The daily gardening routine distilled it:

- it held no dated round, session log or superseded result, so this folder has no `journal.md`;
- every heading, anchor and tier tag is unchanged, since `doc_anchors.py`, `formats_docs/tiers.py` and the site's tier badges read them, and the tier definitions keep their meaning;
- the **No CPU Software Rasterizer** line lists its `PLAYONE`-following exceptions one per ADR;
- the two ADR links the page repeated (0054, 0066) became reference definitions;
- the G05 row's note that `crates/stunt-gltf` replaced the Python exporter joined `[I6]`'s line on the retired glTF tier, and G07's acceptance names the `[I6]` thresholds for its two `i6_gate` booleans instead of repeating them;
- the remaining prose was tightened sentence by sentence; every link target on the old page is still on it.

The page is normative and undated: each sentence is a rule that code comments, ADRs and tests cite, and several ADRs amend its lines by name.
Cutting to three quarters of the budget (15 KB) would mean moving invariants out of the specification, so it stops just under 20 KB.
