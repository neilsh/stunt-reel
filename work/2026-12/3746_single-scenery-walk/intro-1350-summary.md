# Instruction counts

## 1350..=1379

Baseline `base`, 3 repeats: whole-run range 4,747,509, outside the allocator 5,080,050.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 34,150,760,067 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 32,120,151,310 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 34,153,959,233 (+3,199,166, +0.0094%), 0.7x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 32,119,780,907 (-370,403, -0.0012%), 0.1x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <stunt_render::mesh::GpuModel>::in_frustum: 10,143,449 -> 0 (-10,143,449)
    * <stunt_render::mesh::Frustum>::classify: 0 -> 7,770,210 (+7,770,210)
    * <hashbrown::map::HashMap<(u32, u32), ([u32; 3], core::option::Option<u8>), std::hash::random::RandomState>>::remove::<(u32, u32)>: 6,532,190 -> 0 (-6,532,190)
    * <stunt_render::scene_renderer::SceneRenderer>::prepare_view: 16,084,054 -> 22,208,009 (+6,123,955)
    * <stunt_render::mesh::VisibleWalk>::is_visible: 3,449,720 -> 0 (-3,449,720)
    * ???: 17,117,149,015 -> 17,120,583,590 (+3,434,575)
    * stunt_render::mesh::node_visible: 0 -> 3,406,970 (+3,406,970)
    * stunt_render::outline::outlined_cut: 16,926,924 -> 19,873,830 (+2,946,906)
    * __memcpy_avx_unaligned_erms: 507,123,577 -> 509,701,296 (+2,577,719)
    * <stunt_render::mesh::WalkPlan>::push_subtree: 0 -> 1,877,125 (+1,877,125)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
