# Instruction counts

## 1350..=1379

Baseline `base`, 3 repeats: whole-run range 5,294,975, outside the allocator 2,042,131.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 9,931,082,141 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 9,220,772,145 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 9,930,681,387 (-400,754, -0.0040%), 0.1x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 9,220,987,100 (+214,955, +0.0023%), 0.1x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * ???: 3,429,766,359 -> 3,427,875,617 (-1,890,742)
    * __memcpy_avx_unaligned_erms: 221,750,789 -> 221,040,053 (-710,736)
    * _int_malloc: 168,465,638 -> 168,062,553 (-403,085)
    * llvm::SDNode::Profile(llvm::FoldingSetNodeID&) const: 12,416,803 -> 12,179,727 (-237,076)
    * llvm::GenericCycleInfo<llvm::GenericSSAContext<llvm::MachineFunction> >::getCycle(llvm::MachineBasicBlock const*) const: 5,382,277 -> 5,219,266 (-163,011)
    * unlink_chunk.isra.0: 22,558,477 -> 22,408,763 (-149,714)
    * stunt_core::world::mesh::build_world_ir_with: 53,094,967 -> 53,017,379 (-77,588)
    * llvm::FoldingSetBase::FindNodeOrInsertPos(llvm::FoldingSetNodeID const&, void*&, llvm::FoldingSetBase::FoldingSetInfo const&): 15,348,894 -> 15,287,828 (-61,066)
    * llvm::MachineBlockFrequencyInfo::getBlockFreq(llvm::MachineBasicBlock const*) const: 3,254,363 -> 3,314,654 (+60,291)
    * <core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::world::scenery::Placement>, stunt_core::world::assemble::build_world_as::{closure#5}> as core::iter::traits::iterator::Iterator>::fold::<(), core::iter::traits::iterator::Iterator::for_each::call<bool, <alloc::vec::Vec<bool>>::extend_trusted<core::iter::adapters::map::Map<core::slice::iter::Iter<stunt_core::world::scenery::Placement>, stunt_core::world::assemble::build_world_as::{closure#5}>>::{closure#0}>::{closure#0}>: 1,788,669 -> 1,839,664 (+50,995)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
