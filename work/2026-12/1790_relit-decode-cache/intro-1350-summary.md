# Instruction counts

## 1350..=1379

Baseline `base`, 3 repeats: whole-run range 12,752,874, outside the allocator 5,619,969.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 30,857,344,005 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 29,019,608,916 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 30,594,314,278 (-263,029,727, -0.8524%), 20.6x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 28,770,696,398 (-248,912,518, -0.8577%), 44.3x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 499,148,658 -> 307,327,973 (-191,820,685)
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32)>: 58,615,642 -> 0 (-58,615,642)
    * <hashbrown::raw::RawTable<(((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32)>>::reserve_rehash::<hashbrown::map::make_hasher<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>::{closure#0}>: 0 -> 14,865,709 (+14,865,709)
    * <hashbrown::map::HashMap<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>>::insert: 0 -> 14,048,373 (+14,048,373)
    * <hashbrown::map::HashMap<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, std::hash::random::RandomState>>::insert: 11,061,045 -> 0 (-11,061,045)
    * <hashbrown::raw::RawTable<(((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32)>>::reserve_rehash::<hashbrown::map::make_hasher<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, std::hash::random::RandomState>::{closure#0}>: 10,294,875 -> 0 (-10,294,875)
    * __memcpy_avx_unaligned_erms: 491,983,677 -> 481,697,838 (-10,285,839)
    * <core::iter::adapters::peekable::Peekable<core::iter::adapters::filter_map::FilterMap<core::slice::iter::Iter<stunt_core::contracts::shape::SodNode>, <stunt_core::contracts::shape::SodModelIr>::meshes::{closure#0}>>>::next_if::<<stunt_render::mesh::GpuModel>::plan::{closure#0}::{closure#0}>: 0 -> 6,972,768 (+6,972,768)
    * <core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::contracts::shape::SodNode>, <stunt_render::mesh::GpuModel>::plan::{closure#0}> as core::iter::traits::iterator::Iterator>::fold::<(), core::iter::traits::iterator::Iterator::for_each::call<core::option::Option<stunt_render::mesh::GpuMeshSlice>, <alloc::vec::Vec<core::option::Option<stunt_render::mesh::GpuMeshSlice>>>::extend_trusted<core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::contracts::shape::SodNode>, <stunt_render::mesh::GpuModel>::plan::{closure#0}>>::{closure#0}>::{closure#0}>: 6,295,584 -> 0 (-6,295,584)
    * <hashbrown::raw::RawTable<((u32, u32), [u32; 3])>>::remove_entry::<hashbrown::map::equivalent_key<(u32, u32), (u32, u32), [u32; 3]>::{closure#0}>: 0 -> 4,981,808 (+4,981,808)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
