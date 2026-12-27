# Instruction counts

## 1350..=1379

Baseline `base`, 3 repeats: whole-run range 6,620,312, outside the allocator 8,061,865.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 34,153,282,164 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 32,137,605,695 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 34,131,208,437 (-22,073,727, -0.0646%), 3.3x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 32,114,509,220 (-23,096,475, -0.0719%), 2.9x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * floorf: 25,987,114 -> 5,975,914 (-20,011,200)
    * <core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::world::scenery::PartitionStep>, <stunt_core::world::ground_order::GroundOrder>::ranks::{closure#0}> as core::iter::traits::iterator::Iterator>::fold::<(), core::iter::traits::iterator::Iterator::for_each::call<core::option::Option<u16>, <alloc::vec::Vec<core::option::Option<u16>>>::extend_trusted<core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::world::scenery::PartitionStep>, <stunt_core::world::ground_order::GroundOrder>::ranks::{closure#0}>>::{closure#0}>::{closure#0}>: 19,128,840 -> 0 (-19,128,840)
    * <core::hash::BuildHasherDefault<stunt_core::hash::FxHasher> as core::hash::BuildHasher>::hash_one::<&((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32)>: 0 -> 15,103,647 (+15,103,647)
    * <core::hash::BuildHasherDefault<stunt_core::hash::FxHasher> as core::hash::BuildHasher>::hash_one::<&[i64; 4]>: 0 -> 13,922,355 (+13,922,355)
    * <hashbrown::raw::RawTable<(((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32)>>::reserve_rehash::<hashbrown::map::make_hasher<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, core::hash::BuildHasherDefault<stunt_core::hash::FxHasher>>::{closure#0}>: 14,110,366 -> 9,442,313 (-4,668,053)
    * <hashbrown::map::HashMap<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, core::hash::BuildHasherDefault<stunt_core::hash::FxHasher>>>::insert: 13,875,915 -> 10,634,161 (-3,241,754)
    * stunt_core::sod::tessellate::decode: 38,246,145 -> 35,553,856 (-2,692,289)
    * <stunt_core::sod::decal::PlaneIndex>::candidates: 37,331,383 -> 34,962,658 (-2,368,725)
    * __memcpy_avx_unaligned_erms: 501,269,778 -> 502,653,021 (+1,383,243)
    * ???: 17,113,402,701 -> 17,114,772,081 (+1,369,380)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
