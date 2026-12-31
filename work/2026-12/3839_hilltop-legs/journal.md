## 2026-12-30: Hilltop draw order

**Question** — Does the walk put hill `0x0213` after the man in COLLAGE5-COL5-8?

**Method** — On `86f137d` with Windows llvmpipe (LLVM 21.1.7), set `$film` to the data root's `corpus/siarchive/Films/MultiFLM/Collage5/col5-8.flm`.
Run `mise run frame -- --film "$film" --ticks 529 --look both --scale 3 --software-only`, repeating for 1057 and 1574.
Run `mise run exe:scene -- walk "$film" --tick 529 --slot 10` and repeat for 1057, then for 1574 with slots 9 and 11 separately.

For the [probe rows and walk excerpts](order.txt), temporarily clone `self.unbaked` instead of taking it in `World::take_mesh`.
In the actor map in [frame.rs](../../../crates/stunt-core/src/scene/frame.rs), use the camera and slot entry from the calculation in `drawn_after` for each shape below.
Print sample tick, shape in hex, DOS position, placement index for `0x0213`, its renderer position, and the corresponding `slot_order` bit.
Append sorted distinct Y values from `placed_position(vertex.position, node.pos, node.base_y)` over the unbaked nodes whose shared mesh has that shape.
Run the frame command with `--ticks 529,530,1057,1058,1574,1575 --scale 1` to cover both the displayed states and the literal samples ([playback.rs](../../../crates/stunt-cli/src/playback.rs) draws tick T from T − 1).

**Result** — In both looks the hill starts at a placement Y of zero and its highest vertex reaches 299.875 m Y up.
At 529 and 1057 slot 10 (`0x3B25`) stands at 300.1886 m.
At 1574 the slot list lacks slot 10 and shows slots 9 (`0x3B14`) and 11 (`0x3A04`) at 300 m.
Each single-slot replay places the hill at step 68198 and the entry at 68199 in leaf `0x8A72`.
The probe returns `Some(false)` for “hill after entry” in both samples of each pair.
Both looks cut off the legs at the three reported ticks ([Modern at 529](images/col5-8-529-hill-86f137d.png)).
The local capture was absent, so the original's appearance comes from [#3839](https://github.com/neilsh/stunt-reel/issues/3839).

**Verdict** — Control under [Option A](https://github.com/neilsh/stunt-reel/issues/3839#issuecomment-8198997820).
The two order calculations agree.
Making painted actors win against nearer props indiscriminately would violate [the nearer-wall test](../../../crates/stunt-render/tests/gpu/draw_order.rs).
No rendering candidate or repin.

**Lives in** — [Actors in the scenery walk](../../../research/playone-exe/scene-walk-actors.md#the-hill-in-collage5-col5-8).
