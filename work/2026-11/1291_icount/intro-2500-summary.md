# Instruction counts

## 2500..=2529

Baseline `base`, 3 repeats: whole-run range 26,595,757, outside the allocator 1,128,273.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 11,945,161,984 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 11,033,601,149 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 11,151,724,080 (-793,437,904, -6.6423%), 29.8x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 10,353,711,448 (-679,889,701, -6.1620%), 602.6x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&(u32, u32)>: 255,743,216 -> 38,902,044 (-216,841,172)
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 766,762,957 -> 563,232,127 (-203,530,830)
    * stunt_core::world::mesh::push_prop_mesh: 144,708,418 -> 42,754,259 (-101,954,159)
    * stunt_render::outline::numbered_boundary_edges::<stunt_render::mesh::plan_edges::{closure#2}>: 98,515,274 -> 8,080,581 (-90,434,693)
    * stunt_core::world::assemble::build_world_as: 0 -> 80,422,554 (+80,422,554)
    * stunt_core::world::assemble::build_world: 69,307,745 -> 0 (-69,307,745)
    * <hashbrown::raw::RawTable<((u32, u32), u32)>>::reserve_rehash::<hashbrown::map::make_hasher<(u32, u32), u32, std::hash::random::RandomState>::{closure#0}>: 49,941,176 -> 4,647,944 (-45,293,232)
    * <alloc::vec::Vec<([u32; 3], usize)>>::retain::<stunt_render::outline::numbered_boundary_edges_with_apex<stunt_render::outline::append_outline::{closure#0}>::{closure#1}>: 41,320,350 -> 5,578,986 (-35,741,364)
    * _int_free: 142,224,026 -> 114,170,721 (-28,053,305)
    * stunt_core::world::mesh::build_world_ir_with: 26,148,245 -> 53,102,517 (+26,954,272)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
