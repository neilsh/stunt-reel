# Journal: open-model meshes mark night-lit faces and place lamps

## 2026-12-12: the colours of the stock shapes' dots

- **Question**: which palette entries do the stock shapes' `OP_DOT` dots use, so open-model lamps can name a usual range?
- **Method**: [`dot_census.rs`](dot_census.rs) at `main` `8ae595c` decodes every chunk of the patched retail build's `RES/*.RES` (`mise run cloud-assets -- fetch corpus-patched-retail`) with `decode_sod` in lenient mode (one walk at rest, so an untaken branch arm is missed, as in [#2394's opcode census](../2394_shape-packs/opcode-census.txt)), takes each line corner with a zero vector to its other end (a zero-length line, which an `OP_DOT` is) as a dot's, and counts each entry's shapes and dots (a dot is four corners; two dots at one point weld, so dot counts are a floor).
  Raw output: [`dot-census.txt`](dot-census.txt).
- **Result**: 2,457 shapes decode; 192 have dots, the count #2394's census gives for `DOT`.
  Of 2,035 dots, 1,306 (64%) are in entries 216-223, the entries that keep full brightness at night; 218 alone has 757 dots in 83 shapes.
  95 dots, in at most 28 shapes (each entry counts its shapes apart), are in 213-214, the entries that switch to their night colours, so a few stock lamps are night-lit, not always-lit.
  The rest are spread over scene entries (3-205) and 215, 239.
  The walk sees 14 shapes with faces in 213-214, fewer than the 43 the 2026-12-11 opcode scan counted, which read every `COLOR` operand, taken or not.
- **Verdict**: adopted as the census `LAMP_ENTRIES` (216-223) cites: the usual range, not a rule, so nothing rejects a lamp outside it.
- **Lives in**: [`research/playone-exe/sod-vm-lines.md` § Dots](../../../research/playone-exe/sod-vm-lines.md#dots-dot).
