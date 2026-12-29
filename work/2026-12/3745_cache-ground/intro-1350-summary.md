# Instruction counts

## 1350..=1379

Baseline `base`, 3 repeats: whole-run range 1,813,842, outside the allocator 1,134,910.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 34,661,125,608 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 32,599,335,303 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 34,660,477,692 (-647,916, -0.0019%), 0.4x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 32,598,840,647 (-494,656, -0.0015%), 0.4x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * ???: 17,350,250,058 -> 17,352,265,885 (+2,015,827)
    * <alloc::vec::Vec<u32> as alloc::vec::spec_from_iter::SpecFromIter<u32, core::iter::adapters::GenericShunt<core::iter::adapters::map::Map<core::slice::iter::Iter<u32>, <stunt_render::world_stream::WorldStream>::append::{closure#3}>, core::result::Result<!, stunt_render::world_stream::SliceOutsideSource>>>>::from_iter: 783,930 -> 0 (-783,930)
    * llvm::SmallPtrSetImplBase::insert_imp_big(void const*): 218,668,399 -> 217,940,034 (-728,365)
    * __memcpy_avx_unaligned_erms: 515,594,468 -> 514,995,028 (-599,440)
    * llvm::SmallPtrSetImplBase::doFind(void const*) const: 58,832,905 -> 58,430,507 (-402,398)
    * llvm::SDNode::Profile(llvm::FoldingSetNodeID&) const: 50,522,563 -> 50,262,877 (-259,686)
    * llvm::SmallPtrSetImplBase::Grow(unsigned int): 63,535,265 -> 63,324,815 (-210,450)
    * <stunt_render::world_stream::WorldStream>::restage: 2,457,764 -> 2,659,517 (+201,753)
    * realloc: 21,295,216 -> 21,122,217 (-172,999)
    * llvm::MachineBlockFrequencyInfo::getBlockFreq(llvm::MachineBasicBlock const*) const: 20,105,318 -> 19,934,983 (-170,335)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
