# Instruction counts

## 2500..=2529

Baseline `base`, 3 repeats: whole-run range 4,199,086, outside the allocator 430,061.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 12,207,931,955 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 11,348,676,803 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 12,199,998,273 (-7,933,682, -0.0650%), 1.9x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 11,333,432,550 (-15,244,253, -0.1343%), 35.4x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 506,995,103 -> 727,680,103 (+220,685,000)
    * stunt_core::sod::vm::compute_polygon_normal: 211,747,712 -> 4,693,536 (-207,054,176)
    * stunt_core::sod::decal::is_coplanar_facet: 186,508,753 -> 0 (-186,508,753)
    * <stunt_core::sod::decal::PlaneIndex>::candidates: 0 -> 154,414,216 (+154,414,216)
    * <stunt_core::world::scenery::LodGate as core::hash::Hash>::hash_slice::<std::hash::random::DefaultHasher>: 0 -> 15,034,825 (+15,034,825)
    * stunt_core::sod::decal::identify_coplanar_decals: 23,653,286 -> 9,063,323 (-14,589,963)
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&alloc::vec::Vec<stunt_core::world::scenery::LodGate>>: 21,794,582 -> 7,981,218 (-13,813,364)
    * <stunt_core::sod::decal::Facet>::of: 0 -> 6,974,250 (+6,974,250)
    * stunt_core::sod::decal::decal_ties: 10,157,860 -> 6,106,715 (-4,051,145)
    * <stunt_core::sod::decal::PlaneIndex>::insert: 0 -> 3,523,750 (+3,523,750)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
