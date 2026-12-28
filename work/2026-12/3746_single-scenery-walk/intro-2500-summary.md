# Instruction counts

## 2500..=2529

Baseline `base`, 3 repeats: whole-run range 2,633,737, outside the allocator 2,732,444.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 44,220,611,937 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 41,819,407,816 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 44,220,407,908 (-204,029, -0.0005%), 0.1x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 41,817,396,274 (-2,011,542, -0.0048%), 0.7x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <hashbrown::map::HashMap<(u32, u32), ([u32; 3], core::option::Option<u8>), std::hash::random::RandomState>>::remove::<(u32, u32)>: 7,287,644 -> 0 (-7,287,644)
    * ???: 21,619,665,909 -> 21,625,709,571 (+6,043,662)
    * <stunt_render::mesh::GpuModel>::in_frustum: 3,476,898 -> 0 (-3,476,898)
    * <stunt_render::mesh::VisibleWalk>::is_visible: 3,292,392 -> 0 (-3,292,392)
    * stunt_render::outline::outlined_cut: 20,879,667 -> 24,154,424 (+3,274,757)
    * stunt_render::mesh::node_visible: 0 -> 3,157,254 (+3,157,254)
    * <stunt_render::scene_renderer::SceneRenderer>::prepare_view: 8,085,469 -> 11,143,314 (+3,057,845)
    * <stunt_render::mesh::VisibleWalk>::collect_world: 3,008,616 -> 0 (-3,008,616)
    * <stunt_render::mesh::Frustum>::classify: 0 -> 2,965,044 (+2,965,044)
    * <stunt_render::mesh::WalkPlan>::push_subtree: 0 -> 1,877,125 (+1,877,125)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
