# Instruction counts

## 3680..=3709

Baseline `base`, 3 repeats: whole-run range 8,729,931, outside the allocator 4,378,193.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 19,661,155,503 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 18,378,606,275 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 19,664,577,558 (+3,422,055, +0.0174%), 0.4x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 18,354,279,602 (-24,326,673, -0.1324%), 5.6x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 848,108,926 -> 1,503,487,461 (+655,378,535)
    * stunt_core::sod::vm::compute_polygon_normal: 609,367,585 -> 10,953,408 (-598,414,177)
    * stunt_core::sod::decal::is_coplanar_facet: 519,559,201 -> 0 (-519,559,201)
    * <stunt_core::sod::decal::PlaneIndex>::candidates: 0 -> 455,463,939 (+455,463,939)
    * stunt_core::sod::decal::decal_ties: 55,524,799 -> 11,634,042 (-43,890,757)
    * <stunt_core::world::scenery::LodGate as core::hash::Hash>::hash_slice::<std::hash::random::DefaultHasher>: 0 -> 30,647,709 (+30,647,709)
    * stunt_core::sod::decal::identify_coplanar_decals: 47,058,524 -> 17,676,904 (-29,381,620)
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&alloc::vec::Vec<stunt_core::world::scenery::LodGate>>: 44,800,287 -> 16,710,078 (-28,090,209)
    * <std::hash::random::RandomState as core::hash::BuildHasher>::hash_one::<&[i64; 4]>: 0 -> 12,146,320 (+12,146,320)
    * <stunt_core::sod::decal::Facet>::of: 0 -> 11,713,124 (+11,713,124)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
