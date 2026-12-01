# Instruction counts

## 3680..=3709

Baseline `base`, 3 repeats: whole-run range 7,804,717, outside the allocator 1,784,563.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 20,222,886,456 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 18,881,806,172 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 19,286,638,369 (-936,248,087, -4.6296%), 120.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 17,941,517,453 (-940,288,719, -4.9799%), 526.9x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 1,464,611,708 -> 829,992,413 (-634,619,295)
    * <stunt_core::sod::decal::PlaneIndex>::candidates: 441,489,810 -> 146,924,324 (-294,565,486)
    * <stunt_core::world::scenery::LodGate as core::hash::Hash>::hash_slice::<std::hash::random::DefaultHasher>: 30,647,709 -> 0 (-30,647,709)
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&alloc::vec::Vec<stunt_core::world::scenery::LodGate>>: 16,710,078 -> 44,800,287 (+28,090,209)
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&[i64; 4]>: 11,758,720 -> 0 (-11,758,720)
    * stunt_core::sod::decal::identify_coplanar_decals: 17,652,096 -> 10,428,069 (-7,224,027)
    * <stunt_core::sod::decal::BoundsGrid>::insert: 0 -> 5,302,096 (+5,302,096)
    * stunt_core::sod::vm::compute_polygon_normal: 10,751,142 -> 6,515,210 (-4,235,932)
    * <hashbrown::map::HashMap<[i64; 4], stunt_core::sod::decal::PlaneCell, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>>::rustc_entry: 0 -> 4,206,666 (+4,206,666)
    * <hashbrown::raw::RawTable<([i64; 4], stunt_core::sod::decal::PlaneCell)>>::reserve_rehash::<hashbrown::map::make_hasher<[i64; 4], stunt_core::sod::decal::PlaneCell, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>::{closure#0}>: 0 -> 3,563,526 (+3,563,526)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
