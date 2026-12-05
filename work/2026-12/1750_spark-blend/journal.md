# Journal: spark blend options

## 2026-12-05: Spark blend options recorded

- **Question**: do the plan's blends B (`over`), C (`halo`) and D (`hot`), and S1 (sparks under the walk's sprites), keep the modern look's sparks visible over INTRO's sand, against today's additive A?
- **Method**: the `--sparks` and `--sparks-under-sprites` switches on this branch; release `stuntreel --look modern --bloom --headless --software-only --width 640 --height 400 --fps 50 --video` on lavapipe over `stisldem` INTRO 2700..=2850 and CTRY 830..=980, one clip per option, tiled with ffmpeg; the still crops INTRO tick 2741 (200x110 at 200,170) and CTRY tick 881 (320x200 at 160,100), each scaled 2x.
  The GPU test `the_spark_blends_stand_out_over_bright_ground` sums the RGB distance from the cels frame over the pixels the spheres leave uncovered, at age 0.375 in front of an unshaded wall in the palette index nearest (224, 196, 128).
- **Result**:
  - In the clips the sparks are specks one or two pixels across at 640x400 in both films, and the five options are hard to tell apart by eye: ![INTRO tick 2741 and CTRY tick 881, options A, B, C, D and S1](images/intro-2741-ctry-881-spark-blends.png)
  - In the GPU test, `halo` and `hot` stand out more than `added`; `over` stood out 0.71 of `added` (3136 against 4419), its deep orange rim and white core averaging toward the sand's colour across a streak that is a pixel or two wide.
- **Conclusion**: at these films' camera distances the blend changes little; a spark's width (`reach * 0.035`, `particles.rs`) bounds what any blend can show.
  Neil picks the default from the clips; a wider spark is a candidate if none reads well.
