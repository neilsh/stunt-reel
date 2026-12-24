# Instruction counts

## 2500..=2529

Baseline `base`, 3 repeats: whole-run range 3,453,434, outside the allocator 1,155,853.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 34,027,549,978 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 32,124,361,050 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 33,762,620,348 (-264,929,630, -0.7786%), 76.7x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 31,868,872,036 (-255,489,014, -0.7953%), 221.0x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 512,088,543 -> 306,084,398 (-206,004,145)
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32)>: 62,973,450 -> 0 (-62,973,450)
    * <hashbrown::raw::RawTable<(((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32)>>::reserve_rehash::<hashbrown::map::make_hasher<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>::{closure#0}>: 0 -> 15,962,150 (+15,962,150)
    * <hashbrown::map::HashMap<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>>::insert: 0 -> 15,046,920 (+15,046,920)
    * <hashbrown::map::HashMap<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, std::hash::random::RandomState>>::insert: 11,917,231 -> 0 (-11,917,231)
    * <hashbrown::raw::RawTable<(((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32)>>::reserve_rehash::<hashbrown::map::make_hasher<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, std::hash::random::RandomState>::{closure#0}>: 11,241,244 -> 0 (-11,241,244)
    * <stunt_render::paint::PaintOrder>::of: 0 -> 8,048,192 (+8,048,192)
    * <stunt_render::mesh::GpuModel>::plan: 52,840,148 -> 44,888,393 (-7,951,755)
    * <core::iter::adapters::peekable::Peekable<core::iter::adapters::filter_map::FilterMap<core::slice::iter::Iter<stunt_core::contracts::shape::SodNode>, <stunt_core::contracts::shape::SodModelIr>::meshes::{closure#0}>>>::next_if::<<stunt_render::mesh::GpuModel>::plan::{closure#0}::{closure#0}>: 0 -> 7,182,904 (+7,182,904)
    * <core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::contracts::shape::SodNode>, <stunt_render::mesh::GpuModel>::plan::{closure#0}> as core::iter::traits::iterator::Iterator>::fold::<(), core::iter::traits::iterator::Iterator::for_each::call<core::option::Option<stunt_render::mesh::GpuMeshSlice>, <alloc::vec::Vec<core::option::Option<stunt_render::mesh::GpuMeshSlice>>>::extend_trusted<core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::contracts::shape::SodNode>, <stunt_render::mesh::GpuModel>::plan::{closure#0}>>::{closure#0}>::{closure#0}>: 6,480,436 -> 0 (-6,480,436)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
