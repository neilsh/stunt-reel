# Instruction counts

## 3680..=3709

Baseline `steps13`, 2 repeats: whole-run range 641,034, outside the allocator 60,814.

* `steps13` (2 repeats), median, change, multiple of range:
  * whole run: 19,284,266,793 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 17,940,747,546 (+0, +0.0000%), 0.0x the baseline's range
* `head` (2 repeats), median, change, multiple of range:
  * whole run: 19,289,536,720 (+5,269,928, +0.0273%), 8.2x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 17,945,264,917 (+4,517,371, +0.0252%), 74.3x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <hashbrown::map::HashMap<[i64; 4], stunt_core::sod::decal::PlaneCell, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>>::rustc_entry: 0 -> 4,209,468 (+4,209,468)
    * <hashbrown::map::HashMap<[i64; 4], alloc::vec::Vec<usize>, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>>::rustc_entry: 4,206,666 -> 0 (-4,206,666)
    * <hashbrown::raw::RawTable<([i64; 4], stunt_core::sod::decal::PlaneCell)>>::reserve_rehash::<hashbrown::map::make_hasher<[i64; 4], stunt_core::sod::decal::PlaneCell, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>::{closure#0}>: 0 -> 4,031,104 (+4,031,104)
    * <hashbrown::raw::RawTable<([i64; 4], alloc::vec::Vec<usize>)>>::reserve_rehash::<hashbrown::map::make_hasher<[i64; 4], alloc::vec::Vec<usize>, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>::{closure#0}>: 3,563,526 -> 0 (-3,563,526)
    * _int_malloc: 334,600,976 -> 337,147,971 (+2,546,995)
    * <stunt_core::sod::decal::PlaneIndex>::insert: 8,709,296 -> 9,921,396 (+1,212,100)
    * core::ptr::drop_glue::<([i64; 4], stunt_core::sod::decal::PlaneCell)>: 0 -> 1,141,784 (+1,141,784)
    * stunt_core::sod::decal::identify_coplanar_decals: 11,240,074 -> 10,320,299 (-919,775)
    * __memcpy_avx_unaligned_erms: 394,248,387 -> 393,492,172 (-756,215)
    * <stunt_core::sod::decal::PlaneIndex>::candidates: 150,482,900 -> 151,226,164 (+743,264)
    * <stunt_core::sod::decal::BoundsGrid>::insert: 4,620,274 -> 5,302,096 (+681,822)
    * _int_free_merge_chunk: 34,059,826 -> 34,684,770 (+624,944)
    * unlink_chunk.isra.0: 45,401,158 -> 46,025,440 (+624,282)
    * <stunt_core::sod::decal::BoundsIndex>::insert: 0 -> 551,593 (+551,593)
    * <alloc::vec::Vec<[f32; 3]> as core::clone::Clone>::clone: 0 -> 510,983 (+510,983)
    * <stunt_core::sod::decal::BoundsIndex>::extend_candidates: 0 -> 310,001 (+310,001)
    * core::ptr::drop_glue::<stunt_core::sod::decal::PlaneIndex>: 946,605 -> 657,155 (-289,450)
    * <hashbrown::raw::RawTable<([i64; 3], alloc::vec::Vec<usize>)>>::reserve_rehash::<hashbrown::map::make_hasher<[i64; 3], alloc::vec::Vec<usize>, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>::{closure#0}>: 287,294 -> 0 (-287,294)
    * <hashbrown::raw::RawTable<([i64; 3], alloc::vec::Vec<(usize, [i64; 3])>)>>::reserve_rehash::<hashbrown::map::make_hasher<[i64; 3], alloc::vec::Vec<(usize, [i64; 3])>, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>::{closure#0}>: 0 -> 287,294 (+287,294)
    * <alloc::raw_vec::RawVec<(usize, [i64; 3])>>::grow_one: 0 -> 280,512 (+280,512)
    * llvm::SmallPtrSetImplBase::doFind(void const*) const: 27,684,479 -> 27,954,012 (+269,533)
    * <alloc::vec::Vec<u8> as core::clone::Clone>::clone: 0 -> 254,499 (+254,499)
    * <alloc::raw_vec::RawVec<usize>>::grow_one: 2,655,912 -> 2,418,120 (-237,792)
    * _int_free_maybe_consolidate: 12,970,958 -> 13,171,775 (+200,817)
    * _int_free: 193,293,361 -> 193,096,522 (-196,839)
* `boxed` (2 repeats), median, change, multiple of range:
  * whole run: 19,281,406,916 (-2,859,876, -0.0148%), 4.5x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 17,938,329,234 (-2,418,312, -0.0135%), 39.8x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <hashbrown::map::HashMap<[i64; 4], stunt_core::sod::decal::PlaneCell, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>>::rustc_entry: 0 -> 4,206,666 (+4,206,666)
    * <hashbrown::map::HashMap<[i64; 4], alloc::vec::Vec<usize>, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>>::rustc_entry: 4,206,666 -> 0 (-4,206,666)
    * <hashbrown::raw::RawTable<([i64; 4], stunt_core::sod::decal::PlaneCell)>>::reserve_rehash::<hashbrown::map::make_hasher<[i64; 4], stunt_core::sod::decal::PlaneCell, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>::{closure#0}>: 0 -> 3,563,526 (+3,563,526)
    * <hashbrown::raw::RawTable<([i64; 4], alloc::vec::Vec<usize>)>>::reserve_rehash::<hashbrown::map::make_hasher<[i64; 4], alloc::vec::Vec<usize>, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>::{closure#0}>: 3,563,526 -> 0 (-3,563,526)
    * <stunt_core::sod::decal::PlaneIndex>::candidates: 150,482,900 -> 146,924,324 (-3,558,576)
    * _int_malloc: 334,600,976 -> 333,297,975 (-1,303,001)
    * <stunt_core::sod::decal::PlaneIndex>::insert: 8,709,296 -> 9,795,908 (+1,086,612)
    * core::ptr::drop_glue::<([i64; 4], stunt_core::sod::decal::PlaneCell)>: 0 -> 978,672 (+978,672)
    * stunt_core::sod::decal::identify_coplanar_decals: 11,240,074 -> 10,428,069 (-812,005)
    * <stunt_core::sod::decal::BoundsGrid>::insert: 4,620,274 -> 5,302,096 (+681,822)
    * __memcpy_avx_unaligned_erms: 394,248,387 -> 393,570,274 (-678,113)
    * <stunt_core::sod::decal::BoundsIndex>::insert: 0 -> 551,593 (+551,593)
    * <alloc::vec::Vec<[f32; 3]> as core::clone::Clone>::clone: 0 -> 510,983 (+510,983)
    * llvm::GenericCycleInfo<llvm::GenericSSAContext<llvm::MachineFunction> >::getCycle(llvm::MachineBasicBlock const*) const: 9,839,813 -> 9,342,414 (-497,399)
    * <stunt_core::sod::decal::BoundsIndex>::extend_candidates: 0 -> 475,509 (+475,509)
    * unlink_chunk.isra.0: 45,401,158 -> 44,979,154 (-422,004)
    * _int_free_merge_chunk: 34,059,826 -> 34,476,701 (+416,875)
    * llvm::SmallPtrSetImplBase::insert_imp_big(void const*): 55,919,748 -> 55,528,181 (-391,567)
    * ???: 5,410,069,129 -> 5,409,734,631 (-334,498)
    * core::ptr::drop_glue::<stunt_core::sod::decal::PlaneIndex>: 946,605 -> 657,155 (-289,450)
    * <hashbrown::raw::RawTable<([i64; 3], alloc::vec::Vec<usize>)>>::reserve_rehash::<hashbrown::map::make_hasher<[i64; 3], alloc::vec::Vec<usize>, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>::{closure#0}>: 287,294 -> 0 (-287,294)
    * <hashbrown::raw::RawTable<([i64; 3], alloc::vec::Vec<(usize, [i64; 3])>)>>::reserve_rehash::<hashbrown::map::make_hasher<[i64; 3], alloc::vec::Vec<(usize, [i64; 3])>, core::hash::BuildHasherDefault<stunt_core::sod::decal::FxHasher>>::{closure#0}>: 0 -> 287,294 (+287,294)
    * <alloc::raw_vec::RawVec<(usize, [i64; 3])>>::grow_one: 0 -> 280,512 (+280,512)
    * llvm::SmallPtrSetImplBase::doFind(void const*) const: 27,684,479 -> 27,424,676 (-259,803)
    * <alloc::vec::Vec<u8> as core::clone::Clone>::clone: 0 -> 254,499 (+254,499)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
