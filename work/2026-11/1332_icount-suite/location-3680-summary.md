# Instruction counts

## 3680..=3709

Baseline `base`, 3 repeats: whole-run range 2,029,303, outside the allocator 522,653.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 20,736,297,761 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 19,494,834,672 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 20,736,015,084 (-282,677, -0.0014%), 0.1x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 19,495,280,529 (+445,857, +0.0023%), 0.9x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * _int_malloc: 301,797,698 -> 301,234,934 (-562,764)
    * <hashbrown::map::HashMap<usize, (), std::hash::random::RandomState>>::insert: 10,747,777 -> 11,126,672 (+378,895)
    * __memcpy_avx_unaligned_erms: 386,354,317 -> 386,089,826 (-264,491)
    * ???: 4,305,605,408 -> 4,305,869,485 (+264,077)
    * unlink_chunk.isra.0: 41,677,568 -> 41,559,865 (-117,703)
    * <stunt_core::scene::film::FilmScene>::drawn_only: 2,724,772 -> 2,633,400 (-91,372)
    * <core::iter::adapters::map::Map<core::iter::adapters::zip::Zip<core::iter::adapters::zip::Zip<core::slice::iter::Iter<stunt_core::world::scenery::Placement>, core::slice::iter::Iter<bool>>, core::iter::adapters::chain::Chain<core::iter::adapters::copied::Copied<core::slice::iter::Iter<core::option::Option<stunt_core::world::placed::MeshSpans>>>, core::iter::sources::repeat::Repeat<core::option::Option<stunt_core::world::placed::MeshSpans>>>>, <stunt_core::world::placed::PlacementRecords>::new::{closure#0}> as core::iter::traits::iterator::Iterator>::fold::<(), core::iter::traits::iterator::Iterator::for_each::call<stunt_core::world::placed::PlacementRecord, <alloc::vec::Vec<stunt_core::world::placed::PlacementRecord>>::extend_trusted<core::iter::adapters::map::Map<core::iter::adapters::zip::Zip<core::iter::adapters::zip::Zip<core::slice::iter::Iter<stunt_core::world::scenery::Placement>, core::slice::iter::Iter<bool>>, core::iter::adapters::chain::Chain<core::iter::adapters::copied::Copied<core::slice::iter::Iter<core::option::Option<stunt_core::world::placed::MeshSpans>>>, core::iter::sources::repeat::Repeat<core::option::Option<stunt_core::world::placed::MeshSpans>>>>, <stunt_core::world::placed::PlacementRecords>::new::{closure#0}>>::{closure#0}>::{closure#0}>: 6,365,395 -> 6,412,566 (+47,171)
    * malloc_consolidate: 68,156,497 -> 68,199,730 (+43,233)
    * llvm::SDNode::Profile(llvm::FoldingSetNodeID&) const: 16,163,665 -> 16,195,011 (+31,346)
    * <hashbrown::raw::RawTable<(usize, ())>>::remove_entry::<hashbrown::map::equivalent_key<usize, usize, ()>::{closure#0}>: 9,421,462 -> 9,390,553 (-30,909)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
