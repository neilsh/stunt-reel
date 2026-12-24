# Instruction counts

## 1350..=1379

Baseline `base`, 3 repeats: whole-run range 3,138,072, outside the allocator 3,090,634.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 11,052,415,683 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 10,265,474,558 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 10,752,359,253 (-300,056,430, -2.7148%), 95.6x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 9,968,032,558 (-297,442,000, -2.8975%), 96.2x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 690,285,201 -> 493,290,446 (-196,994,755)
    * <stunt_core::sod::decal::PlaneIndex>::candidates: 138,136,118 -> 45,467,825 (-92,668,293)
    * <stunt_core::world::scenery::LodGate as core::hash::Hash>::hash_slice::<std::hash::random::DefaultHasher>: 15,034,825 -> 0 (-15,034,825)
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&alloc::vec::Vec<stunt_core::world::scenery::LodGate>>: 7,981,218 -> 21,794,582 (+13,813,364)
    * stunt_core::sod::decal::identify_coplanar_decals: 7,675,174 -> 4,650,603 (-3,024,571)
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&[i64; 4]>: 2,932,460 -> 0 (-2,932,460)
    * ???: 4,249,053,249 -> 4,246,195,712 (-2,857,537)
    * stunt_core::sod::vm::compute_polygon_normal: 4,086,434 -> 1,899,938 (-2,186,496)
    * <hashbrown::map::HashMap<[i64; 4], stunt_core::sod::decal::PlaneCell, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>>::rustc_entry: 0 -> 1,316,086 (+1,316,086)
    * <stunt_core::scene::projection::OpenGates>::new: 12,997,482 -> 11,738,562 (-1,258,920)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
