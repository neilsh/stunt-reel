# Instruction counts

## 3680..=3709

Baseline `base`, 3 repeats: whole-run range 5,791,789, outside the allocator 4,052,647.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 39,218,112,659 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 36,856,386,391 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 38,580,869,421 (-637,243,238, -1.6249%), 110.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 36,264,014,544 (-592,371,847, -1.6072%), 146.2x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * stunt_core::world::terrain::prop_overlay_vertices: 343,006,001 -> 0 (-343,006,001)
    * <&mut core::array::drain::Drain<u32, <core::ops::try_trait::NeverShortCircuit<core::option::Option<(usize, &stunt_core::contracts::shape::SodVertex, [f32; 3])>>>::wrap_mut_1<u32, stunt_core::world::mesh::prop_triangle::{closure#0}>::{closure#0}> as core::ops::function::FnMut<(usize,)>>::call_mut: 164,871,831 -> 0 (-164,871,831)
    * stunt_core::world::mesh::push_prop_mesh: 150,903,346 -> 66,708,945 (-84,194,401)
    * <core::iter::adapters::map::Map<core::slice::iter::Iter<[u32; 3]>, <stunt_core::world::mesh::Scratch>::classify::{closure#0}> as core::iter::traits::iterator::Iterator>::fold::<(), core::iter::traits::iterator::Iterator::for_each::call<core::option::Option<stunt_core::world::mesh::Classified>, <alloc::vec::Vec<core::option::Option<stunt_core::world::mesh::Classified>>>::extend_trusted<core::iter::adapters::map::Map<core::slice::iter::Iter<[u32; 3]>, <stunt_core::world::mesh::Scratch>::classify::{closure#0}>>::{closure#0}>::{closure#0}>: 0 -> 83,387,241 (+83,387,241)
    * stunt_core::world::assemble::build_world_placed: 100,513,883 -> 161,804,531 (+61,290,648)
    * <stunt_core::world::unbaked::UnbakedProps>::baked_extent: 61,263,307 -> 0 (-61,263,307)
    * <stunt_core::contracts::shape::SodModelIr>::extent: 66,880,657 -> 6,089,923 (-60,790,734)
    * <[u32; 3]>::try_map::<core::ops::try_trait::NeverShortCircuit<core::option::Option<(usize, &stunt_core::contracts::shape::SodVertex, [f32; 3])>>, <core::ops::try_trait::NeverShortCircuit<core::option::Option<(usize, &stunt_core::contracts::shape::SodVertex, [f32; 3])>>>::wrap_mut_1<u32, stunt_core::world::mesh::prop_triangle::{closure#0}>::{closure#0}>: 0 -> 58,765,722 (+58,765,722)
    * <std::hash::random::DefaultHasher as core::hash::Hasher>::write: 619,400,677 -> 567,833,901 (-51,566,776)
    * stunt_core::world::mesh::build_world_ir_with: 101,382,709 -> 70,775,848 (-30,606,861)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
