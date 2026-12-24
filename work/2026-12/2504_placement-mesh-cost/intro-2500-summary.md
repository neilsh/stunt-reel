# Instruction counts

## 2500..=2529

Baseline `base`, 3 repeats: whole-run range 1,064,069, outside the allocator 2,614,311.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 32,407,891,511 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 30,653,542,689 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 32,375,040,216 (-32,851,295, -0.1014%), 30.9x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 30,620,537,178 (-33,005,511, -0.1077%), 12.6x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <&mut core::array::drain::Drain<u32, <core::ops::try_trait::NeverShortCircuit<core::option::Option<(usize, &stunt_core::contracts::shape::SodVertex, [f32; 3])>>>::wrap_mut_1<u32, stunt_core::world::mesh::prop_triangle::{closure#0}>::{closure#0}> as core::ops::function::FnMut<(usize,)>>::call_mut: 10,812,078 -> 0 (-10,812,078)
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 102,080,859 -> 93,307,896 (-8,772,963)
    * stunt_core::world::terrain::prop_overlay_vertices: 8,341,523 -> 0 (-8,341,523)
    * <core::iter::adapters::map::Map<core::slice::iter::Iter<[u32; 3]>, <stunt_core::world::mesh::Scratch>::classify::{closure#0}> as core::iter::traits::iterator::Iterator>::fold::<(), core::iter::traits::iterator::Iterator::for_each::call<core::option::Option<stunt_core::world::mesh::Classified>, <alloc::vec::Vec<core::option::Option<stunt_core::world::mesh::Classified>>>::extend_trusted<core::iter::adapters::map::Map<core::slice::iter::Iter<[u32; 3]>, <stunt_core::world::mesh::Scratch>::classify::{closure#0}>>::{closure#0}>::{closure#0}>: 0 -> 5,286,943 (+5,286,943)
    * stunt_core::world::mesh::push_prop_mesh: 7,390,189 -> 2,634,622 (-4,755,567)
    * ???: 16,212,904,365 -> 16,208,636,917 (-4,267,448)
    * <stunt_core::contracts::shape::SodModelIr>::extent: 4,582,208 -> 461,364 (-4,120,844)
    * stunt_core::world::assemble::build_world_placed: 25,903,751 -> 29,871,299 (+3,967,548)
    * <stunt_core::world::unbaked::UnbakedProps>::baked_extent: 3,967,063 -> 0 (-3,967,063)
    * <[u32; 3]>::try_map::<core::ops::try_trait::NeverShortCircuit<core::option::Option<(usize, &stunt_core::contracts::shape::SodVertex, [f32; 3])>>, <core::ops::try_trait::NeverShortCircuit<core::option::Option<(usize, &stunt_core::contracts::shape::SodVertex, [f32; 3])>>>::wrap_mut_1<u32, stunt_core::world::mesh::prop_triangle::{closure#0}>::{closure#0}>: 0 -> 3,953,700 (+3,953,700)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
