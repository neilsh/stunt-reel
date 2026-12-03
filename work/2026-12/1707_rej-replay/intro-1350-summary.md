# Instruction counts

## 1350..=1379

Baseline `base`, 3 repeats: whole-run range 3,577,819, outside the allocator 1,879,022.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 26,072,314,908 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 24,550,269,543 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 26,077,969,451 (+5,654,543, +0.0217%), 1.6x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 24,554,325,240 (+4,055,697, +0.0165%), 2.2x the baseline's range
  * stores: DIFFER from the baseline's
  * top function differences, repeat 0 against the baseline's:
    * ???: 11,691,705,907 -> 11,677,955,034 (-13,750,873)
    * stunt_render::outline::outlined_with_words: 0 -> 11,690,707 (+11,690,707)
    * stunt_render::gouraud::outlined_shape: 13,168,207 -> 1,839,544 (-11,328,663)
    * <stunt_core::contracts::shape::VisibilityCondition as core::cmp::PartialEq>::eq: 0 -> 5,537,141 (+5,537,141)
    * <stunt_core::contracts::shape::register_tape::RegisterTape>::replay: 0 -> 5,347,260 (+5,347,260)
    * <stunt_core::scene::projection::GateView>::holds: 38,758,456 -> 41,584,612 (+2,826,156)
    * __memset_avx2_unaligned_erms: 276,284,265 -> 277,398,146 (+1,113,881)
    * llvm::SmallPtrSetImplBase::insert_imp_big(void const*): 144,249,918 -> 145,219,598 (+969,680)
    * stunt_core::sod::tessellate::decode_sod_posed: 38,702,532 -> 37,800,848 (-901,684)
    * __memcpy_avx_unaligned_erms: 355,923,364 -> 355,164,214 (-759,150)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
