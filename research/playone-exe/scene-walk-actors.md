---
summary: "How the scenery walk places actors among world objects: one actor queue split by plane nodes, each entry drawn beside its `SP_LEAF`'s object or inside its display list, checked on CTRY and INTRO."
sidebar_label: "Actors in the scenery walk"
---
# `PLAYONE.EXE`: Actors in the Scenery Walk

`[Established]` for the instruction sequences, static, read from the unpatched load image `build/re/playone.img` with `mise run re-tool` (2026-11-18, [#680](https://github.com/neilsh/stunt-reel/issues/680)); nothing here has been run, except what § 7 and [The barrel in CITY](#the-barrel-in-city) record.
The walk's node layouts are [`scenery.md`](../formats/auxiliary/scenery.md)'s and its dispatch tables are in [`lod.md` § 1.1](lod.md#11-it-is-the-sp_1node-handler-and-obj-is-a-far-stand-in).

## 1. The Pending List

The actor queue `0x1A90` and the shadow queue `0x19FC` ([`actor-shadow.md`](actor-shadow.md#1-the-scene-walk-queues-a-shadow)) both end at `0x1AD8`, which takes a 16-byte entry from the arena pointer `DGROUP:0x22D2` and pushes it onto one list headed at `DGROUP:0x4F00` (`0x1B02..0x1B09`).
They write no `DGROUP:0x2346` head.
The scene walk `0x1DD5` clears `0x4F00` (`0x1DFA`) and sets `0x22D2` to `0x4A00` (`0x1E00`) before its slot loop.

| Entry offset | Holds |
|---|---|
| `+0x0` | next entry; the left child once `0x1B8C` sorts the list |
| `+0x2` | right child, once `0x1B8C` sorts the list ([`actor-shadow.md`](actor-shadow.md#1-the-scene-walk-queues-a-shadow)) |
| `+0x4` | the slot record |
| `+0x6`, `+0x8`, `+0xA` | the view-space point after `0x1B0C` (`DX`, `BP`, `DI`); `+0xA` is the depth word the sort compares |
| `+0xC` | extent: shape header word 4 shifted right by header byte 8, plus 1 |
| `+0xE` | scale byte (`CH` from `0x1B0C`) |
| `+0xF` | `AL` from `0x1B0C` (shape header byte 9), with bit `0x80` set by the actor queue (`0x1AD6`) |

After the loop, `0x1E3C` loads `DI = [0x4F00]` and starts the scenery walk at `SS:0` (`0x1E82`, `jmp [bx+0x554]`).
`DI` is the pending list, handed from node to node.

Before an actor is queued, `0x31CF` shifts its 16.16 eye-relative position down by `s`, one more than the bit length of the largest high word, `0824:06B0` (image `0x88F0`) returns each view row's 32-bit sum, of which the queue keeps the high word, and [`0x1B0C`](memory-map-main.md) takes the gap `scale_index + s - 16` (`[Established]`, static).
A negative gap shifts the three words down by it and culls at the shape's own exponent, `scale_byte = scale_index` (`0x1B15..0x1B21`).
So a shape whose `bounding_size` is 0 is kept only while its origin is inside the frustum.
The renderer applies the cull to actors in the parity look under the film's camera ([`world/actor_cull.rs`](../../crates/stunt-core/src/world/actor_cull.rs)).
_Source: [the actor cull applied](../../work/2026-12/3410_actor-cull/journal.md#2026-12-24-the-actor-cull)._

## 2. How Each Node Passes It On

| Node | Handler | What happens to the list |
|---|---|---|
| `SP_POS`, `SP_POSXZ` | `0x1E89`, `0x1EA8` | passed on unchanged |
| `SP_2NODE` | `0x1EC0` | the first child is walked with an empty list; the second gets the list |
| `SP_XPLANE`, `SP_ZPLANE` | `0x1EF2`, `0x1EF6` | split by the high word of the slot's `x` (`+6`) or `z` (`+0xE`) against the plane `[bp+6]` at the accumulated position: a slot whose extent `+0xC` lies wholly on one side goes to that side's list; a slot the plane cuts goes to its centre's side when its probe recorded one bucket (word `+0x1C` nonzero, byte `+0x1D` zero), else to the eye's side. The side away from the eye is walked first with its list, then the eye's side with its own |
| `SP_HSLOPE`, `SP_VSLOPE` | `0x200B`, `0x2059` | split the same way by the slot's centre alone, no extent |
| `SP_1NODE` | `0x20A7`, `0x2121` | near: carried to `next`; far (`0x2152`): drawn by `0x1B8C` after the stand-in; culled (`0x2149`): drawn by `0x1B8C` |
| `SP_LEAF` | `0x220B` | no object (`0x2211`) or culled (`0x226E`): drawn by `0x1B8C`. Else per entry (`0x228F..0x22EC`): if the slot's `+0x18` is this node, pushed onto the head `0x2346 + [slot+0x1C]`, or if `+0x1A` is, onto `0x2346 + [slot+0x1D]`; otherwise compared with the object's own depth word, scales aligned: a larger depth goes to `0x232E`, drawn by `0x1B8C` before the object (`0x22EE..0x22FA`), the rest to `0x2330`, drawn after it (`0x2354`) |
| `SP_GROUND`, `SP_GLEAF`, `SP_LIST` | `0x2360`, `0x23BF`, `0x1FD0` | not drawn: a ground-leaf chain returns at its end and `SP_LIST` walks each child with an empty list |

The split lists are `DGROUP:0x232E` (child `+2`) and `DGROUP:0x2330` (child `+4`).
`SP_1NODE` rejects its own box, extent word `+4`, against the view before it measures the distance (`0x20A7..0x2120`); an `SP_1NODE` reached as the near child of another is entered at `0x2121` and keeps the depth already measured.
`SP_LEAF` queues its object's origin, with the shape's ground offset applied, through `0x31CF` and `0x1B0C` as an actor's is (`0x2220..0x226A`).
`0x1B8C` sorts a list into the tree of [`actor-shadow.md`](actor-shadow.md#1-the-scene-walk-queues-a-shadow) and draws it, so the entry sort there is also the list draw of the `SP_1NODE` and `SP_LEAF` handlers.
`SP_LEAF` draws an entry whose depth word exceeds the object's before the object, and the sort draws the larger depth first, so both read a larger depth word as farther.
The cull `0x1B0C` confirms the sign: it rejects a point whose depth word plus half its scaled extent is negative, behind the eye (`0x1B3C..0x1B3E`), so the depth word grows away from the eye (`[Established]`, static, [§ 6](#6-intro-tick-1398)).

In the image's tree the list never reaches the nodes that would drop it (`[Established]`, static, for the image's tree): a scratch walk that hands the list on as the table does reaches 496 `SP_LEAF` and 866 `SP_1NODE` nodes with it, and no `SP_GROUND`, `SP_GLEAF` or `SP_LIST` node.

**The order of a list.**
`0x1AD8` pushes each entry onto the head, so the list starts with the highest slot.
Each plane, slope and drawn leaf that splits a list pushes onto the head of the list it chooses, so each part comes out reversed.
`0x1B8C` takes the first entry as the root and inserts the rest in list order: an entry farther than a node goes to its right, else to its left, the depths compared at the coarser of the two scale bytes, and the draw takes the right subtree, the node, then the left.
So of two entries at one depth the one met later in the list is drawn afterwards, and the comparison is not transitive across scale bytes.
The list-order, `SP_1NODE` and `SP_LEAF` statements above are read statically from the image and not watched live (`[Established]`, static).
_Source: [actors painted in the walk's order](../../work/2026-12/3411_actor-paint-order/journal.md#2026-12-24-actors-painted-in-the-walks-order)._

So an actor is ordered against world objects by the scenery's partition planes, the eye's side last; against the object of the leaf it reaches, by depth; and after a far `SP_1NODE`'s stand-in.
No step compares it with an object of another leaf by distance.
_Source: [the actor queue's entries, read statically](../../work/2026-11/680_actor-buckets/journal.md#2026-11-18-where-the-actor-queues-entries-go-read-statically)._

## 3. Buckets

The probe `0x240A` ([`actor-shadow.md`](actor-shadow.md#3-where-the-plane-and-height-come-from), run for slots with `SIF_MOVES`) zeroes the word at slot `+0x1C` (`0x2417`).
Its per-object routine `0x26D0` stores the object node at `DGROUP:0x233A` (`0x2730`) and clears the byte `DGROUP:0x226A` (`0x275A`) before walking the object's collision boxes.
A box that passes `0x3047` with code word `+0xE` from 1 to 7 records `w = 2 × code` (`0x2A2D..0x2A56`), once per object (`0x226A`):

* when the word at `+0x1C` is zero, into it, so `+0x1C = w` and `+0x1D = 0`, with the node at `+0x18`;
* else into the byte `+0x1D`, with the node at `+0x1A`, so a third object overwrites the second.

Code 8 is the box top that sets `+0x20/+0x22`, and a code above 8 points at a nested box list (`0x29C5..0x2A0B`).
A slot without `SIF_MOVES` is never probed, so its `+0x1C` keeps what it held, zero in the load image's records.

At that object's `SP_LEAF` the entry goes onto the head `DGROUP:0x2346 + w`.
The object's display list then draws the head where it runs `OP_IPG` type 4 with operand `w` (`0xB54C`, [`sod-vm-generators.md`](sod-vm-generators.md)): `0x1B75` takes the head, leaving it 0, and sorts and draws the list with `0x1B8C`.
So an actor with a bucket is painted among that object's own polygons, at the place the object's author put the bucket.
A linear disassembly of `0x0000..0xD510` finds four references to `0x2346`: the two pushes (`0x22A8`, `0x22B8`), the test at `0xB557` and the take at `0x1B7F`; none clears the heads at the frame start, so an entry pushed to a head that the object's display list does not reach stays there.
_Source: [the actor queue's entries, read statically](../../work/2026-11/680_actor-buckets/journal.md#2026-11-18-where-the-actor-queues-entries-go-read-statically)._

## 4. `CTRY` Tick 871

`[Bounded Observation]`, one frame of one film, replayed statically: the slot and eye positions from `CTRY.FLM` at tick 871 walked through the image's tree as § 2's handlers split the list (`0x1EF2`, `0x200B`, `0x2059`); nothing was run in the game.
The explosion is slot 11 (shape `0x0107`, [`sod-animate.md`](sod-animate.md)), and its entry's extent is `([es:4] >> [es:8]) + 1` (`0x1AF3..0x1AFE`), 17 for `MODEL_0107.SOD`, since the loaded segment is the `.SOD` file two bytes on.

| Object | Leaf | Place in the walk |
|---|---|---|
| Tower, shape `0x03DD` at `(−3191, 0, 2485)` and `(−3191, 0, 2491)` | `0x7C14` | far side (`x < −3188`) of the `SP_XPLANE` at `0x7BBE`, walked before the eye's side |
| Explosion, slot 11 at `(−3192.7, −1.9, 2489.4)` | `0x7BE0` | its centre is on the far side of `0x7BBE`, but its extent crosses that plane and four others on its path, so with no bucket it goes to each one's eye's side; it reaches `0x7BE0` with the larger depth (22.5 m against 10.4 m) and is drawn before the object |
| Foreground hill, shape `0x0262` at `(−3180, 0, 2488)` | `0x7BE0` | drawn after the explosion |

`mise run exe:scene -- walk corpus/stisldem/VAULT/CTRY.FLM --tick 871 --slot 11` reproduces this replay: it samples the film with `stuntreel film-slots`, reads the extent from the shapes' headers and walks the image's tree with `scene_tree.walk_slot`, which splits the entry as § 2's handlers do.
It reports leaf `0x7BE0`, the five cutting planes above, each sent to the eye's side, and the five `SP_1NODE` nodes on the path, taken as near.
It also reports five slope nodes (`0x0622`, `0x062C`, `0x5126`, `0x75DE`, `0x75E8`, each split by the slot's centre) and five plane nodes whose planes the extent clears (`0x77C4`, `0x77E4`, `0x7A4C`, `0x7A54`, `0x7BAE`).
Without `--slot` it prints each slot's DOS-axes position, shape and extent, and the eye and look target.
The draw order it prints around the explosion is the `0x03DD` tower twice, shape `0x060A` at `(−3156, 0, 2482)` in leaf `0x7BF6`, the explosion, then the hill; `0x060A` has depth −12.2 m, behind the eye.
It prints each step's view depth, taken along the eye-to-target axis at the shape's origin without its ground offset: 22.5 m for the explosion, 10.4 m for the hill and 21.7 and 20.7 m for the two towers.
The handler compares a plane at the high word of the eye plus the high word of the negated eye plus the node's sum (`0x1F05..0x1F0D`, with the walk's start at `0x1E43..0x1E7E`), which is one metre below the sum for an eye with a fractional part; the command prints the sum (`x = −3188` for `0x7BBE`) and compares at the lower value.

So the replay gives tower, explosion, hill, the order the capture shows (over the tower, under the hill).
The plane `x = −3188` separates the tower from the explosion; the hill is ordered against it by the depth compare of the leaf both reach, not by a plane.
The hill's place rests on § 2's reading that a larger depth word is farther.
The two shapes are named the tower and the hill by their place in the picture.
The replay assumes slot 11 recorded no bucket: with one, a plane its extent crosses sends it to its centre's side (§ 2), and it reaches leaf `0x7C14` instead.
`MODEL_0262.SOD` has a collision-box list and `MODEL_03DD.SOD` none.
_Source: [the CTRY tick 871 explosion replayed](../../work/2026-11/721_ctry-871-replay/journal.md#2026-11-18-the-ctry-tick-871-explosion-replayed-through-the-images-tree)._

`PlacementRecords::slot_order` ([`world/slot_order.rs`](../../crates/stunt-core/src/world/slot_order.rs)) orders an entry against the world's placement records by their partition steps, without walking the tree: a record's path agrees with the entry's down to the node where they part, whose walk order decides, and a record at the end of the entry's path is its leaf, ordered by depth, or a stand-in, drawn before it.
From `SCENERY.scn` at tick 871 it gives the same order: the towers and `0x060A` before the explosion, the hill after (`[Bounded Observation]`, one frame).
_Source: [the Rust walk at CTRY tick 871](../../work/2026-11/737_sprite-partition-order/journal.md#2026-11-20-the-rust-walk-at-ctry-tick-871)._

## 5. Which Shapes Carry Buckets

`[Bounded Observation]`, one static census of the game's own shapes: the 2,516 shapes of the stock `RES` files (`SUPERSET.ALL`; FreeFlight's six `SCENERY*.RES` are byte-identical to the game's), every box their collision lists reach, nested lists included, read as the probe's object walk `0x2886..0x289E` reads them (record types and sizes: the tables at `DGROUP:0x09FC` in [`memory-map.md`](memory-map.md); each record's words: [`sod.md` § 2.3](../formats/sod.md#23-collision-list)); nothing was run.
The list starts at the shape segment's word `+0xA`, the `.SOD` header's `collision_meta` ([`sod.md`](../formats/sod.md)), an offset that counts from two bytes before the file's first byte: read so, all 1,279 lists end at a type word `0xFFFF`; read as a file offset, none does.
Types 0 and 4 (12 bytes) lead to a nested list at `+0xA` when that word is nonzero (`0x2922`, `0x295D`, `0x2AD3`, `0x2B0E`); type 2 (16 bytes) carries § 3's code word at `+0xE`.
A code records only in the walk's first context, the table `0x09FC` (`0x2979`).
The walk holds the actor's own collision list in `DI` (`0x285B`): when the actor's shape has none, a nested list is walked in that context once its object record overlaps the actor's extent (`0x290A`, `0x29B6`, `0x2ABB`; then `0x2955`, `0x2A0C`, `0x2B06`); when it has one, a nested list is walked through the actor's records instead (tables `0x0A02`, `0x0A08`, `0x0A0E`), which skip an actor box coded 1 to 8 (`0x2B31`, `0x2D05`), every actor box met by an object record of type 4 (`0x2CFA`) and every actor record of type 4 (`0x2CF6`), and return to `0x09FC` on the object's nested list only after an actor record passes the overlap test (`0x2BD9`, `0x2CA2`, `0x2DAA`, `0x2E74`, `0x2F3A`).
So the census counts the codes an actor with no collision list can reach; 68 of the 83 coded shapes have a coded box in the top list itself, and the other 15 only in nested lists.

| Shapes | Count |
|---|---|
| With a collision list | 1,279 |
| With a box coded 1 to 7 | 83, every one with a code-1 box; codes 2 to 7 in 32, 21, 12, 8, 4 and 2 |
| Whose traced display list runs `OP_IPG` type 4 with `w` for each of its codes, and with no other `w` | 75 |
| With a code whose `w` no `OP_IPG` type 4 in the shape's bytes carries | 8: `0x024A` (`w` 2 and 4), `0x02DE` (6 and 8), and `0x03FD`, `0x3F08`, `0x3F18`, `0x3F1E`, `0x3F24` and `0x4059` (2) |
| With an `OP_IPG` type 4 and no box coded 1 to 7 | 0 |

The traced display list is the path `stuntreel sod-trace` walks; a branch it does not take is not checked.
The image's scenery tree places 72 of the 83 at an `SP_LEAF`, `0x024A`, `0x02DE` and `0x03FD` among them (846 of its 68,035 distinct leaf placements).
An actor whose probe records one of those three shapes' missing `w` goes onto a head that shape's display list does not take (§ 3).
_Source: [the collision-code census](../../work/2026-11/721_ctry-871-replay/journal.md#2026-11-18-which-stock-shapes-carry-buckets-counted-statically)._

## 6. `INTRO` Tick 1398

`[Bounded Observation]` for the leaf, one frame of one film replayed statically as in § 4; `[Established]`, static, for where the depth word comes from.
The explosion is slot 15 (shape `0x0105`) and the dark vehicle drawn beside it is slot 12 (shape `0x4150`), named by their place in the picture.
Their entries, and those of the triplane `0x7F04` (slot 10) and the second `0x4150` (slot 13), take one path to leaf `0x5FD8`: five slopes split by the centre and nine planes their extents clear, none cutting them.
So they share that leaf's pending list, and the entry sort `0x1B8C` orders them by the depth word, the larger first (§ 2); no plane decides.
`mise run exe:scene -- walk corpus/stisldem/VAULT/INTRO.FLM --tick 1398 --slot 15` (and `--slot 12`, `10`, `13`) reproduces it, with view depths 56.6 m for the vehicle, 55.8 m for the explosion, 53.4 m for the triplane and 52.9 m for slot 13, so the sort draws the vehicle, then the explosion, then the other two: the explosion over the vehicle, as the capture shows.

The depth word is the slot's own position: the actor queue `0x1A90` subtracts the eye `0x2A68` from the slot's `+4..+0xE` (`0x1A91..0x1AB7`), normalises the difference (`0x31CF`) and turns it by the view matrix `0x80C0` (`0x1AC4`), leaving the depth in `DI`, which the cull `0x1B0C` only shifts to align scales (`0x1B1D`).
No header word but `[es:4]`, `[es:8]` and `[es:9]` is read between them, so the shape's ground offset, which the renderer takes out of an actor's model matrix ([`projection.rs`](../../crates/stunt-core/src/scene/projection.rs) `lifted`), does not move the point the sort compares.
_Source: [the `INTRO` tick 1398 entries replayed through the walk](../../work/2026-11/819_actor-slot-depth/journal.md#2026-11-22-the-intro-tick-1398-entries-replayed-through-the-walk)._

Outside the film's camera or the Mode 13h look, `stunt-render` orders a 3D actor against a placed sprite by the two slots' view depths taken at `ActorDraw::position`, the slot's position, the nearer actor after the sprite; it took them at the model matrix's origin before, which the explosion's ground offset puts 4.0 m below its slot, and so drew the vehicle over the explosion at this frame.
Taking the slots' positions puts the explosion over the vehicle, as the capture does, and raised `INTRO` (evidence-backed, adopted; one run on one GPU; the other six reference films did not move a scored frame).
_Source: [actors and placed sprites by their slots' depth](../../work/2026-11/819_actor-slot-depth/journal.md#2026-11-22-actors-and-placed-sprites-by-their-slots-depth)._

## 7. The Unit a Close Actor Is Drawn In

A negative gap (§ 1) means the distance would give a finer register unit than the shape's own, `2^(1 − scale_index)` m, and `PLAYONE` keeps the shape's (`[Established]`, static, for `0x1B15..0x1B21`).
That is an actor whose largest coordinate from the eye is under 1,024 m at `scale_index` 4, or 512 m at 5.
The renderer takes the facing verdicts of an actor of a game shape in that unit in every look under the film's camera.
In the parity look it draws such an actor's corners where `PLAYONE`'s registers put them: it replays the shape's register tape, the program the facing verdicts already run, with `PLAYONE`'s own draw matrix and draws each corner of a polygon, pen line or dot at its register plus origin, then cuts at the eye as for any actor.
The draw matrix is `V · R`, `V` the zoomed view matrix from the view slot's angle words and lens ([`lod.md` § 2.2](lod.md#22-how-the-lens-scales-the-projection)) and `R` the actor's from its own ([`light.md` § 1.3](light.md#13-a-rotated-actor-is-lit-by-r--l)); the origin is turned by `V`.
A matrix rounded from floats instead cannot be used where the camera looks straight along an axis: an entry is then 1.0, or 32768, which no 16-bit word holds, while `PLAYONE`'s sines stop at 32767 and its products floor.
A corner the tape does not model (an `OP_TAP`, quad or `ROT*` point), and every corner of a draw no slot turns or no view slot's words drive, keep the expected floors of [`sod-vm.md`](sod-vm.md#vector-accumulator); a disc stays at its decoded place, as it has no floors.

`PLAYONE` queues a world object through the same `0x1B0C` (§ 2); the renderer leaves world props on the distance's unit, a known departure.
A close prop's error from that is about `2^(8 − scale_index) / d` pixels at `d` metres (worked out, not measured).
`[Bounded Observation]`, lavapipe, the trial that planned this ([#3662](https://github.com/neilsh/stunt-reel/issues/3662)): holding world props to their shape's unit moved no film mean of `land`, `ctry`, `bomb` or `intro` by more than 0.0001 SSIM, and 4 frames fell by over 0.005 (`ctry` 1003, 914 and 881, `land` 749).

`[Bounded Observation]`, `egalloc`'s `EGALLOC5.FLM`, DOSBox-X, Patch #3, plan `actor-registers`, film ticks 7290 to 7343, the two copies of the tunnel `0x7E14` (scale index 5) at slots 7 and 8, 18 draws:

* The two copies' draw matrices are turned opposite ways and come in the same order on every page.
* Their origin words are (10, 11, 11) in 1/16 m, the shape's own unit.
* The order is slot 7, then slot 8, as the renderer's is: of two entries at one depth, the one met later in the list is drawn afterwards (§ 2).
  The run that planned #3639 [reported](https://github.com/neilsh/stunt-reel/issues/3639) the slots; the plan captures none.
* A replay of the shape's vector program from those words gives all 169 registers and all 184 facing flags ([replayed on the issue](https://github.com/neilsh/stunt-reel/issues/3639); the replay script was not kept).

The two faults [#3639](https://github.com/neilsh/stunt-reel/issues/3639) recorded were this unit, not paint order.
`twars2-b`'s ground sheet `0x5F7B` (scale index 4, unit 12.5 cm, the eye about 20 cm above it; `[Supported Inference]`, read from the code, not traced) ended 8 to 10 rows from the capture's far edge; in its unit the 43 pages of the fault go from 0.9424 to 0.9682 of equal palette indices, none worse.
The unit alone fixed `egalloc5`'s tunnel only partly: ticks 7150 to 7920 went from 0.8377 to 0.8560, 47 pages up and 23 down by more than 0.001.
Cutting the actor at the eye before it is snapped then takes those ticks to 0.938 ([`truncated-vertices.md` § 2](../parity/drawing/truncated-vertices.md#2-the-slide-plane)).
`PLAYONE` also clips in whole numbers, which the renderer does not.
Pages outside the faults move both ways: every community film measured rose in mean SSIM, but 212 of `twars2-b`'s 1,312 scored pages lose over 0.01.
Under the expected floors, a black seam one row high and about 39 pixels long opened between ground sheets on tick 892 (ticks 1717 and 2718 look alike, not scored): each vertex was moved by an average, so neighbouring sheets need not meet.
On whole-number corners it closes: `[Bounded Observation]`, lavapipe, tick 892 goes from 0.982 to 0.997 of equal palette indices, the 43 pages of the fault from 0.9682 to 0.9710, and `egalloc5`'s ticks 7150 to 7920 from 0.970 (`main` at `f8dd37b`, the eye cut and later changes included) to 0.977, 48 pages up and 15 down by more than 0.001; no reference film's SSIM falls below its pin.
_Source: [close actors drawn in their shape's unit](../../work/2026-12/3639_actor-register-unit/journal.md#2026-12-26-close-actors-drawn-in-their-shapes-unit), [on whole-number corners](../../work/2026-12/3694_actor-whole-corners/journal.md#2026-12-27-close-coarse-actors-drawn-on-whole-number-corners)._

## The hill in COLLAGE5-COL5-8

[Bounded Observation] At ticks 529 and 1057 the walk replay draws hill `0x0213` at leaf `0x8A72` immediately before slot 10 (`0x3B25`).
The placement origin is at zero, but its mesh rises to 299.875 m, below the slot origin at 300.1886 m (Y up).
At 1574 slot 10 is absent.
The replay puts the hill before each of slots 9 (`0x3B14`) and 11 (`0x3A04`), both at 300 m.
`PlacementRecords::slot_order` agrees in each case.

The man's legs disappear into the hill in both looks at these ticks.
The port uses the walk to order painted actors against one another, but still tests them against world props by depth ([ADR 0081](../../docs/adr/0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md), [ADR 0085](../../docs/adr/0085-the-modern-look-paints-actors-in-the-games-order.md)).
The replay predicts draw order without identifying which fragments the original draws.
_Source: [Hilltop draw order](../../work/2026-12/3839_hilltop-legs/journal.md#2026-12-30-hilltop-draw-order)._

## The barrel in CITY

`[Bounded Observation]` At scene tick 19098 of `boz-city`, the moving enclosure (slot 31, `0x3E3A`) and barrel (slot 32, `0x3F4A`) reach leaf `0x0DB0`.
In the port's ordinary list the barrel paints first, with depth 1934 against the enclosure's −1005 at exponent 12.
With the island loaded, the port's box probe logs code 2 for the enclosure immediately after logging the leaf's object `0x02DA`, suggesting that placement as the source.
It reports no box hit for the barrel.
Both actors have collision lists of their own, so the [port's probe](../../crates/stunt-core/src/world/probe.rs) skips nested lists and the overlap log cannot establish the game's final bucket words.
The traced display list has `OP_IPG` type 4 with the matching operand 4 at shape offset `0x037E` between polygon commands.
_Source: [The enclosure hits code 2 in the port probe](../../work/2026-12/3840_barrel-order/journal.md#2026-12-31-the-enclosure-hits-code-2-in-the-port-probe)._

`[Bounded Observation]` Watched on DOSBox-X (Patch #3, one run, film ticks 19047 to 19105 for the frames quoted), `PLAYONE` does that.
The probe records `w = 4` at node `0x0DB0` for the enclosure, and no bucket write or push is seen for the barrel.
At the leaf both of the enclosure's entries, its shadow's and its own, go onto head `0x2346 + 4`.
In the frame at 19047 an `IPG` handler runs with that head filled, at the position of `0x02DA`'s `OP_IPG` type 4 operand 4 (`0x037E`; the shape is matched by instruction positions, not bytes).
Each quoted frame takes the head and draws shadow then enclosure, and the barrel is drawn after them.
`[Supported Inference]` So the wall is painted among the object's polygons and the barrel over it; those polygons were not watched.
_Source: [The live run takes the enclosure inside object 0x02DA](../../work/2026-12/3840_barrel-order/journal.md#2026-12-31-the-live-run-takes-the-enclosure-inside-object-0x02da)._

`[Bounded Observation]` The port now paints the enclosure at that leaf, before the barrel, and the barrel shows whole as in the capture in both looks (lavapipe, this one frame).
_Source: [The enclosure takes its place at the leaf](../../work/2026-12/3840_barrel-order/journal.md#2027-01-01-the-enclosure-takes-its-place-at-the-leaf)._

## Ruled out

* **A single-bucket plane split separates the enclosure and barrel in CITY at 19098.**
  Neither extent crosses a plane on the traced path ([probe](../../work/2026-12/3840_barrel-order/journal.md#2026-12-31-the-enclosure-hits-code-2-in-the-port-probe)).

* **The actor queue inserts into a `DGROUP:0x2346` head** (the lead of [`sod-animate.md` § Open questions](sod-animate.md#open-questions)): it pushes onto `0x4F00`; an entry reaches a head only at the `SP_LEAF` its probe recorded (§ 1, § 3) ([the static read](../../work/2026-11/680_actor-buckets/journal.md#2026-11-18-where-the-actor-queues-entries-go-read-statically)).
* **A world prop painted over a 3D actor at `TRAINTNL` 1189 because the renderer depth-tests actors against props** ([#1691](https://github.com/neilsh/stunt-reel/issues/1691)): `mise run exe:scene -- walk` draws the tunnel portal `0x05F2` three steps before the biplane, and no actor fragment on that frame loses the depth test to a world prop; the portal shows only where our biplane draws no fragment, so walking actors against props would not change those pixels ([journal](../../work/2026-12/1691_traintnl-prop-over-plane/journal.md#2026-12-03-the-prop-shows-where-our-plane-draws-nothing-not-over-a-nearer-fragment)).

* **Whole-number registers lose `land` 0.030 of SSIM** (an earlier trial): it replayed the at-rest shape's tape for corners decoded in the actor's pose, shuffling them; a corner is now replayed by the tape of its own decode ([plan](https://github.com/neilsh/stunt-reel/issues/3662#issuecomment-8099964527)).

* **Flooring the object's offset to whole register units before `V` turns it** draws close coarse actors worse: `twars2-b` tick 892 falls from 0.9966 to 0.9701 of equal palette indices and the 43 pages of #3639 from 0.9710 to 0.9676 (`[Bounded Observation]`, lavapipe; [journal](../../work/2026-12/3694_actor-whole-corners/journal.md#2026-12-27-close-coarse-actors-drawn-on-whole-number-corners)).

* **A collision bucket behind `windstrm-twiste2`'s cloud painting over the trees** ([#3820](https://github.com/neilsh/stunt-reel/issues/3820)): the cloud's slot has no `SIF_MOVES` and its word `+0x1C` reads 0 at the plane split, and `PLAYONE` draws it last, as our walk does; the difference is its discs (`[Bounded Observation]`, one frame watched on DOSBox-X; [journal](../../work/2026-12/3820_classic-paint-order/journal.md#2026-12-31-the-grey-surface-is-a-cloud-disc-playone-drops)).

## Open questions

* **Slot 11's bucket at tick 871.**
  § 4 assumes no bucket; whether slot 11 is probed and records one at `0x0262`'s leaf, which would send it to leaf `0x7C14`, is not read.
* **The three tree shapes without a matching bucket.**
  Whether an actor's probe ever records `0x024A`'s, `0x02DE`'s or `0x03FD`'s missing `w` (§ 5), and which object's display list then takes that head, is not read.
* **Buckets beyond the stock shapes and the traced path.**
  § 5 leaves out the shapes of `corpus/siarchive` beyond FreeFlight, which only `local-windows` holds, and the display-list branches `sod-trace` does not take.
* **Actors against props in the renderer.**
  Under the film's camera the parity and Modern looks paint actors over each other ([ADR 0085](../../docs/adr/0085-the-modern-look-paints-actors-in-the-games-order.md)), and place `OP_ANIMATE` sprites among them, in the walk's order ([ADR 0081](../../docs/adr/0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md), [`world/actor_walk.rs`](../../crates/stunt-core/src/world/actor_walk.rs)); 3D actors stay depth-tested against props.
  The port gives a bucketed actor its place at the leaf among the actors, not among the object's polygons (§ 3), and draws shadows before every actor; a giant one goes at its place among the props ([`actor-shadow.md` § 1](actor-shadow.md#1-the-scene-walk-queues-a-shadow)).
* **Live check.**
  § 7 sees one tie drawn in a steady order; no breakpoint has confirmed a plane split at run time; a bucket push and take were watched once ([The barrel in CITY](#the-barrel-in-city)).
