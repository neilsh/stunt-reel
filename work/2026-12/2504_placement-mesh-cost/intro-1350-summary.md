# Instruction counts

## 1350..=1379

Baseline `base`, 3 repeats: whole-run range 6,197,644, outside the allocator 6,335,334.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 29,085,945,037 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 27,427,051,893 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 29,054,930,444 (-31,014,593, -0.1066%), 5.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 27,394,068,630 (-32,983,263, -0.1203%), 5.2x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <&mut core::array::drain::Drain<u32, <core::ops::try_trait::NeverShortCircuit<core::option::Option<(usize, &stunt_core::contracts::shape::SodVertex, [f32; 3])>>>::wrap_mut_1<u32, stunt_core::world::mesh::prop_triangle::{closure#0}>::{closure#0}> as core::ops::function::FnMut<(usize,)>>::call_mut: 10,812,078 -> 0 (-10,812,078)
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 100,530,014 -> 91,758,866 (-8,771,148)
    * stunt_core::world::terrain::prop_overlay_vertices: 8,341,523 -> 0 (-8,341,523)
    * <core::iter::adapters::map::Map<core::slice::iter::Iter<[u32; 3]>, <stunt_core::world::mesh::Scratch>::classify::{closure#0}> as core::iter::traits::iterator::Iterator>::fold::<(), core::iter::traits::iterator::Iterator::for_each::call<core::option::Option<stunt_core::world::mesh::Classified>, <alloc::vec::Vec<core::option::Option<stunt_core::world::mesh::Classified>>>::extend_trusted<core::iter::adapters::map::Map<core::slice::iter::Iter<[u32; 3]>, <stunt_core::world::mesh::Scratch>::classify::{closure#0}>>::{closure#0}>::{closure#0}>: 0 -> 5,286,943 (+5,286,943)
    * stunt_core::world::mesh::push_prop_mesh: 7,390,189 -> 2,634,622 (-4,755,567)
    * <stunt_core::contracts::shape::SodModelIr>::extent: 4,582,208 -> 461,364 (-4,120,844)
    * <stunt_core::world::unbaked::UnbakedProps>::baked_extent: 3,967,063 -> 0 (-3,967,063)
    * stunt_core::world::assemble::build_world_placed: 25,903,376 -> 29,869,102 (+3,965,726)
    * <[u32; 3]>::try_map::<core::ops::try_trait::NeverShortCircuit<core::option::Option<(usize, &stunt_core::contracts::shape::SodVertex, [f32; 3])>>, <core::ops::try_trait::NeverShortCircuit<core::option::Option<(usize, &stunt_core::contracts::shape::SodVertex, [f32; 3])>>>::wrap_mut_1<u32, stunt_core::world::mesh::prop_triangle::{closure#0}>::{closure#0}>: 0 -> 3,953,700 (+3,953,700)
    * stunt_core::world::mesh::build_world_ir_with::{closure#0}: 0 -> 3,199,370 (+3,199,370)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
