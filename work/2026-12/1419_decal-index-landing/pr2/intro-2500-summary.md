# Instruction counts

## 2500..=2529

Baseline `base`, 3 repeats: whole-run range 1,602,326, outside the allocator 2,762,030.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 12,824,178,897 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 11,926,093,865 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 12,494,197,548 (-329,981,349, -2.5731%), 205.9x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 11,596,122,227 (-329,971,638, -2.7668%), 119.5x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 724,652,425 -> 506,131,330 (-218,521,095)
    * <stunt_core::sod::decal::PlaneIndex>::candidates: 153,078,183 -> 50,463,197 (-102,614,986)
    * <stunt_core::world::scenery::LodGate as core::hash::Hash>::hash_slice::<std::hash::random::DefaultHasher>: 15,034,825 -> 0 (-15,034,825)
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&alloc::vec::Vec<stunt_core::world::scenery::LodGate>>: 7,981,218 -> 21,794,582 (+13,813,364)
    * stunt_core::sod::decal::identify_coplanar_decals: 9,247,393 -> 5,369,054 (-3,878,339)
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&[i64; 4]>: 3,426,650 -> 0 (-3,426,650)
    * stunt_core::sod::vm::compute_polygon_normal: 4,673,544 -> 2,100,034 (-2,573,510)
    * <hashbrown::map::HashMap<[i64; 4], stunt_core::sod::decal::PlaneCell, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>>::rustc_entry: 0 -> 1,493,928 (+1,493,928)
    * <stunt_core::scene::projection::OpenGates>::new: 12,467,010 -> 11,208,090 (-1,258,920)
    * __memcpy_avx_unaligned_erms: 260,519,354 -> 261,676,329 (+1,156,975)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
