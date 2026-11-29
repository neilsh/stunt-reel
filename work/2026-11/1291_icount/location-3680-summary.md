# Instruction counts

## 3680..=3709

Baseline `base`, 3 repeats: whole-run range 5,839,467, outside the allocator 2,166,354.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 27,084,073,661 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 25,534,953,827 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 20,735,627,473 (-6,348,446,188, -23.4398%), 1087.2x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 19,494,812,611 (-6,040,141,216, -23.6544%), 2788.2x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&(u32, u32)>: 2,169,575,817 -> 129,673,771 (-2,039,902,046)
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 2,992,677,359 -> 991,044,533 (-2,001,632,826)
    * stunt_render::outline::numbered_boundary_edges::<stunt_render::mesh::plan_edges::{closure#2}>: 755,451,713 -> 40,147,911 (-715,303,802)
    * stunt_core::world::mesh::push_prop_mesh: 963,177,842 -> 292,567,481 (-670,610,361)
    * stunt_core::world::assemble::build_world_as: 0 -> 452,162,474 (+452,162,474)
    * <hashbrown::raw::RawTable<((u32, u32), u32)>>::reserve_rehash::<hashbrown::map::make_hasher<(u32, u32), u32, std::hash::random::RandomState>::{closure#0}>: 445,073,509 -> 25,667,889 (-419,405,620)
    * stunt_core::world::assemble::build_world: 373,472,812 -> 0 (-373,472,812)
    * <alloc::vec::Vec<([u32; 3], usize)>>::retain::<stunt_render::outline::numbered_boundary_edges_with_apex<stunt_render::outline::append_outline::{closure#0}>::{closure#1}>: 305,431,259 -> 22,852,395 (-282,578,864)
    * stunt_core::world::mesh::build_world_ir_with: 50,870,859 -> 228,888,162 (+178,017,303)
    * _int_malloc: 380,865,304 -> 301,367,945 (-79,497,359)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
