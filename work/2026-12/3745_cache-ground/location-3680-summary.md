# Instruction counts

## 3680..=3709

Baseline `base`, 3 repeats: whole-run range 724,008, outside the allocator 2,144,525.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 36,490,300,477 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 33,971,727,990 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 36,486,652,694 (-3,647,783, -0.0100%), 5.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 33,969,094,420 (-2,633,570, -0.0078%), 1.2x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * ???: 15,978,320,126 -> 15,974,009,744 (-4,310,382)
    * _int_malloc: 662,712,334 -> 665,135,854 (+2,423,520)
    * <alloc::vec::Vec<u32> as alloc::vec::spec_from_iter::SpecFromIter<u32, core::iter::adapters::GenericShunt<core::iter::adapters::map::Map<core::slice::iter::Iter<u32>, <stunt_render::world_stream::WorldStream>::append::{closure#3}>, core::result::Result<!, stunt_render::world_stream::SliceOutsideSource>>>>::from_iter: 909,648 -> 0 (-909,648)
    * unlink_chunk.isra.0: 96,597,129 -> 97,200,046 (+602,917)
    * llvm::SDNode::Profile(llvm::FoldingSetNodeID&) const: 50,580,278 -> 49,991,578 (-588,700)
    * malloc_consolidate: 130,226,199 -> 130,766,653 (+540,454)
    * llvm::GenericCycleInfo<llvm::GenericSSAContext<llvm::MachineFunction> >::getCycle(llvm::MachineBasicBlock const*) const: 16,493,099 -> 16,033,229 (-459,870)
    * llvm::SmallPtrSetImplBase::doFind(void const*) const: 55,972,509 -> 56,383,020 (+410,511)
    * stunt_render::coplanar::ties: 241,252,636 -> 241,656,485 (+403,849)
    * llvm::MachineBlockFrequencyInfo::getBlockFreq(llvm::MachineBasicBlock const*) const: 20,404,279 -> 20,045,558 (-358,721)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
