# Instruction counts

## 3680..=3709

Baseline `base`, 3 repeats: whole-run range 5,325,009, outside the allocator 7,697,233.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 42,242,195,249 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 39,865,866,774 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 42,031,821,904 (-210,373,345, -0.4980%), 39.5x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 39,665,439,416 (-200,427,358, -0.5028%), 26.0x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 782,552,237 -> 620,162,092 (-162,390,145)
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32)>: 49,921,196 -> 0 (-49,921,196)
    * <hashbrown::raw::RawTable<(((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32)>>::reserve_rehash::<hashbrown::map::make_hasher<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>::{closure#0}>: 0 -> 13,645,024 (+13,645,024)
    * <hashbrown::map::HashMap<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>>::insert: 0 -> 12,538,116 (+12,538,116)
    * <core::iter::adapters::peekable::Peekable<core::iter::adapters::filter_map::FilterMap<core::slice::iter::Iter<stunt_core::contracts::shape::SodNode>, <stunt_core::contracts::shape::SodModelIr>::meshes::{closure#0}>>>::next_if::<<stunt_render::mesh::GpuModel>::plan::{closure#0}::{closure#0}>: 0 -> 11,690,410 (+11,690,410)
    * <core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::contracts::shape::SodNode>, <stunt_render::mesh::GpuModel>::plan::{closure#0}> as core::iter::traits::iterator::Iterator>::fold::<(), core::iter::traits::iterator::Iterator::for_each::call<core::option::Option<stunt_render::mesh::GpuMeshSlice>, <alloc::vec::Vec<core::option::Option<stunt_render::mesh::GpuMeshSlice>>>::extend_trusted<core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::contracts::shape::SodNode>, <stunt_render::mesh::GpuModel>::plan::{closure#0}>>::{closure#0}>::{closure#0}>: 10,701,854 -> 0 (-10,701,854)
    * <hashbrown::raw::RawTable<(((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32)>>::reserve_rehash::<hashbrown::map::make_hasher<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, std::hash::random::RandomState>::{closure#0}>: 10,215,250 -> 0 (-10,215,250)
    * <hashbrown::map::HashMap<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, std::hash::random::RandomState>>::insert: 9,561,102 -> 0 (-9,561,102)
    * __memcpy_avx_unaligned_erms: 564,740,249 -> 555,274,762 (-9,465,487)
    * ???: 16,306,360,072 -> 16,300,187,132 (-6,172,940)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
