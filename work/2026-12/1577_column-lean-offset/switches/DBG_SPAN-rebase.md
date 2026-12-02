# #1499's DBG_SPAN on 6055472

`git apply` takes [`DBG_SPAN.diff`](../../1499_edge-coverage/switches/DBG_SPAN.diff)'s `gouraud.rs` and `mode13h.wgsl` hunks as they are and its `tessellate.rs` hunks once [`DBG_FACE_ID.diff`](../../1499_edge-coverage/switches/DBG_FACE_ID.diff) is applied, all but one: the `DBG_SPAN_FLAT` branch, added by hand as the `else if` after the `ir.gouraud.push` of a Gouraud polygon in `process_polygon_batch`, as the diff writes it.
`tessellate.rs` builds the IR of the shapes the renderer decodes per frame; at `bomb` 1585 no prop pixel came from a walked polygon ([`raw/kind-bomb-1585.txt`](../raw/kind-bomb-1585.txt)), so on this tree the world's props are drawn without the walk.
