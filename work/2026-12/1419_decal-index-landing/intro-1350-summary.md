# Instruction counts

## 1350..=1379

Baseline `base`, 3 repeats: whole-run range 823,739, outside the allocator 1,517,880.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 10,599,974,423 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 9,840,980,870 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 10,595,082,348 (-4,892,075, -0.0462%), 5.9x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 9,828,289,970 (-12,690,900, -0.1290%), 8.4x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 494,157,904 -> 693,315,794 (+199,157,890)
    * stunt_core::sod::vm::compute_polygon_normal: 187,772,465 -> 4,106,426 (-183,666,039)
    * stunt_core::sod::decal::is_coplanar_facet: 168,751,154 -> 0 (-168,751,154)
    * <stunt_core::sod::decal::PlaneIndex>::candidates: 0 -> 139,537,743 (+139,537,743)
    * <stunt_core::world::scenery::LodGate as core::hash::Hash>::hash_slice::<std::hash::random::DefaultHasher>: 0 -> 15,034,825 (+15,034,825)
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&alloc::vec::Vec<stunt_core::world::scenery::LodGate>>: 21,794,582 -> 7,981,218 (-13,813,364)
    * stunt_core::sod::decal::identify_coplanar_decals: 20,465,901 -> 7,521,960 (-12,943,941)
    * <stunt_core::sod::decal::Facet>::of: 0 -> 6,374,646 (+6,374,646)
    * stunt_core::sod::decal::decal_ties: 9,653,016 -> 6,068,784 (-3,584,232)
    * <stunt_core::sod::decal::PlaneIndex>::insert: 0 -> 3,090,040 (+3,090,040)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
