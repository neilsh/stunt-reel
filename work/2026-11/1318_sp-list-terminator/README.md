---
title: "SP_LIST walks past its child-list terminator"
started: 2026-11-29
issue: 1318
outcome: "The walker now ends an SP_LIST branch at its terminator; the continuation only re-walked the list's own child, so no placement changed (visits 367,365 to 291,589 on SCENERY.scn)."
---

# SP_LIST walks past its child-list terminator

`SP_LIST` has no `next` field, but the walker used to continue at the word after its `0` terminator, as both corpus `simap.cpp` copies do.
In the retail `SCENERY.scn` that word is one of the list's own children for all 102 reachable lists, so the continuation re-walked a child and added no distinct placement ([journal](journal.md#2026-12-01-continuation-after-an-sp_list-terminator-re-walks-a-child)).

The walker now ends the branch at the terminator, as `SP_LEAF` does, in `crates/stunt-core/src/world/scenery/mod.rs`.
The placement set is unchanged (68,001 with the same filter before and after, byte-identical dumps) and the node visits fall from 367,365 to 291,589.
`scene_tree.py`, which walks PLAYONE's image tree, already ended the branch there.

Whether PLAYONE's own `SP_LIST` handler (image `0x1FD0`) walks on is unread, so the game's behaviour stays open; since the continuation adds no distinct placement, it changes no placement in the retail file ([`scenery.md` § 3](../../../research/formats/auxiliary/scenery.md#3-data-structures--opcode-table)).
`census.py` reproduces the own-child and duplicate checks.
