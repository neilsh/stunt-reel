# Instruction counts

## 2500..=2529

Baseline `base`, 3 repeats: whole-run range 8,018,680, outside the allocator 9,998,680.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 44,222,842,988 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 41,840,507,954 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 44,205,281,739 (-17,561,249, -0.0397%), 2.2x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 41,819,816,734 (-20,691,220, -0.0495%), 2.1x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * floorf: 26,243,526 -> 6,232,146 (-20,011,380)
    * <core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::world::scenery::PartitionStep>, <stunt_core::world::ground_order::GroundOrder>::ranks::{closure#0}> as core::iter::traits::iterator::Iterator>::fold::<(), core::iter::traits::iterator::Iterator::for_each::call<core::option::Option<u16>, <alloc::vec::Vec<core::option::Option<u16>>>::extend_trusted<core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::world::scenery::PartitionStep>, <stunt_core::world::ground_order::GroundOrder>::ranks::{closure#0}>>::{closure#0}>::{closure#0}>: 19,128,840 -> 0 (-19,128,840)
    * <core::hash::BuildHasherDefault<stunt_core::hash::FxHasher> as core::hash::BuildHasher>::hash_one::<&[i64; 4]>: 0 -> 18,074,940 (+18,074,940)
    * <core::hash::BuildHasherDefault<stunt_core::hash::FxHasher> as core::hash::BuildHasher>::hash_one::<&((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32)>: 0 -> 16,875,807 (+16,875,807)
    * ???: 21,627,461,413 -> 21,622,057,976 (-5,403,437)
    * <hashbrown::raw::RawTable<(((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32)>>::reserve_rehash::<hashbrown::map::make_hasher<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, core::hash::BuildHasherDefault<stunt_core::hash::FxHasher>>::{closure#0}>: 15,804,867 -> 10,700,864 (-5,104,003)
    * <hashbrown::map::HashMap<((i64, i64, i64, i32, i32, i32, u8, u8), bool, u32), u32, core::hash::BuildHasherDefault<stunt_core::hash::FxHasher>>>::insert: 15,684,033 -> 12,004,825 (-3,679,208)
    * <stunt_core::sod::decal::PlaneIndex>::candidates: 48,481,787 -> 45,409,291 (-3,072,496)
    * stunt_core::sod::tessellate::decode: 45,860,478 -> 42,870,812 (-2,989,666)
    * _int_malloc: 611,051,273 -> 612,850,638 (+1,799,365)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
