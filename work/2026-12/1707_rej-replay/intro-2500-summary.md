# Instruction counts

## 2500..=2529

Baseline `base`, 3 repeats: whole-run range 2,401,089, outside the allocator 2,783,035.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 29,553,293,143 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 27,901,124,957 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 29,563,538,943 (+10,245,800, +0.0347%), 4.3x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 27,909,968,305 (+8,843,348, +0.0317%), 3.2x the baseline's range
  * stores: DIFFER from the baseline's
  * top function differences, repeat 0 against the baseline's:
    * stunt_render::outline::outlined_with_words: 0 -> 13,353,029 (+13,353,029)
    * stunt_render::gouraud::outlined_shape: 15,740,237 -> 2,772,893 (-12,967,344)
    * ???: 13,640,566,049 -> 13,628,831,783 (-11,734,266)
    * <stunt_core::contracts::shape::VisibilityCondition as core::cmp::PartialEq>::eq: 0 -> 8,624,878 (+8,624,878)
    * <stunt_core::contracts::shape::register_tape::RegisterTape>::replay: 0 -> 4,600,596 (+4,600,596)
    * __memcpy_avx_unaligned_erms: 380,962,301 -> 382,749,345 (+1,787,044)
    * <stunt_core::scene::projection::GateView>::holds: 23,644,296 -> 25,349,814 (+1,705,518)
    * stunt_core::sod::tessellate::decode_sod_posed: 44,272,192 -> 42,877,588 (-1,394,604)
    * _int_malloc: 433,144,863 -> 434,177,486 (+1,032,623)
    * __memset_avx2_unaligned_erms: 300,792,972 -> 301,746,080 (+953,108)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
