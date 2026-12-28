# Instruction counts

## 2500..=2529

Baseline `base`, 3 repeats: whole-run range 7,010,392, outside the allocator 7,548,894.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 44,891,249,370 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 42,453,691,167 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 44,895,007,378 (+3,758,008, +0.0084%), 0.5x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 42,458,314,242 (+4,623,075, +0.0109%), 0.6x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * _int_malloc: 625,601,909 -> 627,177,998 (+1,576,089)
    * ???: 21,924,752,731 -> 21,923,268,183 (-1,484,548)
    * <alloc::vec::Vec<u32> as alloc::vec::spec_from_iter::SpecFromIter<u32, core::iter::adapters::GenericShunt<core::iter::adapters::map::Map<core::slice::iter::Iter<u32>, <stunt_render::world_stream::WorldStream>::append::{closure#3}>, core::result::Result<!, stunt_render::world_stream::SliceOutsideSource>>>>::from_iter: 1,112,664 -> 0 (-1,112,664)
    * llvm::SmallPtrSetImplBase::doFind(void const*) const: 80,460,618 -> 81,370,400 (+909,782)
    * llvm::SmallPtrSetImplBase::insert_imp_big(void const*): 302,221,066 -> 303,129,876 (+908,810)
    * llvm::SmallPtrSetImplBase::Grow(unsigned int): 88,234,301 -> 88,676,527 (+442,226)
    * llvm::SDNode::Profile(llvm::FoldingSetNodeID&) const: 69,218,786 -> 68,831,833 (-386,953)
    * _int_free: 375,384,259 -> 375,022,666 (-361,593)
    * realloc: 27,236,355 -> 26,882,327 (-354,028)
    * <stunt_render::world_stream::WorldStream>::restage: 5,395,881 -> 5,698,893 (+303,012)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
