# Instruction counts

## 3680..=3709

Baseline `base`, 3 repeats: whole-run range 4,227,456, outside the allocator 2,801,605.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 35,849,543,512 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 33,771,476,509 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 35,841,481,762 (-8,061,750, -0.0225%), 1.9x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 33,763,743,434 (-7,733,075, -0.0229%), 2.8x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * ???: 13,392,088,370 -> 13,371,693,702 (-20,394,668)
    * <stunt_core::contracts::shape::VisibilityCondition as core::cmp::PartialEq>::eq: 0 -> 6,324,362 (+6,324,362)
    * stunt_render::outline::outlined_with_words: 0 -> 4,064,535 (+4,064,535)
    * stunt_render::gouraud::outlined_shape: 4,856,442 -> 971,326 (-3,885,116)
    * <stunt_core::scene::projection::GateView>::holds: 51,759,278 -> 55,499,133 (+3,739,855)
    * <stunt_core::contracts::shape::register_tape::RegisterTape>::replay: 0 -> 2,126,880 (+2,126,880)
    * __memset_avx2_unaligned_erms: 347,009,932 -> 348,466,995 (+1,457,063)
    * <stunt_core::sod::vm::Vm>::run: 30,604,951 -> 32,055,241 (+1,450,290)
    * stunt_core::sod::tessellate::decode_sod_posed: 42,578,945 -> 41,380,947 (-1,197,998)
    * unlink_chunk.isra.0: 74,362,609 -> 73,707,944 (-654,665)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
