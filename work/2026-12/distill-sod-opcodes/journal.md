# Journal: distilling `sod-opcodes.md`

The superseded results of [`sod-opcodes.md`](../../../research/formats/sod-opcodes.md) as of commit `aea6cb7`, moved here verbatim when the note was distilled to current truth.
Only relative link paths changed; a section number in the moved text names a section of the note as it stood at `aea6cb7` (`git show aea6cb7:research/formats/sod-opcodes.md`).
Each entry is dated by the commit that first wrote its text.

## 2026-11-11: `PERFDISK` left the operand-order disagreements

From section 3.1 of the note, written by #388 ([`272_generator-model-frame`](../../2026-11/272_generator-model-frame/)):

`PERFDISK` (`0x010E`) left this table: si-tools read one radius and an orientation register where § 1 had two radii, and the handler `0xA040` bears it out, with the radius second and the axis register third ([`sod-vm-perfdisk.md`](../../../research/playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc)).

**Lives in** [`sod-opcodes.md` § 1](../../../research/formats/sod-opcodes.md#1-the-authoritative-107-opcode-reference-table--fmt-sod-opcodes), row 30, and its Ruled out.

## 2026-11-24: `SORTON` left the operand-order disagreements

From section 3.1 of the note, written by #1069 ([`1030_close-shape-order`](../../2026-11/1030_close-shape-order/)):

`SORTON` (`0x018C`) left it too: si-tools read a block size and two skipped words where § 1 had a plane and two offsets, and the handler `0x9183` reads `first, second, flag` and orders the two branches by the facing flag `flag` ([`sod-vm-facing.md`](../../../research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)).

**Lives in** [`sod-opcodes.md` § 2.5](../../../research/formats/sod-opcodes.md#25-bsp-sorting--two-sided-visibility-logic--fmt-sod-ifvis) and its Ruled out.

## 2026-11-30: si-tools' icosahedron sphere, no longer built

From section 3.2 of the note, written by #1426 ([`1166_sphere-disc`](../../2026-11/1166_sphere-disc/)) over the icosahedron text first written here on 2026-10-24:

* `SPHERE` is a 12-vertex, 20-triangle icosahedron at exactly `1.0 × radius`, radius used raw (not multiplied by the shape scale), vertices `centre + trunc(v · radius)`.
  `vm.rs` no longer builds one: `PLAYONE` draws the sphere as a screen disc, which the renderer reproduces ([`sod-vm-screen-shapes.md`](../../../research/playone-exe/sod-vm-screen-shapes.md#op_sphere-the-screen-disc)).

**Lives in** [`sod-opcodes.md`](../../../research/formats/sod-opcodes.md) Ruled out.
