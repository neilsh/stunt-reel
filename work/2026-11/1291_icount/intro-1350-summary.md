# Instruction counts

## 1350..=1379

Baseline `base`, 3 repeats: whole-run range 7,911,512, outside the allocator 1,708,499.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 10,724,872,416 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 9,900,648,419 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 9,934,230,998 (-790,641,418, -7.3720%), 99.9x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 9,222,662,431 (-677,985,988, -6.8479%), 396.8x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&(u32, u32)>: 252,874,344 -> 36,033,172 (-216,841,172)
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 755,378,878 -> 551,852,943 (-203,525,935)
    * stunt_core::world::mesh::push_prop_mesh: 144,708,418 -> 42,754,259 (-101,954,159)
    * stunt_render::outline::numbered_boundary_edges::<stunt_render::mesh::plan_edges::{closure#2}>: 98,519,803 -> 8,084,007 (-90,435,796)
    * stunt_core::world::assemble::build_world_as: 0 -> 80,422,478 (+80,422,478)
    * stunt_core::world::assemble::build_world: 69,307,654 -> 0 (-69,307,654)
    * <hashbrown::raw::RawTable<((u32, u32), u32)>>::reserve_rehash::<hashbrown::map::make_hasher<(u32, u32), u32, std::hash::random::RandomState>::{closure#0}>: 49,465,035 -> 4,197,027 (-45,268,008)
    * <alloc::vec::Vec<([u32; 3], usize)>>::retain::<stunt_render::outline::numbered_boundary_edges_with_apex<stunt_render::outline::append_outline::{closure#0}>::{closure#1}>: 40,962,563 -> 5,217,422 (-35,745,141)
    * _int_free: 130,393,644 -> 102,346,973 (-28,046,671)
    * stunt_core::world::mesh::build_world_ir_with: 26,134,960 -> 53,061,590 (+26,926,630)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
