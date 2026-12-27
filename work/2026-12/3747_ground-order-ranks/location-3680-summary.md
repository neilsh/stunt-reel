# Instruction counts

## 3680..=3709

Baseline `base`, 3 repeats: whole-run range 8,025,038, outside the allocator 817,669.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 36,134,059,153 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 33,665,878,207 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 35,941,433,812 (-192,625,341, -0.5331%), 24.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 33,470,759,423 (-195,118,784, -0.5796%), 238.6x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * floorf: 163,695,092 -> 52,749,752 (-110,945,340)
    * <core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::world::scenery::PartitionStep>, <stunt_core::world::ground_order::GroundOrder>::ranks::{closure#0}> as core::iter::traits::iterator::Iterator>::fold::<(), core::iter::traits::iterator::Iterator::for_each::call<core::option::Option<u16>, <alloc::vec::Vec<core::option::Option<u16>>>::extend_trusted<core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::world::scenery::PartitionStep>, <stunt_core::world::ground_order::GroundOrder>::ranks::{closure#0}>>::{closure#0}>::{closure#0}>: 105,859,290 -> 0 (-105,859,290)
    * <core::hash::BuildHasherDefault<stunt_core::hash::FxHasher> as core::hash::BuildHasher>::hash_one::<&[i64; 4]>: 0 -> 22,037,085 (+22,037,085)
    * <core::hash::BuildHasherDefault<stunt_core::hash::FxHasher> as core::hash::BuildHasher>::hash_one::<&((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32)>: 0 -> 9,123,465 (+9,123,465)
    * <stunt_core::sod::decal::PlaneIndex>::candidates: 57,239,976 -> 53,510,714 (-3,729,262)
    * <hashbrown::raw::RawTable<(((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32)>>::reserve_rehash::<hashbrown::map::make_hasher<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, core::hash::BuildHasherDefault<stunt_core::hash::FxHasher>>::{closure#0}>: 8,633,026 -> 6,425,646 (-2,207,380)
    * <hashbrown::map::HashMap<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, core::hash::BuildHasherDefault<stunt_core::hash::FxHasher>>>::insert: 8,414,128 -> 6,353,466 (-2,060,662)
    * <hashbrown::map::HashMap<[i64; 4], stunt_core::sod::decal::PlaneCell, core::hash::BuildHasherDefault<stunt_core::hash::FxHasher>>>::rustc_entry: 1,771,420 -> 0 (-1,771,420)
    * <stunt_core::scene::film::FilmScene>::frame_with: 15,392,610 -> 17,019,300 (+1,626,690)
    * __memcpy_avx_unaligned_erms: 551,123,900 -> 549,646,108 (-1,477,792)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
