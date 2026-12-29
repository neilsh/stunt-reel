# Instruction counts

## 3680..=3709

Baseline `base`, 3 repeats: whole-run range 5,196,935, outside the allocator 4,474,834.

* `base` (3 repeats), median, change, multiple of range:
  * whole run: 35,960,155,423 (+0, +0.0000%), 0.0x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 33,471,254,239 (+0, +0.0000%), 0.0x the baseline's range
* `new` (3 repeats), median, change, multiple of range:
  * whole run: 35,989,157,870 (+29,002,447, +0.0807%), 5.6x the baseline's range
  * outside glibc's `malloc.c` and `memmove`: 33,497,674,934 (+26,420,695, +0.0789%), 5.9x the baseline's range
  * stores: same
  * top function differences, repeat 0 against the baseline's:
    * <stunt_render::mesh::WalkPlan>::push_subtree: 0 -> 31,472,330 (+31,472,330)
    * <stunt_render::mesh::VisibleWalk>::collect_world: 11,882,647 -> 0 (-11,882,647)
    * <stunt_render::mesh::Frustum>::classify: 0 -> 5,198,069 (+5,198,069)
    * <stunt_render::mesh::GpuModel>::in_frustum: 3,364,480 -> 0 (-3,364,480)
    * <stunt_render::scene_renderer::SceneRenderer>::prepare_view: 9,844,522 -> 12,838,128 (+2,993,606)
    * _int_malloc: 652,348,588 -> 655,306,782 (+2,958,194)
    * <stunt_render::mesh::GpuModel>::collect_world_meshes: 0 -> 2,279,882 (+2,279,882)
    * __memcpy_avx_unaligned_erms: 551,444,822 -> 553,265,971 (+1,821,149)
    * <stunt_render::mesh::VisibleWalk>::is_visible: 1,311,964 -> 0 (-1,311,964)
    * ???: 15,751,942,313 -> 15,753,174,459 (+1,232,146)

One span's repeat range does not bound another's: the allocator's noise differs by film and span, and a difference of two spans adds both spans' noise.
