# Instruction counts

## 2500..=2529

Baseline `base`, 3 repeats: whole-run range 4,226,171, outside the allocator 576,673.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 11,152,002,498 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 10,353,082,562 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 11,151,398,980 (-603,518, -0.0054%), 0.1x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 10,353,085,719 (+3,157, +0.0000%), 0.0x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * __memcpy_avx_unaligned_erms: 252,811,149 -> 254,067,679 (+1,256,530)
    * ???: 4,043,749,940 -> 4,044,342,069 (+592,129)
    * _int_malloc: 187,977,708 -> 188,476,225 (+498,517)
    * llvm::GenericCycleInfo<llvm::GenericSSAContext<llvm::MachineFunction> >::getCycle(llvm::MachineBasicBlock const*) const: 7,303,079 -> 6,849,685 (-453,394)
    * llvm::SDNode::Profile(llvm::FoldingSetNodeID&) const: 16,067,366 -> 15,725,661 (-341,705)
    * llvm::GenericCycleInfo<llvm::GenericSSAContext<llvm::MachineFunction> >::getCycleDepth(llvm::MachineBasicBlock const*) const: 3,281,442 -> 3,112,955 (-168,487)
    * unlink_chunk.isra.0: 25,184,655 -> 25,307,075 (+122,420)
    * llvm::SmallPtrSetImplBase::doFind(void const*) const: 5,456,987 -> 5,530,367 (+73,380)
    * malloc: 77,591,736 -> 77,657,117 (+65,381)
    * llvm::MachineBlockFrequencyInfo::getBlockFreq(llvm::MachineBasicBlock const*) const: 4,321,761 -> 4,378,026 (+56,265)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
